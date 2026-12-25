//! Lets a phone open `rustube.local` instead of a row of numbers. Phones ask the
//! whole home network who has that name (multicast DNS, RFC 6762), and this
//! answers with the PC's address of the moment. So the link on a phone keeps
//! working when the router gives the PC another address.

use crate::log::log;
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
const PORT: u16 = 5353;
/// How often to look whether the PC has another address.
const LOOK: Duration = Duration::from_secs(10);
/// How long a phone may remember the answer, in seconds.
const REMEMBER: u32 = 120;

const ADDRESS: u16 = 1; // A
const ADDRESS_V6: u16 = 28; // AAAA
const NOTHING_ELSE: u16 = 47; // NSEC
const ANY: u16 = 255;

/// Answers while it exists.
pub struct Name {
    stop: Arc<AtomicBool>,
}

impl Name {
    /// `addresses` lists the PC's own. `on_change` hears the name that phones can
    /// use, again after every change, and `None` when there is none.
    pub fn claim(
        computer: &str,
        addresses: impl Fn() -> Vec<Ipv4Addr> + Send + 'static,
        on_change: impl Fn(Option<String>) + Send + 'static,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let own = own_name(computer);
        std::thread::spawn(move || {
            let answer =
                Answerer::open(own).and_then(|mut a| a.run(&stopped, addresses, &on_change));
            if let Err(error) = answer {
                log(format_args!("phone name: {error}"));
                on_change(None);
            }
        });
        Self { stop }
    }
}

impl Drop for Name {
    fn drop(&mut self) {
        // The thread notices within seconds, and answers nothing until then.
        self.stop.store(true, Ordering::Relaxed);
    }
}

const SHORT: &str = "rustube.local";

/// For a second PC with Rustube Music on the same network.
fn own_name(computer: &str) -> String {
    let plain: String = computer
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .take(40)
        .collect();
    match plain.trim_matches('-') {
        "" => "rustube-pc.local".to_owned(),
        plain => format!("rustube-{plain}.local"),
    }
}

struct Answerer {
    socket: UdpSocket,
    own: String,
    /// The names to answer to. `own` always, `SHORT` if nobody else has it.
    names: Vec<String>,
    joined: Vec<Ipv4Addr>,
}

