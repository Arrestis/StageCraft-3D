// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Network I/O for show control on the local network (no internet needed): Art-Net and
//! sACN listeners, an OSC listener and OSC sending, the MIDI input, and the message log.

use crate::osc::{self, OscMsg};
use crate::show::ShowSettings;
use std::collections::{BTreeMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Universe {
    pub data: Vec<u8>,
    pub packets: u64,
    pub last: Instant,
    pub source: &'static str,
    pub from: String,
    /// Packets per second (updated about once a second).
    pub rate: f32,
    counted: (Instant, u64),
}

#[derive(Default)]
pub struct Inbox {
    pub osc: Vec<(SocketAddr, OscMsg)>,
    pub universes: BTreeMap<u16, Universe>,
}

impl Inbox {
    fn dmx(&mut self, u: u16, data: &[u8], source: &'static str, from: SocketAddr) {
        let now = Instant::now();
        let e = self.universes.entry(u).or_insert_with(|| Universe { data: vec![0; 512], packets: 0, last: now, source, from: String::new(), rate: 0.0, counted: (now, 0) });
        e.data[..data.len().min(512)].copy_from_slice(&data[..data.len().min(512)]);
        e.packets += 1;
        e.last = now;
        e.source = source;
        e.from = from.ip().to_string();
        let el = now.duration_since(e.counted.0).as_secs_f32();
        if el >= 1.0 {
            e.rate = (e.packets - e.counted.1) as f32 / el;
            e.counted = (now, e.packets);
        }
    }
}

pub struct Listener {
    stop: Arc<AtomicBool>,
    #[allow(dead_code)]
    pub label: String,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn listen(addr: SocketAddr, label: &str, inbox: Arc<Mutex<Inbox>>, setup: impl FnOnce(&UdpSocket) + Send + 'static, mut handle: impl FnMut(&[u8], SocketAddr, &mut Inbox) + Send + 'static) -> Result<Listener, String> {
    let sock = UdpSocket::bind(addr).map_err(|e| format!("{label}: can't listen on {addr} ({e}) – is another program using that port?"))?;
    sock.set_read_timeout(Some(Duration::from_millis(200))).ok();
    let _ = sock.set_broadcast(true);
    setup(&sock);
    let stop = Arc::new(AtomicBool::new(false));
    let st = stop.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 2048];
        while !st.load(Ordering::SeqCst) {
            if let Ok((n, from)) = sock.recv_from(&mut buf) {
                let mut ib = inbox.lock().unwrap();
                handle(&buf[..n], from, &mut ib);
            }
        }
    });
    Ok(Listener { stop, label: format!("{label} on {addr}") })
}

#[derive(Default)]
pub struct Net {
    pub inbox: Arc<Mutex<Inbox>>,
    pub osc_in: Option<Listener>,
    pub artnet: Option<Listener>,
    pub sacn: Option<Listener>,
    pub midi: Option<crate::midi::Input>,
    pub midi_rx: Option<Receiver<Vec<u8>>>,
    /// (seconds since start, "IN"/"OUT"/"MIDI", text), newest first.
    pub log: VecDeque<(f64, &'static str, String)>,
    pub errors: Vec<String>,
    send: Option<UdpSocket>,
    pub applied: Option<ShowSettings>,
    pub ips: Vec<String>,
}

impl Net {
    pub fn logline(&mut self, now: f64, dir: &'static str, text: String) {
        self.log.push_front((now, dir, text));
        self.log.truncate(300);
    }

    pub fn listening(&self) -> bool {
        self.osc_in.is_some() || self.artnet.is_some() || self.sacn.is_some() || self.midi.is_some()
    }

