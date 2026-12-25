//! How far each song's lyrics were moved by hand, for the PC and phones alike.

use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

const MOST: usize = 300;
/// Nobody needs more than this, and it keeps nonsense out of the file.
const LIMIT: f64 = 60.0;

pub struct Timing {
    path: PathBuf,
    list: Vec<Shift>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct Shift {
    /// YouTube's id for the song.
    id: String,
    seconds: f64,
}

impl Timing {
    pub fn load(folder: &Path) -> Self {
        let path = folder.join("lyrics-timing.json");
        let list = fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self { path, list }
    }

    pub fn get(&self, id: &str) -> f64 {
        self.list
            .iter()
            .find(|s| s.id == id)
            .map_or(0.0, |s| s.seconds)
    }

    /// Positive shows the lines earlier. Returns what was kept.
    pub fn set(&mut self, id: &str, seconds: f64) -> f64 {
        let seconds = if seconds.is_finite() {
            (seconds.clamp(-LIMIT, LIMIT) * 10.0).round() / 10.0
        } else {
            0.0
        };
        if id.is_empty() || self.get(id) == seconds {
            return seconds;
        }
        self.list.retain(|s| s.id != id);
        if seconds != 0.0 {
            self.list.push(Shift {
                id: id.to_owned(),
                seconds,
            });
        }
        let extra = self.list.len().saturating_sub(MOST);
        self.list.drain(..extra); // the oldest come first
        if let Ok(text) = serde_json::to_string(&self.list) {
            let _ = fs::write(&self.path, text);
        }
        seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_newest_songs() {
        let folder = std::env::temp_dir().join(format!("rustube-timing-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut timing = Timing::load(&folder);
        assert_eq!(timing.get("a"), 0.0);
        assert_eq!(timing.set("a", 1.4999), 1.5);
        assert_eq!(timing.set("b", 900.0), 60.0);
        assert_eq!(timing.set("c", f64::NAN), 0.0);
        assert_eq!(Timing::load(&folder).get("a"), 1.5);
        timing.set("a", 0.0);
        assert_eq!(Timing::load(&folder).list.len(), 1);
        for i in 0..MOST {
            timing.set(&format!("song{i}"), 0.5);
        }
        assert_eq!((timing.list.len(), timing.get("b")), (MOST, 0.0));
        fs::remove_dir_all(folder).unwrap();
    }
}
