//! The running app: reacts to the window, the menu and the player.

mod frame;
mod services;

use crate::{
    bridge::{self, Command, Message, PlayerState},
    cover::Colours,
    discord::{self, Discord},
    log::log,
    lyrics::{self, Song},
    nav,
    panel::{Panel, Switch},
    platform::{self, Frame, Shell},
    remote::{Name, Remote},
    settings::{self, Blur, Look, Settings},
    timing::Timing,
    tray::{Action, Sleep, Tray},
    update, web, UserEvent,
};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::EventLoopProxy,
    monitor::MonitorHandle,
    window::{Fullscreen, Window},
};
use wry::{WebContext, WebView};

const FIRST_UPDATE_CHECK: Duration = Duration::from_secs(20);
const CRASH_PAUSE: Duration = Duration::from_secs(30);

pub struct App {
    // Dropped in this order: the shell and the frame must let go of the window first.
    shell: Shell,
    frame: Frame,
    webview: WebView,
    panel: Option<Panel>,
    window: Window,
    tray: Tray,
    proxy: EventLoopProxy<UserEvent>,
    settings: Settings,
    data_dir: PathBuf,
    player: PlayerState,
    /// Whether the panel is wanted on screen. A closed one is kept for a while.
    panel_open: bool,
    /// Whether its page has loaded. Until then it cannot be shown.
    panel_ready: bool,
    /// The page it was opened at, and whether with the keyboard.
    panel_page: &'static str,
    panel_keys: bool,
    panel_drawn: bool,
    panel_drop_at: Option<Instant>,
    /// Whether YouTube's top bar can take the place of the title bar.
    bar_ready: bool,
    /// Whether it does.
    frameless: bool,
    covers: frame::Covers,
    /// The look, blur and colours that the backdrop was last made for.
    painted: Option<((Look, Blur, bool), Colours)>,
    /// The backdrop as the pages get it.
    picture: Option<String>,
    /// Whether the player's page has the typeface of the Floating look.
    font_sent: bool,
    /// What the two pages were last told about the window.
    told_page: serde_json::Value,
    told_panel: serde_json::Value,
    equaliser_failed: bool,
    discord: Discord,
    discord_status: discord::Status,
    remote: Option<Remote>,
    remote_error: Option<String>,
    /// Answers to `rustube.local` while phone control is on.
    name: Option<Name>,
    /// The name it got, which can be a longer one.
    phone_name: Option<String>,
    lyrics_open: bool,
    /// The song whose lyrics were last asked for.
    lyrics_song: Option<Song>,
    /// How often that song was looked up, in case its length keeps changing.
    lyrics_tries: u32,
    /// Lyrics found since the app started, shared with phones.
    library: Arc<lyrics::Library>,
    timing: Timing,
    /// What Rustube Music could not find on YouTube's page, if it was changed.
    missing: Vec<String>,
    update: update::Status,
    /// A downloaded version and its installer. It stays when a later check fails.
    ready: Option<(String, PathBuf)>,
    update_check_at: Instant,
    /// How often it has looked for an installer that was not there yet.
    installer_tries: u32,
    /// False when another copy or the installer asked this one to close.
    install_on_exit: bool,
    /// Start the new version after installing it.
    restart: bool,
    /// Set while a page other than the player is open, such as sign-in.
    foreign_host: Option<String>,
    /// False while the player's page is loading.
    loaded: bool,
    /// Phones' questions that came while it was loading.
    held: Vec<Command>,
    /// False while the app is only in the tray.
    shown: bool,
    mini: bool,
    fullscreen: bool,
    sleep: Sleep,
    sleep_at: Option<Instant>,
    /// The clock time that belongs to it.
    sleep_until: Option<String>,
    /// Whether the window could be seen when last checked.
    seen: bool,
    /// Whether the web view was last told that people can see it.
    drawing: bool,
    /// Whether the open page has played a song yet.
    has_played: bool,
    crashed_at: Option<Instant>,
}