impl Answerer {
    fn open(own: String) -> io::Result<Self> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_reuse_address(true)?; // Windows itself and browsers listen here too
        socket.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, PORT)).into())?;
        socket.set_multicast_ttl_v4(255)?;
        Ok(Self {
            socket: socket.into(),
            names: vec![own.clone()],
            own,
            joined: Vec::new(),
        })
    }

    fn run(
        &mut self,
        stop: &AtomicBool,
        addresses: impl Fn() -> Vec<Ipv4Addr>,
        on_change: &impl Fn(Option<String>),
    ) -> io::Result<()> {
        self.join(addresses());
        self.settle(stop)?;
        self.tell(on_change);
        let mut look = Instant::now() + LOOK;
        let mut packet = [0; 9000];
        while !stop.load(Ordering::Relaxed) {
            if let Some((length, from)) = self.hear(&mut packet)? {
                if !stop.load(Ordering::Relaxed) {
                    self.answer(&packet[..length], from);
                }
            }
            if Instant::now() >= look {
                look = Instant::now() + LOOK;
                let now = addresses();
                if now != self.joined {
                    self.join(now);
                    self.settle(stop)?;
                    self.tell(on_change);
                }
            }
        }
        Ok(())
    }

    /// Listens on every network the PC is on, and leaves the ones it is not.
    fn join(&mut self, now: Vec<Ipv4Addr>) {
        for old in self.joined.iter().filter(|ip| !now.contains(ip)) {
            let _ = self.socket.leave_multicast_v4(&GROUP, old);
        }
        for new in now.iter().filter(|ip| !self.joined.contains(ip)) {
            if let Err(error) = self.socket.join_multicast_v4(&GROUP, new) {
                log(format_args!("phone name: a network was left out: {error}"));
            }
        }
        self.joined = now;
    }

    /// Takes the short name, unless another PC answers to it already.
    fn settle(&mut self, stop: &AtomicBool) -> io::Result<()> {
        let question = question(SHORT);
        let mut packet = [0; 9000];
        let mut free = true;
        self.names = vec![self.own.clone()];
        self.socket
            .set_read_timeout(Some(Duration::from_millis(50)))?;
        for _ in 0..3 {
            for ip in &self.joined {
                self.send_from(*ip, &question);
            }
            let until = Instant::now() + Duration::from_millis(250);
            while Instant::now() < until && !stop.load(Ordering::Relaxed) {
                let Some((length, _)) = self.hear(&mut packet)? else {
                    continue;
                };
                let theirs = |ip: &Ipv4Addr| !self.joined.contains(ip);
                if addresses_in(&packet[..length], SHORT).iter().any(theirs) {
                    free = false;
                }
            }
        }
        if free {
            self.names.insert(0, SHORT.to_owned());
        }
        self.socket.set_read_timeout(Some(Duration::from_secs(3)))
    }

    /// Says the name to the app and to the network.
    fn tell(&self, on_change: &impl Fn(Option<String>)) {
        let name = (!self.joined.is_empty()).then(|| self.names[0].clone());
        log(format_args!(
            "phone name: {}",
            name.as_deref().unwrap_or("none")
        ));
        for ip in &self.joined {
            let records: Vec<_> = self.names.iter().map(|n| (n.as_str(), *ip)).collect();
            self.send_from(*ip, &response(&records, REMEMBER));
        }
        on_change(name);
    }

    fn hear(&self, packet: &mut [u8]) -> io::Result<Option<(usize, SocketAddrV4)>> {
        use io::ErrorKind::*;
        match self.socket.recv_from(packet) {
            Ok((length, SocketAddr::V4(from))) => Ok(Some((length, from))),
            Ok(_) => Ok(None),
            // ConnectionReset is Windows saying that an earlier answer was not
            // wanted. A packet too long for the buffer is not meant for us.
            Err(e)
                if matches!(
                    e.kind(),
                    WouldBlock | TimedOut | Interrupted | ConnectionReset
                ) =>
            {
                Ok(None)
            }
            Err(e) if e.raw_os_error() == Some(10040) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn answer(&self, packet: &[u8], from: SocketAddrV4) {
        let Some(asked) = Questions::read(packet) else {
            return;
        };
        let Some(ip) = nearest(&self.joined, *from.ip()) else {
            return;
        };
        if from.port() != PORT {
            // A simple asker, such as Android, that only listens for one answer.
            if let Some(reply) = asked.simple_reply(packet, &self.names, ip) {
                let _ = self.socket.send_to(&reply, from);
            }
            return;
        }
        let wanted: Vec<_> = self
            .names
            .iter()
            .filter(|name| asked.wants(name))
            .map(|name| (name.as_str(), ip))
            .collect();
        if wanted.is_empty() {
            return;
        }
        let reply = response(&wanted, REMEMBER);
        if asked.direct {
            let _ = self.socket.send_to(&reply, from);
        }
        self.send_from(ip, &reply);
    }

    fn send_from(&self, ip: Ipv4Addr, packet: &[u8]) {
        let socket = socket2::SockRef::from(&self.socket);
        if socket.set_multicast_if_v4(&ip).is_ok() {
            let _ = self.socket.send_to(packet, (IpAddr::V4(GROUP), PORT));
        }
    }
}

/// The PC's address on the same network as the phone.
fn nearest(own: &[Ipv4Addr], phone: Ipv4Addr) -> Option<Ipv4Addr> {
    let alike = |ip: &Ipv4Addr| (u32::from(*ip) ^ u32::from(phone)).leading_zeros();
    // The first of equals, because the likeliest network comes first.
    own.iter().rev().max_by_key(|ip| alike(ip)).copied()
}

// ------------------------------------------------------------------- packets

struct Question {
    name: String,
    kind: u16,
}

struct Questions {
    list: Vec<Question>,
    /// The asker would like the answer sent to it alone.
    direct: bool,
    /// Where the questions end in the packet.
    end: usize,
}

fn number(packet: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*packet.get(at)?, *packet.get(at + 1)?]))
}

/// Reads a name and returns where it ends. Names may point to earlier ones.
fn read_name(packet: &[u8], mut at: usize) -> Option<(String, usize)> {
    let (mut name, mut end) = (String::new(), None);
    for _ in 0..64 {
        let length = usize::from(*packet.get(at)?);
        match length {
            0 => return Some((name, end.unwrap_or(at + 1))),
            1..=63 => {
                let label = packet.get(at + 1..at + 1 + length)?;
                if !name.is_empty() {
                    name.push('.');
                }
                name.push_str(&String::from_utf8_lossy(label).to_lowercase());
                at += 1 + length;
            }
            192.. => {
                end = end.or(Some(at + 2));
                at = usize::from(number(packet, at)? & 0x3fff);
            }
            _ => return None,
        }
    }
    None // it points in circles
}

impl Questions {
    fn read(packet: &[u8]) -> Option<Self> {
        let is_answer = number(packet, 2)? & 0x8000 != 0;
        if is_answer {
            return None;
        }
        let (mut list, mut direct, mut at) = (Vec::new(), false, 12);
        for _ in 0..number(packet, 4)?.min(100) {
            let (name, end) = read_name(packet, at)?;
            direct |= number(packet, end + 2)? & 0x8000 != 0;
            list.push(Question {
                name,
                kind: number(packet, end)?,
            });
            at = end + 4;
        }
        Some(Self {
            list,
            direct,
            end: at,
        })
    }

