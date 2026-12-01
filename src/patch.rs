// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! DMX patch: channel numbers, universes and addresses for the rig, clash checks, and the
//! CSV patch file that lighting consoles and visualisers can read.

use crate::model::*;

/// Give every unpatched fixture the next free channel and address (fixtures that already
/// have an address keep it). Addresses never run past 512: a fixture that would cross the
/// end of a universe starts the next one.
pub fn auto_patch(lights: &mut [Light]) {
    let mut next_ch = lights.iter().map(|l| l.dmx.channel).max().unwrap_or(0) + 1;
    let mut used: Vec<(u16, u16, u16)> = lights
        .iter()
        .filter(|l| l.dmx.address > 0 && l.kind.footprint() > 0)
        .map(|l| (l.dmx.universe, l.dmx.address, l.dmx.address + l.kind.footprint() - 1))
        .collect();
    for l in lights.iter_mut() {
        let fp = l.kind.footprint();
        if l.dmx.channel == 0 && fp > 0 {
            l.dmx.channel = next_ch;
            next_ch += 1;
        }
        if fp == 0 || l.dmx.address > 0 {
            continue;
        }
        let (u, a) = free_slot(&used, fp);
        l.dmx.universe = u;
        l.dmx.address = a;
        used.push((u, a, a + fp - 1));
    }
}

/// Renumber everything from channel 1 / universe 1 address 1, in list order.
pub fn repatch_all(lights: &mut [Light]) {
    for l in lights.iter_mut() {
        l.dmx = Dmx { channel: 0, universe: 1, address: 0 };
    }
    auto_patch(lights);
}

fn free_slot(used: &[(u16, u16, u16)], fp: u16) -> (u16, u16) {
    let mut u = 1u16;
    let mut a = 1u16;
    loop {
        if a + fp - 1 > 512 {
            u += 1;
            a = 1;
            continue;
        }
        let end = a + fp - 1;
        if let Some(hit) = used.iter().filter(|(uu, s, e)| *uu == u && *s <= end && a <= *e).map(|(_, _, e)| *e).max() {
            a = hit + 1;
            continue;
        }
        return (u, a);
    }
}

/// Indices of fixtures whose DMX addresses overlap another fixture, or run past 512.
pub fn clashes(lights: &[Light]) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, a) in lights.iter().enumerate() {
        let fa = a.kind.footprint();
        if fa == 0 || a.dmx.address == 0 {
            continue;
        }
        let a0 = a.dmx.address;
        let a1 = a0 + fa - 1;
        if a1 > 512 {
            out.push(i);
            continue;
        }
        for (j, b) in lights.iter().enumerate() {
            let fb = b.kind.footprint();
            if i == j || fb == 0 || b.dmx.address == 0 || b.dmx.universe != a.dmx.universe {
                continue;
            }
            let b0 = b.dmx.address;
            let b1 = b0 + fb - 1;
            if a0 <= b1 && b0 <= a1 {
                out.push(i);
                break;
            }
        }
    }
    out
}

