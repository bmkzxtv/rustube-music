//! Shows the current song as "Listening to" on Discord, by talking to the
//! Discord program on this computer. Nothing is sent when this is off.

use crate::{
    bridge::{shorten, PlayerState},
    log::log,
};
use serde_json::{json, Value};
use std::{
    io::{self, Read, Write},
    sync::mpsc::{self, RecvTimeoutError, Sender},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const RETRY: Duration = Duration::from_secs(20);
/// Discord allows five updates in twenty seconds.
const GAP: Duration = Duration::from_secs(4);

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Off,
    /// Discord is not running, or not answering yet.
    Waiting,
    Connected,
    /// Discord refused, for example because the application id is wrong.
    Refused(String),
}

pub struct Discord {
    orders: Sender<Order>,
}

enum Order {
    /// The application id, or `None` to disconnect.
    Use(Option<String>),
    Show(Option<Value>),
}

impl Discord {
    pub fn start(on_status: impl Fn(Status) + Send + 'static) -> Self {
        let (orders, inbox) = mpsc::channel();
        std::thread::spawn(move || {
            let mut worker = Worker {
                on_status,
                status: Status::Off,
                id: None,
                pipe: None,
                wanted: None,
                shown: None,
                last: None,
                retry_at: Instant::now(),
            };
            loop {
                match inbox.recv_timeout(worker.wait()) {
                    Ok(Order::Use(id)) => worker.use_id(id),
                    Ok(Order::Show(activity)) => worker.want(activity),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                worker.work();
            }
        });
        Self { orders }
    }

    pub fn set_id(&self, id: Option<String>) {
        let _ = self.orders.send(Order::Use(id));
    }

    pub fn show(&self, player: &PlayerState) {
        let _ = self.orders.send(Order::Show(activity(player, now())));
    }
}

struct Worker<F: Fn(Status)> {
    on_status: F,
    status: Status,
    id: Option<String>,
    pipe: Option<Pipe>,
    wanted: Option<Value>,
    shown: Option<Value>,
    last: Option<Instant>,
    retry_at: Instant,
}

impl<F: Fn(Status)> Worker<F> {
    fn wait(&self) -> Duration {
        let now = Instant::now();
        if self.id.is_none() || matches!(self.status, Status::Refused(_)) {
            Duration::from_secs(3600)
        } else if self.pipe.is_none() {
            self.retry_at.saturating_duration_since(now)
        } else if self.wanted != self.shown {
            self.last
                .map_or(Duration::ZERO, |l| (l + GAP).saturating_duration_since(now))
        } else {
            Duration::from_secs(3600)
        }
    }

    /// The start time is worked out from the position, which is never exact. A
    /// second more or less is not worth one of Discord's few updates.
    fn want(&mut self, mut activity: Option<Value>) {
        if let (Some(new), Some(old)) = (&mut activity, &self.wanted) {
            let start = |a: &Value| a["timestamps"]["start"].as_i64();
            let close = start(new)
                .zip(start(old))
                .is_some_and(|(a, b)| (a - b).abs() <= 2000);
            if close && new["details"] == old["details"] {
                let length = |a: &Value| Some(a["timestamps"]["end"].as_i64()? - start(a)?);
                if length(new) == length(old) {
                    new["timestamps"] = old["timestamps"].clone();
                }
            }
        }
        self.wanted = activity;
    }

    fn set_status(&mut self, status: Status) {
        if self.status != status {
            self.status = status.clone();
            (self.on_status)(status);
        }
    }

    fn use_id(&mut self, id: Option<String>) {
        if self.id == id {
            return;
        }
        self.pipe = None; // closing it also removes the activity
        self.shown = None;
        self.last = None;
        self.retry_at = Instant::now();
        self.set_status(if id.is_some() {
            Status::Waiting
        } else {
            Status::Off
        });
        self.id = id;
    }

