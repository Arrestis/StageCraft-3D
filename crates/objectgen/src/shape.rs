// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From a draft to recipe parts: which size is which, usual sizes, doors, windows and roofs.

use crate::curves::arc_box;
use crate::draft::{DOpen, DRoof, DUnit};
use crate::kinds::{Base, Style};
use crate::recipe::*;
use crate::vocab::Dim;

/// How far out curved stairs reach, so their treads are deep enough to stand on.
pub fn stair_radius(w: f32, treads: u32, arc: f32) -> f32 {
    (treads as f32 * 0.28 / arc.max(10.0).to_radians() + w * 0.5).max(w + 0.4)
}

/// Width, depth and height, each if it was given.
fn read_sizes(d: &DUnit, u: &mut Unit) -> (Option<f32>, Option<f32>, Option<f32>) {
    let s = &d.sizes;
    let thin = u.base.is_thin();
    let (mut w, mut dep, mut h) = (s.get(Dim::W), s.get(Dim::D), s.get(Dim::H));
    let r = s.get(Dim::Radius).or(s.get(Dim::Across).map(|x| x * 0.5));
    if let Some(r) = r {
        match u.base {
            Base::CurvedStairs => dep = dep.or(Some(r)),
            b if b.bends() && b != Base::SpiralStairs => {
                // A radius and a width say how far round it goes; a radius alone sets the width.
                match w.or(s.get(Dim::Chord)).or(s.get(Dim::Long)) {
                    Some(x) if s.get(Dim::Arc).is_none() && d.deg.is_none() && x < 2.0 * r => {
                        u.arc = 2.0 * (x * 0.5 / r).asin().to_degrees();
                        w = Some(x);
                    }
                    Some(_) => {}
                    None => w = Some(2.0 * r * arc_box(0.0, u.arc).0),
                }
            }
            _ => {
                w = w.or(Some(r * 2.0));
                dep = dep.or(Some(r * 2.0));
            }
        }
    }
    w = w.or(s.get(Dim::Chord));
    if let Some(t) = s.get(Dim::Thick) {
        if thin {
            dep = dep.or(Some(t));
        } else if u.base == Base::Box {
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
        if u.base.leads() || u.base == Base::Bed || (w.is_some() && !thin) {
            dep = dep.or(Some(l));
        } else {
            w = w.or(Some(l));
        }
    }
    // Sizes with no labels, in the order people write them.
    let p = &s.plain;
    let whole = d.label == "Cube" || u.base == Base::Sphere;
    match p.len() {
        0 => {}
        1 => {
            let x = p[0];
            let none = w.is_none() && dep.is_none() && h.is_none();
            if whole || (none && matches!(d.base, Base::Box | Base::Crate) && u.base == d.base && !d.is_building() && d.openings.is_empty()) {
                // "a 1m box", "a 2m cube"
                (w, dep, h) = (w.or(Some(x)), dep.or(Some(x)), h.or(Some(x)));
            } else {
                let tall = u.base.is_tall() || (matches!(u.base, Base::Platform | Base::Ramp) && x <= 1.2);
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
        2 if u.base.is_round() => {
            // A column's smaller size is how thick it is.
            let (a, b) = if u.base == Base::Column && p[0] > p[1] { (p[1], p[0]) } else { (p[0], p[1]) };
            (w, dep, h) = (w.or(Some(a)), dep.or(Some(a)), h.or(Some(b)));
        }
        3 if u.base.is_wall() => {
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
    if u.base.is_round() && dep.is_none() {
        dep = w;
    }
    (w, dep, h)
}

/// The kind of thing it is once "curved" and "round" are taken into account.
fn bent(d: &DUnit) -> Base {
    let bends = d.curved || d.sizes.get(Dim::Arc).is_some() || (d.sizes.get(Dim::Radius).is_some() && matches!(d.base, Base::Wall | Base::Backdrop));
    match d.base {
        b if bends => b.curved(),
        Base::Box if d.round => Base::Cylinder,
        Base::Platform if d.round => Base::Disc,
        Base::Wall if d.round => Base::CurvedWall,
        b => b,
    }
}

/// Things that grow: give one size and the rest follow. Domes and vaults keep their curve.
fn in_proportion(u: &Unit, w: Option<f32>, dep: Option<f32>, h: Option<f32>) -> (Option<f32>, Option<f32>, Option<f32>) {
    let keeps = u.base.keeps_shape() || matches!(u.base, Base::Dome | Base::Rotunda);
    if keeps {
        let k = match (w, h) {
            (Some(w), None) => w / u.w.max(0.01),
            (None, Some(h)) => h / u.h.max(0.01),
            _ => return (w, dep, h),
        };
        let k = if u.base == Base::Rotunda { 1.0 } else { k };
        return (Some(w.unwrap_or(u.w * k)), Some(dep.unwrap_or(u.d * k)), Some(h.unwrap_or(u.h * k)));
    }
    match (u.base, w) {
        (Base::Vault, Some(x)) if h.is_none() => (w, dep, Some(if u.style == Style::Round { x * 0.3 } else { x })),
        _ => (w, dep, h),
    }
}

/// One part from its draft. Also returns the height asked for its roof, if any.
pub fn make_unit(d: &DUnit, notes: &mut Vec<String>) -> (Unit, Option<f32>) {
    let t = d.term;
    let base = bent(d);
    let mut u = Unit::new(base);
    u.label = d.label.clone();
    u.count = d.count;
    if base != d.base {
        u.label = match (base, t.label) {
            (Base::Cyc, _) => t.label.to_string(),
            (Base::Cylinder | Base::Disc, l) => format!("Round {}", l.to_lowercase()),
            (_, l) => format!("Curved {}", l.to_lowercase()),
        };
    }
    if base.is_named() {
        u.feature = t.words[0].into();
    }
    if t.style != Style::Plain {
        u.style = t.style;
    }
    if let Some((k, color)) = t.finish {
        u.finish = Finish { kind: k, color };
    }
    // How far round it bends.
    if t.arc > 0.0 {
        u.arc = t.arc;
    } else if d.curved && base.bends() {
        u.arc = base.usual_arc();
    }
    if let Some(a) = d.sizes.get(Dim::Arc).or(d.deg.filter(|_| base.bends() && d.roof.is_none())) {
        if base.bends() {
            u.arc = a;
        } else {
            notes.push(format!("The {} can't be bent, so the arc was left out", t.label.to_lowercase()));
        }
    }
    (u.convex, u.dado, u.cornice, u.rail) = (d.convex, d.dado, d.cornice, u.rail || d.rail);
    u.turn_left = d.turn_left.unwrap_or(false);
    u.riser = d.sizes.get(Dim::Riser).unwrap_or(0.0);
    u.tread = d.sizes.get(Dim::Tread).unwrap_or(0.0);
    if let Some(s) = d.rail_side {
        (u.rail_side, u.rail) = (s, true);
    }
    if let Some(s) = d.rail_style {
        (u.rail_style, u.rail) = (s, true);
    }
    // Flats that swing.
    if base == Base::Wall {
        u.hinge = match t.style {
            Style::HingedFlat => d.hinge.unwrap_or(HingeEdge::Left),
            Style::BiParting => HingeEdge::Pair,
            Style::BookFlat => HingeEdge::Centre,
            _ => HingeEdge::None,
        };
    }
    u.swing_in = d.swing_in.unwrap_or(false);
    if base == Base::Piano {
        if let Some(a) = d.lid {
            u.swing_deg = a;
        }
        u.bench = !d.no_bench;
    }
    if d.ajar && u.hinge != HingeEdge::None {
        u.swing_deg = if u.hinge == HingeEdge::Centre { 120.0 } else { 60.0 };
    }
    // Set dressing.
    if let Some(p) = d.paper {
        u.dressing.set_paper(if p == Paper::None { Paper::Damask } else { p });
    }
    if d.dado && u.hinge != HingeEdge::None {
        // Hinged flats carry their wainscoting painted on.
        u.dado = false;
        if u.dressing.paper == Paper::None {
            u.dressing.set_paper(Paper::Wainscot);
        }
    }
    if let Some(s) = d.paper_side {
        u.dressing.side = s;
    }
    u.dressing.window_boxes = d.window_boxes;
    if d.dressed {
        u.dressing.potted = true;
        if u.dressing.paper == Paper::None && matches!(base, Base::Box | Base::Wall) {
            u.dressing.set_paper(Paper::Damask);
        }
    }
    u.density = d.density;
    if let Some(s) = d.style {
        u.style = s;
    }
    if d.round && d.base == Base::Table {
        u.style = Style::Round;
    }
    if d.sheer || u.style == Style::Scrim {
        u.opacity = 0.35;
    }
    if d.pleated {
        u.pleats = 1.4;
    }
    if let Some((w, dep, h)) = t.size.filter(|_| base == d.base) {
        (u.w, u.d, u.h) = (w, dep, h);
    }
    u.w *= d.grow[0] * if d.wide_top { 1.35 } else { 1.0 };
    if !base.is_thin() {
        u.d *= if base.is_round() { u.w / u.d.max(0.01) } else { d.grow[2] };
    }
    u.h *= d.grow[1];
    let (w, dep, h) = read_sizes(d, &mut u);
    let (w, dep, h) = in_proportion(&u, w, dep, h);
    let room = d.label == "Room";
    let building = d.is_building() || room;
    let cut = !d.openings.is_empty() || !d.open.is_empty() || building || d.hollow == Some(true);
    let roofed = !d.no_roof && (d.roof.is_some() || d.is_building());
    u.w = w.unwrap_or(u.w);
    u.d = dep.unwrap_or(u.d);
    match h {
        Some(x) => u.h = x,
        None if base == Base::Box && t.size.is_none() => {
            let tallest = d.openings.iter().filter_map(|o| o.sizes.get(Dim::H).or(o.sizes.plain.get(1).copied())).fold(0.0, f32::max);
            u.h = if !d.openings.is_empty() || roofed { 2.2f32.max(tallest + 0.2) } else { 1.0 };
            notes.push(format!("No height given, so the {} is {:.2} m high – change it in the recipe", d.label.to_lowercase(), u.h));
        }
        None => {}
    }
    if crate::scenic::has_treads(&u.feature) {
        u.treads = d.treads.unwrap_or(crate::scenic::usual_treads(&u));
    }
    if base == Base::CurvedPlatform && u.arc >= 170.0 && dep.is_none() {
        // Half a round platform, not half a ring.
        u.d = u.w * 0.5;
    }
    u.hang = d.sizes.get(Dim::Hang).or(d.sizes.get(Dim::Sill)).unwrap_or(u.hang);
    if base.leads_round() {
        let n = d.treads.unwrap_or_else(|| (u.h / 0.19).round().max(1.0) as u32).clamp(1, 60);
        u.treads = n;
        if h.is_none() && d.treads.is_some() {
            u.h = n as f32 * 0.18;
        }
        let given = d.sizes.get(Dim::Arc).or(d.deg).is_some();
        if base == Base::SpiralStairs && !given {
            u.arc = (n as f32 * 26.0).clamp(180.0, 720.0);
        }
        if base == Base::CurvedStairs && dep.is_none() {
            u.d = stair_radius(u.w, n, u.arc);
        }
    }
    if base == Base::Stairs {
        let n = d.treads.unwrap_or_else(|| h.map(|h| (h / 0.18).round().max(1.0) as u32).unwrap_or(4)).clamp(1, 60);
        u.treads = n;
        u.h = h.unwrap_or(n as f32 * 0.18);
        u.d = dep.unwrap_or(n as f32 * 0.28);
    }
    u.hollow = base == Base::Box && d.hollow.unwrap_or(cut);
    u.open = d.open.clone();
    if room {
        // A box set: no front wall and no ceiling.
        u.open.extend([Face::Front, Face::Top]);
    }
    if d.bevel || d.sizes.get(Dim::Bevel).is_some() {
        u.bevel = d.sizes.get(Dim::Bevel).unwrap_or((u.w.min(u.d).min(u.h) * 0.15).min(0.1));
    }
    u.finish = d.look.finish(u.finish);
    if d.is_building() && !d.look.set() && t.finish.is_none() {
        u.finish = Finish::of(FinishKind::Plaster);
    }
    // A round tower with a door in it: walls all the way round, bulging to the audience.
    if base == Base::Cylinder && (!d.openings.is_empty() || d.hollow == Some(true)) {
        (u.base, u.arc, u.convex, u.d) = (Base::CurvedWall, 360.0, true, 0.1);
    }
    // Doors and windows.
    for o in &d.openings {
        // A pair of flat doors is one opening, however many flats were counted.
        let count = if o.kind == OpeningKind::FlatDoors { 1 } else { o.count.clamp(1, 12) };
        for _ in 0..count {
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
                let (f, side) = match (u.base.is_wall(), f) {
                    (true, Face::Left) => (Face::Front, Some(-1.0)),
                    (true, Face::Right) => (Face::Front, Some(1.0)),
                    (true, _) => (Face::Front, None),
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
    if u.style == Style::Facade && d.openings.is_empty() {
        for (kind, x, sill) in [(OpeningKind::Door, 0.0, 0.0), (OpeningKind::Window, -1.0, 1.0), (OpeningKind::Window, 1.0, 1.0)] {
            let mut o = make_opening(&DOpen::new(kind), Face::Front, None, &u);
            o.x = x * u.w * 0.31;
            o.sill = sill;
            u.openings.push(o);
        }
    }
    // Nothing to cut where a side is left out.
    let open = u.open.clone();
    u.openings.retain(|o| !open.contains(&o.face));
    let mut rise = None;
    if roofed {
        let none = DRoof::default();
        let dr = d.roof.as_ref().unwrap_or(&none);
        let kind = match (d.base.is_round() || u.base == Base::CurvedWall, dr.kind) {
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
    o.shutters = d.shutters;
    o.reveal = d.sizes.get(Dim::Reveal).unwrap_or(0.0);
    o.frame = d.frame.unwrap_or(o.frame);
    o.inward = d.inward.unwrap_or(false);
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