    fn wants(&self, name: &str) -> bool {
        self.list
            .iter()
            .any(|q| q.name == name && matches!(q.kind, ADDRESS | ADDRESS_V6 | ANY))
    }

    /// The way an ordinary name server would answer.
    fn simple_reply(&self, packet: &[u8], names: &[String], ip: Ipv4Addr) -> Option<Vec<u8>> {
        let [question] = &self.list[..] else {
            return None;
        };
        if !names.contains(&question.name) || !self.wants(&question.name) {
            return None;
        }
        let found = question.kind != ADDRESS_V6;
        let mut reply = packet[..2].to_vec(); // the same number as the question
        push(&mut reply, &[0x8400, 1, u16::from(found), 0, 0]);
        reply.extend(&packet[12..self.end]);
        if found {
            push_address(&mut reply, &question.name, 1, 10, ip);
        }
        Some(reply)
    }
}

fn push(packet: &mut Vec<u8>, numbers: &[u16]) {
    for n in numbers {
        packet.extend(n.to_be_bytes());
    }
}

fn push_name(packet: &mut Vec<u8>, name: &str) {
    for label in name.split('.') {
        packet.push(label.len() as u8);
        packet.extend(label.bytes());
    }
    packet.push(0);
}

fn push_address(packet: &mut Vec<u8>, name: &str, class: u16, remember: u32, ip: Ipv4Addr) {
    push_name(packet, name);
    push(packet, &[ADDRESS, class]);
    packet.extend(remember.to_be_bytes());
    push(packet, &[4]);
    packet.extend(ip.octets());
}

/// Class 1 is "internet". The top bit replaces what a phone knew before.
const REPLACES: u16 = 0x8001;

fn response(records: &[(&str, Ipv4Addr)], remember: u32) -> Vec<u8> {
    let count = records.len() as u16;
    let mut packet = Vec::new();
    push(&mut packet, &[0, 0x8400, 0, count, 0, count]);
    for (name, ip) in records {
        push_address(&mut packet, name, REPLACES, remember, *ip);
    }
    // There is no IPv6 address. Saying so spares an iPhone from waiting for one.
    for (name, _) in records {
        push_name(&mut packet, name);
        push(&mut packet, &[NOTHING_ELSE, REPLACES]);
        packet.extend(remember.to_be_bytes());
        push(&mut packet, &[name.len() as u16 + 2 + 3]);
        push_name(&mut packet, name);
        packet.extend([0, 1, 0x40]); // a list of kinds with only ADDRESS in it
    }
    packet
}

fn question(name: &str) -> Vec<u8> {
    let mut packet = Vec::new();
    push(&mut packet, &[0, 0, 1, 0, 0, 0]);
    push_name(&mut packet, name);
    push(&mut packet, &[ANY, 1]);
    packet
}

