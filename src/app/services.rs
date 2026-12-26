//! The parts of the app that work beside the player: what the side panel asks
//! for, the equaliser, Discord, the phone server, lyrics and updates.

use super::App;
use crate::{
    bridge::Command,
    discord,
    log::log,
    lyrics::{Library, Lyrics, Song},
    panel::{self, Ask},
    platform,
    remote::{self, Actions, Host, Name, Order, Remote},
    tray::Sleep,
    update, UserEvent,
};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const UPDATE_CHECK_EVERY: Duration = Duration::from_secs(12 * 60 * 60);
/// A release gets its installer a few minutes after it was made.
const INSTALLER_CHECK_EVERY: Duration = Duration::from_secs(10 * 60);
const INSTALLER_CHECKS: u32 = 18;
const DISCORD_SITE: &str = "https://discord.com/developers/applications";
const AUTHOR_SITE: &str = "https://github.com/bmkzxtv";

impl App {
    // ------------------------------------------------ what the panel asks for

    /// Returns true when the app should quit.
    pub(super) fn on_ask(&mut self, ask: Ask) -> bool {
        match ask {
            Ask::Ready => {
                self.on_panel_ready();
                return false;
            }
            Ask::Close => {
                self.close_panel();
                return false;
            }
            Ask::Window { act } => return self.on_act(act),
            Ask::Drag => {
                if self.frameless {
                    let _ = self.window.drag_window();
                }
                return false;
            }
            Ask::Sleep { choice } => {
                if let Some(choice) = Sleep::from_word(&choice) {
                    self.set_sleep(choice);
                }
                return false;
            }
            Ask::Mini => {
                self.set_mini(!self.mini);
                return false;
            }
            Ask::Lyrics => {
                self.send(Command::ToggleLyrics);
                return false;
            }
            Ask::Reload => {
                self.reload();
                return false;
            }
            Ask::Quit => return true,
            Ask::Set { switch, on } => {
                self.set_switch(switch, on);
                return false;
            }
            Ask::Look { look, blur } => {
                self.settings.look = look;
                self.settings.blur = blur;
                self.refresh_frame();
            }
            Ask::MiniShape { shape } => self.settings.mini = shape,
            Ask::Equaliser { on, gains } => {
                self.settings.equaliser.on = on;
                self.settings.equaliser.gains = gains.map(|g| g.clamp(-12.0, 12.0));
                self.apply_equaliser();
                return false; // the page already shows this, and it comes often
            }
            Ask::PresetSave { name } => {
                self.settings.equaliser.save_as(&name);
                self.tell_phones();
            }
            Ask::PresetDelete { name } => {
                self.settings.equaliser.saved.retain(|p| p.name != name);
                self.tell_phones();
            }
            Ask::PhoneAddress { ip } => self.settings.phone.address = ip,
            Ask::Phone { on } => {
                self.settings.phone.on = on;
                self.apply_phone();
            }
            Ask::PhoneReset => {
                self.settings.phone.key.clear();
                self.apply_phone();
            }
            Ask::Discord { on, id } => {
                self.settings.discord.on = on;
                self.settings.discord.id = id.trim().chars().take(40).collect();
                self.apply_discord();
            }
            Ask::OpenDiscordSite => platform::open_external(DISCORD_SITE),
            Ask::OpenAuthorSite => platform::open_external(AUTHOR_SITE),
            Ask::OpenReleases => {
                let releases = format!("https://github.com/{}/releases", update::SOURCE);
                platform::open_external(&releases);
            }
            Ask::AutoUpdate { on } => {
                self.settings.auto_update = on;
                if on {
                    self.check_for_update();
                }
            }
            Ask::UpdateCheck => self.check_for_update(),
            Ask::UpdateInstall => {
                self.restart = self.ready.is_some();
                return self.restart;
            }
        }
        self.save_settings();
        self.refresh_panel();
        false
    }

