//! Lets a phone on the same network use the player. A small web server shows one
//! page; the page needs the key from the QR code to do or see anything. Home,
//! Library, search and so on come from the player's own page, through the app.
//! It only runs while "Phone control" is on.

mod name;

pub use name::Name;

use crate::{
    bridge::{self, Command, Lists, PlayerState},
    log::log,
    lyrics::{Lyrics, Song},
    tray::Sleep,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    io::Read,
    net::{Ipv4Addr, TcpStream},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server};

const PAGE: &str = include_str!("phone.html");
const STYLE: &str = include_str!("phone.css");
const SCRIPT: &str = include_str!("phone.js");
const ICON: &[u8] = include_bytes!("../../assets/icon.png");
const PORTS: std::ops::Range<u16> = 47810..47820;
/// The web's own port. A link to it needs no number, but it may be taken.
const PLAIN_PORT: u16 = 80;
/// How long a phone's question stays open while nothing changes.
const HOLD: Duration = Duration::from_secs(25);
/// How long YouTube may take to answer a phone's question.
const PATIENCE: Duration = Duration::from_secs(15);
const MOST_REQUESTS: usize = 48;

/// What a phone may tell the player to do.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "lowercase")]
enum Wish {
    /// From phone pages that were opened before version 0.6.1.
    Toggle,
    Playing {
        to: bool,
    },
    Next,
    Previous,
    Like,
    Dislike,
    Shuffle,
    Repeat,
    Lists,
    Seek {
        to: f64,
    },
    Volume {
        to: u8,
    },
    Queue {
        index: usize,
    },
    Play(Music),
    Enqueue(Music),
    /// `off`, `end`, or minutes.
    Sleep {
        to: String,
    },
    /// Moves the lyrics of a song by this many seconds in total.
    Timing {
        id: String,
        to: f64,
    },
    /// A preset by name, or an empty name to turn it off.
    Equaliser {
        to: String,
    },
}

/// What a phone wants from the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Player(Command),
    Sleep(Sleep),
    Timing { id: String, seconds: f64 },
    Equaliser(String),
}

/// A song, a list, or a song within a list, by YouTube's own ids.
#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
struct Music {
    /// The song.
    v: String,
    /// The list.
    p: String,
    /// Shuffle, radio and the like.
    x: String,
    /// The place of a song that is in a list more than once.
    s: String,
    /// Only for the queue: right after this song instead of at the end.
    next: bool,
}

impl Music {
    fn is_fine(&self) -> bool {
        !(self.v.is_empty() && self.p.is_empty())
            && [&self.v, &self.p, &self.x, &self.s]
                .iter()
                .all(|s| is_token(s, 300))
    }
}

impl Wish {
    fn order(self) -> Option<Order> {
        Some(Order::Player(match self {
            Wish::Sleep { to } => return Sleep::from_word(&to).map(Order::Sleep),
            Wish::Timing { id, to } => {
                return bridge::is_song_id(&id).then_some(Order::Timing { id, seconds: to })
            }
            Wish::Equaliser { to } => {
                return (to.chars().count() <= 24).then_some(Order::Equaliser(to))
            }
            Wish::Toggle => Command::Toggle,
            Wish::Playing { to } => Command::SetPlaying(to),
            Wish::Next => Command::Next,
            Wish::Previous => Command::Previous,
            Wish::Like => Command::Like,
            Wish::Dislike => Command::Dislike,
            Wish::Shuffle => Command::Shuffle,
            Wish::Repeat => Command::Repeat,
            Wish::Lists => Command::Lists,
            Wish::Seek { to } => Command::Seek(to.clamp(0.0, 1e6)),
            Wish::Volume { to } => Command::SetVolume(to.min(100)),
            Wish::Queue { index } => Command::PlayQueue(index),
            Wish::Play(m) if m.is_fine() => {
                Command::PlayThis(json!({ "v": m.v, "p": m.p, "x": m.x, "s": m.s }))
            }
            Wish::Enqueue(m) if m.is_fine() => {
                Command::Enqueue(json!({ "v": m.v, "p": m.p, "next": m.next }))
            }
            Wish::Play(_) | Wish::Enqueue(_) => return None,
        }))
    }
}

/// What a phone may want to see.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Question {
    /// Home, an album, an artist, a playlist.
    Page {
        id: String,
        #[serde(default)]
        params: String,
    },
    /// The rest of a long page.
    More {
        token: String,
    },
    Search {
        q: String,
        #[serde(default)]
        params: String,
    },
    Suggest {
        q: String,
    },
    Related {
        v: String,
    },
    /// For the song that is playing.
    Lyrics,
}

