// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From a draft to recipe parts: which size is which, usual sizes, doors, windows and roofs.

use crate::draft::{DOpen, DRoof, DUnit};
use crate::recipe::*;
use crate::vocab::Dim;

/// Usual sizes for the things people name.
fn usual(label: &str) -> Option<(f32, f32, f32)> {
    Some(match label {
        "House" | "Cottage" => (2.4, 2.4, 2.2),
        "Hut" | "Shed" => (2.0, 1.6, 2.2),
        "Booth" => (1.2, 1.0, 2.2),
        "Room" => (4.0, 3.0, 2.6),
        "Tower" => (1.5, 1.5, 4.0),
        "Round tower" => (1.5, 1.5, 3.0),
        "Stage" => (4.0, 3.0, 0.6),
        "Riser" => (2.4, 1.2, 0.2),
        "Bench" => (1.5, 0.4, 0.45),
        "Flat" => (1.2, 0.08, 2.4),
        "Curtain" => (3.0, 0.1, 3.0),
        "Picture frame" => (0.8, 0.05, 1.0),
        _ => return None,
    })
}

/// Width, depth and height, each if it was given.
fn read_sizes(d: &DUnit, u: &mut Unit) -> (Option<f32>, Option<f32>, Option<f32>) {
    let s = &d.sizes;
    let thin = matches!(d.base, Base::Wall | Base::Arch | Base::Frame);
    let (mut w, mut dep, mut h) = (s.get(Dim::W), s.get(Dim::D), s.get(Dim::H));
    if let Some(x) = s.get(Dim::Across).or(s.get(Dim::Radius).map(|r| r * 2.0)) {
        w = w.or(Some(x));
        dep = dep.or(Some(x));
    }
    if let Some(t) = s.get(Dim::Thick) {
        if thin {
            dep = dep.or(Some(t));
        } else if d.base == Base::Box {
            u.wall_t = t;
        } else {
            h = h.or(Some(t));
        }
    }
    if let Some(t) = s.get(Dim::WallT) {
        if thin {
            dep = dep.or(Some(t));
        } else {
            u.wall_t = t;
        }
    }
    if let Some(l) = s.get(Dim::Long) {
        if matches!(d.base, Base::Stairs | Base::Ramp) || (w.is_some() && !thin) {
            dep = dep.or(Some(l));
        } else {
            w = w.or(Some(l));
        }
    }
    // Sizes with no labels, in the order people write them.
    let p = &s.plain;
    let whole = d.label == "Cube" || d.base == Base::Sphere;
    match p.len() {
        0 => {}
        1 => {
            let x = p[0];
            let none = w.is_none() && dep.is_none() && h.is_none();
            if whole || (none && matches!(d.base, Base::Box | Base::Crate) && !d.is_building() && d.openings.is_empty()) {
                // "a 1m box", "a 2m cube"
                (w, dep, h) = (w.or(Some(x)), dep.or(Some(x)), h.or(Some(x)));
            } else {
                let tall = matches!(d.base, Base::Column | Base::Cylinder | Base::Cone | Base::Stairs) || (matches!(d.base, Base::Platform | Base::Ramp) && x <= 1.2);
                if tall && h.is_none() {
                    h = Some(x);
                } else if w.is_none() {
                    w = Some(x);
                } else if thin || dep.is_some() {
                    h = h.or(Some(x));
                } else {
                    dep = Some(x);
                }
            }
        }
        2 if d.base.is_round() => {
            // A column's smaller size is how thick it is.
            let (a, b) = if d.base == Base::Column && p[0] > p[1] { (p[1], p[0]) } else { (p[0], p[1]) };
            (w, dep, h) = (w.or(Some(a)), dep.or(Some(a)), h.or(Some(b)));
        }
        3 if d.base == Base::Wall => {
            // The smallest is the thickness, wherever it's written.
            let k = (0..3).min_by(|a, b| p[*a].total_cmp(&p[*b])).unwrap_or(1);
            let rest: Vec<f32> = (0..3).filter(|i| *i != k).map(|i| p[i]).collect();
            (w, dep, h) = (w.or(Some(rest[0])), dep.or(Some(p[k])), h.or(Some(rest[1])));
        }
        n => {
            // W x D (x H); for walls, arches and frames W x H.
            let mut left = p.iter().copied();
            if w.is_none() {
                w = left.next();
            }
            if dep.is_none() && !(thin && n == 2) {
                dep = left.next();
            }
            if h.is_none() {
                h = left.next();
            }
        }
    }
    if whole {
        let x = w.or(dep).or(h);
        (w, dep, h) = (w.or(x), dep.or(x), h.or(x));
    }
    if d.base.is_round() && dep.is_none() {
        dep = w;
    }
    (w, dep, h)
}

