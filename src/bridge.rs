//! Messages between the page's script and the app.

use crate::settings::Mini;
use serde::{Deserialize, Serialize};
use url::Url;

/// Everything the page may say. Anything else is dropped.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Message {
    /// The script is running in a freshly loaded page.
    Ready,
    State(Box<PlayerState>),
    /// The button for the side panel was clicked, or pressed on the keyboard.
    Panel {
        #[serde(default)]
        keys: bool,
    },
    /// Whether the top bar can do the work of a title bar.
    Bar {
        ready: bool,
    },
    Window {
        act: Act,
    },
    /// Switch between the mini player and the full window.
    Mini,
    /// The mini player, or the window by its top bar, is being dragged.
    Drag,
    /// "End of this song" paused the player.
    Stopped,
    /// The lyrics view was opened or closed.
    Lyrics {
        open: bool,
    },
    /// The equaliser could not be connected to the player.
    EqFailed,
    /// The lyrics of this song were moved by hand. See `timing.rs`.
    Timing {
        id: String,
        seconds: f64,
    },
    /// Parts of YouTube's page that Rustube Music needs and could not find.
    Health {
        missing: Vec<String>,
    },
    /// The queue, for the phone page.
    Lists(Lists),
    /// What the page found for `Command::Ask` with the same number.
    Answer {
        n: u32,
        data: serde_json::Value,
    },
    /// Timings from `probe.js`, only sent when debug logging is on.
    Log {
        text: String,
    },
}