impl Question {
    /// In the form the page's script expects, or `None` for anything odd.
    fn for_page(&self) -> Option<Value> {
        let (fine, question) = match self {
            Question::Page { id, params } => (
                !id.is_empty() && is_token(id, 300) && is_token(params, 2000),
                json!({ "kind": "page", "id": id, "params": params }),
            ),
            Question::More { token } => (
                !token.is_empty() && is_token(token, 8000),
                json!({ "kind": "more", "token": token }),
            ),
            Question::Search { q, params } => (
                !q.trim().is_empty() && q.len() <= 600 && is_token(params, 2000),
                json!({ "kind": "search", "q": q, "params": params }),
            ),
            Question::Suggest { q } => (
                !q.trim().is_empty() && q.len() <= 600,
                json!({ "kind": "suggest", "q": q }),
            ),
            Question::Related { v } => (
                !v.is_empty() && is_token(v, 20),
                json!({ "kind": "related", "v": v }),
            ),
            Question::Lyrics => return None,
        };
        fine.then_some(question)
    }
}

/// YouTube's ids and page tokens only use these characters.
fn is_token(s: &str, most: usize) -> bool {
    s.len() <= most
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_%=.".contains(&b))
}

struct State {
    /// Goes up with every change, so a phone can ask "anything after this?"
    version: u64,
    player: PlayerState,
    /// When `player.position` was right.
    at: Instant,
    lists: Lists,
    /// The sleep timer, the equaliser and the like, as the page expects them.
    extras: Value,
    closed: bool,
    seen: bool,
}

/// Questions that the page has not answered yet, by number.
#[derive(Default)]
struct Asked {
    last: u32,
    open: HashMap<u32, Option<Value>>,
}

struct Shared {
    key: String,
    state: Mutex<State>,
    changed: Condvar,
    asked: Mutex<Asked>,
    answered: Condvar,
    /// The song that lyrics were last found for.
    lyrics: Mutex<Option<(Song, Value)>>,
    /// The numbers of the latest taps, newest last.
    taps: Mutex<VecDeque<u64>>,
    busy: AtomicUsize,
    actions: Actions,
}

/// How a phone finds the PC.
#[derive(Clone, Debug, PartialEq)]
pub enum Host {
    /// Such as `rustube.local`. See `name.rs`.
    Name(String),
    Number(Ipv4Addr),
}

/// What the server needs from the app. All of it is called on other threads.
pub struct Actions {
    pub order: Box<dyn Fn(Order) + Send + Sync>,
    /// A phone with the right key connected for the first time.
    pub paired: Box<dyn Fn() + Send + Sync>,
    pub find_lyrics: Box<dyn Fn(&Song) -> Lyrics + Send + Sync>,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, f: impl FnOnce(&mut State)) {
        let mut state = self.state();
        f(&mut state);
        state.version += 1;
        self.changed.notify_all();
    }

    /// Asks the player's page and waits for its answer.
    fn ask(&self, question: Value) -> Option<Value> {
        let n = {
            let mut asked = lock(&self.asked);
            asked.last = asked.last.wrapping_add(1);
            let n = asked.last;
            asked.open.insert(n, None);
            n
        };
        (self.actions.order)(Order::Player(Command::Ask(n, question)));
        let mut asked = self
            .answered
            .wait_timeout_while(lock(&self.asked), PATIENCE, |a| {
                matches!(a.open.get(&n), Some(None))
            })
            .unwrap_or_else(PoisonError::into_inner)
            .0;
        asked.open.remove(&n).flatten().filter(|v| !v.is_null())
    }

    /// Timed lyrics if there are any, or else YouTube Music's own.
    fn lyrics(&self) -> Value {
        let mut player = self.state().player.clone();
        let mut song = Song::of(&player);
        // The song's other names may still be on their way.
        for _ in 0..10 {
            if song.is_some() || player.title.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(150));
            player = self.state().player.clone();
            song = Song::of(&player);
        }
        player.names = None;
        let Some(song) = song.or_else(|| Song::of(&player)).filter(|_| !player.live) else {
            return json!({ "state": "missing" });
        };
        if let Some((known, found)) = &*lock(&self.lyrics) {
            if known.is_same(&song) {
                return found.clone();
            }
        }
        let found = (self.actions.find_lyrics)(&song);
        let mut answer = found.to_page();
        if matches!(found, Lyrics::Missing | Lyrics::Offline) && !player.id.is_empty() {
            let own = self.ask(json!({ "kind": "lyrics", "v": player.id }));
            if let Some(own) = own.filter(|o| o["text"].is_string()) {
                answer = json!({ "state": "plain", "plain": own["text"], "source": own["source"] });
            }
        }
        if answer["state"] != "offline" {
            *lock(&self.lyrics) = Some((song, answer.clone()));
        }
        answer
    }
}