impl App {
    pub fn new(
        window: Window,
        webview: WebView,
        tray: Tray,
        proxy: EventLoopProxy<UserEvent>,
        settings: Settings,
        data_dir: PathBuf,
        shown: bool,
    ) -> Self {
        // The shell comes second, because it can hold back news from the frame.
        let frame = Frame::new(&window, &webview);
        let (p, q) = (proxy.clone(), proxy.clone());
        let shell = Shell::new(
            &window,
            move |command| {
                let _ = p.send_event(UserEvent::Command(command));
            },
            move || {
                let _ = q.send_event(UserEvent::Resized);
            },
        );
        if settings.global_shortcuts {
            shell.set_shortcuts(true);
        }
        let p = proxy.clone();
        platform::watch_fullscreen(&webview, move |full| {
            let _ = p.send_event(UserEvent::Fullscreen(full));
        });
        let p = proxy.clone();
        platform::watch_crash(&webview, move || {
            let _ = p.send_event(UserEvent::Crashed);
        });
        tray.set_window_visible(shown);
        if platform::starts_with_system() {
            // The program may have moved since, for example by installing it.
            platform::set_starts_with_system(true);
        }
        let p = proxy.clone();
        let discord = Discord::start(move |status| {
            let _ = p.send_event(UserEvent::Discord(status));
        });
        let timing = Timing::load(&data_dir);
        let mut app = Self {
            shell,
            frame,
            webview,
            panel: None,
            window,
            tray,
            proxy,
            settings,
            data_dir,
            player: PlayerState::default(),
            panel_open: false,
            panel_ready: false,
            panel_page: "controls",
            panel_keys: false,
            panel_drawn: false,
            panel_drop_at: None,
            bar_ready: false,
            frameless: false,
            covers: frame::Covers::default(),
            painted: None,
            picture: None,
            font_sent: false,
            told_page: serde_json::Value::Null,
            told_panel: serde_json::Value::Null,
            equaliser_failed: false,
            discord,
            discord_status: discord::Status::Off,
            remote: None,
            remote_error: None,
            name: None,
            phone_name: None,
            lyrics_open: false,
            lyrics_song: None,
            lyrics_tries: 0,
            library: Arc::default(),
            timing,
            missing: Vec::new(),
            update: update::Status::Idle,
            ready: None,
            update_check_at: Instant::now() + FIRST_UPDATE_CHECK,
            installer_tries: 0,
            install_on_exit: true,
            restart: false,
            foreign_host: None,
            loaded: false,
            held: Vec::new(),
            shown,
            mini: false,
            fullscreen: false,
            sleep: Sleep::Off,
            sleep_at: None,
            sleep_until: None,
            seen: true,
            drawing: true,
            has_played: false,
            crashed_at: None,
        };
        app.apply_discord();
        app.apply_phone();
        app.refresh_frame();
        app
    }

    /// Runs after everything that happens. Returns when to run again if nothing does.
    pub fn tick(&mut self) -> Option<Instant> {
        if self.sleep_at.is_some_and(|at| Instant::now() >= at) {
            log(format_args!("sleep timer finished"));
            self.set_sleep(Sleep::Off);
            if self.player.playing {
                self.send(Command::Fade);
            }
        }
        let updates = self.settings.auto_update;
        if updates && Instant::now() >= self.update_check_at {
            self.check_for_update();
        }
        self.drop_idle_panel();
        self.save_memory();
        let update_check = updates.then_some(self.update_check_at);
        [self.sleep_at, update_check, self.panel_drop_at]
            .into_iter()
            .flatten()
            .min()
    }

