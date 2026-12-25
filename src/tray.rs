//! The menu, shown by the tray icon and by the menu button in the window.

use crate::{bridge, platform, settings::Settings};
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu},
    Icon, TrayIcon, TrayIconBuilder,
};

const IDLE: &str = "Nothing playing";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sleep {
    Off,
    Minutes(u32),
    EndOfSong,
}

impl Sleep {
    /// As the phone page writes it: `off`, `end`, or a number of minutes.
    pub fn from_word(word: &str) -> Option<Self> {
        SLEEP_CHOICES
            .iter()
            .map(|(_, choice)| *choice)
            .find(|choice| choice.word() == word)
    }

    pub fn word(self) -> String {
        match self {
            Sleep::Off => "off".to_owned(),
            Sleep::EndOfSong => "end".to_owned(),
            Sleep::Minutes(m) => m.to_string(),
        }
    }
}

const SLEEP_CHOICES: [(&str, Sleep); 6] = [
    ("Off", Sleep::Off),
    ("15 minutes", Sleep::Minutes(15)),
    ("30 minutes", Sleep::Minutes(30)),
    ("1 hour", Sleep::Minutes(60)),
    ("2 hours", Sleep::Minutes(120)),
    ("End of this song", Sleep::EndOfSong),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Next,
    Previous,
    Mini,
    Lyrics,
    Sleep(Sleep),
    /// Opens the settings window at this page.
    Open(&'static str),
    ShowOrHide,
    Reload,
    CloseToTray,
    GlobalShortcuts,
    StartWithSystem,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    pub menu: Menu,
    track: MenuItem,
    toggle: MenuItem,
    show: MenuItem,
    mini: CheckMenuItem,
    sleep: Submenu,
    sleep_items: Vec<(CheckMenuItem, Sleep)>,
    close_to_tray: CheckMenuItem,
    shortcuts: CheckMenuItem,
    start: CheckMenuItem,
    updates: MenuItem,
    ids: Vec<(MenuId, Action)>,
}

impl Tray {
    pub fn new(settings: &Settings) -> Result<Self, Box<dyn std::error::Error>> {
        let line = PredefinedMenuItem::separator;
        let track = MenuItem::new(IDLE, false, None);
        let toggle = MenuItem::new("Play", true, None);
        let next = MenuItem::new("Next", true, None);
        let previous = MenuItem::new("Previous", true, None);
        let mini = CheckMenuItem::new("Mini player\tCtrl+M", true, false, None);
        let lyrics = MenuItem::new("Lyrics\tCtrl+L", true, None);
        let equaliser = MenuItem::new("Equaliser…", true, None);
        let phone = MenuItem::new("Phone control…", true, None);
        let discord = MenuItem::new("Discord…", true, None);
        let updates = MenuItem::new("Updates…", true, None);
        let about = MenuItem::new("About…", true, None);
        let show = MenuItem::new("Hide window", true, None);
        let reload = MenuItem::new("Reload player", true, None);
        let quit = MenuItem::new("Quit Rustube Music", true, None);

        let sleep_items: Vec<_> = SLEEP_CHOICES
            .map(|(name, choice)| {
                (
                    CheckMenuItem::new(name, true, choice == Sleep::Off, None),
                    choice,
                )
            })
            .into();
        let sleep = Submenu::new("Sleep timer", true);
        for (item, _) in &sleep_items {
            sleep.append(item)?;
        }

        let on_windows = cfg!(windows);
        let close_to_tray = CheckMenuItem::new(
            "Close button keeps music playing",
            true,
            settings.close_to_tray,
            None,
        );
        let shortcuts = CheckMenuItem::new(
            "Shortcuts in every app (Ctrl+Alt+P and arrows)",
            on_windows,
            settings.global_shortcuts,
            None,
        );
        let start = CheckMenuItem::new(
            "Start with Windows",
            on_windows,
            platform::starts_with_system(),
            None,
        );
        let options = Submenu::with_items(
            "Settings",
            true,
            &[
                &close_to_tray,
                &shortcuts,
                &start,
                &line(),
                &discord,
                &updates,
                &about,
            ],
        )?;

        let menu = Menu::with_items(&[
            &track,
            &line(),
            &toggle,
            &next,
            &previous,
            &line(),
            &mini,
            &lyrics,
            &sleep,
            &line(),
            &equaliser,
            &phone,
            &options,
            &line(),
            &show,
            &reload,
            &line(),
            &quit,
        ])?;

        let mut ids = vec![
            (toggle.id().clone(), Action::Toggle),
            (next.id().clone(), Action::Next),
            (previous.id().clone(), Action::Previous),
            (mini.id().clone(), Action::Mini),
            (lyrics.id().clone(), Action::Lyrics),
            (equaliser.id().clone(), Action::Open("equaliser")),
            (phone.id().clone(), Action::Open("phone")),
            (discord.id().clone(), Action::Open("discord")),
            (updates.id().clone(), Action::Open("updates")),
            (about.id().clone(), Action::Open("about")),
            (show.id().clone(), Action::ShowOrHide),
            (reload.id().clone(), Action::Reload),
            (close_to_tray.id().clone(), Action::CloseToTray),
            (shortcuts.id().clone(), Action::GlobalShortcuts),
            (start.id().clone(), Action::StartWithSystem),
            (quit.id().clone(), Action::Quit),
        ];
        ids.extend(
            sleep_items
                .iter()
                .map(|(i, s)| (i.id().clone(), Action::Sleep(*s))),
        );

        let image = match platform::tray_icon() {
            Some(icon) => icon,
            None => Icon::from_rgba(
                crate::ICON_RGBA.to_vec(),
                crate::ICON_SIZE,
                crate::ICON_SIZE,
            )?,
        };
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_menu_on_left_click(false)
            .with_tooltip("Rustube Music")
            .with_icon(image)
            .build()?;

        Ok(Self {
            icon,
            menu,
            track,
            toggle,
            show,
            mini,
            sleep,
            sleep_items,
            close_to_tray,
            shortcuts,
            start,
            updates,
            ids,
        })
    }

    pub fn action(&self, id: &MenuId) -> Option<Action> {
        self.ids
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, action)| *action)
    }

    pub fn set_player(&self, playing: bool, label: Option<&str>) {
        self.toggle.set_text(if playing { "Pause" } else { "Play" });
        // A single & would underline the next letter instead of being shown.
        self.track
            .set_text(bridge::shorten(label.unwrap_or(IDLE), 40).replace('&', "&&"));
        // Windows cuts tooltips at 127 characters.
        let _ = self
            .icon
            .set_tooltip(Some(bridge::shorten(label.unwrap_or("Rustube Music"), 120)));
    }

    pub fn set_window_visible(&self, visible: bool) {
        self.show.set_text(if visible {
            "Hide window"
        } else {
            "Show window"
        });
    }

    pub fn set_mini(&self, mini: bool) {
        self.mini.set_checked(mini);
    }

    /// `until` is the clock time shown beside the menu's name.
    pub fn set_sleep(&self, choice: Sleep, until: Option<&str>) {
        for (item, own) in &self.sleep_items {
            item.set_checked(*own == choice);
        }
        self.sleep.set_text(match (choice, until) {
            (Sleep::Off, _) => "Sleep timer".to_owned(),
            (Sleep::EndOfSong, _) => "Sleep timer (after this song)".to_owned(),
            (Sleep::Minutes(_), Some(time)) => format!("Sleep timer (stops at {time})"),
            (Sleep::Minutes(m), None) => format!("Sleep timer ({m} minutes)"),
        });
    }

    /// Mentions a downloaded version in the menu.
    pub fn set_update(&self, ready: Option<&str>) {
        self.updates.set_text(match ready {
            Some(version) => format!("Update to {version}…"),
            None => "Updates…".to_owned(),
        });
    }

    pub fn close_to_tray_checked(&self) -> bool {
        self.close_to_tray.is_checked()
    }

    pub fn shortcuts_checked(&self) -> bool {
        self.shortcuts.is_checked()
    }

    /// Applies the tick to Windows, then shows what Windows actually kept.
    pub fn apply_start_with_system(&self) {
        self.start
            .set_checked(platform::set_starts_with_system(self.start.is_checked()));
    }
}
