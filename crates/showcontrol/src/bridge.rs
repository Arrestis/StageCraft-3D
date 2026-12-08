// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The OSC bridge: OSC over UDP and over TCP (SLIP framed, OSC 1.1) on one port (default
//! 53000), replies to the client's reply port (default 53001, or `/udpReplyPort`), a
//! plain-text UDP port (default 53535: "/go", "/cue/5/start 2.5"), per-client sessions with
//! permission scopes, Override Controls, and `/listen` broadcasts.

use crate::command::{self, Context, HostRequest, Session};
use crate::engine::Engine;
use crate::model::{OscSettings, Workspace};
use crate::osc::{self, OscMsg};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Where a message came from (and where its reply goes).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Client {
    Udp(SocketAddr),
    Tcp(u64, SocketAddr),
    Text(SocketAddr),
}

impl Client {
    /// Sessions are per IP for UDP (any source port), per connection for TCP.
    fn key(&self) -> String {
        match self {
            Client::Udp(a) => format!("udp {}", a.ip()),
            Client::Tcp(n, _) => format!("tcp #{n}"),
            Client::Text(a) => format!("text {}", a.ip()),
        }
    }
    pub fn label(&self) -> String {
        match self {
            Client::Udp(a) => format!("{a} (UDP)"),
            Client::Tcp(_, a) => format!("{a} (TCP)"),
            Client::Text(a) => format!("{a} (text)"),
        }
    }
}

pub struct Incoming {
    pub client: Client,
    pub msg: OscMsg,
}

const END: u8 = 0xC0;
const ESC: u8 = 0xDB;

/// SLIP-frame one packet (OSC 1.1 over TCP).
pub fn slip_encode(p: &[u8]) -> Vec<u8> {
    let mut out = vec![END];
    for &b in p {
        match b {
            END => out.extend_from_slice(&[ESC, 0xDC]),
            ESC => out.extend_from_slice(&[ESC, 0xDD]),
            _ => out.push(b),
        }
    }
    out.push(END);
    out
}

/// Collects SLIP frames from a byte stream.
#[derive(Default)]
pub struct SlipDecoder {
    buf: Vec<u8>,
    esc: bool,
}

impl SlipDecoder {
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        for &b in bytes {
            if self.esc {
                self.buf.push(match b {
                    0xDC => END,
                    0xDD => ESC,
                    x => x,
                });
                self.esc = false;
            } else if b == ESC {
                self.esc = true;
            } else if b == END {
                if !self.buf.is_empty() {
                    out.push(std::mem::take(&mut self.buf));
                }
            } else {
                self.buf.push(b);
            }
        }
        out
    }
}