    /// Returns true when the app should quit.
    pub fn on_user_event(&mut self, event: UserEvent, context: &mut WebContext) -> bool {
        match event {
            UserEvent::Player(Message::Panel { keys }) => {
                if self.panel_open {
                    self.close_panel();
                } else {
                    self.open_panel("controls", keys, context);
                }
            }
            UserEvent::Player(message) => return self.on_message(message),
            UserEvent::Command(command) => {
                log(format_args!("command {command:?}"));
                self.send(command);
            }
            UserEvent::Phone(order) => self.on_phone(order),
            UserEvent::Page(url) => {
                let (home, _) = web::player_address();
                self.loaded = false;
                self.bar_ready = false;
                self.has_played = false;
                self.told_page = serde_json::Value::Null;
                self.font_sent = false;
                self.foreign_host = if web::is_player_page(&url, &home) {
                    None
                } else {
                    nav::host_of(&url)
                };
                if self.foreign_host.is_some() {
                    if self.mini {
                        self.set_mini(false); // a login page needs room
                    }
                    for question in std::mem::take(&mut self.held) {
                        self.ask_page(question);
                    }
                }
                // The new page reports its own state once it has loaded.
                self.set_player(PlayerState::default());
                self.refresh_frame();
            }
            UserEvent::Open(url) => {
                let _ = self.webview.load_url(&url);
            }
            UserEvent::Menu(event) => match self.tray.action(event.id()) {
                Some(Action::Open(page)) => self.open_panel(page, false, context),
                Some(action) => return self.on_action(action),
                None => {}
            },
            // A minimised window comes back instead of being hidden.
            UserEvent::TrayClicked => self.set_shown(!self.webview_visible()),
            UserEvent::SecondLaunch => self.set_shown(true),
            UserEvent::Fullscreen(full) => {
                if full && self.mini {
                    self.set_mini(false); // both at once would mix up the window's edges
                }
                self.fullscreen = full;
                self.refresh_frame(); // the title bar must be back before
                self.window
                    .set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
            }
            UserEvent::Crashed => {
                // If it ends again at once, loading it over and over does not help.
                let again = self.crashed_at.is_some_and(|t| t.elapsed() < CRASH_PAUSE);
                log(format_args!("the page crashed, again: {again}"));
                self.crashed_at = Some(Instant::now());
                // The buttons of a title bar were on that page, so Windows' own must
                // be back, and the mini player would be a strip that does nothing.
                self.loaded = false;
                self.bar_ready = false;
                if !again {
                    let _ = self.webview.reload();
                } else if self.mini {
                    self.set_mini(false);
                }
                self.refresh_frame();
            }
            UserEvent::Resized => {} // `tick` looks at the new state
            UserEvent::Panel(ask) => return self.on_ask(ask),
            UserEvent::Cover(art, found) => self.on_colours(art, found),
            UserEvent::Lyrics(song, found) => self.on_lyrics(song, found),
            UserEvent::Discord(status) => {
                log(format_args!("discord: {status:?}"));
                self.discord_status = status;
                self.refresh_panel();
            }
            UserEvent::PhoneSeen => {
                log(format_args!("a phone connected"));
                self.refresh_panel();
            }
            UserEvent::PhoneName(name) => {
                self.phone_name = name.filter(|_| self.name.is_some());
                self.refresh_panel();
            }
            UserEvent::Update(status) => {
                log(format_args!("update: {status:?}"));
                match &status {
                    update::Status::Ready(version, file) => {
                        self.ready = Some((version.clone(), file.clone()));
                    }
                    update::Status::UpToDate => self.ready = None,
                    update::Status::Soon(_) => self.wait_for_installer(),
                    _ => {} // whatever happens, a good installer stays good
                }
                self.tray
                    .set_update(self.ready.as_ref().map(|(version, _)| version.as_str()));
                self.update = status;
                self.refresh_panel();
            }
            UserEvent::HandOver => {
                self.install_on_exit = false;
                return true;
            }
        }
        false
    }