/// One part from its draft. Also returns the height asked for its roof, if any.
pub fn make_unit(d: &DUnit, notes: &mut Vec<String>) -> (Unit, Option<f32>) {
    let mut u = Unit::new(d.base);
    u.label = d.label.clone();
    u.count = d.count;
    if let Some((w, dep, h)) = usual(&d.label) {
        (u.w, u.d, u.h) = (w, dep, h);
    }
    let (w, dep, h) = read_sizes(d, &mut u);
    let room = d.label == "Room";
    let building = d.is_building() || room;
    let cut = !d.openings.is_empty() || !d.open.is_empty() || building || d.hollow == Some(true);
    let roofed = !d.no_roof && (d.roof.is_some() || d.is_building());
    u.w = w.unwrap_or(u.w);
    u.d = dep.unwrap_or(u.d);
    match h {
        Some(x) => u.h = x,
        None if d.base == Base::Box && usual(&d.label).is_none() => {
            let tallest = d.openings.iter().filter_map(|o| o.sizes.get(Dim::H).or(o.sizes.plain.get(1).copied())).fold(0.0, f32::max);
            u.h = if !d.openings.is_empty() || roofed { 2.2f32.max(tallest + 0.2) } else { 1.0 };
            notes.push(format!("No height given, so the {} is {:.2} m high – change it in the recipe", d.label.to_lowercase(), u.h));
        }
        None => {}
    }
    if d.base == Base::Stairs {
        let n = d.treads.unwrap_or_else(|| h.map(|h| (h / 0.18).round().max(1.0) as u32).unwrap_or(4)).clamp(1, 60);
        u.treads = n;
        u.h = h.unwrap_or(n as f32 * 0.18);
        u.d = dep.unwrap_or(n as f32 * 0.28);
    }
    u.hollow = d.base == Base::Box && d.hollow.unwrap_or(cut);
    u.open = d.open.clone();
    if room {
        // A box set: no front wall and no ceiling.
        u.open.extend([Face::Front, Face::Top]);
    }
    if d.bevel || d.sizes.get(Dim::Bevel).is_some() {
        u.bevel = d.sizes.get(Dim::Bevel).unwrap_or((u.w.min(u.d).min(u.h) * 0.15).min(0.1));
    }
    u.finish = d.look.finish(u.finish);
    if d.label == "Curtain" && d.look.color.is_none() {
        u.finish = Finish::of(FinishKind::Curtain);
    }
    if d.is_building() && !d.look.set() {
        u.finish = Finish::of(FinishKind::Plaster);
    }
    // Doors and windows.
    for o in &d.openings {
        for _ in 0..o.count.clamp(1, 12) {
            let faces = if o.faces.is_empty() { vec![if room { Face::Back } else { Face::Front }] } else { o.faces.clone() };
            for f in faces {
                if !f.is_wall() {
                    // A hole in the top or bottom leaves that side open.
                    if !u.open.contains(&f) {
                        u.open.push(f);
                    }
                    continue;
                }
                // On a wall, "on the left" is its left-hand end.
                let (f, side) = match (d.base, f) {
                    (Base::Wall, Face::Left) => (Face::Front, Some(-1.0)),
                    (Base::Wall, Face::Right) => (Face::Front, Some(1.0)),
                    (Base::Wall, _) => (Face::Front, None),
                    (_, f) => (f, None),
                };
                u.openings.push(make_opening(o, f, o.x.or(side), &u));
            }
        }
    }
    let has_way_in = d.openings.iter().any(|o| matches!(o.kind, OpeningKind::Door | OpeningKind::Doorway | OpeningKind::Curtain));
    if d.is_building() && !has_way_in && !u.open.contains(&Face::Front) {
        let o = make_opening(&DOpen::new(OpeningKind::Door), Face::Front, None, &u);
        u.openings.push(o);
    }
    // Nothing to cut where a side is left out.
    let open = u.open.clone();
    u.openings.retain(|o| !open.contains(&o.face));
    let mut rise = None;
    if roofed {
        let none = DRoof::default();
        let dr = d.roof.as_ref().unwrap_or(&none);
        let kind = match (d.base.is_round(), dr.kind) {
            (true, Some(RoofKind::Flat)) => RoofKind::Flat,
            (true, _) => RoofKind::Cone,
            (false, k) => k.unwrap_or(RoofKind::Gable),
        };
        let mut rf = Roof::new(kind);
        rf.finish = dr.look.finish(rf.finish);
        rf.pitch = dr.pitch.unwrap_or(rf.pitch);
        if matches!(d.base, Base::Wall | Base::Arch | Base::Frame) {
            rf.overhang = 0.06;
        }
        rf.overhang = dr.sizes.get(Dim::Overhang).unwrap_or(rf.overhang);
        rf.thick = dr.sizes.get(Dim::Thick).unwrap_or(rf.thick);
        rise = dr.sizes.get(Dim::H).or(dr.sizes.plain.first().copied()).filter(|_| dr.pitch.is_none());
        u.roof = Some(rf);
        // A roof closes the top.
        u.open.retain(|f| *f != Face::Top);
    }
    (u, rise)
}