/// One port that phones can come in through.
struct Door {
    /// The server that is listening now. It is replaced if it breaks down.
    server: Arc<Mutex<Weak<Server>>>,
    thread: JoinHandle<()>,
}

impl Door {
    fn open(port: u16, shared: &Arc<Shared>) -> Option<Self> {
        let server = listen(port)?;
        let current = Arc::new(Mutex::new(Arc::downgrade(&server)));
        let (slot, shared) = (current.clone(), shared.clone());
        let thread = std::thread::spawn(move || keep_serving(server, port, &slot, &shared));
        Some(Self {
            server: current,
            thread,
        })
    }

    /// Like `open`, but gives a port that was just closed a moment to get free.
    fn open_patiently(port: u16, shared: &Arc<Shared>) -> Option<Self> {
        (0..6).find_map(|n| {
            if n > 0 {
                std::thread::sleep(Duration::from_millis(40));
            }
            Self::open(port, shared)
        })
    }
}

pub struct Remote {
    shared: Arc<Shared>,
    doors: Vec<Door>,
    /// Stays the same as long as it can, because paired phones remember it.
    pub port: u16,
    /// Whether the web's own port is open too.
    plain: bool,
}

impl Remote {
    pub fn start(key: String, actions: Actions) -> Result<Self, String> {
        let shared = Arc::new(Shared {
            key,
            state: Mutex::new(State {
                version: 1,
                player: PlayerState::default(),
                at: Instant::now(),
                lists: Lists::default(),
                extras: json!({}),
                closed: false,
                seen: false,
            }),
            changed: Condvar::new(),
            asked: Mutex::default(),
            answered: Condvar::new(),
            lyrics: Mutex::new(None),
            taps: Mutex::default(),
            busy: AtomicUsize::new(0),
            actions,
        });
        let first = PORTS.start;
        let (door, port) = Door::open_patiently(first, &shared)
            .map(|door| (door, first))
            .or_else(|| {
                PORTS
                    .clone()
                    .find_map(|port| Some((Door::open(port, &shared)?, port)))
            })
            .ok_or("No free network port was found.")?;
        let plain = Door::open_patiently(PLAIN_PORT, &shared);
        Ok(Self {
            shared,
            port,
            plain: plain.is_some(),
            doors: std::iter::once(door).chain(plain).collect(),
        })
    }

    /// The link for the code. The part after # stays on the phone and is never
    /// sent over the network by the browser. The page puts it in a header itself.
    pub fn link(&self, host: &Host) -> String {
        format!("http://{}/#{}", self.address(host), self.shared.key)
    }

    /// Without the key, to show and to type.
    pub fn address(&self, host: &Host) -> String {
        match host {
            Host::Name(name) if self.plain => name.clone(),
            Host::Name(name) => format!("{name}:{}", self.port),
            // Phones that were paired before there was a name use this one.
            Host::Number(ip) => format!("{ip}:{}", self.port),
        }
    }

    pub fn set_player(&self, player: &PlayerState) {
        self.shared.change(|s| {
            s.player = player.clone();
            s.at = Instant::now();
        });
    }

    pub fn set_lists(&self, lists: Lists) {
        if self.shared.state().lists != lists {
            self.shared.change(|s| s.lists = lists);
        }
    }

    pub fn set_extras(&self, extras: Value) {
        if self.shared.state().extras != extras {
            self.shared.change(|s| s.extras = extras);
        }
    }

    /// What the page found for the question with this number.
    pub fn answer(&self, n: u32, data: Value) {
        if let Some(open) = lock(&self.shared.asked).open.get_mut(&n) {
            *open = Some(data);
            self.shared.answered.notify_all();
        }
    }