    /// Returns true when the app should quit.
    fn on_message(&mut self, message: Message) -> bool {
        match message {
            Message::Ready => {
                log(format_args!("page ready"));
                // A reloaded page has forgotten these.
                if self.mini {
                    self.show_mini(self.window.scale_factor());
                }
                if self.sleep == Sleep::EndOfSong {
                    self.send(Command::StopAtEnd(true));
                }
                self.send(Command::ArabicNames(self.settings.arabic_names));
                self.equaliser_failed = false;
                if self.settings.equaliser.on {
                    self.apply_equaliser();
                }
                self.lyrics_open = false;
                self.loaded = true;
                self.told_page = serde_json::Value::Null;
                self.font_sent = false;
                self.refresh_frame();
                for question in std::mem::take(&mut self.held) {
                    self.send(question);
                }
            }
            Message::State(state) => {
                log(format_args!("playing: {}", state.playing));
                self.set_player(*state);
            }
            Message::Panel { .. } => {} // handled where web views can be made
            Message::Bar { ready } => {
                log(format_args!("top bar usable: {ready}"));
                self.bar_ready = ready;
                self.refresh_frame();
            }
            Message::Window { act } => return self.on_act(act),
            Message::Mini => self.set_mini(!self.mini),
            Message::Drag => {
                if self.mini || self.frameless {
                    let _ = self.window.drag_window();
                }
            }
            Message::Stopped => self.set_sleep(Sleep::Off),
            Message::Lyrics { open } => {
                self.lyrics_open = open;
                self.lyrics_song = None;
                self.look_up_lyrics();
            }
            Message::Timing { id, seconds } => {
                self.timing.set(&id, seconds);
                self.tell_phones();
            }
            Message::Health { missing } => {
                log(format_args!("not found on the page: {missing:?}"));
                self.missing = missing;
                self.refresh_panel();
            }
            Message::EqFailed => {
                self.equaliser_failed = true;
                self.refresh_panel();
            }
            Message::Lists(lists) => {
                if let Some(remote) = &self.remote {
                    remote.set_lists(lists);
                }
            }
            Message::Answer { n, data } => {
                log(format_args!("answer {n}: {}", outline(&data)));
                if let Some(remote) = &self.remote {
                    remote.answer(n, data);
                }
            }
            Message::Log { text } => log(format_args!("page: {text}")),
        }
        false
    }

    fn on_action(&mut self, action: Action) -> bool {
        match action {
            Action::Toggle => self.send(Command::Toggle),
            Action::Next => self.send(Command::Next),
            Action::Previous => self.send(Command::Previous),
            Action::Mini => {
                self.set_mini(!self.mini);
                if !self.shown {
                    self.set_shown(true);
                }
            }
            Action::Lyrics => {
                if self.mini {
                    self.set_mini(false);
                }
                self.set_shown(true);
                self.send(Command::ToggleLyrics);
            }
            Action::Sleep(choice) => self.set_sleep(choice),
            Action::Open(_) => {} // handled where windows can be made
            Action::ShowOrHide => self.set_shown(!self.webview_visible()),
            Action::Reload => self.reload(),
            Action::CloseToTray => {
                self.set_switch(Switch::CloseToTray, !self.settings.close_to_tray);
            }
            Action::GlobalShortcuts => {
                self.set_switch(Switch::Shortcuts, !self.settings.global_shortcuts);
            }
            Action::StartWithSystem => {
                self.set_switch(Switch::Start, !platform::starts_with_system());
            }
            Action::Quit => return true,
        }
        false
    }

    fn reload(&mut self) {
        let _ = self.webview.load_url(&web::player_address().0);
    }

    /// Turns one of the switches that the menu and the side panel share.
    fn set_switch(&mut self, switch: Switch, on: bool) {
        match switch {
            Switch::CloseToTray => self.settings.close_to_tray = on,
            Switch::Shortcuts => {
                let taken = self.shell.set_shortcuts(on);
                if !taken.is_empty() {
                    platform::show_error(&format!(
                        "Another program already uses {}. The other shortcuts work.",
                        taken.join(", ")
                    ));
                }
                self.settings.global_shortcuts = on;
            }
            Switch::Start => {
                platform::set_starts_with_system(on);
            }
        }
        self.save_settings();
        self.tray.set_options(
            self.settings.close_to_tray,
            self.settings.global_shortcuts,
            platform::starts_with_system(), // what Windows actually kept
        );
        self.refresh_panel();
    }

    /// The close button, wherever it is. Returns true when the app should quit.
    fn on_close(&mut self) -> bool {
        if self.settings.close_to_tray {
            self.set_shown(false);
        }
        !self.settings.close_to_tray
    }

