// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Live DMX input: reading Art-Net (ArtDmx) and sACN / E1.31 packets, and turning a
//! fixture's DMX channels into its level, colour and pan / tilt aim.
//!
//! Universe numbers follow the console: sACN universe 1 is universe 1; Art-Net's first
//! universe (port-address 0) is universe 1.
//!
//! Channel layouts (Stagecraft generic profiles, also listed in the Network tab):
//! - Profile, Fresnel, PAR, cyc flood: 1 intensity.
//! - LED wash (8): intensity, red, green, blue, white, strobe, macro, (spare).
//! - Moving head spot (16): pan, pan fine, tilt, tilt fine, intensity, shutter, red, green,
//!   blue, gobo, gobo rotation, zoom, focus, prism, speed, control.
//! - Moving head beam (14): pan, pan fine, tilt, tilt fine, intensity, shutter, red, green,
//!   blue, gobo, prism, zoom, speed, control.
//! - Hazer (2): haze output, fan.

use crate::math::*;
use crate::model::LightKind;

/// (universe, DMX data) from an ArtDmx packet.
pub fn parse_artnet(b: &[u8]) -> Option<(u16, &[u8])> {
    if b.len() < 18 || &b[0..8] != b"Art-Net\0" {
        return None;
    }
    let op = u16::from_le_bytes([b[8], b[9]]);
    if op != 0x5000 {
        return None;
    }
    let port_addr = (b[14] as u16) | ((b[15] as u16 & 0x7F) << 8);
    let len = (u16::from_be_bytes([b[16], b[17]]) as usize).min(512);
    let data = b.get(18..18 + len)?;
    Some((port_addr + 1, data))
}

/// (universe, DMX data) from an E1.31 data packet (start code 0 only).
pub fn parse_sacn(b: &[u8]) -> Option<(u16, &[u8])> {
    if b.len() < 126 || &b[4..16] != b"ASC-E1.17\0\0\0" {
        return None;
    }
    // Root vector 0x00000004 (data), framing vector 0x00000002, DMP vector 0x02.
    if u32::from_be_bytes([b[18], b[19], b[20], b[21]]) != 4 || u32::from_be_bytes([b[40], b[41], b[42], b[43]]) != 2 || b[117] != 2 {
        return None;
    }
    let universe = u16::from_be_bytes([b[113], b[114]]);
    let count = u16::from_be_bytes([b[123], b[124]]) as usize;
    if count == 0 || b[125] != 0 {
        return None;
    }
    let data = b.get(126..125 + count.min(513))?;
    Some((universe, data))
}

/// What the desk says a fixture should do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drive {
    pub intensity: f32,
    pub color: Option<[f32; 3]>,
    /// Where it points (only moving heads).
    pub target: Option<[f32; 3]>,
}

fn ch(data: &[u8], addr: u16, n: u16) -> f32 {
    data.get((addr + n - 2) as usize).copied().unwrap_or(0) as f32 / 255.0
}

fn ch16(data: &[u8], addr: u16, n: u16) -> f32 {
    let hi = data.get((addr + n - 2) as usize).copied().unwrap_or(0) as f32;
    let lo = data.get((addr + n - 1) as usize).copied().unwrap_or(0) as f32;
    (hi * 256.0 + lo) / 65535.0
}

/// A moving head's aim from 16-bit pan (540°) and tilt (270°): with both at half it points
/// straight down when hung (straight up on the floor); tilt swings it towards the audience,
/// pan turns it about its base. The target is where the beam meets the stage floor.
pub fn aim(pos: V3, pan: f32, tilt: f32) -> [f32; 3] {
    let hung = pos.y > 1.2;
    let p = (pan - 0.5) * 540.0;
    let t = (tilt - 0.5) * 270.0;
    let base = if hung { v3(0.0, -1.0, 0.0) } else { v3(0.0, 1.0, 0.0) };
    // Tilt about the x axis (towards +z = audience), then pan about y.
    let (s, c) = t.to_radians().sin_cos();
    let d = v3(base.x, base.y * c, base.y.abs() * s);
    let d = d.rot_y(p).norm();
    if d.y < -0.05 {
        let k = -pos.y / d.y;
        (pos + d * k.min(40.0)).arr()
    } else {
        (pos + d * 10.0).arr()
    }
}