    /// Tells the side panel how things stand, if there is one.
    pub(super) fn refresh_panel(&self) {
        let Some(panel) = &self.panel else { return };
        let mut status = panel::settings_status(&self.settings);
        status["equaliser"]["failed"] = self.equaliser_failed.into();
        status["equaliser"]["name"] = json!(self.settings.equaliser.current());
        status["sleep"] = json!({ "choice": self.sleep.word(), "until": self.sleep_until });
        status["switches"] = json!({
            "close-to-tray": self.settings.close_to_tray,
            "shortcuts": self.settings.global_shortcuts,
            "start": platform::starts_with_system(),
        });
        status["phone"]["error"] = json!(self.remote_error);
        if let Some(remote) = &self.remote {
            // The name comes first, because it stays right when the number changes.
            let name = self.phone_name.clone().map(Host::Name);
            let numbers = platform::lan_addresses();
            let hosts: Vec<(String, Host)> = name
                .map(|host| ("Name".to_owned(), host))
                .into_iter()
                .chain(numbers.into_iter().map(|(n, ip)| (n, Host::Number(ip))))
                .collect();
            let chosen = hosts.iter().find(|(_, host)| {
                matches!(host, Host::Number(ip) if ip.to_string() == self.settings.phone.address)
            });
            match chosen.or(hosts.first()) {
                Some((_, host)) => {
                    let link = remote.link(host);
                    if let Some((path, size)) = remote::qr_path(&link) {
                        status["phone"]["qr"] = path.into();
                        status["phone"]["size"] = size.into();
                    }
                    status["phone"]["link"] = link.into();
                    status["phone"]["hosts"] = hosts
                        .iter()
                        .map(|(network, other)| {
                            // Empty stands for the name, whatever it is at the time.
                            let (id, network) = match other {
                                Host::Name(_) => (String::new(), Value::Null),
                                Host::Number(ip) => (ip.to_string(), json!(network)),
                            };
                            let address = remote.address(other);
                            json!({ "id": id, "network": network, "address": address, "now": other == host })
                        })
                        .collect();
                    status["phone"]["seen"] = remote.seen().into();
                }
                None => {
                    status["phone"]["error"] =
                        "This PC is not connected to a home network, so a phone cannot reach it."
                            .into();
                }
            }
        }

        let (short, text, kind) = match &self.discord_status {
            _ if !self.settings.discord.on => ("Off", String::new(), ""),
            _ if self.discord_id().is_empty() => {
                ("Needs an ID", "Save an application ID to start.".into(), "")
            }
            _ if !discord::is_id(self.discord_id()) => (
                "Wrong ID",
                "That is not an application ID. It has 17 to 20 digits.".into(),
                "bad",
            ),
            discord::Status::Off | discord::Status::Waiting => (
                "Waiting",
                "Waiting for Discord. Open its app on this PC.".into(),
                "",
            ),
            discord::Status::Connected => (
                "Connected",
                "Connected. Your profile shows the song while it plays.".into(),
                "good",
            ),
            discord::Status::Refused(why) => {
                ("Refused", format!("Discord refused the ID: {why}"), "bad")
            }
        };
        status["discord"]["short"] = short.into();
        status["discord"]["text"] = text.into();
        status["discord"]["kind"] = kind.into();
        // With one built in, a single tap is enough.
        status["discord"]["built_in"] = (!discord::APP_ID.is_empty()).into();

        let (text, kind) = match &self.update {
            update::Status::Idle => (String::new(), ""),
            update::Status::Checking => ("Looking for a newer version…".into(), ""),
            update::Status::UpToDate => ("You have the newest version.".into(), "good"),
            update::Status::Downloading(v) => (format!("Downloading version {v}…"), ""),
            update::Status::Soon(v) => (
                format!("Version {v} is on its way. It is not ready to download yet."),
                "",
            ),
            update::Status::Failed(why) if self.ready.is_some() => {
                let (version, _) = self.ready.as_ref().expect("checked above");
                (format!("Version {version} is ready to install. The last check for a newer one failed: {why}"), "good")
            }
            update::Status::Ready(v, _) if self.settings.auto_update && is_installed() => (
                format!("Version {v} is ready. It installs when you quit."),
                "good",
            ),
            update::Status::Ready(v, _) => (format!("Version {v} is ready to install."), "good"),
            update::Status::Failed(why) => (why.clone(), "bad"),
        };
        status["updates"]["text"] = text.into();
        status["updates"]["kind"] = kind.into();
        status["updates"]["ready"] = self.ready.is_some().into();
        status["updates"]["busy"] = self.update_busy().into();
        status["updates"]["missing"] = json!(self.missing);
        panel.show(&status);
    }

