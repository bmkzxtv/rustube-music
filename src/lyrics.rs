//! Finds lyrics on LRCLIB, a free public lyrics library. The song's name,
//! artist and length are sent there, and only while the lyrics view is open.

use crate::bridge::PlayerState;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Mutex, PoisonError};
use url::Url;

const SEARCH: &str = "https://lrclib.net/api/search";

#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub duration: f64,
    /// Another title and artist that it may be found under.
    pub also: Option<(String, String)>,
}

impl Song {
    /// The song that plays, unless its names are not known yet. Most Arabic songs are
    /// in LRCLIB with English letters, so those come first.
    pub fn of(player: &PlayerState) -> Option<Self> {
        let shown = (player.title.clone(), player.artist.clone());
        let (first, also) = match &player.names {
            Some(names) if (&names.title, &names.artist) != (&shown.0, &shown.1) => {
                ((names.title.clone(), names.artist.clone()), Some(shown))
            }
            _ => (shown, None),
        };
        (!first.0.is_empty()).then_some(Self {
            title: first.0,
            artist: first.1,
            duration: player.duration,
            also,
        })
    }

    /// The length can be a little off when it is first reported.
    pub fn is_same(&self, other: &Self) -> bool {
        self.title == other.title
            && self.artist == other.artist
            && self.also == other.also
            && (self.duration - other.duration).abs() < 2.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Lyrics {
    /// Seconds and text.
    Synced(Vec<(f64, String)>),
    Plain(String),
    Instrumental,
    Missing,
    Offline,
}

impl Lyrics {
    pub fn to_page(&self) -> Value {
        match self {
            Lyrics::Synced(lines) => json!({ "state": "synced", "lines": lines }),
            Lyrics::Plain(text) => json!({ "state": "plain", "plain": text }),
            Lyrics::Instrumental => json!({ "state": "instrumental" }),
            Lyrics::Missing => json!({ "state": "missing" }),
            Lyrics::Offline => json!({ "state": "offline" }),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(default)]
    track_name: String,
    #[serde(default)]
    artist_name: String,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    instrumental: bool,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

/// Finds lyrics and remembers them, for the window and phones together.
#[derive(Default)]
pub struct Library {
    /// Newest last.
    found: Mutex<Vec<(Song, Lyrics)>>,
}

impl Library {
    pub fn known(&self, song: &Song) -> Option<Lyrics> {
        let found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        found
            .iter()
            .find(|(s, _)| s.is_same(song))
            .map(|(_, l)| l.clone())
    }

    pub fn find(&self, song: &Song, get: impl Fn(&str) -> Option<Vec<u8>>) -> Lyrics {
        if let Some(known) = self.known(song) {
            return known;
        }
        let lyrics = find(song, get);
        if lyrics != Lyrics::Offline {
            let mut found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
            found.push((song.clone(), lyrics.clone()));
            if found.len() > 60 {
                found.remove(0);
            }
        }
        lyrics
    }
}

/// `get` fetches an address and returns the body, or `None` on a network error.
fn find(song: &Song, get: impl Fn(&str) -> Option<Vec<u8>>) -> Lyrics {
    let first = find_as(&song.title, &song.artist, song.duration, &get);
    let Some((title, artist)) = &song.also else {
        return first;
    };
    let worth = |found: &Lyrics| match found {
        Lyrics::Synced(_) => 4,
        Lyrics::Plain(_) => 3,
        Lyrics::Instrumental => 2,
        Lyrics::Offline => 1,
        Lyrics::Missing => 0,
    };
    if worth(&first) == 4 {
        return first;
    }
    let second = find_as(title, artist, song.duration, &get);
    if worth(&second) > worth(&first) {
        second
    } else {
        first
    }
}

fn find_as(
    title: &str,
    artist: &str,
    duration: f64,
    get: &impl Fn(&str) -> Option<Vec<u8>>,
) -> Lyrics {
    let title = search_title(title, artist);
    let artist = search_artist(artist);
    let searches = [
        address(&[("track_name", &title), ("artist_name", &artist)]),
        address(&[("q", &format!("{title} {artist}"))]),
        address(&[("q", &title)]),
    ];
    let mut reached = false;
    let mut fallback = None;
    for search in searches {
        let Some(body) = get(&search) else { continue };
        reached = true;
        let entries: Vec<Entry> = serde_json::from_slice(&body).unwrap_or_default();
        match pick(&entries, &title, &artist, duration) {
            Some(found @ Lyrics::Synced(_)) => return found,
            Some(other) => fallback = fallback.or(Some(other)),
            None => {}
        }
    }
    match fallback {
        Some(found) => found,
        None if reached => Lyrics::Missing,
        None => Lyrics::Offline,
    }
}

fn address(parameters: &[(&str, &str)]) -> String {
    Url::parse_with_params(SEARCH, parameters)
        .map(String::from)
        .unwrap_or_default()
}

/// The best match. Timed lyrics only fit a recording of nearly the same length.
fn pick(entries: &[Entry], title: &str, artist: &str, duration: f64) -> Option<Lyrics> {
    let mut good: Vec<(&Entry, f64)> = entries
        .iter()
        .filter(|e| {
            if !alike(&e.track_name, title) {
                return false;
            }
            // The same singer may be written in Arabic here and in English
            // there. Then the length has to show that it is the same song.
            let other_script = is_arabic(&e.artist_name) != is_arabic(artist);
            let same_length =
                duration > 0.0 && e.duration.is_some_and(|d| (d - duration).abs() <= 3.0);
            artist.is_empty() || alike(&e.artist_name, artist) || (other_script && same_length)
        })
        .map(|e| {
            let off = match e.duration {
                Some(d) if duration > 0.0 => (d - duration).abs(),
                _ => 6.0,
            };
            (e, off)
        })
        .collect();
    good.sort_by(|a, b| a.1.total_cmp(&b.1));

    let timed = good
        .iter()
        .filter(|(_, off)| *off <= 8.0)
        .find_map(|(e, _)| {
            let lines = parse_lrc(e.synced_lyrics.as_deref()?);
            (lines.len() > 1).then_some(Lyrics::Synced(lines))
        });
    let plain = || {
        good.iter().find_map(|(e, _)| {
            let text = e.plain_lyrics.as_deref()?.trim();
            (!text.is_empty()).then(|| Lyrics::Plain(text.to_owned()))
        })
    };
    let instrumental = || {
        good.iter()
            .any(|(e, off)| e.instrumental && *off <= 8.0)
            .then_some(Lyrics::Instrumental)
    };
    timed.or_else(plain).or_else(instrumental)
}

/// Reads `[mm:ss.xx] text` lines. One line of text may have several times.
fn parse_lrc(text: &str) -> Vec<(f64, String)> {
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim();
        let mut times = Vec::new();
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let Some(time) = parse_time(tag) else { break };
            times.push(time);
            rest = after.trim_start();
        }
        lines.extend(times.into_iter().map(|t| (t, rest.to_owned())));
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines
}

fn parse_time(tag: &str) -> Option<f64> {
    let (minutes, seconds) = tag.split_once(':')?;
    let (minutes, seconds) = (minutes.parse::<u32>().ok()?, seconds.parse::<f64>().ok()?);
    (0.0..60.0)
        .contains(&seconds)
        .then(|| f64::from(minutes) * 60.0 + seconds)
}

/// Words that describe the video rather than the song, as `normal` writes them.
const EXTRAS: &[&str] = &[
    "official",
    "video",
    "audio",
    "lyric",
    "lyrics",
    "clip",
    "visualizer",
    "remaster",
    "remastered",
    "hd",
    "4k",
    "hq",
    "mv",
    "m/v",
    "feat",
    "ft",
    "بمشاركه",
    "exclusive",
    "كليب",
    "حصري",
    "حصريا",
    "فيديو",
    "كلمات",
    "النسخه",
    "الاصليه",
];

/// Words after a dash that name a version of the song, not the song.
const VARIANTS: &[&str] = &[
    "live",
    "remix",
    "acoustic",
    "edit",
    "version",
    "radio",
    "instrumental",
    "ريمكس",
    "جلسه",
];

/// Turns a video's title into a song's name: drops notes in brackets, anything
/// after a bar, and the artist's name in front of or behind a dash.
fn search_title(title: &str, artist: &str) -> String {
    let mut kept = String::new();
    let mut note = String::new();
    let mut depth = 0;
    for c in title.chars() {
        match c {
            '(' | '[' | '{' | '【' => depth += 1,
            ')' | ']' | '}' | '】' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    if !words(&note).iter().any(|w| EXTRAS.contains(&w.as_str())) {
                        kept = format!("{kept} {note} ");
                    }
                    note.clear();
                }
            }
            _ if depth > 0 => note.push(c),
            _ => kept.push(c),
        }
    }
    let first = kept.split(['|', '｜']).next().unwrap_or_default();
    let dashed = first.replace(" – ", " - ").replace(" — ", " - ");
    let parts: Vec<&str> = dashed
        .split(" - ")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let is_variant = |p: &str| {
        words(p)
            .iter()
            .all(|w| VARIANTS.contains(&w.as_str()) || EXTRAS.contains(&w.as_str()))
    };
    let others: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|p| artist.is_empty() || !alike(p, artist))
        .collect();
    let chosen = match others.as_slice() {
        // Nothing here is the artist as we know it, perhaps because the title
        // uses another alphabet. Video titles usually put the artist first.
        [_, second, ..] if others.len() == parts.len() && !is_variant(second) => second,
        [one, ..] => one,
        [] => parts.first().copied().unwrap_or_default(),
    };
    let plain: String = chosen
        .chars()
        .filter(|c| !is_arabic_mark(*c)) // LRCLIB only finds the bare word
        .map(|c| {
            if c.is_alphanumeric() || "'’&".contains(c) {
                c
            } else {
                ' '
            }
        })
        .collect();
    let mut result: Vec<&str> = plain.split_whitespace().collect();
    // Trailing notes without brackets, such as "Song Official Video 2021".
    let whole = result.len();
    while result.len() > 1 {
        let end = normal(result[result.len() - 1]);
        let after_note = result.len() < whole && end == "music"; // "Music Video"
        let year =
            end.len() == 4 && end.starts_with("20") && end.bytes().all(|b| b.is_ascii_digit());
        if !year && !after_note && !EXTRAS.contains(&end.as_str()) {
            break;
        }
        result.pop();
    }
    result.join(" ")
}