/// The addresses that an answer from the network gives for a name.
fn addresses_in(packet: &[u8], wanted: &str) -> Vec<Ipv4Addr> {
    let read = || -> Option<Vec<Ipv4Addr>> {
        let mut found = Vec::new();
        if number(packet, 2)? & 0x8000 == 0 {
            return Some(found);
        }
        let mut at = 12;
        for _ in 0..number(packet, 4)? {
            at = read_name(packet, at)?.1 + 4;
        }
        for _ in 0..number(packet, 6)? {
            let (name, end) = read_name(packet, at)?;
            let length = usize::from(number(packet, end + 8)?);
            let data = packet.get(end + 10..end + 10 + length)?;
            let alive = packet.get(end + 4..end + 8)? != [0; 4];
            if name == wanted && number(packet, end)? == ADDRESS && alive {
                found.push(Ipv4Addr::from(<[u8; 4]>::try_from(data).ok()?));
            }
            at = end + 10 + length;
        }
        Some(found)
    };
    read().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Mutex};

    const PC: Ipv4Addr = Ipv4Addr::new(192, 168, 0, 20);

    fn ask(name: &str, kind: u16, class: u16) -> Vec<u8> {
        let mut packet = Vec::new();
        push(&mut packet, &[77, 0, 1, 0, 0, 0]);
        push_name(&mut packet, name);
        push(&mut packet, &[kind, class]);
        packet
    }

    #[test]
    fn names_are_fit_for_a_network() {
        assert_eq!(own_name("LIVING_ROOM"), "rustube-living-room.local");
        assert_eq!(own_name("حاسوب"), "rustube-pc.local");
        assert_eq!(own_name(""), "rustube-pc.local");
    }

    #[test]
    fn answers_only_to_its_own_name() {
        let names = [SHORT.to_owned()];
        let wants = |packet: &[u8]| Questions::read(packet).is_some_and(|q| q.wants(SHORT));
        assert!(wants(&ask("Rustube.LOCAL", ADDRESS, 1)));
        assert!(wants(&ask(SHORT, ADDRESS_V6, 0x8001)));
        assert!(!wants(&ask("other.local", ADDRESS, 1)));
        assert!(!wants(&ask(SHORT, 16, 1)));
        assert!(!wants(&response(&[(SHORT, PC)], 120)), "that is an answer");
        assert!(Questions::read(&ask(SHORT, 1, 0x8001)).unwrap().direct);

        let packet = ask(SHORT, ADDRESS, 1);
        let reply = Questions::read(&packet).unwrap();
        let reply = reply.simple_reply(&packet, &names, PC).unwrap();
        assert_eq!(number(&reply, 0), Some(77));
        assert_eq!(addresses_in(&reply, SHORT), [PC]);
        let packet = ask(SHORT, ADDRESS_V6, 1);
        let reply = Questions::read(&packet).unwrap();
        let reply = reply.simple_reply(&packet, &names, PC).unwrap();
        assert_eq!(number(&reply, 6), Some(0), "no IPv6, but an answer");
    }

    #[test]
    fn reads_what_others_send() {
        assert_eq!(addresses_in(&response(&[(SHORT, PC)], 120), SHORT), [PC]);
        assert!(addresses_in(&response(&[(SHORT, PC)], 0), SHORT).is_empty());
        // The second name points back to the first.
        let mut packet = ask(SHORT, ADDRESS, 1);
        packet[5] = 2;
        packet.extend([4, b'm', b'i', b'n', b'i', 192, 12, 0, 1, 0, 1]);
        let read = Questions::read(&packet).unwrap();
        assert_eq!(read.list[1].name, "mini.rustube.local");
        assert_eq!(read.end, packet.len());
        // Damaged ones are left alone: cut short anywhere, or pointing in circles.
        for length in 0..packet.len() {
            let _ = addresses_in(&packet[..length], SHORT);
            assert!(Questions::read(&packet[..length]).is_none());
        }
        let mut circle = ask("x", ADDRESS, 1);
        circle[12..14].copy_from_slice(&[192, 12]);
        assert!(Questions::read(&circle).is_none());
    }

    #[test]
    fn uses_the_address_on_the_phones_network() {
        let own = [
            Ipv4Addr::new(10, 0, 0, 5),
            PC,
            Ipv4Addr::new(192, 168, 1, 7),
        ];
        let near = |ip: [u8; 4]| nearest(&own, ip.into()).unwrap();
        assert_eq!(near([192, 168, 0, 40]), PC);
        assert_eq!(near([192, 168, 1, 99]), own[2]);
        assert_eq!(near([172, 20, 0, 1]), own[1], "something, at least");
        assert_eq!(nearest(&[], PC), None);
    }

    /// The tests share one network, so they take turns.
    static TURN: Mutex<()> = Mutex::new(());

    #[test]
    fn a_second_pc_takes_a_longer_name() {
        let _turn = TURN.lock();
        let (names, name) = mpsc::channel();
        let claim = |computer: &str, last: u8| {
            let names = names.clone();
            Name::claim(
                computer,
                move || vec![Ipv4Addr::new(127, 0, 0, last)],
                move |n| names.send(n).unwrap(),
            )
        };
        let next = || name.recv_timeout(Duration::from_secs(5)).unwrap();
        let _first = claim("one", 1);
        if next().is_none() {
            return eprintln!("no multicast here, so this was not tested");
        }
        let _second = claim("two", 2);
        assert_eq!(next().as_deref(), Some("rustube-two.local"));
    }

    /// Asks over a real socket, the way Android does.
    #[test]
    fn a_phone_finds_it_until_it_is_turned_off() {
        let _turn = TURN.lock();
        let home = Ipv4Addr::LOCALHOST;
        let (names, name) = mpsc::channel();
        let claimed = Name::claim("test", move || vec![home], move |n| names.send(n).unwrap());
        let first = name.recv_timeout(Duration::from_secs(5)).unwrap();
        let Some(first) = first else {
            return eprintln!("no multicast here, so this was not tested");
        };
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, None).unwrap();
        socket.set_multicast_if_v4(&home).unwrap();
        socket.bind(&SocketAddr::from((home, 0)).into()).unwrap();
        let phone: UdpSocket = socket.into();
        phone
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let look = |name: &str| {
            phone
                .send_to(&ask(name, ADDRESS, 1), (GROUP, PORT))
                .unwrap();
            let mut packet = [0; 500];
            let (length, _) = phone.recv_from(&mut packet).ok()?;
            Some(addresses_in(&packet[..length], name))
        };
        assert_eq!(look(&first), Some(vec![home]));
        assert_eq!(look("rustube-test.local"), Some(vec![home]));
        drop(claimed);
        assert_eq!(look(&first), None, "silent once it is turned off");
    }
}