    fn work(&mut self) {
        let Some(id) = self.id.clone() else { return };
        if matches!(self.status, Status::Refused(_)) {
            return;
        }
        if self.pipe.is_none() && Instant::now() >= self.retry_at {
            match Pipe::open(&id) {
                Ok(pipe) => {
                    self.pipe = Some(pipe);
                    self.set_status(Status::Connected);
                }
                Err(Failure::Refused(reason)) => return self.set_status(Status::Refused(reason)),
                Err(Failure::Lost) => self.lost(),
            }
        }
        let due = self.last.is_none_or(|l| l.elapsed() >= GAP);
        if self.wanted == self.shown || !due {
            return;
        }
        let Some(pipe) = &mut self.pipe else { return };
        let message = json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": self.wanted },
            "nonce": format!("{}", now()),
        });
        match pipe.ask(1, &message) {
            Ok(answer) => {
                if answer["evt"] == "ERROR" {
                    // Discord did not like this one song. The next may be fine.
                    let reason = answer["data"]["message"].as_str().unwrap_or("no reason");
                    log(format_args!("discord turned an update down: {reason}"));
                }
                self.shown = self.wanted.clone();
                self.last = Some(Instant::now());
            }
            Err(Failure::Refused(reason)) => self.set_status(Status::Refused(reason)),
            Err(Failure::Lost) => self.lost(),
        }
    }

    fn lost(&mut self) {
        self.pipe = None;
        self.shown = None;
        self.retry_at = Instant::now() + RETRY;
        self.set_status(Status::Waiting);
    }
}

enum Failure {
    Lost,
    Refused(String),
}

impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Failure::Lost
    }
}

#[cfg(windows)]
type Stream = std::fs::File;
#[cfg(not(windows))]
type Stream = std::os::unix::net::UnixStream;

struct Pipe(Stream);

impl Pipe {
    /// Connects and introduces the application to Discord.
    fn open(id: &str) -> Result<Self, Failure> {
        let mut pipe = Self((0..10).find_map(connect).ok_or(Failure::Lost)?);
        pipe.ask(0, &json!({ "v": 1, "client_id": id }))?;
        Ok(pipe)
    }

    fn write(&mut self, kind: u32, body: &[u8]) -> io::Result<()> {
        // In one write, because a pipe keeps the edges between writes.
        let mut frame = Vec::with_capacity(body.len() + 8);
        frame.extend(kind.to_le_bytes());
        frame.extend((body.len() as u32).to_le_bytes());
        frame.extend(body);
        self.0.write_all(&frame)
    }

    /// Sends a message and waits for Discord's answer.
    fn ask(&mut self, kind: u32, message: &Value) -> Result<Value, Failure> {
        self.write(kind, message.to_string().as_bytes())?;
        loop {
            let mut head = [0; 8];
            self.0.read_exact(&mut head)?;
            let number = |at: usize| {
                u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]])
            };
            let (kind, length) = (number(0), number(4) as usize);
            if length > 1024 * 1024 {
                return Err(Failure::Lost);
            }
            let mut body = vec![0; length];
            self.0.read_exact(&mut body)?;
            let answer: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            match kind {
                2 => {
                    let reason = answer["message"].as_str().unwrap_or("no reason given");
                    return Err(Failure::Refused(shorten(reason, 120)));
                }
                3 => self.write(4, &body)?, // ping, pong
                _ => return Ok(answer),
            }
        }
    }
}

#[cfg(windows)]
fn connect(number: u32) -> Option<Stream> {
    let path = format!(r"\\.\pipe\discord-ipc-{number}");
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .ok()
}

#[cfg(not(windows))]
fn connect(number: u32) -> Option<Stream> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into());
    Stream::connect(std::path::Path::new(&folder).join(format!("discord-ipc-{number}"))).ok()
}