/// The first artist, without YouTube's " - Topic".
fn search_artist(artist: &str) -> String {
    let artist = artist.strip_suffix(" - Topic").unwrap_or(artist);
    artist
        .split([',', '،', '&', '|', '•'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// Vowel marks, and the stroke that stretches a word.
fn is_arabic_mark(c: char) -> bool {
    matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}')
}

fn is_arabic(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{0600}'..='\u{06FF}'))
}

/// Lower case, without Arabic vowel marks, and with letters that are often
/// swapped in Arabic spelling made the same.
fn normal(s: &str) -> String {
    s.chars()
        .filter(|c| !is_arabic_mark(*c))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            other => other,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

fn words(s: &str) -> Vec<String> {
    normal(s)
        .split(|c: char| !c.is_alphanumeric() && c != '/')
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// True when most words of the shorter name are in the longer one.
fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (words(a), words(b));
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if short.is_empty() {
        return false;
    }
    let shared = short.iter().filter(|w| long.contains(w)).count();
    shared * 3 >= short.len() * 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge::Names;

    fn entry(
        track: &str,
        artist: &str,
        duration: f64,
        synced: Option<&str>,
        plain: Option<&str>,
    ) -> Entry {
        Entry {
            track_name: track.into(),
            artist_name: artist.into(),
            duration: Some(duration),
            instrumental: false,
            plain_lyrics: plain.map(Into::into),
            synced_lyrics: synced.map(Into::into),
        }
    }

    #[test]
    fn video_titles_become_song_names() {
        for (title, artist, wanted) in [
            ("Al Masafa", "Ayed", "Al Masafa"),
            (
                "حمزة المحمداوي - تدري | Hamza Al Mhmdawi - Tidry",
                "حمزة المحمداوي - Hamza El Mahawaday",
                "تدري",
            ),
            (
                "راشد الماجد - المسافر (النسخة الأصلية) | 2020",
                "راشد الماجد",
                "المسافر",
            ),
            ("راشد الماجد - المسافر", "Rashed Al-Majid", "المسافر"),
            ("Song Name - Live", "Someone", "Song Name"),
            ("The Sound of Music", "Someone", "The Sound of Music"),
            ("Song Name (Official Video) [4K]", "Someone", "Song Name"),
            (
                "Someone - Song Name Official Music Video 2021",
                "Someone",
                "Song Name",
            ),
            (
                "Love (Taylor's Version)",
                "Taylor Swift",
                "Love Taylor's Version",
            ),
            ("اغنيه 😍 💔", "", "اغنيه"),
            ("قَلْبِي", "", "قلبي"),
            ("تـــدري", "", "تدري"),
        ] {
            assert_eq!(search_title(title, artist), wanted, "{title}");
        }
        assert_eq!(search_artist("Ayed - Topic"), "Ayed");
        assert_eq!(search_artist("A, B & C"), "A");
    }

    #[test]
    fn arabic_spelling_variants_match() {
        assert!(alike("أُغنيّة", "اغنيه"));
        assert!(alike("ٱلرحمٰن", "الرحمن"));
        assert!(alike("Rashed Al-Majid", "rashed al majid"));
        assert!(!alike("Totally Different", "Al Masafa"));
        assert!(!alike("", "x"));
    }

    #[test]
    fn reads_lrc() {
        let lines = parse_lrc("[ar:Someone]\n[00:12.50]One\n[01:02.00][00:20.25] Two\n[00:30.00]\nnoise\n[00:75.00]bad");
        assert_eq!(
            lines,
            vec![
                (12.5, "One".into()),
                (20.25, "Two".into()),
                (30.0, String::new()),
                (62.0, "Two".into())
            ]
        );
    }

    #[test]
    fn timing_is_only_used_for_the_same_recording() {
        let synced = Some("[00:01.00]a\n[00:02.00]b");
        let same = [entry("Song", "Artist", 203.0, synced, Some("a\nb"))];
        assert!(matches!(
            pick(&same, "Song", "Artist", 200.0),
            Some(Lyrics::Synced(_))
        ));
        assert_eq!(
            pick(&same, "Song", "Artist", 260.0),
            Some(Lyrics::Plain("a\nb".into()))
        );
        assert_eq!(pick(&same, "Song", "Nobody", 200.0), None);
    }

    #[test]
    fn a_singer_written_in_another_script_still_counts() {
        let synced = Some("[00:01.00]a\n[00:02.00]b");
        let list = [entry("المسافر", "Rashed Al-Majed", 462.0, synced, None)];
        let look = |title: &str, artist: &str, duration| pick(&list, title, artist, duration);
        assert!(matches!(
            look("المسافر", "راشد الماجد", 461.0),
            Some(Lyrics::Synced(_))
        ));
        // Another length may be another song with the same name.
        assert_eq!(look("المسافر", "راشد الماجد", 300.0), None);
        assert_eq!(look("المسافر", "راشد الماجد", 0.0), None);
        // The same script and another name is another singer.
        assert_eq!(look("المسافر", "Somebody Else", 462.0), None);
    }

    #[test]
    fn both_the_window_and_phones_use_what_was_found() {
        let library = Library::default();
        let song = Song {
            title: "Song".into(),
            artist: "Artist".into(),
            duration: 200.0,
            also: None,
        };
        assert_eq!(library.find(&song, |_| None), Lyrics::Offline);
        assert_eq!(library.known(&song), None, "worth another try");
        assert_eq!(
            library.find(&song, |_| Some(b"[]".to_vec())),
            Lyrics::Missing
        );
        assert_eq!(
            library.find(&song, |_| panic!("asked twice")),
            Lyrics::Missing
        );
    }

    #[test]
    fn arabic_names_find_what_english_ones_do() {
        let mut player = PlayerState {
            title: "ألفين باب".into(),
            artist: "أميمة طالب".into(),
            duration: 286.0,
            ..PlayerState::default()
        };
        let shown = Some((player.title.clone(), player.artist.clone()));
        assert_eq!(Song::of(&player).unwrap().title, "ألفين باب");
        player.names = Some(Names::default());
        assert_eq!(Song::of(&player), None, "the names are on their way");
        player.names = Some(Names {
            title: "Alfin Bab".into(),
            artist: "Oumaima Taleb".into(),
        });
        let song = Song::of(&player).unwrap();
        assert_eq!((song.title.as_str(), &song.also), ("Alfin Bab", &shown));

        // Each library entry is found under one spelling only.
        let entry = |title: &str, artist: &str, words: &str| {
            format!(
                r#"[{{"trackName":"{title}","artistName":"{artist}","duration":286.0,{words}}}]"#
            )
        };
        let timed = r#""syncedLyrics":"[00:01.00]a\n[00:02.00]b""#;
        let plain = r#""plainLyrics":"la la""#;
        let look = |english: Option<&str>, arabic: Option<&str>| {
            find(&song, |url| {
                let is_arabic = url.contains('%');
                let (words, title, artist) = if is_arabic {
                    (arabic, "ألفين باب", "أميمة طالب")
                } else {
                    (english, "Alfin Bab", "Oumaima Taleb")
                };
                Some(
                    words
                        .map_or("[]".into(), |w| entry(title, artist, w))
                        .into(),
                )
            })
        };
        assert!(matches!(look(Some(timed), None), Lyrics::Synced(_)));
        assert!(matches!(look(None, Some(timed)), Lyrics::Synced(_)));
        assert!(matches!(look(Some(plain), Some(timed)), Lyrics::Synced(_)));
        assert!(matches!(look(Some(plain), None), Lyrics::Plain(_)));
        assert_eq!(look(None, None), Lyrics::Missing);
        assert_eq!(find(&song, |_| None), Lyrics::Offline);

        // Songs from elsewhere have one name, and are looked up once.
        player.names = Some(Names {
            title: player.title.clone(),
            artist: player.artist.clone(),
        });
        assert_eq!(Song::of(&player).unwrap().also, None);
    }

    #[test]
    fn tells_missing_from_offline() {
        let song = Song {
            title: "Song".into(),
            artist: "Artist".into(),
            duration: 200.0,
            also: None,
        };
        assert_eq!(find(&song, |_| None), Lyrics::Offline);
        assert_eq!(find(&song, |_| Some(b"[]".to_vec())), Lyrics::Missing);
        let body = r#"[{"id":1,"trackName":"Song","artistName":"Artist","duration":200.0,"instrumental":false,"plainLyrics":null,"syncedLyrics":"[00:01.00]a\n[00:02.00]b"}]"#;
        let found = find(&song, |url| {
            assert!(url.starts_with("https://lrclib.net/api/search?"));
            Some(body.as_bytes().to_vec())
        });
        assert!(matches!(found, Lyrics::Synced(l) if l.len() == 2));
    }
}