    /// True once a phone with the right key has connected.
    pub fn seen(&self) -> bool {
        self.shared.state().seen
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        self.shared.change(|s| s.closed = true);
        lock(&self.shared.asked).open.clear();
        self.shared.answered.notify_all();
        for door in &self.doors {
            let server = lock(&door.server).upgrade();
            if let Some(server) = server {
                server.unblock();
            }
        }
        // Once these threads are done, the ports are free but for a few milliseconds.
        for door in self.doors.drain(..) {
            let _ = door.thread.join();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn listen(port: u16) -> Option<Arc<Server>> {
    Server::http((Ipv4Addr::UNSPECIFIED, port))
        .ok()
        .map(Arc::new)
}

/// Answers phones until phone control is turned off. The server gives up for
/// good after one failed connection, such as a phone that loses its Wi-Fi while
/// it connects, so start a new one on the same port when that happens.
fn keep_serving(
    mut server: Arc<Server>,
    port: u16,
    slot: &Mutex<Weak<Server>>,
    shared: &Arc<Shared>,
) {
    loop {
        for request in server.incoming_requests() {
            if shared.busy.load(Ordering::Relaxed) >= MOST_REQUESTS {
                let _ = request.respond(Response::empty(503));
                continue;
            }
            shared.busy.fetch_add(1, Ordering::Relaxed);
            let shared = shared.clone();
            std::thread::spawn(move || {
                answer(request, &shared);
                shared.busy.fetch_sub(1, Ordering::Relaxed);
            });
        }

        // The port is only free once the server has noticed that it is closed,
        // which takes one more connection. It tries that itself, but at the
        // address 0.0.0.0, which Windows refuses.
        let old = Arc::downgrade(&server);
        drop(server);
        while old.strong_count() > 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = TcpStream::connect_timeout(
            &(Ipv4Addr::LOCALHOST, port).into(),
            Duration::from_millis(500),
        );

        let started = loop {
            if shared.state().closed {
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
            if let Some(new) = listen(port) {
                break new;
            }
        };
        server = started;
        *lock(slot) = Arc::downgrade(&server);
        // It may have been turned off while the new one was starting.
        if shared.state().closed {
            server.unblock();
        }
        log(format_args!("phone control: started again"));
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("headers here are plain ASCII")
}

fn send(request: Request, code: u16, kind: &str, body: impl Into<Vec<u8>>) {
    let response = Response::from_data(body)
        .with_status_code(code)
        .with_header(header("Content-Type", kind))
        .with_header(header("Cache-Control", "no-store"))
        .with_header(header("X-Content-Type-Options", "nosniff"))
        .with_header(header("Referrer-Policy", "no-referrer"))
        .with_header(header(
            "Content-Security-Policy",
            "default-src 'none'; img-src 'self' https:; style-src 'self'; script-src 'self'; \
             connect-src 'self'; frame-ancestors 'none'; base-uri 'none'",
        ));
    let _ = request.respond(response);
}

fn answer(mut request: Request, shared: &Shared) {
    let address = request.url().to_owned();
    let (path, query) = address.split_once('?').unwrap_or((&address, ""));
    match (request.method(), path) {
        (Method::Get, "/") => {
            log(format_args!("phone control: page opened"));
            return send(request, 200, "text/html; charset=utf-8", PAGE);
        }
        (Method::Get, "/phone.css") => {
            return send(request, 200, "text/css; charset=utf-8", STYLE);
        }
        (Method::Get, "/phone.js") => {
            return send(request, 200, "text/javascript; charset=utf-8", SCRIPT);
        }
        (Method::Get, "/icon.png") => return send(request, 200, "image/png", ICON),
        (Method::Get, "/api/state") | (Method::Post, "/api/do" | "/api/ask") => {}
        _ => return send(request, 404, "text/plain", "Not found"),
    }

    // A header of our own also keeps other websites from sending commands.
    let key = request
        .headers()
        .iter()
        .find(|h| h.field.equiv("X-Rustube-Key"));
    if !key.is_some_and(|h| same(h.value.as_str(), &shared.key)) {
        log(format_args!("phone control: wrong key"));
        return send(request, 401, "text/plain", "Wrong key");
    }
    let first = !std::mem::replace(&mut shared.state().seen, true);
    if first {
        log(format_args!("phone control: paired"));
        (shared.actions.paired)();
    }

    if path != "/api/state" {
        let mut body = String::new();
        if request
            .as_reader()
            .take(16 * 1024)
            .read_to_string(&mut body)
            .is_err()
        {
            return send(request, 400, "text/plain", "Not understood");
        }
        return if path == "/api/do" {
            carry_out(request, shared, &body)
        } else {
            look_up(request, shared, &body)
        };
    }

    let known = query
        .strip_prefix("v=")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let state = shared
        .changed
        .wait_timeout_while(shared.state(), HOLD, |s| s.version == known && !s.closed)
        .unwrap_or_else(PoisonError::into_inner)
        .0;
    if state.closed {
        drop(state);
        return send(request, 503, "text/plain", "Phone control was turned off");
    }
    let mut player = state.player.clone();
    if player.playing {
        player.position += state.at.elapsed().as_secs_f64();
        if player.duration > 0.0 {
            player.position = player.position.min(player.duration);
        }
    }
    let body = json!({
        "version": state.version,
        "player": player,
        "lists": state.lists,
        "extras": state.extras,
    })
    .to_string();
    drop(state);
    send(request, 200, "application/json", body)
}

/// A tap has a number, because a phone sends it again when no answer comes. The
/// first one may have arrived all the same.
#[derive(Deserialize)]
struct Tap {
    n: Option<u64>,
}

fn carry_out(request: Request, shared: &Shared, body: &str) {
    let order = serde_json::from_str::<Wish>(body)
        .ok()
        .and_then(Wish::order);
    let Some(order) = order else {
        return send(request, 400, "text/plain", "Not understood");
    };
    if let Ok(Tap { n: Some(n) }) = serde_json::from_str(body) {
        let mut taps = lock(&shared.taps);
        if taps.contains(&n) {
            return send(request, 200, "application/json", "{}");
        }
        taps.push_back(n);
        if taps.len() > 100 {
            taps.pop_front();
        }
    }
    (shared.actions.order)(order);
    send(request, 200, "application/json", "{}")
}

fn look_up(request: Request, shared: &Shared, body: &str) {
    let Ok(question) = serde_json::from_str::<Question>(body) else {
        return send(request, 400, "text/plain", "Not understood");
    };
    let answer = match &question {
        Question::Lyrics => Some(shared.lyrics()),
        other => match other.for_page() {
            Some(question) => shared.ask(question),
            None => return send(request, 400, "text/plain", "Not understood"),
        },
    };
    match answer {
        Some(data) if data["error"] == "signin" => send(
            request,
            409,
            "text/plain",
            "The PC is showing a sign-in page",
        ),
        Some(data) => send(request, 200, "application/json", data.to_string()),
        None => send(request, 504, "text/plain", "The player did not answer"),
    }
}

/// Compares in the same time however many characters are right.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |all, (x, y)| all | (x ^ y))
            == 0
}

/// A new random key, 128 bits.
pub fn new_key() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the system can make random numbers");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A QR code as an SVG path, and the width of its square in units.
pub fn qr_path(text: &str) -> Option<(String, i32)> {
    let code = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium).ok()?;
    let mut path = String::new();
    for y in 0..code.size() {
        for x in 0..code.size() {
            if code.get_module(x, y) {
                path.push_str(&format!("M{x} {y}h1v1h-1z"));
            }
        }
    }
    Some((path, code.size()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, sync::mpsc};

    /// The tests share the same few ports, so they take turns.
    static TURN: Mutex<()> = Mutex::new(());

    fn ask(port: u16, method: &str, path: &str, key: &str, body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: x\r\nX-Rustube-Key: {key}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut text = String::new();
        stream.read_to_string(&mut text).unwrap();
        let code = text.split(' ').nth(1).unwrap().parse().unwrap();
        (code, text.split_once("\r\n\r\n").unwrap().1.to_owned())
    }

    fn actions(command: impl Fn(Command) + Send + Sync + 'static) -> Actions {
        Actions {
            order: Box::new(move |order| {
                if let Order::Player(c) = order {
                    command(c);
                }
            }),
            paired: Box::new(|| {}),
            find_lyrics: Box::new(|_| Lyrics::Missing),
        }
    }

    #[test]
    fn a_phone_can_look_and_control_only_with_the_key() {
        let _turn = lock(&TURN);
        let (commands, heard) = mpsc::channel();
        let commands = Mutex::new(commands);
        let (phones, phone) = mpsc::channel();
        let phones = Mutex::new(phones);
        let key = new_key();
        let remote = Remote::start(
            key.clone(),
            Actions {
                paired: Box::new(move || phones.lock().unwrap().send(()).unwrap()),
                ..actions(move |c| commands.lock().unwrap().send(c).unwrap())
            },
        )
        .unwrap();
        let port = remote.port;

        let (code, page) = ask(port, "GET", "/", "", "");
        assert!(
            code == 200 && page.contains("<title>Rustube Music</title>") && !page.contains(&key)
        );
        assert_eq!(ask(port, "GET", "/api/state", "", "").0, 401);
        assert_eq!(
            ask(port, "POST", "/api/do", &new_key(), r#"{"do":"next"}"#).0,
            401
        );
        assert!(heard.try_recv().is_err() && phone.try_recv().is_err() && !remote.seen());

        for (body, command) in [
            (r#"{"do":"next"}"#, Command::Next),
            (r#"{"do":"volume","to":130}"#, Command::SetVolume(100)),
            (r#"{"do":"seek","to":-5}"#, Command::Seek(0.0)),
            (
                r#"{"do":"play","v":"dQw4w9WgXcQ","p":"RDAMVM-_1","x":"wAEB8gECKAE%3D"}"#,
                Command::PlayThis(
                    json!({ "v": "dQw4w9WgXcQ", "p": "RDAMVM-_1", "x": "wAEB8gECKAE%3D", "s": "" }),
                ),
            ),
            (
                r#"{"do":"enqueue","p":"PL1","next":true}"#,
                Command::Enqueue(json!({ "v": "", "p": "PL1", "next": true })),
            ),
        ] {
            assert_eq!(ask(port, "POST", "/api/do", &key, body).0, 200, "{body}");
            assert_eq!(heard.recv().unwrap(), command);
        }
        for odd in [
            r#"{"do":"format c:"}"#,
            r#"{"do":"play"}"#,
            r#"{"do":"play","v":"a');alert(1)//"}"#,
        ] {
            assert_eq!(ask(port, "POST", "/api/do", &key, odd).0, 400, "{odd}");
        }
        assert!(heard.try_recv().is_err());
        for file in ["/phone.js", "/phone.css"] {
            assert_eq!(ask(port, "GET", file, "", "").0, 200);
        }
        assert_eq!(ask(port, "GET", "/api/do", &key, "").0, 404);
        assert_eq!(ask(port, "GET", "/../Cargo.toml", &key, "").0, 404);
        assert!(phone.try_recv().is_ok() && phone.try_recv().is_err() && remote.seen());

        // A waiting phone hears about a change at once.
        let (_, now) = ask(port, "GET", "/api/state?v=0", &key, "");
        let version = serde_json::from_str::<serde_json::Value>(&now).unwrap()["version"]
            .as_u64()
            .unwrap();
        let waiting = {
            let key = key.clone();
            std::thread::spawn(move || {
                let start = Instant::now();
                let (_, body) = ask(port, "GET", &format!("/api/state?v={version}"), &key, "");
                (start.elapsed(), body)
            })
        };
        std::thread::sleep(Duration::from_millis(300));
        remote.set_player(&PlayerState {
            playing: true,
            title: "تدري".into(),
            position: 5.0,
            ..Default::default()
        });
        let (waited, body) = waiting.join().unwrap();
        assert!(
            waited > Duration::from_millis(250) && waited < Duration::from_secs(3),
            "{waited:?}"
        );
        assert!(body.contains("تدري"));

        // The position moves on by itself while playing.
        std::thread::sleep(Duration::from_millis(500));
        let (_, body) = ask(port, "GET", "/api/state?v=0", &key, "");
        let position = serde_json::from_str::<serde_json::Value>(&body).unwrap()["player"]
            ["position"]
            .as_f64();
        assert!(position.unwrap() > 5.4);

        drop(remote);
        std::thread::sleep(Duration::from_millis(200));
        assert!(
            TcpStream::connect(("127.0.0.1", port)).is_err(),
            "the port is closed when turned off"
        );
    }

    #[test]
    fn questions_reach_the_page_and_each_phone_gets_its_own_answer() {
        let _turn = lock(&TURN);
        let (commands, heard) = mpsc::channel();
        let commands = Mutex::new(commands);
        let key = new_key();
        let remote = Remote::start(
            key.clone(),
            actions(move |c| commands.lock().unwrap().send(c).unwrap()),
        )
        .unwrap();
        let port = remote.port;
        let look = |body: &'static str| {
            let key = key.clone();
            std::thread::spawn(move || ask(port, "POST", "/api/ask", &key, body))
        };

        assert_eq!(
            ask(port, "POST", "/api/ask", "", r#"{"kind":"lyrics"}"#).0,
            401
        );
        for odd in [
            r#"{"kind":"page","id":""}"#,
            r#"{"kind":"page","id":"FE<script>"}"#,
            r#"{"kind":"search","q":"  "}"#,
            r#"{"kind":"cookies"}"#,
        ] {
            assert_eq!(ask(port, "POST", "/api/ask", &key, odd).0, 400, "{odd}");
        }

        // Two questions, answered in the other order.
        let home = look(r#"{"kind":"page","id":"FEmusic_home"}"#);
        let Command::Ask(first, question) = heard.recv().unwrap() else {
            panic!()
        };
        assert_eq!(
            question,
            json!({ "kind": "page", "id": "FEmusic_home", "params": "" })
        );
        let search = look(r#"{"kind":"search","q":"شيلات"}"#);
        let Command::Ask(second, question) = heard.recv().unwrap() else {
            panic!()
        };
        assert_eq!(question["q"], "شيلات");
        remote.answer(second, json!("found"));
        remote.answer(99, json!("nobody asked"));
        assert_eq!(search.join().unwrap(), (200, r#""found""#.to_owned()));
        remote.answer(first, json!({ "sections": [] }));
        assert_eq!(home.join().unwrap(), (200, r#"{"sections":[]}"#.to_owned()));

        // The page could not find it.
        let related = look(r#"{"kind":"related","v":"dQw4w9WgXcQ"}"#);
        let Command::Ask(n, _) = heard.recv().unwrap() else {
            panic!()
        };
        remote.answer(n, Value::Null);
        assert_eq!(related.join().unwrap().0, 504);

        // LRCLIB has no lyrics, YouTube Music does. The second look is remembered.
        remote.set_player(&PlayerState {
            title: "Song".into(),
            id: "dQw4w9WgXcQ".into(),
            duration: 200.0,
            ..Default::default()
        });
        let lyrics = look(r#"{"kind":"lyrics"}"#);
        let Command::Ask(n, question) = heard.recv().unwrap() else {
            panic!()
        };
        assert_eq!(question["v"], "dQw4w9WgXcQ");
        remote.answer(n, json!({ "text": "la la", "source": "Source: X" }));
        assert!(lyrics.join().unwrap().1.contains("la la"));
        assert!(look(r#"{"kind":"lyrics"}"#)
            .join()
            .unwrap()
            .1
            .contains("la la"));
        assert!(heard.try_recv().is_err());

        // The PC is on a sign-in page, so there is nothing to show.
        let page = look(r#"{"kind":"page","id":"FEmusic_home"}"#);
        let Command::Ask(n, _) = heard.recv().unwrap() else {
            panic!()
        };
        remote.answer(n, json!({ "error": "signin" }));
        assert_eq!(page.join().unwrap().0, 409);

        // Turning it off does not leave anyone waiting.
        let left = look(r#"{"kind":"page","id":"FEmusic_explore"}"#);
        heard.recv().unwrap();
        let start = Instant::now();
        drop(remote);
        let _ = left.join();
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn links_are_as_short_as_they_can_be() {
        let _turn = lock(&TURN);
        let name = Host::Name("rustube.local".into());
        let number = Host::Number(Ipv4Addr::new(192, 168, 1, 20));
        let mut remote = Remote::start("k".into(), actions(|_| {})).unwrap();
        let port = remote.port;
        assert_eq!(remote.address(&number), format!("192.168.1.20:{port}"));
        if remote.plain {
            assert_eq!(remote.link(&name), "http://rustube.local/#k");
            assert_eq!(ask(PLAIN_PORT, "GET", "/api/state?v=0", "k", "").0, 200);
            assert_eq!(ask(PLAIN_PORT, "GET", "/api/state?v=0", "x", "").0, 401);
        }
        remote.plain = false;
        assert_eq!(
            remote.link(&name),
            format!("http://rustube.local:{port}/#k")
        );
        let was_plain = remote.doors.len() == 2;
        drop(remote);

        // Another program has the port.
        if was_plain {
            let until = Instant::now() + Duration::from_secs(2);
            let taken = loop {
                if let Ok(l) = std::net::TcpListener::bind(("0.0.0.0", PLAIN_PORT)) {
                    break l;
                }
                assert!(Instant::now() < until, "the port was not given back");
            };
            let remote = Remote::start("k".into(), actions(|_| {})).unwrap();
            assert!(
                !remote.plain
                    && remote
                        .address(&name)
                        .ends_with(&format!(":{}", remote.port))
            );
            drop(taken);
        }
    }

    #[test]
    fn a_phone_can_set_the_timer_the_sound_and_the_lyrics() {
        let _turn = lock(&TURN);
        let (orders, heard) = mpsc::channel();
        let orders = Mutex::new(orders);
        let key = new_key();
        let remote = Remote::start(
            key.clone(),
            Actions {
                order: Box::new(move |o| orders.lock().unwrap().send(o).unwrap()),
                ..actions(|_| {})
            },
        )
        .unwrap();
        for (body, order) in [
            (
                r#"{"do":"sleep","to":"30"}"#,
                Order::Sleep(Sleep::Minutes(30)),
            ),
            (
                r#"{"do":"sleep","to":"end"}"#,
                Order::Sleep(Sleep::EndOfSong),
            ),
            (r#"{"do":"sleep","to":"off"}"#, Order::Sleep(Sleep::Off)),
            (
                r#"{"do":"timing","id":"dQw4w9WgXcQ","to":-1.5}"#,
                Order::Timing {
                    id: "dQw4w9WgXcQ".into(),
                    seconds: -1.5,
                },
            ),
            (
                r#"{"do":"playing","to":true}"#,
                Order::Player(Command::SetPlaying(true)),
            ),
            (
                r#"{"do":"equaliser","to":"Bass"}"#,
                Order::Equaliser("Bass".into()),
            ),
        ] {
            assert_eq!(
                ask(remote.port, "POST", "/api/do", &key, body).0,
                200,
                "{body}"
            );
            assert_eq!(heard.recv().unwrap(), order);
        }
        for odd in [
            r#"{"do":"sleep","to":"31"}"#,
            r#"{"do":"timing","id":"x","to":1}"#,
        ] {
            assert_eq!(
                ask(remote.port, "POST", "/api/do", &key, odd).0,
                400,
                "{odd}"
            );
        }

        // The same tap again, because its answer got lost on the way.
        for n in [5, 5, 6, 5] {
            let body = format!(r#"{{"do":"next","n":{n}}}"#);
            assert_eq!(ask(remote.port, "POST", "/api/do", &key, &body).0, 200);
        }
        let next = Order::Player(Command::Next);
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [next.clone(), next]);

        // Only news is sent on.
        let version = |remote: &Remote| remote.shared.state().version;
        remote.set_extras(json!({ "sleep": { "choice": "30" } }));
        let before = version(&remote);
        remote.set_extras(json!({ "sleep": { "choice": "30" } }));
        remote.set_lists(Lists::default());
        assert_eq!(version(&remote), before);
        let (_, body) = ask(remote.port, "GET", "/api/state?v=0", &key, "");
        assert!(body.contains(r#""choice":"30""#));
    }

    #[test]
    fn it_starts_again_by_itself_and_closes_when_told() {
        let _turn = lock(&TURN);
        let key = new_key();
        let remote = Remote::start(key.clone(), actions(|_| {})).unwrap();
        let port = remote.port;
        assert_eq!(ask(port, "GET", "/api/state?v=0", &key, "").0, 200);

        // What the server does after a connection that fails.
        lock(&remote.doors[0].server).upgrade().unwrap().unblock();
        let until = Instant::now() + Duration::from_secs(5);
        while TcpStream::connect(("127.0.0.1", port)).is_ok() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        while TcpStream::connect(("127.0.0.1", port)).is_err() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(ask(port, "GET", "/api/state?v=0", &key, "").0, 200);

        drop(remote);
        while TcpStream::connect(("127.0.0.1", port)).is_ok() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(TcpStream::connect(("127.0.0.1", port)).is_err());

        // Off and on again keeps the address that a phone already knows.
        let again = Remote::start(key.clone(), actions(|_| {})).unwrap();
        assert_eq!(again.port, port);
        drop(again);
        assert_eq!(Remote::start(key, actions(|_| {})).unwrap().port, port);
    }

    #[test]
    fn keys_and_codes() {
        assert_eq!(new_key().len(), 32);
        assert_ne!(new_key(), new_key());
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "abcd"));
        let link = format!("http://192.168.1.20:47810/#{}", new_key());
        let (path, size) = qr_path(&link).unwrap();
        assert!(size >= 29 && path.starts_with('M'));
    }
}