/// A plain-text command line: "/cue/5/start 1 2.5".
pub fn parse_text_line(line: &str) -> Option<OscMsg> {
    let line = line.trim();
    if !line.starts_with('/') {
        return None;
    }
    let (addr, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    Some(OscMsg::new(addr, osc::parse_args(rest)))
}

#[derive(Default)]
pub struct Bridge {
    stop: Arc<AtomicBool>,
    inbox: Arc<Mutex<Vec<Incoming>>>,
    tcp: Arc<Mutex<HashMap<u64, TcpStream>>>,
    udp: Option<UdpSocket>,
    text: Option<UdpSocket>,
    sessions: HashMap<String, (Client, Session)>,
    reply_port: u16,
    pub applied: Option<OscSettings>,
    /// What is listening (for the Network tab).
    pub listening: Vec<String>,
    pub errors: Vec<String>,
    /// Recent traffic, newest first.
    pub log: VecDeque<String>,
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

impl Bridge {
    /// Start, restart or stop the listeners to match the settings.
    pub fn apply(&mut self, s: &OscSettings) {
        if self.applied.as_ref() == Some(s) {
            return;
        }
        let log = std::mem::take(&mut self.log);
        // Dropping the old bridge stops its listener threads.
        *self = Bridge::default();
        self.log = log;
        self.reply_port = s.reply_port;
        self.applied = Some(s.clone());
        if !s.enabled {
            return;
        }
        let ip: IpAddr = s.bind.parse().unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        match UdpSocket::bind(SocketAddr::new(ip, s.port)) {
            Ok(sock) => {
                self.listening.push(format!("OSC over UDP on {ip}:{}", s.port));
                self.udp = sock.try_clone().ok();
                self.spawn_udp(sock, false);
            }
            Err(e) => self.errors.push(format!("OSC UDP port {}: {e}", s.port)),
        }
        if s.tcp {
            match TcpListener::bind(SocketAddr::new(ip, s.port)) {
                Ok(l) => {
                    self.listening.push(format!("OSC over TCP (SLIP) on {ip}:{}", s.port));
                    self.spawn_tcp(l);
                }
                Err(e) => self.errors.push(format!("OSC TCP port {}: {e}", s.port)),
            }
        }
        if s.text_enabled {
            match UdpSocket::bind(SocketAddr::new(ip, s.text_port)) {
                Ok(sock) => {
                    self.listening.push(format!("Plain-text UDP on {ip}:{}", s.text_port));
                    self.text = sock.try_clone().ok();
                    self.spawn_udp(sock, true);
                }
                Err(e) => self.errors.push(format!("Text port {}: {e}", s.text_port)),
            }
        }
    }

    fn spawn_udp(&self, sock: UdpSocket, text: bool) {
        sock.set_read_timeout(Some(Duration::from_millis(200))).ok();
        let (stop, inbox) = (self.stop.clone(), self.inbox.clone());
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            while !stop.load(Ordering::SeqCst) {
                let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
                let mut ib = inbox.lock().unwrap();
                if text {
                    for line in String::from_utf8_lossy(&buf[..n]).lines() {
                        if let Some(m) = parse_text_line(line) {
                            ib.push(Incoming { client: Client::Text(from), msg: m });
                        }
                    }
                } else {
                    for m in osc::decode(&buf[..n]) {
                        ib.push(Incoming { client: Client::Udp(from), msg: m });
                    }
                }
            }
        });
    }

    fn spawn_tcp(&self, l: TcpListener) {
        l.set_nonblocking(true).ok();
        let (stop, inbox, conns) = (self.stop.clone(), self.inbox.clone(), self.tcp.clone());
        let next = Arc::new(AtomicU64::new(1));
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                match l.accept() {
                    Ok((mut s, from)) => {
                        let id = next.fetch_add(1, Ordering::SeqCst);
                        s.set_nonblocking(false).ok();
                        s.set_read_timeout(Some(Duration::from_millis(200))).ok();
                        if let Ok(w) = s.try_clone() {
                            conns.lock().unwrap().insert(id, w);
                        }
                        let (stop, inbox, conns) = (stop.clone(), inbox.clone(), conns.clone());
                        std::thread::spawn(move || {
                            let mut dec = SlipDecoder::default();
                            let mut buf = [0u8; 8192];
                            while !stop.load(Ordering::SeqCst) {
                                match s.read(&mut buf) {
                                    Ok(0) => break,
                                    Ok(n) => {
                                        let mut ib = inbox.lock().unwrap();
                                        for f in dec.feed(&buf[..n]) {
                                            for m in osc::decode(&f) {
                                                ib.push(Incoming { client: Client::Tcp(id, from), msg: m });
                                            }
                                        }
                                    }
                                    Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                                    Err(_) => break,
                                }
                            }
                            conns.lock().unwrap().remove(&id);
                        });
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(50)),
                }
            }
        });
    }

    pub fn running(&self) -> bool {
        !self.listening.is_empty()
    }

    /// Send a message to a client in the way it talks to us.
    pub fn send(&self, client: &Client, port: Option<u16>, m: &OscMsg) {
        match client {
            Client::Udp(a) => {
                if let Some(s) = &self.udp {
                    let _ = s.send_to(&osc::encode(m), SocketAddr::new(a.ip(), port.unwrap_or(self.reply_port)));
                }
            }
            Client::Tcp(id, _) => {
                if let Some(s) = self.tcp.lock().unwrap().get_mut(id) {
                    let _ = s.write_all(&slip_encode(&osc::encode(m)));
                }
            }
            Client::Text(a) => {
                if let Some(s) = &self.text {
                    let _ = s.send_to(format!("{}\n", m.text()).as_bytes(), a);
                }
            }
        }
    }

    fn note(&mut self, s: String) {
        self.log.push_front(s);
        self.log.truncate(300);
    }

    /// Handle everything that arrived. `osc_in` false (Override Controls) drops it all.
    pub fn process(&mut self, ws: &mut Workspace, engine: &mut Engine, show_mode: bool, list: usize) -> (Vec<HostRequest>, bool) {
        let msgs: Vec<Incoming> = std::mem::take(&mut *self.inbox.lock().unwrap());
        let mut host = Vec::new();
        let mut edited = false;
        for inc in msgs {
            if !ws.settings.overrides.osc_in {
                self.note(format!("IN  {}  (ignored: OSC input is off in Override Controls)", inc.msg.text()));
                continue;
            }
            let key = inc.client.key();
            let mut sess = self.sessions.get(&key).map(|(_, s)| s.clone()).unwrap_or_else(|| Session::new(ws));
            let out = {
                let mut cx = Context { ws, engine, show_mode, list };
                command::handle(&mut cx, &mut sess, &inc.msg)
            };
            self.note(format!("IN  {}  ← {}", inc.msg.text(), inc.client.label()));
            if let Some(r) = &out.reply {
                if ws.settings.overrides.osc_out || r.addr.starts_with("/reply") {
                    self.send(&inc.client, sess.reply_port, r);
                    self.note(format!("OUT {}", r.addr));
                }
            }
            edited |= out.edited;
            host.extend(out.host);
            self.sessions.insert(key, (inc.client, sess));
        }
        (host, edited)
    }

    /// Send `/listen` updates to every client that asked for them.
    pub fn broadcast(&self, msgs: &[OscMsg]) {
        if msgs.is_empty() {
            return;
        }
        for (client, s) in self.sessions.values() {
            if s.listen && s.view {
                for m in msgs {
                    self.send(client, s.reply_port, m);
                }
            }
        }
    }

    pub fn listeners(&self) -> usize {
        self.sessions.values().filter(|(_, s)| s.listen).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::CueState;
    use crate::model::*;

    #[test]
    fn slip_round_trip_with_escapes() {
        let p = vec![1, END, 2, ESC, 3];
        let f = slip_encode(&p);
        let mut d = SlipDecoder::default();
        assert_eq!(d.feed(&f[..3]), Vec::<Vec<u8>>::new());
        assert_eq!(d.feed(&f[3..]), vec![p]);
    }

    #[test]
    fn text_lines() {
        let m = parse_text_line("  /cue/5/load 2.5").unwrap();
        assert_eq!(m.addr, "/cue/5/load");
        assert_eq!(m.args[0].as_f32(), Some(2.5));
        assert!(parse_text_line("hello").is_none());
    }

    #[test]
    fn udp_tcp_and_text_over_loopback_with_replies() {
        let mut ws = Workspace::default();
        ws.settings.double_go_protection = 0.0;
        let mut a = Cue::new(1, "1", "One", CueAction::Wait);
        a.duration = 30.0;
        ws.lists[0].cues = vec![a, Cue::new(2, "2", "Two", CueAction::Wait)];
        ws.settings.osc = OscSettings { enabled: true, port: 53917, reply_port: 53918, text_port: 53919, bind: "127.0.0.1".into(), ..Default::default() };
        let mut b = Bridge::default();
        b.apply(&ws.settings.osc);
        assert!(b.errors.is_empty(), "{:?}", b.errors);
        let mut e = Engine::default();
        let replies = UdpSocket::bind("127.0.0.1:53918").unwrap();
        replies.set_read_timeout(Some(Duration::from_millis(1500))).unwrap();
        let c = UdpSocket::bind("127.0.0.1:0").unwrap();
        c.send_to(&osc::encode(&OscMsg::new("/go", vec![])), "127.0.0.1:53917").unwrap();
        c.send_to(&osc::encode(&OscMsg::new("/playhead", vec![])), "127.0.0.1:53917").unwrap();
        let mut t = TcpStream::connect("127.0.0.1:53917").unwrap();
        t.write_all(&slip_encode(&osc::encode(&OscMsg::new("/thump", vec![])))).unwrap();
        // GO is handled before the pause is sent: the listeners are separate threads, so on a
        // busy machine a later packet on another port can otherwise be read first.
        let t0 = std::time::Instant::now();
        while e.status(1).0 != CueState::Running && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
            b.process(&mut ws, &mut e, false, 0);
        }
        c.send_to(b"/pause\n", "127.0.0.1:53919").unwrap();
        let t0 = std::time::Instant::now();
        while e.status(1).0 != CueState::Paused && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
            b.process(&mut ws, &mut e, false, 0);
        }
        assert_eq!(e.status(1).0, CueState::Paused, "GO over UDP then pause over text");
        let mut buf = [0u8; 2048];
        let (n, _) = replies.recv_from(&mut buf).unwrap();
        let r = osc::decode(&buf[..n]);
        assert_eq!(r[0].addr, "/reply/playhead", "reply sent to the reply port");
        t.set_read_timeout(Some(Duration::from_millis(1500))).unwrap();
        let n = t.read(&mut buf).unwrap();
        let mut d = SlipDecoder::default();
        let f = d.feed(&buf[..n]);
        assert_eq!(osc::decode(&f[0])[0].addr, "/reply/thump");
    }
}