/// Where a fixture hangs, in words.
pub fn position_name(l: &Light, battens: &[Batten], rig: &[RigItem]) -> String {
    match &l.mount {
        LightMount::Batten { index, .. } => battens.get(*index).map(|b| b.name.clone()).unwrap_or_else(|| "Fly bar".into()),
        LightMount::Fixed { position_name, .. } => position_name.clone(),
        LightMount::Rig { id, .. } => rig.iter().find(|r| r.id == *id).map(|r| r.name.clone()).unwrap_or_else(|| "Rigging".into()),
    }
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub const CSV_HEADER: &str = "Channel,Universe,Address,Footprint,Absolute Address,Fixture Type,Label,Position,Gel,Gobo,Beam Angle,Intensity,Focus,X (m),Y (m),Z (m)";

/// The rig's patch as CSV: one row per fixture, sorted by channel. Columns follow the usual
/// paperwork layout (channel, universe/address, type, label, position, colour) that Eos,
/// MagicQ and QLC+ patch importers can map.
pub fn to_csv(lights: &[Light], battens: &[Batten], rig: &[RigItem], positions: &[[f32; 3]]) -> String {
    let mut rows: Vec<usize> = (0..lights.len()).collect();
    rows.sort_by_key(|&i| (lights[i].dmx.channel == 0, lights[i].dmx.channel, i));
    let mut out = String::from(CSV_HEADER);
    out.push_str("\r\n");
    for i in rows {
        let l = &lights[i];
        let fp = l.kind.footprint();
        let abs = if l.dmx.address > 0 { (l.dmx.universe as u32 - 1) * 512 + l.dmx.address as u32 } else { 0 };
        let p = positions.get(i).copied().unwrap_or([0.0; 3]);
        let cols = [
            if l.dmx.channel > 0 { l.dmx.channel.to_string() } else { String::new() },
            if fp > 0 { l.dmx.universe.to_string() } else { String::new() },
            if fp > 0 && l.dmx.address > 0 { l.dmx.address.to_string() } else { String::new() },
            fp.to_string(),
            if abs > 0 { abs.to_string() } else { String::new() },
            csv_field(l.kind.short()),
            csv_field(&l.name),
            csv_field(&position_name(l, battens, rig)),
            csv_field(&l.gel),
            csv_field(if l.gobo > 0 { GOBOS.get(l.gobo as usize).copied().unwrap_or("") } else { "" }),
            format!("{:.0}", l.beam_deg),
            format!("{:.0}", l.intensity * 100.0),
            csv_field(&l.focus),
            format!("{:.2}", p[0]),
            format!("{:.2}", p[1]),
            format!("{:.2}", -p[2]),
        ];
        out.push_str(&cols.join(","));
        out.push_str("\r\n");
    }
    out
}

/// Split one CSV line into fields (handles quoted fields with commas and doubled quotes).
pub fn split_csv(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|s| s.trim().to_string()).collect()
}

