//! A small JSON file with the window size and the person's choices.

use crate::platform;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

pub const MIN_WIDTH: f64 = 420.0;
pub const MIN_HEIGHT: f64 = 480.0;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub width: f64,
    pub height: f64,
    /// Physical pixels, so it means the same thing on every monitor.
    pub position: Option<(i32, i32)>,
    pub maximized: bool,
    pub close_to_tray: bool,
    pub global_shortcuts: bool,
    pub mini: Mini,
    /// Ask YouTube for the names of songs in Arabic.
    pub arabic_names: bool,
    /// Where the mini player was last put, in each of its shapes.
    pub mini_position: Option<(i32, i32)>,
    pub square_position: Option<(i32, i32)>,
    pub equaliser: Equaliser,
    pub discord: Discord,
    pub phone: Phone,
    /// Look for new versions, and install them when the app quits.
    pub auto_update: bool,
    pub look: Look,
    /// Only for the Floating look.
    pub blur: Blur,
}

/// How the window looks around YouTube Music's page.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Look {
    Floating,
    /// Also for a name from a newer version, so that it does not spoil the file.
    #[default]
    #[serde(other)]
    Black,
}

/// The mini player's shape.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Mini {
    /// All cover. The name and the buttons appear under the mouse.
    Square,
    /// A small cover beside the name and the buttons.
    #[default]
    #[serde(other)]
    Strip,
}

impl Mini {
    pub fn size(self) -> (f64, f64) {
        match self {
            Mini::Square => (260.0, 260.0),
            Mini::Strip => (380.0, 112.0),
        }
    }
}

/// How much of the cover shows behind the Floating look.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Blur {
    Off,
    Reduced,
    #[default]
    #[serde(other)]
    Full,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Equaliser {
    pub on: bool,
    /// Decibels for 32 Hz to 16 kHz.
    pub gains: [f32; 10],
    /// The person's own presets, in the order they were saved.
    pub saved: Vec<Preset>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub gains: [f32; 10],
}