/// A door or window sized for its wall. `side` = -1 left, 0 middle, 1 right.
fn make_opening(d: &DOpen, face: Face, side: Option<f32>, u: &Unit) -> Opening {
    let mut o = Opening::new(d.kind, face);
    let (len, wall_h) = (u.face_len(face), u.h);
    let walk = matches!(d.kind, OpeningKind::Door | OpeningKind::Doorway | OpeningKind::Curtain);
    o.arched = d.arched;
    o.double = d.double;
    o.frame = d.frame.unwrap_or(o.frame);
    if d.ajar {
        o.open_deg = 70.0;
    }
    if d.look.set() {
        let usual = if d.kind == OpeningKind::Curtain { Finish::of(FinishKind::Curtain) } else { Finish { kind: FinishKind::Timber, color: [120, 70, 40] } };
        o.finish = Some(d.look.finish(usual));
    }
    let s = &d.sizes;
    let (mut w, mut h) = (s.get(Dim::W), s.get(Dim::H));
    match s.plain.as_slice() {
        [] => {}
        [a] if walk && *a >= 1.5 && h.is_none() => h = Some(*a),
        [a] if walk => w = w.or(Some(*a)),
        [a] => (w, h) = (w.or(Some(*a)), h.or(Some(*a))),
        [a, b, ..] => (w, h) = (w.or(Some(*a)), h.or(Some(*b))),
    }
    if d.double {
        o.w = 1.4;
    } else if d.arched && walk {
        o.w = 1.1;
    }
    // Usual sizes, smaller on small walls.
    o.w = w.unwrap_or(o.w.min(len * if walk { 0.7 } else { 0.5 }));
    o.h = h.unwrap_or(if walk { o.h.min(wall_h - 0.12).max(wall_h * 0.5) } else { o.h.min(wall_h * 0.45) });
    o.sill = s.get(Dim::Sill).unwrap_or(if walk { 0.0 } else { o.sill.min(wall_h - o.h - 0.2).max((wall_h - o.h).max(0.0) * 0.3) });
    if let Some(k) = side {
        o.x = k * len * 0.28;
    }
    o
}
