//! Local read-only GSI receiver. No input, no remote access or payload logging.
use ada_core::{command::{AddressMode, Interpreter}, grammar, hero_alias};
use serde_json::Value;
use std::{io::{self, Read, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, time::{Duration, Instant}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, thread::JoinHandle};

const MAX_HEADER: usize = 8192;
const MAX_BODY: usize = 256 * 1024;
const FRESH: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Unavailable, Hero(&'static str) }

fn decode(body: &[u8], token: &str) -> Result<State, &'static str> {
    if body.len() > MAX_BODY { return Err("oversized body"); }
    let v: Value = serde_json::from_slice(body).map_err(|_| "invalid JSON")?;
    if v.pointer("/auth/token").and_then(Value::as_str) != Some(token) { return Err("unauthorized"); }
    // A spectator or menu may also expose hero fields. Require explicit playing state.
    if v.pointer("/player/activity").and_then(Value::as_str) != Some("playing")
        || !matches!(v.pointer("/map/game_state").and_then(Value::as_str),
            Some("DOTA_GAMERULES_STATE_PRE_GAME" | "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS"))
    { return Ok(State::Unavailable); }
    // Do not infer input eligibility, focus, chat state, live ability slots or ownership.
    let hero = v.pointer("/hero/name").and_then(Value::as_str);
    Ok(hero.filter(|h| h.starts_with("npc_dota_hero_"))
        .and_then(hero_alias::hero_id).map_or(State::Unavailable, State::Hero))
}

struct Tracker {
    last: Option<(Instant, State)>,
    revision: u64,
}
impl Tracker {
    fn new() -> Self { Self { last: None, revision: 0 } }
    fn update(&mut self, now: Instant, state: State) {
        if self.current(now) != state || self.last.is_some_and(|(_, old)| old != self.current(now)) {
            self.revision = self.revision.saturating_add(1);
        }
        self.last = Some((now, state));
    }
    fn current(&self, now: Instant) -> State {
        self.last.filter(|(t, _)| now.saturating_duration_since(*t) <= FRESH)
            .map_or(State::Unavailable, |(_, state)| state)
    }
}

fn describe(state: State) {
    match state {
        State::Unavailable => println!("GSI unavailable; no hero-specific grammar selected"),
        State::Hero(id) => {
            let mut parser = Interpreter { address: AddressMode::Required, hero_spells: &[], ..Interpreter::default() };
            if parser.select_hero(id) {
                println!("GSI hero={id} candidate_phrases={}", grammar::candidates(&parser).len());
            }
        }
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn request(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    stream.set_nonblocking(false)?;
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut buffer = Vec::new();
    let mut chunk = [0; 4096];
    let mut body_info = None;
    loop {
        if let Some((start, len)) = body_info {
            if buffer.len() >= start + len {
                if buffer.len() != start + len { return Err(invalid("unexpected trailing data")); }
                return Ok(buffer.split_off(start));
            }
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Err(invalid("request deadline")); }
        stream.set_read_timeout(Some(remaining))?;
        let n = stream.read(&mut chunk)?;
        if n == 0 { return Err(invalid("truncated request")); }
        buffer.extend_from_slice(&chunk[..n]);
        if buffer.len() > MAX_HEADER + MAX_BODY { return Err(invalid("request too large")); }
        if body_info.is_none() {
            if let Some(end) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                if end > MAX_HEADER { return Err(invalid("header too large")); }
                let header = std::str::from_utf8(&buffer[..end]).map_err(|_| invalid("invalid header"))?;
                let mut lines = header.split("\r\n");
                if !matches!(lines.next(), Some("POST / HTTP/1.1" | "POST / HTTP/1.0")) {
                    return Err(invalid("expected POST /"));
                }
                let mut length = None;
                for line in lines {
                    let (key, value) = line.split_once(':').ok_or_else(|| invalid("invalid header"))?;
                    if key.eq_ignore_ascii_case("transfer-encoding") { return Err(invalid("chunked request unsupported")); }
                    if key.eq_ignore_ascii_case("content-length") {
                        if length.is_some() { return Err(invalid("duplicate length")); }
                        length = Some(value.trim().parse::<usize>().map_err(|_| invalid("invalid length"))?);
                    }
                }
                let len = length.filter(|n| (1..=MAX_BODY).contains(n)).ok_or_else(|| invalid("missing or oversized length"))?;
                body_info = Some((end + 4, len));
            } else if buffer.len() > MAX_HEADER { return Err(invalid("header too large")); }
        }
    }
}

fn respond(stream: &mut TcpStream, status: &str) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
}

fn bind(port: u16, token: &str) -> io::Result<TcpListener> {
    if port == 0 || !(16..=128).contains(&token.len()) { return Err(invalid("invalid port or token length")); }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

fn serve(listener: TcpListener, token: &str, tracker: &Mutex<Tracker>, stop: &AtomicBool, deadline: Instant) -> io::Result<()> {
    while !stop.load(Ordering::Acquire) && Instant::now() < deadline {
        match listener.accept() {
            Ok((mut stream, _)) => match request(&mut stream) {
                Ok(body) => match decode(&body, token) {
                    Ok(state) => {
                        tracker.lock().map_err(|_| invalid("state poisoned"))?.update(Instant::now(), state);
                        respond(&mut stream, "200 OK");
                    }
                    Err("unauthorized") => respond(&mut stream, "403 Forbidden"),
                    Err(_) => respond(&mut stream, "400 Bad Request"),
                },
                Err(_) => respond(&mut stream, "400 Bad Request"),
            },
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

pub struct Session {
    tracker: Arc<Mutex<Tracker>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<io::Result<()>>>,
}

impl Session {
    pub fn start(port: u16, seconds: u64, token: String) -> io::Result<Self> {
        if !(1..=600).contains(&seconds) { return Err(invalid("duration must be 1..600")); }
        let listener = bind(port, &token)?;
        let tracker = Arc::new(Mutex::new(Tracker::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let shared = tracker.clone();
        let cancel = stop.clone();
        let worker = std::thread::Builder::new().name("ada-gsi".into()).spawn(move || {
            let result = serve(listener, &token, &shared, &cancel, Instant::now() + Duration::from_secs(seconds));
            cancel.store(true, Ordering::Release);
            result
        })?;
        println!("GSI listening on 127.0.0.1:{port} (diagnostics only)");
        Ok(Self { tracker, stop, worker: Some(worker) })
    }

    pub fn snapshot(&self) -> io::Result<(State, u64)> {
        if self.stop.load(Ordering::Acquire) { return Err(invalid("GSI session stopped")); }
        let tracker = self.tracker.lock().map_err(|_| invalid("state poisoned"))?;
        Ok((tracker.current(Instant::now()), tracker.revision))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}

pub fn listen(port: u16, seconds: u64, token: &str) -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::start(port, seconds, token.to_owned())?;
    let mut previous = State::Unavailable;
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline {
        let (state, _) = session.snapshot()?;
        if state != previous { describe(state); previous = state; }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const TOKEN: &str = "test-token-123456";
    fn fixture(hero: &str, activity: &str, game: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "auth": {"token": TOKEN}, "hero": {"name": hero},
            "player": {"activity": activity}, "map": {"game_state": game}
        })).unwrap()
    }
    #[test]
    fn only_authenticated_known_playing_heroes_and_fresh_state() {
        let game = "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS";
        let b = fixture("npc_dota_hero_pudge", "playing", game);
        let state = decode(&b, TOKEN).unwrap();
        assert_eq!(state, State::Hero("npc_dota_hero_pudge"));
        assert!(decode(&b, "wrong").is_err());
        assert_eq!(decode(&fixture("npc_dota_hero_unknown", "playing", game), TOKEN), Ok(State::Unavailable));
        assert_eq!(decode(&fixture("npc_dota_hero_pudge", "menu", game), TOKEN), Ok(State::Unavailable));
        assert_eq!(decode(&fixture("npc_dota_hero_pudge", "playing", "DOTA_GAMERULES_STATE_HERO_SELECTION"), TOKEN), Ok(State::Unavailable));
        let now = Instant::now();
        let mut tracker = Tracker::new();
        tracker.update(now, state);
        assert_eq!(tracker.current(now + Duration::from_secs(4)), state);
        assert_eq!(tracker.current(now + Duration::from_secs(6)), State::Unavailable);
        let revision = tracker.revision;
        tracker.update(now + Duration::from_secs(7), state);
        assert!(tracker.revision > revision);
        tracker.update(now + Duration::from_secs(7), State::Hero("npc_dota_hero_lion"));
        assert_eq!(tracker.current(now + Duration::from_secs(7)), State::Hero("npc_dota_hero_lion"));
    }

    #[test]
    fn http_parser_reads_bounded_post() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let client = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(addr).unwrap();
            stream.write_all(b"POST / HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}").unwrap();
        });
        let (mut stream, _) = listener.accept().unwrap();
        assert_eq!(request(&mut stream).unwrap(), b"{}");
        client.join().unwrap();
    }
}
