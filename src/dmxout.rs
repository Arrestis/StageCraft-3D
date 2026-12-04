// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! DMX output: the rig's live levels (lighting cues, grand master) sent to real fixtures as
//! Art-Net, sACN (E1.31) or through an Enttec DMX USB Pro–compatible interface. Uses the same
//! channel layouts as DMX input (see `dmxin.rs`), so a fixture patched in Stagecraft at
//! universe / address reacts exactly as it shows in the 3D view.

use crate::math::*;
use crate::model::{Light, LightKind};
use stagecraft_showcontrol::connections::{DmxOutput, DmxProtocol};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

pub type Universes = BTreeMap<u16, [u8; 512]>;

fn b(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Pan / tilt (0..1, 16-bit range) that point a moving head at `target` from `pos`
/// (the inverse of `dmxin::aim`).
pub fn pan_tilt(pos: V3, target: V3) -> (f32, f32) {
    let d = (target - pos).norm();
    let hung = pos.y > 1.2;
    let y = if hung { -d.y } else { d.y };
    let t = y.clamp(-1.0, 1.0).acos().to_degrees();
    let p = if t.abs() < 0.01 { 0.0 } else { d.x.atan2(d.z).to_degrees() };
    ((p / 540.0 + 0.5).clamp(0.0, 1.0), (t / 270.0 + 0.5).clamp(0.0, 1.0))
}

/// Write one fixture into its universe.
pub fn put(u: &mut [u8; 512], l: &Light, pos: V3) {
    let a = l.dmx.address as usize;
    let fp = l.kind.footprint() as usize;
    if a == 0 || fp == 0 || a + fp - 1 > 512 {
        return;
    }
    let mut set = |n: usize, v: u8| u[a + n - 2] = v;
    let [r, g, bl] = l.color;
    match l.kind {
        LightKind::LedWash => {
            set(1, b(l.intensity));
            set(2, b(r));
            set(3, b(g));
            set(4, b(bl));
            for n in 5..=8 {
                set(n, 0);
            }
        }
        LightKind::MovingSpot | LightKind::MovingBeam => {
            let (p, t) = pan_tilt(pos, V3::from_arr(l.target));
            let (p16, t16) = ((p * 65535.0).round() as u16, (t * 65535.0).round() as u16);
            set(1, (p16 >> 8) as u8);
            set(2, (p16 & 0xFF) as u8);
            set(3, (t16 >> 8) as u8);
            set(4, (t16 & 0xFF) as u8);
            set(5, b(l.intensity));
            set(6, 255);
            set(7, b(r));
            set(8, b(g));
            set(9, b(bl));
        }
        LightKind::Hazer => {
            set(1, b(l.intensity));
            set(2, b(l.intensity));
        }
        _ => set(1, b(l.intensity)),
    }
}

/// Every patched fixture's levels, by universe.
pub fn universes(lights: &[Light], positions: &[V3]) -> Universes {
    let mut out = Universes::new();
    for (l, p) in lights.iter().zip(positions) {
        if l.kind.footprint() == 0 || l.dmx.address == 0 {
            continue;
        }
        put(out.entry(l.dmx.universe.max(1)).or_insert([0; 512]), l, *p);
    }
    out
}

pub fn artnet_packet(universe: u16, seq: u8, data: &[u8; 512]) -> Vec<u8> {
    let port = universe.saturating_sub(1);
    let mut p = b"Art-Net\0".to_vec();
    p.extend_from_slice(&0x5000u16.to_le_bytes());
    p.extend_from_slice(&[0, 14, seq, 0, (port & 0xFF) as u8, ((port >> 8) & 0x7F) as u8]);
    p.extend_from_slice(&512u16.to_be_bytes());
    p.extend_from_slice(data);
    p
}

pub fn sacn_packet(universe: u16, seq: u8, data: &[u8; 512]) -> Vec<u8> {
    let mut p = vec![0u8; 638];
    p[0..2].copy_from_slice(&0x0010u16.to_be_bytes());
    p[4..16].copy_from_slice(b"ASC-E1.17\0\0\0");
    p[16..18].copy_from_slice(&(0x7000u16 | (638 - 16)).to_be_bytes());
    p[18..22].copy_from_slice(&4u32.to_be_bytes());
    p[22..38].copy_from_slice(b"Stagecraft3D-cid");
    p[38..40].copy_from_slice(&(0x7000u16 | (638 - 38)).to_be_bytes());
    p[40..44].copy_from_slice(&2u32.to_be_bytes());
    let name = b"Stagecraft 3D";
    p[44..44 + name.len()].copy_from_slice(name);
    p[108] = 100; // priority
    p[111] = seq;
    p[113..115].copy_from_slice(&universe.to_be_bytes());
    p[115..117].copy_from_slice(&(0x7000u16 | (638 - 115)).to_be_bytes());
    p[117] = 2;
    p[118] = 0xA1;
    p[121..123].copy_from_slice(&1u16.to_be_bytes());
    p[123..125].copy_from_slice(&513u16.to_be_bytes());
    p[125] = 0;
    p[126..].copy_from_slice(data);
    p
}

/// Enttec DMX USB Pro "send DMX" message (label 6).
pub fn enttec_packet(data: &[u8; 512]) -> Vec<u8> {
    let mut p = vec![0x7E, 6, (513 & 0xFF) as u8, (513 >> 8) as u8, 0];
    p.extend_from_slice(data);
    p.push(0xE7);
    p
}

/// Sends frames at the configured rate.
#[derive(Default)]
pub struct DmxSender {
    sock: Option<UdpSocket>,
    usb: Option<(String, std::fs::File)>,
    seq: u8,
    last: f64,
    pub frames: u64,
    pub status: String,
    pub ok: bool,
}

fn serial_path(name: &str) -> String {
    if cfg!(windows) && name.to_uppercase().starts_with("COM") {
        format!(r"\\.\{name}")
    } else {
        name.to_string()
    }
}

impl DmxSender {
    /// Send now if a frame is due. Returns true when a frame went out.
    pub fn tick(&mut self, cfg: &DmxOutput, u: &Universes, now: f64, force: bool) -> bool {
        let gap = 1.0 / cfg.rate.clamp(1, 44) as f64;
        if !force && now - self.last < gap {
            return false;
        }
        self.last = now;
        self.seq = self.seq.wrapping_add(1).max(1);
        let res = match cfg.protocol {
            DmxProtocol::UsbDmx => self.send_usb(cfg, u),
            p => self.send_udp(cfg, u, p),
        };
        match res {
            Ok(n) => {
                self.frames += 1;
                self.ok = true;
                self.status = n;
                true
            }
            Err(e) => {
                self.ok = false;
                self.status = e;
                false
            }
        }
    }

    fn send_udp(&mut self, cfg: &DmxOutput, u: &Universes, p: DmxProtocol) -> Result<String, String> {
        if self.sock.is_none() {
            let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
            let _ = s.set_broadcast(true);
            let _ = s.set_multicast_ttl_v4(4);
            self.sock = Some(s);
        }
        let sock = self.sock.as_ref().unwrap();
        let empty = [0u8; 512];
        let mut list: Vec<(u16, &[u8; 512])> = u.iter().map(|(k, v)| (*k, v)).collect();
        if list.is_empty() {
            list.push((1, &empty));
        }
        for (uni, data) in &list {
            let (pkt, addr) = match p {
                DmxProtocol::Sacn => {
                    let a = if cfg.dest.trim().is_empty() { SocketAddr::new(Ipv4Addr::new(239, 255, (uni >> 8) as u8, (uni & 0xFF) as u8).into(), 5568) } else { resolve(&cfg.dest, 5568)? };
                    (sacn_packet(*uni, self.seq, data), a)
                }
                _ => {
                    let a = if cfg.dest.trim().is_empty() { SocketAddr::new(Ipv4Addr::BROADCAST.into(), 6454) } else { resolve(&cfg.dest, 6454)? };
                    (artnet_packet(*uni, self.seq, data), a)
                }
            };
            sock.send_to(&pkt, addr).map_err(|e| format!("{addr}: {e}"))?;
        }
        Ok(format!("{} universe{} → {}", list.len(), if list.len() == 1 { "" } else { "s" }, if cfg.dest.trim().is_empty() { if p == DmxProtocol::Sacn { "multicast" } else { "broadcast" } } else { cfg.dest.trim() }))
    }

    fn send_usb(&mut self, cfg: &DmxOutput, u: &Universes) -> Result<String, String> {
        if cfg.usb_port.trim().is_empty() {
            return Err("choose the USB DMX interface's port".into());
        }
        if self.usb.as_ref().map(|(n, _)| n != &cfg.usb_port).unwrap_or(true) {
            let f = std::fs::OpenOptions::new().write(true).open(serial_path(cfg.usb_port.trim())).map_err(|e| format!("{}: {e}", cfg.usb_port))?;
            self.usb = Some((cfg.usb_port.clone(), f));
        }
        let first = u.iter().next().map(|(_, d)| *d).unwrap_or([0; 512]);
        let pkt = enttec_packet(&first);
        let (_, f) = self.usb.as_mut().unwrap();
        if let Err(e) = f.write_all(&pkt) {
            self.usb = None;
            return Err(e.to_string());
        }
        Ok(format!("universe {} → {}", u.keys().next().copied().unwrap_or(1), cfg.usb_port))
    }
}

fn resolve(host: &str, port: u16) -> Result<SocketAddr, String> {
    use std::net::ToSocketAddrs;
    let h = host.trim();
    let s = if h.contains(':') { h.to_string() } else { format!("{h}:{port}") };
    s.to_socket_addrs().map_err(|e| format!("{h}: {e}"))?.find(|a| a.is_ipv4()).ok_or(format!("{h}: no IPv4 address"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Dmx;

    fn light(kind: LightKind, addr: u16) -> Light {
        Light { kind, dmx: Dmx { channel: 1, universe: 2, address: addr }, intensity: 0.5, color: [1.0, 0.0, 0.5], target: [1.0, 0.0, -3.0], ..Default::default() }
    }

    #[test]
    fn output_reads_back_through_dmx_input() {
        let lights = vec![light(LightKind::Fresnel, 1), light(LightKind::LedWash, 10), light(LightKind::MovingSpot, 100)];
        let pos = vec![v3(0.0, 6.0, -2.0); 3];
        let u = universes(&lights, &pos);
        let data = u.get(&2).expect("patched to universe 2");
        // Art-Net and sACN packets parse back to the same universe and data.
        let a = artnet_packet(2, 1, data);
        assert_eq!(crate::dmxin::parse_artnet(&a), Some((2, &data[..])));
        let s = sacn_packet(2, 1, data);
        assert_eq!(crate::dmxin::parse_sacn(&s), Some((2, &data[..])));
        // The levels, colour and aim come back out.
        let d = crate::dmxin::drive(LightKind::Fresnel, 1, data, pos[0]).unwrap();
        assert!((d.intensity - 0.5).abs() < 0.01);
        let d = crate::dmxin::drive(LightKind::LedWash, 10, data, pos[1]).unwrap();
        assert_eq!(d.color.map(|c| c.map(|x| (x * 10.0).round())), Some([10.0, 0.0, 5.0]));
        let d = crate::dmxin::drive(LightKind::MovingSpot, 100, data, pos[2]).unwrap();
        let t = d.target.unwrap();
        assert!((t[0] - 1.0).abs() < 0.05 && (t[2] + 3.0).abs() < 0.05, "aim round trip: {t:?}");
    }

    #[test]
    fn enttec_frame_layout() {
        let mut d = [0u8; 512];
        d[0] = 255;
        let p = enttec_packet(&d);
        assert_eq!(&p[..6], &[0x7E, 6, 0x01, 0x02, 0, 255]);
        assert_eq!(p.len(), 518);
        assert_eq!(*p.last().unwrap(), 0xE7);
    }

    #[test]
    fn sends_to_loopback() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_millis(800))).unwrap();
        let cfg = DmxOutput { enabled: true, protocol: DmxProtocol::ArtNet, dest: rx.local_addr().unwrap().to_string(), ..Default::default() };
        let mut u = Universes::new();
        u.insert(1, [7; 512]);
        let mut s = DmxSender::default();
        assert!(s.tick(&cfg, &u, 0.0, true), "{}", s.status);
        let mut buf = [0u8; 1024];
        let (n, _) = rx.recv_from(&mut buf).unwrap();
        assert_eq!(crate::dmxin::parse_artnet(&buf[..n]).map(|(u, d)| (u, d[0])), Some((1, 7)));
    }
}