/// What a title bar does. Both the page and the side panel can take its place.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Act {
    Minimize,
    /// Or back to the normal size.
    Maximize,
    Close,
    /// The menu that a right-click on a title bar opens.
    Menu,
    /// The upper edge is being pulled.
    SizeTop,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PlayerState {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Cover picture address.
    pub art: String,
    /// YouTube's id for the song.
    pub id: String,
    /// Seconds. 0 when unknown, and for a live stream.
    pub duration: f64,
    pub live: bool,
    pub position: f64,
    pub volume: u8,
    pub like: String,
    /// "off", "all" or "one".
    pub repeat: String,
    /// The English names, if the song is shown with Arabic ones. They are empty
    /// until YouTube has answered.
    #[serde(default, skip_serializing)]
    pub names: Option<Names>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Names {
    pub title: String,
    pub artist: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lists {
    pub queue: Vec<QueueItem>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct QueueItem {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub art: String,
    #[serde(default)]
    pub length: String,
    pub now: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Toggle,
    /// Play or pause, whichever is asked for. Asking twice changes nothing.
    SetPlaying(bool),
    Next,
    Previous,
    /// Change the volume by this many points out of 100.
    Volume(i8),
    SetVolume(u8),
    Seek(f64),
    /// Fade out, then pause.
    Fade,
    StopAtEnd(bool),
    /// Show the mini player in this shape, on a monitor with this scale in percent.
    Mini(Mini, u32),
    /// Back to the whole page.
    NoMini,
    /// Whether songs have their Arabic names.
    ArabicNames(bool),
    Like,
    Dislike,
    Shuffle,
    /// Off, all, one, and off again.
    Repeat,
    /// Ask for the queue.
    Lists,
    PlayQueue(usize),
    /// A song or list from one of the pages below.
    PlayThis(serde_json::Value),
    Enqueue(serde_json::Value),
    /// Ask for Home, a search and so on. `Message::Answer` brings the result.
    Ask(u32, serde_json::Value),
    ToggleLyrics,
    /// Already in the form the page expects.
    Lyrics(serde_json::Value),
    /// A phone moved the lyrics of this song.
    Timing(String, f64),
    Equaliser {
        on: bool,
        gains: [f32; 10],
    },
    /// How the window looks and which of its parts the page has to draw.
    Frame(serde_json::Value),
    /// The typeface of what the app draws.
    Font(serde_json::Value),
}

impl Command {
    pub fn script(&self) -> String {
        use serde_json::{json, Value};
        let (name, argument) = match self {
            Command::Toggle => ("toggle", Value::Null),
            Command::SetPlaying(on) => ("set-playing", json!(on)),
            Command::Next => ("next", Value::Null),
            Command::Previous => ("previous", Value::Null),
            Command::Volume(step) => ("volume", json!(step)),
            Command::SetVolume(level) => ("set-volume", json!(level.min(&100))),
            Command::Seek(seconds) => ("seek", json!(seconds)),
            Command::Fade => ("fade", Value::Null),
            Command::StopAtEnd(on) => ("stop-at-end", json!(on)),
            Command::Mini(shape, percent) => {
                let (width, height) = shape.size();
                let square = *shape == Mini::Square;
                (
                    "mini",
                    json!({ "scale": f64::from(*percent) / 100.0, "width": width, "height": height, "square": square }),
                )
            }
            Command::NoMini => ("mini", json!({ "scale": 0 })),
            Command::ArabicNames(on) => ("names", json!(on)),
            Command::Like => ("like", Value::Null),
            Command::Dislike => ("dislike", Value::Null),
            Command::Shuffle => ("shuffle", Value::Null),
            Command::Repeat => ("repeat", Value::Null),
            Command::Lists => ("lists", Value::Null),
            Command::PlayQueue(index) => ("play-queue", json!(index)),
            Command::PlayThis(what) => ("play-this", what.clone()),
            Command::Enqueue(what) => ("enqueue", what.clone()),
            Command::Ask(n, what) => {
                let mut what = what.clone();
                what["n"] = json!(n);
                ("ask", what)
            }
            Command::ToggleLyrics => ("toggle-lyrics", Value::Null),
            Command::Lyrics(data) => ("lyrics", data.clone()),
            Command::Timing(id, seconds) => ("timing", json!({ "id": id, "seconds": seconds })),
            Command::Equaliser { on, gains } => ("eq", json!({ "on": on, "gains": gains })),
            Command::Frame(data) => ("frame", data.clone()),
            Command::Font(files) => ("font", files.clone()),
        };
        // JSON is also valid JavaScript, so nothing in it can run as code.
        format!("window.__rustube && window.__rustube('{name}', {argument})")
    }
}

pub fn parse(body: &str) -> Option<Message> {
    // A long playlist takes a few hundred kilobytes.
    if body.len() > 4 * 1024 * 1024 {
        return None;
    }
    let mut message = serde_json::from_str(body).ok()?;
    if let Message::State(state) = &mut message {
        state.tidy();
    }
    if let Message::Timing { id, .. } = &message {
        if !is_song_id(id) {
            return None;
        }
    }
    if let Message::Health { missing } = &mut message {
        missing.truncate(10);
        for name in missing {
            *name = shorten(&clean(name), 60);
        }
    }
    if let Message::Lists(lists) = &mut message {
        for item in &mut lists.queue {
            if !is_google_picture(&item.art) {
                item.art.clear();
            }
        }
    }
    Some(message)
}

impl PlayerState {
    /// The values go on to a phone and to Discord, so only expected ones pass.
    fn tidy(&mut self) {
        self.title = clean(&self.title);
        self.artist = clean(&self.artist);
        self.album = clean(&self.album);
        if let Some(names) = &mut self.names {
            names.title = clean(&names.title);
            names.artist = clean(&names.artist);
        }
        if !is_google_picture(&self.art) {
            self.art.clear();
        }
        if !is_song_id(&self.id) {
            self.id.clear();
        }
        if !matches!(self.like.as_str(), "like" | "dislike") {
            self.like = "none".to_owned();
        }
        if !matches!(self.repeat.as_str(), "all" | "one") {
            self.repeat = "off".to_owned();
        }
        self.duration = self.duration.clamp(0.0, 1e6);
        self.position = self.position.clamp(0.0, 1e6);
        self.volume = self.volume.min(100);
    }

    /// `Title - Artist`, or `None` when nothing is loaded.
    pub fn label(&self) -> Option<String> {
        match (self.title.is_empty(), self.artist.is_empty()) {
            (true, _) => None,
            (false, true) => Some(self.title.clone()),
            (false, false) => Some(format!("{} - {}", self.title, self.artist)),
        }
    }
}

pub fn is_song_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_google_picture(address: &str) -> bool {
    Url::parse(address).is_ok_and(|u| {
        let host = u.host_str().unwrap_or_default();
        u.scheme() == "https"
            && ["googleusercontent.com", "ytimg.com", "ggpht.com"]
                .iter()
                .any(|d| {
                    host.strip_suffix(d)
                        .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
                })
    })
}

fn clean(s: &str) -> String {
    s.split(|c: char| c.is_control() || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Shortens to `max` UTF-16 units, which is how Windows counts text length.
pub fn shorten(s: &str, max: usize) -> String {
    if s.encode_utf16().count() <= max {
        return s.to_owned();
    }
    let mut used = 1; // the ellipsis
    let kept: String = s
        .chars()
        .take_while(|c| {
            used += c.len_utf16();
            used <= max
        })
        .collect();
    format!("{}…", kept.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_normal_messages() {
        let text = r#"{"type":"state","playing":true,"title":" أغنية\n","artist":"فنان","album":"","art":"https://lh3.googleusercontent.com/x=w544","id":"dQw4w9WgXcQ","duration":200.5,"volume":80,"like":"like","position":3}"#;
        let Some(Message::State(state)) = parse(text) else {
            panic!("not read")
        };
        assert_eq!(state.label().unwrap(), "أغنية - فنان");
        assert_eq!(
            (state.id.as_str(), state.like.as_str()),
            ("dQw4w9WgXcQ", "like")
        );
        assert!(!state.art.is_empty());
        assert_eq!(parse(r#"{"type":"eq-failed"}"#), Some(Message::EqFailed));
        assert_eq!(
            parse(r#"{"type":"panel"}"#),
            Some(Message::Panel { keys: false })
        );
        assert_eq!(
            parse(r#"{"type":"panel","keys":true}"#),
            Some(Message::Panel { keys: true })
        );
        assert_eq!(
            parse(r#"{"type":"window","act":"size-top"}"#),
            Some(Message::Window { act: Act::SizeTop })
        );
        assert_eq!(parse(r#"{"type":"window","act":"format-disk"}"#), None);
        assert_eq!(
            parse(r#"{"type":"lyrics","open":true}"#),
            Some(Message::Lyrics { open: true })
        );
        assert!(parse(r#"{"type":"timing","id":"dQw4w9WgXcQ","seconds":-1.5}"#).is_some());
        assert!(parse(r#"{"type":"timing","id":"../x","seconds":1}"#).is_none());
    }

    #[test]
    fn rejects_junk() {
        for text in [
            "not json",
            r#"{"playing":true}"#,
            r#"{"type":"run","path":"calc.exe"}"#,
            r#"{"type":"state","playing":"yes"}"#,
            r#"{"type":"state","playing":true,"run":"calc.exe"}"#,
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
        let text = "x".repeat(5_000_000);
        let long = format!(r#"{{"type":"log","text":"{text}"}}"#);
        assert!(parse(&long).is_none(), "far too long");
    }

    #[test]
    fn unexpected_values_are_dropped() {
        let text = r#"{"type":"state","art":"https://evil.test/googleusercontent.com","id":"../../etc/x","like":"<b>","volume":250}"#;
        let Some(Message::State(s)) = parse(text) else {
            panic!("not read")
        };
        assert_eq!(
            (s.art.as_str(), s.id.as_str(), s.like.as_str(), s.volume),
            ("", "", "none", 100)
        );
        assert!(!is_google_picture("https://evilgoogleusercontent.com/x"));
        assert!(!is_google_picture("http://lh3.googleusercontent.com/x"));
        assert!(is_google_picture("https://i.ytimg.com/vi/x/hq.jpg"));
    }

    #[test]
    fn commands_become_calls() {
        assert_eq!(
            Command::Volume(-5).script(),
            "window.__rustube && window.__rustube('volume', -5)"
        );
        let mini = Command::Mini(Mini::Square, 150).script();
        assert!(
            mini.contains("'mini', {") && mini.contains(r#""scale":1.5"#),
            "{mini}"
        );
        assert!(mini.contains(r#""square":true"#) && mini.contains(r#""width":260.0"#));
        let lyrics = serde_json::json!({ "plain": "a'); alert(1); ('\"</script>" });
        assert!(Command::Lyrics(lyrics)
            .script()
            .contains(r#"{"plain":"a'); alert(1); ('\"</script>"}"#));
    }

    #[test]
    fn shorten_counts_utf16_and_keeps_characters_whole() {
        assert_eq!(shorten("abc", 3), "abc");
        assert_eq!(shorten("abcdef", 4), "abc…");
        let s = shorten(&"🎵".repeat(100), 20);
        assert!(s.encode_utf16().count() <= 20);
        assert!(s.ends_with('…'));
    }
}