/// Read a patch CSV (ours, or any file with Channel / Universe / Address / Label columns;
/// "Address" may also be written "1/101" or an absolute address) and apply it to the rig.
/// Rows are matched to fixtures by label first, then by channel. Returns how many fixtures changed.
pub fn apply_csv(lights: &mut [Light], text: &str) -> Result<usize, String> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header = lines.next().ok_or("The file is empty")?;
    let head: Vec<String> = split_csv(header.trim_start_matches('\u{feff}')).into_iter().map(|h| h.to_lowercase()).collect();
    let col = |names: &[&str]| head.iter().position(|h| names.iter().any(|n| h == n || h.starts_with(n)));
    let c_ch = col(&["channel", "chan", "ch"]);
    let c_uni = col(&["universe", "univ"]);
    let c_addr = col(&["address", "addr", "dmx", "start"]);
    let c_abs = col(&["absolute"]);
    let c_label = col(&["label", "name", "fixture name"]);
    let c_gel = col(&["gel", "colour", "color"]);
    if c_ch.is_none() && c_label.is_none() {
        return Err("No Channel or Label column found in the first line".into());
    }
    let mut changed = 0;
    for line in lines {
        let f = split_csv(line);
        let get = |c: Option<usize>| c.and_then(|i| f.get(i)).map(|s| s.as_str()).unwrap_or("");
        let label = get(c_label);
        let ch: u32 = get(c_ch).parse().unwrap_or(0);
        let idx = lights
            .iter()
            .position(|l| !label.is_empty() && l.name.eq_ignore_ascii_case(label))
            .or_else(|| if ch > 0 { lights.iter().position(|l| l.dmx.channel == ch) } else { None });
        let Some(i) = idx else { continue };
        let l = &mut lights[i];
        if ch > 0 {
            l.dmx.channel = ch;
        }
        let mut uni: u16 = get(c_uni).parse().unwrap_or(0);
        let addr_txt = get(c_addr);
        let mut addr: u16 = 0;
        if let Some((u, a)) = addr_txt.split_once(['/', '.', '-']) {
            uni = u.trim().parse().unwrap_or(uni);
            addr = a.trim().parse().unwrap_or(0);
        } else if let Ok(a) = addr_txt.parse::<u32>() {
            if a > 512 && uni == 0 {
                uni = ((a - 1) / 512 + 1) as u16;
                addr = ((a - 1) % 512 + 1) as u16;
            } else {
                addr = a as u16;
            }
        }
        if addr == 0 {
            if let Ok(a) = get(c_abs).parse::<u32>() {
                if a > 0 {
                    uni = ((a - 1) / 512 + 1) as u16;
                    addr = ((a - 1) % 512 + 1) as u16;
                }
            }
        }
        if addr > 0 && addr <= 512 {
            l.dmx.address = addr;
            l.dmx.universe = uni.max(1);
        }
        let gel = get(c_gel);
        if !gel.is_empty() {
            l.gel = gel.to_string();
            if let Some((_, c)) = GEL_LIBRARY.iter().find(|(n, _)| n.eq_ignore_ascii_case(gel) || n.split(' ').next() == gel.split(' ').next()) {
                l.color = *c;
            }
        }
        changed += 1;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fx(name: &str, kind: LightKind) -> Light {
        Light { name: name.into(), kind, ..Default::default() }
    }

    #[test]
    fn auto_patch_packs_addresses_and_starts_a_new_universe_at_512() {
        let mut l = vec![fx("A", LightKind::Fresnel), fx("B", LightKind::MovingSpot), fx("C", LightKind::Speaker)];
        for i in 0..40 {
            l.push(fx(&format!("M{i}"), LightKind::MovingSpot));
        }
        auto_patch(&mut l);
        assert_eq!((l[0].dmx.channel, l[0].dmx.address), (1, 1));
        assert_eq!((l[1].dmx.channel, l[1].dmx.address), (2, 2));
        assert_eq!(l[2].dmx.address, 0, "speakers are not on DMX");
        assert!(clashes(&l).is_empty());
        assert!(l.iter().all(|x| x.dmx.address as u32 + x.kind.footprint() as u32 <= 513));
        assert!(l.iter().any(|x| x.dmx.universe == 2));
    }

    #[test]
    fn overlapping_addresses_are_flagged() {
        let mut l = vec![fx("A", LightKind::LedWash), fx("B", LightKind::Fresnel)];
        l[0].dmx = Dmx { channel: 1, universe: 1, address: 10 };
        l[1].dmx = Dmx { channel: 2, universe: 1, address: 14 };
        assert_eq!(clashes(&l), vec![0, 1]);
        l[1].dmx.universe = 2;
        assert!(clashes(&l).is_empty());
    }

    #[test]
    fn csv_round_trip_restores_the_patch() {
        let mut l = vec![fx("FOH 1", LightKind::Profile), fx("Wash, centre", LightKind::LedWash)];
        auto_patch(&mut l);
        l[1].dmx.universe = 3;
        l[1].dmx.address = 101;
        l[1].gel = "L201 Full CT Blue".into();
        let csv = to_csv(&l, &[], &[], &[]);
        let mut fresh = vec![fx("FOH 1", LightKind::Profile), fx("Wash, centre", LightKind::LedWash)];
        assert_eq!(apply_csv(&mut fresh, &csv).unwrap(), 2);
        assert_eq!(fresh[1].dmx, l[1].dmx);
        assert_eq!(fresh[1].gel, "L201 Full CT Blue");
        assert_eq!(fresh[0].dmx, l[0].dmx);
    }

    #[test]
    fn csv_reads_universe_slash_address() {
        let mut l = vec![fx("Spot", LightKind::MovingSpot)];
        let n = apply_csv(&mut l, "Chan,Label,Address\n12,Spot,2/33\n").unwrap();
        assert_eq!(n, 1);
        assert_eq!(l[0].dmx, Dmx { channel: 12, universe: 2, address: 33 });
    }
}