pub const PRESETS: [(&str, [f32; 10]); 7] = [
    ("Flat", [0.0; 10]),
    ("Bass", [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    (
        "Deep bass",
        [9.0, 7.0, 4.0, 1.0, -1.0, -1.0, 0.0, 0.0, 1.0, 1.0],
    ),
    (
        "Voice",
        [-3.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0, 2.0, 0.0, -1.0],
    ),
    ("Bright", [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0, 5.0]),
    ("Car", [5.0, 4.0, 2.0, 0.0, -1.0, 0.0, 1.0, 3.0, 4.0, 4.0]),
    (
        "Night",
        [-4.0, -3.0, -1.0, 0.0, 2.0, 3.0, 2.0, 0.0, -2.0, -3.0],
    ),
];

impl Equaliser {
    /// Built-in presets first, then the person's own.
    pub fn presets(&self) -> impl Iterator<Item = (&str, &[f32; 10])> {
        let own = self.saved.iter().map(|p| (p.name.as_str(), &p.gains));
        PRESETS
            .iter()
            .map(|(name, gains)| (*name, gains))
            .chain(own)
    }

    /// The preset that the sliders match, if any.
    pub fn current(&self) -> Option<&str> {
        self.presets()
            .find(|(_, gains)| **gains == self.gains)
            .map(|(name, _)| name)
    }

    /// Turns it on with this preset. An unknown name changes nothing.
    pub fn choose(&mut self, name: &str) -> bool {
        let gains = self.presets().find(|(n, _)| *n == name).map(|(_, g)| *g);
        if let Some(gains) = gains {
            self.gains = gains;
            self.on = true;
        }
        gains.is_some()
    }

    /// Keeps the sliders under a name. The same name again replaces it.
    pub fn save_as(&mut self, name: &str) {
        let name: String = name.trim().chars().take(24).collect();
        if name.is_empty() || PRESETS.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
            return;
        }
        let gains = self.gains;
        if let Some(known) = self.saved.iter_mut().find(|p| p.name == name) {
            known.gains = gains;
        } else if self.saved.len() < 20 {
            self.saved.push(Preset { name, gains });
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Discord {
    pub on: bool,
    /// The Discord application whose name is shown.
    pub id: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Phone {
    pub on: bool,
    /// The secret in the QR code. Only phones that have it are let in.
    pub key: String,
    /// The number address to show instead of the PC's name. Usually empty.
    pub address: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: 1180.0,
            height: 780.0,
            position: None,
            maximized: false,
            close_to_tray: true,
            global_shortcuts: false,
            mini: Mini::default(),
            arabic_names: false,
            mini_position: None,
            square_position: None,
            equaliser: Equaliser::default(),
            discord: Discord::default(),
            phone: Phone::default(),
            auto_update: true,
            look: Look::default(),
            blur: Blur::default(),
        }
    }
}

impl Settings {
    /// Where the mini player goes in the shape it has now.
    pub fn mini_place(&mut self) -> &mut Option<(i32, i32)> {
        match self.mini {
            Mini::Square => &mut self.square_position,
            Mini::Strip => &mut self.mini_position,
        }
    }

    /// A missing or damaged file is not an error: the app starts with defaults.
    pub fn load(path: &Path) -> Self {
        let mut s: Self = fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        s.width = s.width.clamp(MIN_WIDTH, 10_000.0);
        s.height = s.height.clamp(MIN_HEIGHT, 10_000.0);
        let fine = |g: f32| {
            if g.is_finite() {
                g.clamp(-12.0, 12.0)
            } else {
                0.0
            }
        };
        s.equaliser.gains = s.equaliser.gains.map(fine);
        for preset in &mut s.equaliser.saved {
            preset.gains = preset.gains.map(fine);
        }
        s
    }

    /// A normal window should leave some of the screen free. If the saved one
    /// does not (a smaller monitor, or a full-screen size saved by an older
    /// version), go back to a sensible size and let Windows place it.
    pub fn fit_to(&mut self, screen_width: f64, screen_height: f64) {
        if self.width > screen_width * 0.95 || self.height > screen_height * 0.95 {
            let normal = Self::default();
            self.width = normal.width.min(screen_width * 0.8).max(MIN_WIDTH);
            self.height = normal.height.min(screen_height * 0.8).max(MIN_HEIGHT);
            self.position = None;
        }
    }

    /// Writes to a second file first, so a crash cannot leave half a file.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

/// `%LOCALAPPDATA%\Rustube Music` on Windows.
pub fn data_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    folder_in(&base.unwrap_or_else(std::env::temp_dir))
}

/// Until version 0.7 the app was called Rustune. Its folder with the settings and
/// the sign-in moves along. If that fails, the old one stays in use until it works.
fn folder_in(base: &Path) -> PathBuf {
    let (folder, old) = (base.join("Rustube Music"), base.join("Rustune"));
    if folder.exists() || !old.exists() {
        return folder;
    }
    platform::close_rustune();
    // The browser engine needs a moment to let go of its files.
    for _ in 0..50 {
        if fs::rename(&old, &folder).is_ok() {
            return folder;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    old
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("rustube-{}-{name}", std::process::id()))
            .join("s.json")
    }

    #[test]
    fn takes_the_old_folder_along() {
        let base = temp("move").with_file_name("base");
        let _ = fs::remove_dir_all(&base);
        let (old, new) = (base.join("Rustune"), base.join("Rustube Music"));
        assert_eq!(folder_in(&base), new, "a first start");
        fs::create_dir_all(old.join("WebView2")).unwrap();
        fs::write(old.join("settings.json"), "mine").unwrap();
        assert_eq!(folder_in(&base), new);
        assert!(!old.exists() && new.join("WebView2").exists());
        // Later the new one counts, even if an old version ran again.
        fs::create_dir_all(&old).unwrap();
        assert_eq!(folder_in(&base), new);
        assert_eq!(fs::read(new.join("settings.json")).unwrap(), b"mine");
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn updates_are_on_after_version_0_7() {
        // It kept an address there, empty until the person typed one.
        let old: Settings = serde_json::from_str(r#"{"update_source":""}"#).unwrap();
        assert!(old.auto_update);
    }

    #[test]
    fn an_unknown_look_does_not_lose_the_rest() {
        let text = r#"{"look":"neon","blur":"reduced","mini":"round","close_to_tray":false}"#;
        let mut s: Settings = serde_json::from_str(text).unwrap();
        assert_eq!((s.look, s.blur), (Look::Black, Blur::Reduced));
        assert!(!s.close_to_tray && s.mini == Mini::Strip);
        // Each shape keeps its own place.
        *s.mini_place() = Some((1, 2));
        s.mini = Mini::Square;
        assert_eq!(*s.mini_place(), None);
        *s.mini_place() = Some((3, 4));
        assert_eq!(
            (s.mini_position, s.square_position),
            (Some((1, 2)), Some((3, 4)))
        );
        let floating = serde_json::to_string(&Look::Floating).unwrap();
        assert_eq!(floating, r#""floating""#);
    }

    #[test]
    fn round_trip() {
        let path = temp("round");
        let s = Settings {
            width: 900.0,
            position: Some((-1200, 40)),
            close_to_tray: false,
            ..Default::default()
        };
        s.save(&path).unwrap();
        s.save(&path).unwrap(); // overwriting works too
        assert_eq!(Settings::load(&path), s);
    }

    #[test]
    fn a_window_as_big_as_the_screen_is_made_normal_again() {
        let mut s = Settings {
            width: 2560.0,
            height: 1420.0,
            position: Some((-2, -11)),
            ..Default::default()
        };
        s.fit_to(2560.0, 1440.0);
        assert_eq!((s.width, s.height, s.position), (1180.0, 780.0, None));
        s.fit_to(1366.0, 768.0);
        assert_eq!((s.width.round(), s.height.round()), (1093.0, 614.0));
        let kept = s.clone();
        s.fit_to(2560.0, 1440.0);
        assert_eq!(s, kept);
    }

    #[test]
    fn presets_can_be_chosen_saved_and_replaced() {
        let mut eq = Equaliser::default();
        assert_eq!(eq.current(), Some("Flat"));
        assert!(eq.choose("Bass") && eq.on && eq.gains[0] == 6.0);
        assert!(!eq.choose("Loud") && eq.current() == Some("Bass"));
        eq.gains[9] = 3.0;
        assert_eq!(eq.current(), None);
        eq.save_as("  سماعات ");
        eq.save_as("bass"); // taken by a built-in one
        eq.save_as(" ");
        assert_eq!((eq.saved.len(), eq.current()), (1, Some("سماعات")));
        eq.gains[9] = 4.0;
        eq.save_as("سماعات");
        assert_eq!((eq.saved.len(), eq.saved[0].gains[9]), (1, 4.0));
        eq.choose("Flat");
        assert!(eq.choose("سماعات") && eq.gains[9] == 4.0);
    }

    #[test]
    fn damaged_or_partial_files_fall_back() {
        let path = temp("bad");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{oops").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        fs::write(&path, r#"{"width":1,"future_option":true}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!((s.width, s.close_to_tray), (MIN_WIDTH, true));
    }
}