    pub fn on_window_event(&mut self, event: WindowEvent) -> bool {
        match event {
            WindowEvent::CloseRequested => return self.on_close(),
            WindowEvent::Resized(_) => {
                self.remember_window();
                if self.webview_visible() {
                    self.refresh_frame(); // it may be maximised now
                }
            }
            WindowEvent::Moved(_) => self.remember_window(),
            // Dragged to a monitor with another scale.
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if self.mini {
                    self.show_mini(scale_factor);
                }
                self.refresh_frame();
            }
            _ => {}
        }
        false
    }

    fn set_player(&mut self, state: PlayerState) {
        self.has_played |= state.playing;
        self.shell.set_playing(state.playing);
        let label = state.label();
        self.tray.set_player(state.playing, label.as_deref());
        self.window.set_title(&match (&self.foreign_host, &label) {
            // There is no address bar, so show which site is asking for a login.
            (Some(host), _) => format!("{host} - Rustube Music"),
            (None, Some(label)) => format!("{} - Rustube Music", bridge::shorten(label, 200)),
            (None, None) => "Rustube Music".to_owned(),
        });
        self.discord.show(&state);
        if let Some(remote) = &self.remote {
            remote.set_player(&state);
        }
        self.player = state;
        self.look_up_colours();
        self.tell_phones(); // the lyrics' timing belongs to the song
        self.look_up_lyrics();
    }

    fn set_sleep(&mut self, choice: Sleep) {
        if (choice == Sleep::EndOfSong) != (self.sleep == Sleep::EndOfSong) {
            self.send(Command::StopAtEnd(choice == Sleep::EndOfSong));
        }
        self.sleep = choice;
        let (at, until) = match choice {
            Sleep::Minutes(m) => (
                Some(Instant::now() + Duration::from_secs(u64::from(m) * 60)),
                platform::clock_in(m),
            ),
            _ => (None, None),
        };
        self.sleep_at = at;
        self.tray.set_sleep(choice, until.as_deref());
        self.sleep_until = until;
        self.tell_phones();
        self.refresh_panel();
    }

    fn set_shown(&mut self, shown: bool) {
        self.shown = shown;
        self.window.set_visible(shown);
        self.tray.set_window_visible(shown);
        if shown {
            self.window.set_minimized(false);
            self.window.set_focus();
            self.save_memory();
            let _ = self.webview.focus();
        } else {
            self.close_panel();
            self.save_settings();
        }
    }

    /// Shrinks the window to the mini player, which stays above other windows.
    fn set_mini(&mut self, mini: bool) {
        if self.mini == mini || (mini && (self.foreign_host.is_some() || self.fullscreen)) {
            self.tray.set_mini(self.mini);
            return;
        }
        if mini {
            self.close_panel();
            // The normal title bar has to be back before the window loses it.
            self.mini = true;
            self.refresh_frame();
            // From here on the page keeps the size it has.
            self.frame.hold(true);
            self.shell.hold_page_size(true);
        }
        self.mini = mini;
        self.tray.set_mini(mini);
        let window = &self.window;
        if mini {
            self.show_mini(window.scale_factor());
            window.set_maximized(false);
            window.set_min_inner_size(None::<LogicalSize<f64>>);
            platform::style_mini(window);
            window.set_decorations(false);
            let size: PhysicalSize<u32> = LogicalSize::<f64>::from(self.settings.mini.size())
                .to_physical(window.scale_factor());
            window.set_inner_size(size);
            let saved = self
                .settings
                .mini_place()
                .filter(|p| on_screen(window.available_monitors(), *p))
                .map(|(x, y)| PhysicalPosition::new(x, y));
            let corner =
                || platform::corner_position(window, size.width as i32, size.height as i32);
            if let Some(position) = saved.or_else(corner) {
                window.set_outer_position(position);
            }
            window.set_resizable(false);
            window.set_always_on_top(true);
        } else {
            window.set_always_on_top(false);
            window.set_resizable(true);
            window.set_decorations(true);
            window.set_min_inner_size(Some(LogicalSize::new(
                settings::MIN_WIDTH,
                settings::MIN_HEIGHT,
            )));
            // The monitor it was on may have been unplugged meanwhile.
            let place = self.settings.position;
            if let Some((x, y)) = place.filter(|p| on_screen(window.available_monitors(), *p)) {
                window.set_outer_position(PhysicalPosition::new(x, y));
            }
            // The steps above still report the small size. Only the last one counts.
            self.shell.hold_page_size(false);
            self.frame.hold(false);
            window.set_inner_size(LogicalSize::new(self.settings.width, self.settings.height));
            window.set_maximized(self.settings.maximized);
            self.send(Command::NoMini);
            self.refresh_frame();
            self.save_settings();
        }
    }

    /// Shows the mini player at the size for a monitor with this scale.
    fn show_mini(&self, scale: f64) {
        self.send(Command::Mini(
            self.settings.mini,
            (scale * 100.0).round() as u32,
        ));
    }

    fn send(&self, command: Command) {
        let _ = self.webview.evaluate_script(&command.script());
    }

    /// A window that nobody can see does not draw, and gives memory back.
    ///
    /// The page is never put to sleep, although WebView2 can do that. A song
    /// started after such a sleep counted as playing but stayed silent until
    /// someone opened the window. So a phone could not start the music.
    fn save_memory(&mut self) {
        let visible = self.webview_visible();
        if visible != self.seen {
            self.seen = visible;
            self.tray.set_window_visible(visible);
            if visible {
                self.look_up_lyrics(); // the song may have changed meanwhile
            }
            self.refresh_frame(); // an unseen panel need not draw
        }
        // A page that nobody has seen yet may not load its first song. When the
        // app starts hidden, the page is therefore told so only once it has played.
        let draw = visible || !self.has_played;
        if draw != self.drawing {
            self.drawing = draw;
            log(format_args!("drawing: {draw}, window visible: {visible}"));
            platform::save_memory(&self.webview, !draw);
        }
    }

    fn webview_visible(&self) -> bool {
        self.shown && !self.window.is_minimized()
    }

    fn remember_window(&mut self) {
        if !self.webview_visible() || self.fullscreen {
            return;
        }
        let position = self.window.outer_position().ok().map(|p| (p.x, p.y));
        if self.mini {
            let place = self.settings.mini_place();
            *place = position.or(*place);
            return;
        }
        self.settings.maximized = platform::is_maximized(&self.window);
        if self.settings.maximized {
            return; // keep the normal size for when it is restored
        }
        // Without a title bar the page is taller. Its rows are not saved, or the
        // window would grow a little with every start.
        let mut size = self.window.inner_size();
        size.height = size.height.saturating_sub(self.frame.gained_rows());
        let size = size.to_logical::<f64>(self.window.scale_factor());
        if size.width >= settings::MIN_WIDTH && size.height >= settings::MIN_HEIGHT {
            self.settings.width = size.width;
            self.settings.height = size.height;
        }
        self.settings.position = position.or(self.settings.position);
    }

    fn save_settings(&self) {
        if let Err(error) = self.settings.save(&self.data_dir.join("settings.json")) {
            log(format_args!("could not save settings: {error}"));
        }
    }
}