/// Seconds since 1970.
fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// `None` clears the status: when paused, or when nothing is loaded.
fn activity(player: &PlayerState, now: f64) -> Option<Value> {
    if !player.playing || player.title.is_empty() {
        return None;
    }
    // Discord wants 2 to 128 characters.
    let text = |s: &str| {
        let s = shorten(s, 128);
        if s.encode_utf16().count() < 2 {
            format!("{s}\u{200b}\u{200b}")
        } else {
            s
        }
    };
    let mut activity = json!({ "type": 2, "details": text(&player.title) });
    if !player.artist.is_empty() {
        activity["state"] = text(&player.artist).into();
    }
    if player.duration > 0.0 {
        let start = (now - player.position).floor();
        // Milliseconds, as in Discord's reference for activity timestamps.
        activity["timestamps"] = json!({
            "start": (start * 1000.0) as u64,
            "end": ((start + player.duration) * 1000.0) as u64,
        });
    }
    if !player.art.is_empty() {
        activity["assets"] = json!({ "large_image": player.art });
        // A single has the name of its song, and nobody needs to read it twice.
        let album = player.album.trim();
        if !album.is_empty() && album.to_lowercase() != player.title.trim().to_lowercase() {
            activity["assets"]["large_text"] = text(&player.album).into();
        }
    }
    if !player.id.is_empty() {
        activity["buttons"] = json!([{
            "label": "Listen on YouTube Music",
            "url": format!("https://music.youtube.com/watch?v={}", player.id),
        }]);
    }
    Some(activity)
}

/// The application that everybody uses who has not saved one of their own. Its
/// name is what friends see after "Listening to". An ID like this is public.
pub const APP_ID: &str = "1586156565638029335";