    pub(super) fn apply_equaliser(&mut self) {
        let equaliser = &self.settings.equaliser;
        let command = Command::Equaliser {
            on: equaliser.on,
            gains: equaliser.gains,
        };
        self.send(command);
        self.tell_phones();
    }

    // ---------------------------------------------------------------- phones

    pub(super) fn on_phone(&mut self, order: Order) {
        match order {
            Order::Player(question @ Command::Ask(..)) => self.ask_page(question),
            Order::Player(command) => {
                match command {
                    // These name a song, which does not belong in the log.
                    Command::PlayThis(_) => log(format_args!("phone: PlayThis")),
                    Command::Enqueue(_) => log(format_args!("phone: Enqueue")),
                    _ => log(format_args!("phone: {command:?}")),
                }
                self.send(command);
            }
            Order::Sleep(choice) => self.set_sleep(choice),
            Order::Timing { id, seconds } => {
                let seconds = self.timing.set(&id, seconds);
                if self.lyrics_open {
                    self.send(Command::Timing(id, seconds));
                }
                self.tell_phones();
            }
            Order::Equaliser(name) => {
                if name.is_empty() {
                    self.settings.equaliser.on = false;
                } else {
                    self.settings.equaliser.choose(&name);
                }
                self.apply_equaliser();
                self.save_settings();
                self.refresh_panel();
            }
        }
    }

    /// Passes a phone's question to the page, or answers it if the page cannot.
    pub(super) fn ask_page(&mut self, question: Command) {
        if self.foreign_host.is_some() {
            if let (Command::Ask(n, _), Some(remote)) = (&question, &self.remote) {
                remote.answer(*n, json!({ "error": "signin" }));
            }
        } else if self.loaded {
            self.send(question);
        } else if self.held.len() < 50 {
            self.held.push(question);
        }
    }

    /// Everything a phone shows besides the player and the queue.
    pub(super) fn tell_phones(&self) {
        let Some(remote) = &self.remote else { return };
        let equaliser = &self.settings.equaliser;
        let presets: Vec<&str> = equaliser.presets().map(|(name, _)| name).collect();
        remote.set_extras(json!({
            "sleep": { "choice": self.sleep.word(), "until": self.sleep_until },
            "equaliser": { "on": equaliser.on, "name": equaliser.current(), "presets": presets },
            "timing": self.timing.get(&self.player.id),
        }));
    }

    pub(super) fn apply_discord(&mut self) {
        let id = self.discord_id();
        let id = (self.settings.discord.on && discord::is_id(id)).then(|| id.to_owned());
        self.discord.set_id(id);
    }

    /// The person's own application ID, or the one that comes with the app.
    fn discord_id(&self) -> &str {
        match self.settings.discord.id.as_str() {
            "" => discord::APP_ID,
            own => own,
        }
    }

    /// Starts, restarts or stops the phone server to match the settings.
    pub(super) fn apply_phone(&mut self) {
        self.remote = None;
        self.remote_error = None;
        self.name = None;
        self.phone_name = None;
        if !self.settings.phone.on {
            return;
        }
        if self.settings.phone.key.len() != 32 {
            self.settings.phone.key = remote::new_key();
        }
        let (orders, phones) = (self.proxy.clone(), self.proxy.clone());
        let library = self.library.clone();
        let started = Remote::start(
            self.settings.phone.key.clone(),
            Actions {
                order: Box::new(move |order| {
                    let _ = orders.send_event(UserEvent::Phone(order));
                }),
                paired: Box::new(move || {
                    let _ = phones.send_event(UserEvent::PhoneSeen);
                }),
                find_lyrics: Box::new(move |song| find_lyrics(&library, song)),
            },
        );
        match started {
            Ok(remote) => {
                log(format_args!("phone control on port {}", remote.port));
                remote.set_player(&self.player);
                self.remote = Some(remote);
                self.tell_phones();
                let names = self.proxy.clone();
                self.name = Some(Name::claim(
                    &platform::computer_name(),
                    || {
                        let networks = platform::lan_addresses();
                        networks.into_iter().map(|(_, ip)| ip).collect()
                    },
                    move |name| {
                        let _ = names.send_event(UserEvent::PhoneName(name));
                    },
                ));
            }
            Err(error) => self.remote_error = Some(error),
        }
    }