/// False for a saved position on a monitor that is no longer connected.
pub fn on_screen(mut monitors: impl Iterator<Item = MonitorHandle>, (x, y): (i32, i32)) -> bool {
    monitors.any(|m| {
        let (p, s) = (m.position(), m.size());
        let (right, bottom) = (p.x + s.width as i32, p.y + s.height as i32);
        x + 100 >= p.x && x + 100 < right && y + 10 >= p.y && y + 10 < bottom
    })
}

/// The kinds and numbers of blocks on a page, for the debug log. No titles.
fn outline(data: &serde_json::Value) -> String {
    let count = |v: &serde_json::Value| v.as_array().map_or(0, Vec::len);
    let Some(sections) = data["sections"].as_array() else {
        return if data.is_null() { "nothing" } else { "ok" }.to_owned();
    };
    let blocks: Vec<String> = sections
        .iter()
        .map(|s| {
            let items = s["items"].as_array().map_or(&[][..], Vec::as_slice);
            let without = |key: &str| {
                items
                    .iter()
                    .filter(|i| i[key].as_str().is_none_or(str::is_empty))
                    .count()
            };
            let dead = items
                .iter()
                .filter(|i| i["play"].is_null() && i["open"].is_null())
                .count();
            format!(
                "{}:{} noart={} nosub={} dead={dead}",
                s["kind"].as_str().unwrap_or("?"),
                items.len(),
                without("art"),
                without("sub"),
            )
        })
        .collect();
    format!(
        "header={} actions={} chips={} items={} next={} [{}]",
        !data["header"].is_null(),
        count(&data["header"]["actions"]),
        count(&data["chips"]),
        count(&data["items"]),
        data["next"].as_str().is_some_and(|n| !n.is_empty()),
        blocks.join(", ")
    )
}