/// Discord application ids are long numbers.
pub fn is_id(id: &str) -> bool {
    (17..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> PlayerState {
        PlayerState {
            playing: true,
            title: "Al Masafa".into(),
            artist: "Ayed".into(),
            album: "2018".into(),
            art: "https://lh3.googleusercontent.com/x".into(),
            id: "dQw4w9WgXcQ".into(),
            duration: 292.0,
            position: 10.0,
            ..Default::default()
        }
    }

    #[test]
    fn a_song_becomes_an_activity() {
        let a = activity(&song(), 1000.0).unwrap();
        assert_eq!(
            (a["type"].as_u64(), a["details"].as_str()),
            (Some(2), Some("Al Masafa"))
        );
        assert_eq!(
            a["timestamps"],
            json!({ "start": 990_000, "end": 1_282_000 })
        );
        assert_eq!(
            a["buttons"][0]["url"],
            "https://music.youtube.com/watch?v=dQw4w9WgXcQ"
        );
    }

    #[test]
    fn a_name_is_not_shown_twice() {
        let album = |name: &str| {
            let song = PlayerState {
                album: name.into(),
                ..song()
            };
            activity(&song, 0.0).unwrap()["assets"]["large_text"].clone()
        };
        assert_eq!(album("2018"), "2018");
        assert_eq!(album("Al Masafa"), Value::Null);
        assert_eq!(album(" al masafa "), Value::Null);
        assert_eq!(album(""), Value::Null);
    }

    #[test]
    fn paused_or_empty_shows_nothing() {
        assert_eq!(
            activity(
                &PlayerState {
                    playing: false,
                    ..song()
                },
                0.0
            ),
            None
        );
        assert_eq!(
            activity(
                &PlayerState {
                    title: String::new(),
                    ..song()
                },
                0.0
            ),
            None
        );
    }

    fn worker() -> Worker<impl Fn(Status)> {
        Worker {
            on_status: |_| {},
            status: Status::Connected,
            id: Some("1234567890123456789".into()),
            pipe: None,
            wanted: None,
            shown: None,
            last: None,
            retry_at: Instant::now(),
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn one_rejected_song_does_not_end_it() {
        let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
        let discord = std::thread::spawn(move || {
            let mut pipe = Pipe(theirs);
            let mut head = [0; 8];
            pipe.0.read_exact(&mut head).unwrap();
            let mut body = vec![0; u32::from_le_bytes(head[4..].try_into().unwrap()) as usize];
            pipe.0.read_exact(&mut body).unwrap();
            pipe.write(
                1,
                br#"{"evt":"ERROR","data":{"code":4000,"message":"bad"}}"#,
            )
            .unwrap();
            pipe
        });
        let mut worker = worker();
        worker.pipe = Some(Pipe(ours));
        worker.want(activity(&song(), 1000.0));
        worker.work();
        assert_eq!(worker.status, Status::Connected);
        assert!(worker.pipe.is_some() && worker.shown == worker.wanted);
        assert!(
            worker.wait() > Duration::from_secs(60),
            "it does not ask again and again"
        );
        discord.join().unwrap();
    }

    #[test]
    fn a_second_more_or_less_is_not_news() {
        let mut worker = worker();
        let at = |song: &PlayerState, now| activity(song, now);
        worker.want(at(&song(), 1000.0));
        let first = worker.wanted.clone();
        worker.want(at(&song(), 1001.2)); // the clock and the position differ a little
        assert_eq!(worker.wanted, first);
        worker.want(at(&song(), 1030.0)); // jumped back half a minute
        assert_ne!(worker.wanted, first);
        let other = PlayerState {
            title: "Tidry".into(),
            ..song()
        };
        worker.want(at(&song(), 1000.0));
        worker.want(at(&other, 1001.0));
        assert_eq!(worker.wanted.as_ref().unwrap()["details"], "Tidry");
        assert_ne!(
            worker.wanted.as_ref().unwrap()["timestamps"],
            first.unwrap()["timestamps"]
        );
    }

    #[test]
    fn ids_are_checked() {
        assert!(is_id("1234567890123456789"));
        assert!(!is_id("12345") && !is_id("12345678901234567ab"));
    }

    #[cfg(not(windows))]
    #[test]
    fn talks_to_discord() {
        use std::os::unix::net::UnixListener;
        let folder = std::env::temp_dir().join(format!("rustube-discord-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let listener = UnixListener::bind(folder.join("discord-ipc-0")).unwrap();
        std::env::set_var("XDG_RUNTIME_DIR", &folder);
        let (heard, hear) = mpsc::channel();
        std::thread::spawn(move || {
            for connection in listener.incoming() {
                let mut pipe = Pipe(connection.unwrap());
                loop {
                    let mut head = [0; 8];
                    if pipe.0.read_exact(&mut head).is_err() {
                        break;
                    }
                    let length = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
                    let mut body = vec![0; length];
                    pipe.0.read_exact(&mut body).unwrap();
                    let message: Value = serde_json::from_slice(&body).unwrap();
                    if message["client_id"] == "00000000000000000" {
                        pipe.write(2, br#"{"code":4000,"message":"Invalid Client ID"}"#)
                            .unwrap();
                        break;
                    }
                    heard.send((head[0], message)).unwrap();
                    pipe.write(3, b"{}").unwrap(); // a ping in between must not confuse it
                    pipe.write(1, br#"{"evt":"READY"}"#).unwrap();
                    pipe.0.read_exact(&mut [0; 10]).unwrap(); // the pong
                }
            }
        });
        let (statuses, status) = mpsc::channel();
        let discord = Discord::start(move |s| statuses.send(s).unwrap());
        let soon = Duration::from_secs(3);

        discord.set_id(Some("00000000000000000".into()));
        assert_eq!(status.recv_timeout(soon), Ok(Status::Waiting));
        assert_eq!(
            status.recv_timeout(soon),
            Ok(Status::Refused("Invalid Client ID".into()))
        );

        discord.set_id(Some("1234567890123456789".into()));
        discord.show(&song());
        assert_eq!(status.recv_timeout(soon), Ok(Status::Waiting));
        assert_eq!(status.recv_timeout(soon), Ok(Status::Connected));
        assert_eq!(hear.recv_timeout(soon).unwrap().0, 0);
        let (kind, message) = hear.recv_timeout(soon).unwrap();
        assert_eq!(
            (kind, message["args"]["activity"]["details"].as_str()),
            (1, Some("Al Masafa"))
        );

        discord.set_id(None);
        assert_eq!(status.recv_timeout(soon), Ok(Status::Off));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