    /// Start or stop listeners to match the settings. `universes` = sACN universes to join.
    pub fn apply(&mut self, s: &ShowSettings, universes: &[u16]) {
        if self.applied.as_ref() == Some(s) {
            return;
        }
        self.errors.clear();
        let ip: IpAddr = s.bind_ip.parse().unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        self.osc_in = None;
        self.artnet = None;
        self.sacn = None;
        if s.osc_in_enabled {
            let r = listen(SocketAddr::new(ip, s.osc_in_port), "OSC", self.inbox.clone(), |_| {}, |b, from, ib| {
                for m in osc::decode(b) {
                    ib.osc.push((from, m));
                }
            });
            match r {
                Ok(l) => self.osc_in = Some(l),
                Err(e) => self.errors.push(e),
            }
        }
        if s.artnet_enabled {
            let r = listen(SocketAddr::new(ip, 6454), "Art-Net", self.inbox.clone(), |_| {}, |b, from, ib| {
                if let Some((u, d)) = crate::dmxin::parse_artnet(b) {
                    ib.dmx(u, d, "Art-Net", from);
                }
            });
            match r {
                Ok(l) => self.artnet = Some(l),
                Err(e) => self.errors.push(e),
            }
        }
        if s.sacn_enabled {
            let iface = match ip {
                IpAddr::V4(v) => v,
                _ => Ipv4Addr::UNSPECIFIED,
            };
            let mut us: Vec<u16> = universes.to_vec();
            if us.is_empty() {
                us.push(1);
            }
            let r = listen(
                SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 5568),
                "sACN",
                self.inbox.clone(),
                move |sock| {
                    for u in us {
                        let _ = sock.join_multicast_v4(&Ipv4Addr::new(239, 255, (u >> 8) as u8, (u & 0xFF) as u8), &iface);
                    }
                },
                |b, from, ib| {
                    if let Some((u, d)) = crate::dmxin::parse_sacn(b) {
                        ib.dmx(u, d, "sACN", from);
                    }
                },
            );
            match r {
                Ok(l) => self.sacn = Some(l),
                Err(e) => self.errors.push(e),
            }
        }
        let midi_changed = self.applied.as_ref().map(|a| (a.midi_enabled, &a.midi_device) != (s.midi_enabled, &s.midi_device)).unwrap_or(true);
        if midi_changed {
            self.midi = None;
            self.midi_rx = None;
            if s.midi_enabled && !s.midi_device.is_empty() {
                let (tx, rx) = channel();
                match crate::midi::open(&s.midi_device, tx) {
                    Ok(m) => {
                        self.midi = Some(m);
                        self.midi_rx = Some(rx);
                    }
                    Err(e) => self.errors.push(format!("MIDI: {e}")),
                }
            }
        }
        self.applied = Some(s.clone());
    }

    /// Send one OSC message.
    pub fn send_osc(&mut self, host: &str, port: u16, m: &OscMsg) -> Result<(), String> {
        if self.send.is_none() {
            let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
            let _ = s.set_broadcast(true);
            self.send = Some(s);
        }
        let addr = (host, port).to_socket_addrs().map_err(|e| format!("{host}: {e}"))?.find(|a| a.is_ipv4()).ok_or(format!("{host}: no IPv4 address"))?;
        self.send.as_ref().unwrap().send_to(&osc::encode(m), addr).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// This computer's IPv4 addresses (found without sending anything).
    pub fn refresh_ips(&mut self) {
        let mut v: Vec<String> = Vec::new();
        #[cfg(windows)]
        let host = std::env::var("COMPUTERNAME").unwrap_or_default();
        #[cfg(not(windows))]
        let host = std::process::Command::new("hostname").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        if !host.is_empty() {
            if let Ok(a) = (host.as_str(), 0).to_socket_addrs() {
                v.extend(a.filter(|a| a.is_ipv4()).map(|a| a.ip().to_string()));
            }
        }
        // The address used for the default route (connecting a UDP socket sends nothing).
        if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
            if s.connect("192.0.2.1:9").is_ok() {
                if let Ok(a) = s.local_addr() {
                    v.push(a.ip().to_string());
                }
            }
        }
        v.push("127.0.0.1".into());
        let mut out: Vec<String> = Vec::new();
        for a in v {
            if a != "0.0.0.0" && !out.contains(&a) {
                out.push(a);
            }
        }
        self.ips = out;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_and_artnet_arrive_over_loopback() {
        let mut n = Net::default();
        let s = ShowSettings { osc_in_enabled: true, osc_in_port: 53917, artnet_enabled: true, bind_ip: "127.0.0.1".into(), ..Default::default() };
        n.apply(&s, &[]);
        assert!(n.errors.is_empty(), "{:?}", n.errors);
        n.send_osc("127.0.0.1", 53917, &OscMsg::new("/stagecraft/cue/4.5/go", vec![])).unwrap();
        let mut art = b"Art-Net\0".to_vec();
        art.extend_from_slice(&[0x00, 0x50, 0, 14, 0, 0, 2, 0, 0, 3, 200, 100, 50]);
        let u = UdpSocket::bind("127.0.0.1:0").unwrap();
        u.send_to(&art, "127.0.0.1:6454").unwrap();
        std::thread::sleep(Duration::from_millis(400));
        let ib = n.inbox.lock().unwrap();
        assert_eq!(ib.osc.first().map(|m| m.1.addr.as_str()), Some("/stagecraft/cue/4.5/go"));
        let uni = ib.universes.get(&3).expect("Art-Net universe 2 arrives as universe 3");
        assert_eq!(&uni.data[..3], &[200, 100, 50]);
    }
}