/// Read a fixture's channels from its universe's data (address is 1-based).
pub fn drive(kind: LightKind, addr: u16, data: &[u8], pos: V3) -> Option<Drive> {
    if addr == 0 || kind.footprint() == 0 {
        return None;
    }
    let rgb = |r: u16| [ch(data, addr, r), ch(data, addr, r + 1), ch(data, addr, r + 2)];
    Some(match kind {
        LightKind::LedWash => {
            let w = ch(data, addr, 5);
            let c = rgb(2);
            let c = [(c[0] + w).min(1.0), (c[1] + w).min(1.0), (c[2] + w).min(1.0)];
            Drive { intensity: ch(data, addr, 1), color: Some(c), target: None }
        }
        LightKind::MovingSpot | LightKind::MovingBeam => {
            let c = rgb(7);
            let c = if c == [0.0; 3] { [1.0, 1.0, 1.0] } else { c };
            let shutter_open = ch(data, addr, 6) > 0.02 || data.get((addr + 4) as usize).is_none();
            Drive {
                intensity: if shutter_open { ch(data, addr, 5) } else { 0.0 },
                color: Some(c),
                target: Some(aim(pos, ch16(data, addr, 1), ch16(data, addr, 3))),
            }
        }
        _ => Drive { intensity: ch(data, addr, 1), color: None, target: None },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artdmx(universe: u16, data: &[u8]) -> Vec<u8> {
        let mut p = b"Art-Net\0".to_vec();
        p.extend_from_slice(&0x5000u16.to_le_bytes());
        p.extend_from_slice(&[0, 14, 1, 0, (universe & 0xFF) as u8, (universe >> 8) as u8]);
        p.extend_from_slice(&(data.len() as u16).to_be_bytes());
        p.extend_from_slice(data);
        p
    }

    fn e131(universe: u16, data: &[u8]) -> Vec<u8> {
        let mut p = vec![0u8; 126 + data.len()];
        p[1] = 0x10;
        p[4..16].copy_from_slice(b"ASC-E1.17\0\0\0");
        p[18..22].copy_from_slice(&4u32.to_be_bytes());
        p[40..44].copy_from_slice(&2u32.to_be_bytes());
        p[113..115].copy_from_slice(&universe.to_be_bytes());
        p[117] = 2;
        p[123..125].copy_from_slice(&((data.len() + 1) as u16).to_be_bytes());
        p[126..].copy_from_slice(data);
        p
    }

    #[test]
    fn artnet_universe_zero_is_universe_one() {
        let p = artdmx(0, &[255, 128, 0]);
        let (u, d) = parse_artnet(&p).unwrap();
        assert_eq!((u, d), (1, &[255u8, 128, 0][..]));
        assert_eq!(parse_artnet(&artdmx(17, &[1])).unwrap().0, 18);
        assert!(parse_artnet(b"Art-Net\0\x00\x20rest-of-a-poll").is_none());
    }

    #[test]
    fn sacn_data_packets_are_read() {
        let p = e131(3, &[10, 20, 30]);
        assert_eq!(parse_sacn(&p), Some((3, &[10u8, 20, 30][..])));
        let mut bad = p.clone();
        bad[125] = 0xDD; // not DMX (priority start code)
        assert!(parse_sacn(&bad).is_none());
    }

    #[test]
    fn fixture_channels_map_to_level_colour_and_aim() {
        let mut data = vec![0u8; 512];
        data[9] = 255; // conventional at 10
        let d = drive(LightKind::Fresnel, 10, &data, v3(0.0, 6.0, 0.0)).unwrap();
        assert_eq!(d.intensity, 1.0);
        // LED wash at 20: half intensity, red.
        data[19] = 128;
        data[20] = 255;
        let d = drive(LightKind::LedWash, 20, &data, V3::ZERO).unwrap();
        assert!((d.intensity - 0.502).abs() < 0.01);
        assert_eq!(d.color, Some([1.0, 0.0, 0.0]));
        // Mover at 100, pan/tilt centred, open, full: points straight down.
        for (i, v) in [128u8, 0, 128, 0, 255, 255].iter().enumerate() {
            data[99 + i] = *v;
        }
        let d = drive(LightKind::MovingSpot, 100, &data, v3(1.0, 6.0, -2.0)).unwrap();
        let t = d.target.unwrap();
        assert!((t[0] - 1.0).abs() < 0.05 && t[1].abs() < 1e-3 && (t[2] + 2.0).abs() < 0.05);
        assert_eq!(d.intensity, 1.0);
    }
}