    // ---------------------------------------------------------------- lyrics

    /// Looks for the current song's lyrics, if they are on screen.
    pub(super) fn look_up_lyrics(&mut self) {
        let player = &self.player;
        if !self.lyrics_open
            || !self.webview_visible()
            || player.title.is_empty()
            || player.duration <= 0.0
        {
            return;
        }
        let song = Song {
            title: player.title.clone(),
            artist: player.artist.clone(),
            duration: player.duration,
        };
        // The name and the length of a new song can arrive one after the other.
        if self.lyrics_song.as_ref().is_some_and(|s| s.is_same(&song)) {
            return;
        }
        // The length may be corrected once or twice, but never keep asking.
        let renamed = !self
            .lyrics_song
            .as_ref()
            .is_some_and(|s| s.title == song.title && s.artist == song.artist);
        self.lyrics_tries = if renamed { 1 } else { self.lyrics_tries + 1 };
        if self.lyrics_tries > 3 {
            return;
        }
        self.lyrics_song = Some(song.clone());
        if let Some(found) = self.library.known(&song) {
            return self.show_lyrics(&found);
        }
        let (proxy, library) = (self.proxy.clone(), self.library.clone());
        std::thread::spawn(move || {
            let found = find_lyrics(&library, &song);
            let _ = proxy.send_event(UserEvent::Lyrics(song, found));
        });
    }

    pub(super) fn on_lyrics(&mut self, song: Song, found: Lyrics) {
        log(format_args!("lyrics: {}", found.to_page()["state"]));
        if self.lyrics_open && self.lyrics_song.as_ref() == Some(&song) {
            self.show_lyrics(&found);
        }
    }

    fn show_lyrics(&self, found: &Lyrics) {
        let mut data = found.to_page();
        data["timing"] = Value::from(self.timing.get(&self.player.id));
        self.send(Command::Lyrics(data));
    }

    // --------------------------------------------------------------- updates

    fn update_busy(&self) -> bool {
        matches!(
            self.update,
            update::Status::Checking | update::Status::Downloading(_)
        )
    }

    /// Looks again soon, for three hours at most. Then something went wrong with
    /// that release, and the usual rhythm is enough.
    pub(super) fn wait_for_installer(&mut self) {
        self.installer_tries += 1;
        if self.installer_tries <= INSTALLER_CHECKS {
            self.update_check_at = Instant::now() + INSTALLER_CHECK_EVERY;
        } else {
            self.installer_tries = 0;
        }
    }

    pub(super) fn check_for_update(&mut self) {
        self.update_check_at = Instant::now() + UPDATE_CHECK_EVERY;
        if self.update_busy() {
            return;
        }
        self.update = update::Status::Checking;
        let proxy = self.proxy.clone();
        let folder = self.data_dir.join("updates");
        std::thread::spawn(move || {
            update::run(&folder, &platform::http_get, &|status| {
                let _ = proxy.send_event(UserEvent::Update(status));
            });
        });
    }

    /// The last thing before the app closes.
    pub fn finish(&mut self) {
        self.save_settings();
        if let Some((version, installer)) = self.ready.as_ref().filter(|(_, file)| file.exists()) {
            let by_itself = self.settings.auto_update && self.install_on_exit && is_installed();
            if self.restart || by_itself {
                log(format_args!("installing version {version}"));
                // It waits for this program to close, then replaces it.
                let mut setup = std::process::Command::new(installer);
                setup.arg("/S");
                if self.restart {
                    setup.arg("/RESTART");
                }
                let _ = setup.spawn();
            }
        }
    }
}

fn find_lyrics(library: &Library, song: &Song) -> Lyrics {
    library.find(song, |address| {
        match platform::http_get(address, 4 * 1024 * 1024) {
            Ok((200, body)) => Some(body),
            _ => None,
        }
    })
}

/// The installer leaves its uninstaller next to the program.
fn is_installed() -> bool {
    std::env::current_exe().is_ok_and(|exe| exe.with_file_name("uninstall.exe").exists())
}
