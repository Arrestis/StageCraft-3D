// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Curved architecture: curved and serpentine walls, curved platforms, revolves, rings,
//! curved and spiral stairs, vaults, domes, rotundas and trusses.
//!
//! A curve bulges upstage (away from the audience) unless it is turned round, the way a
//! cyclorama wraps a stage. Angles run from straight upstage, positive to the audience's right.

use crate::build::*;
use crate::kinds::Style;
use crate::recipe::*;

/// The box round a ring sector of outside radius 1, opening symmetrically either side of
/// straight upstage: half its width, and how far it reaches upstage (-) and downstage.
pub fn arc_box(inner: f32, sweep: f32) -> (f32, f32, f32) {
    let half = (sweep.abs() * 0.5).clamp(0.25, 180.0).to_radians();
    let hw = if half >= std::f32::consts::FRAC_PI_2 { 1.0 } else { half.sin() };
    let z1 = if half >= std::f32::consts::FRAC_PI_2 { -half.cos() } else { -inner * half.cos() };
    (hw, -1.0, z1.max(-0.9999))
}

/// Points round a ring sector, in its box from -1 to 1 each way: how far it really reaches.
pub fn arc_outline(inner: f32, sweep: f32) -> Vec<(f32, f32)> {
    let (w, z0, z1) = arc_box(inner, sweep);
    let n = ((sweep.abs() / 5.0).ceil() as i32).clamp(1, 72);
    let half = (sweep.abs() * 0.5).min(180.0).to_radians();
    (0..=n)
        .flat_map(|i| {
            let (s, c) = (half * (2.0 * i as f32 / n as f32 - 1.0)).sin_cos();
            [1.0, inner].map(|r| (s * r / w, (-c * r - z0) / (z1 - z0).max(1e-5) * 2.0 - 1.0))
        })
        .collect()
}

/// Outside radius of a curve `w` across from end to end.
pub fn radius(w: f32, arc: f32) -> f32 {
    w * 0.5 / arc_box(0.0, arc).0
}

/// A ring sector: centre of the curve (x, z), outside radius, thickness, middle angle and how
/// far round (degrees), bottom and height.
pub(crate) fn ring(tool: Tool, c: (f32, f32), r: f32, thick: f32, mid: f32, sweep: f32, y: f32, h: f32) -> Block {
    let inner = ((r - thick) / r).clamp(0.0, 0.998);
    let (hw, z0, z1) = arc_box(inner, sweep);
    let tool = match tool {
        Tool::ArcArch(..) => Tool::ArcArch(inner, sweep.abs()),
        Tool::Helix(_, _, t) => Tool::Helix(inner, sweep, t),
        Tool::Dome(_) => Tool::Dome(sweep.abs()),
        _ => Tool::Arc(inner, sweep.abs()),
    };
    let (dx, dz) = turn(0.0, r * (z0 + z1) * 0.5, -mid);
    let mut b = blk(tool, [c.0 + dx, y, c.1 + dz], [2.0 * r * hw, h, r * (z1 - z0)]);
    b.rot = -mid;
    b
}

const ARC: Tool = Tool::Arc(0.0, 0.0);

/// The point at an angle round a curve.
fn at(c: (f32, f32), r: f32, deg: f32) -> (f32, f32) {
    let (s, k) = deg.to_radians().sin_cos();
    (c.0 + r * s, c.1 - r * k)
}

/// Where a curve's centre goes so that the whole of it is centred on the spot.
pub(crate) fn centre(r: f32, inner: f32, sweep: f32) -> (f32, f32) {
    let (_, z0, z1) = arc_box(inner, sweep);
    (0.0, -r * (z0 + z1) * 0.5)
}

pub(crate) fn curved_wall(u: &Unit) -> Vec<Block> {
    let arc = u.arc.clamp(8.0, 360.0);
    let r = radius(u.w, arc);
    let t = u.d.min(r * 0.4);
    let c = centre(r, (r - t) / r, arc);
    let rm = r - t * 0.5;
    let mut v = Vec::new();
    // Openings, as spans of angle. `x` is measured along the wall.
    let deg = |len: f32| (len / rm).to_degrees();
    // A wall that faces the audience with its outside reads left to right the other way.
    let way = if u.convex { -1.0 } else { 1.0 };
    let mut os: Vec<&Opening> = u.openings.iter().collect();
    os.sort_by(|a, b| (a.x * way).total_cmp(&(b.x * way)));
    let mut cur = -arc * 0.5;
    let piece = |v: &mut Vec<Block>, a: f32, b: f32, y: f32, h: f32| {
        if b - a > 0.05 && h > 0.002 {
            v.push(ring(ARC, c, r, t, (a + b) * 0.5, b - a, y, h));
        }
    };
    let dado = |v: &mut Vec<Block>, a: f32, b: f32| {
        if u.dado && b - a > 0.5 {
            let mut d = ring(ARC, c, r + 0.015, t + 0.03, (a + b) * 0.5, b - a, 0.0, 0.9f32.min(u.h * 0.5));
            d.finish = Some(TRIM);
            v.push(d);
        }
    };
    for o in os {
        let a = (deg(o.x * way) - deg(o.w) * 0.5).max(cur);
        let b = (deg(o.x * way) + deg(o.w) * 0.5).min(arc * 0.5);
        if b - a < 0.5 {
            continue;
        }
        let m = (a + b) * 0.5;
        piece(&mut v, cur, a, 0.0, u.h);
        dado(&mut v, cur, a);
        let (y0, y1) = (o.sill.min(u.h), (o.sill + o.h).min(u.h));
        piece(&mut v, a, b, 0.0, y0);
        piece(&mut v, a, b, y1, u.h - y1);
        let half = ((b - a) * 0.5).to_radians();
        let flat_w = 2.0 * rm * half.sin();
        let rise = if o.arched { (flat_w * 0.5).min((y1 - y0) * 0.6) } else { 0.0 };
        if rise > 0.0 {
            v.push(ring(Tool::ArcArch(0.0, 0.0), c, r, t, m, b - a, y1 - rise, rise));
        }
        // The door or window itself is flat, across the gap.
        let (x, z) = at(c, rm * half.cos(), m);
        v.extend(moved(&infill(o, flat_w, y0, y1, t), x, 0.0, z, if u.convex { 180.0 - m } else { -m }));
        cur = b;
    }
    piece(&mut v, cur, arc * 0.5, 0.0, u.h);
    dado(&mut v, cur, arc * 0.5);
    if u.cornice {
        let mut k = ring(ARC, c, r + 0.05, t + 0.1, 0.0, arc, u.h - 0.14, 0.14);
        k.finish = Some(TRIM);
        v.push(k);
    }
    if u.style == Style::Apse {
        // Half a dome over the recess.
        let dome_h = r.min(u.h * 0.6);
        let mut d = ring(Tool::Dome(0.0), c, r, r, 0.0, arc.min(359.0), u.h, dome_h);
        d.finish = None;
        v.push(d);
    }
    if u.convex {
        v = moved(&v, 0.0, 0.0, 0.0, 180.0);
    }
    v
}

pub(crate) fn s_curve(u: &Unit) -> Vec<Block> {
    let arc = u.arc.clamp(15.0, 170.0);
    let t = u.d;
    let half = arc * 0.5;
    // Two curves, each half the width, meeting in the middle and bending opposite ways.
    let rm = u.w * 0.25 / half.to_radians().sin();
    let dz = rm * half.to_radians().cos();
    let left = ring(ARC, (-u.w * 0.25, dz), rm + t * 0.5, t, 0.0, arc, 0.0, u.h);
    let mut v = moved(&[left.clone()], 0.0, 0.0, 0.0, 180.0);
    v.push(left);
    v
}

/// A solid or ring-shaped platform with a deck on top.
pub(crate) fn curved_platform(u: &Unit) -> Vec<Block> {
    let arc = u.arc.clamp(10.0, 360.0);
    let r = radius(u.w, arc);
    let t = u.d.min(r);
    let c = centre(r, ((r - t) / r).max(0.0), arc);
    let deck = 0.025f32.min(u.h * 0.3);
    let mut top = ring(ARC, c, r, t, 0.0, arc, u.h - deck, deck);
    top.finish = Some(darker(u.finish, 18));
    vec![ring(ARC, c, r, t, 0.0, arc, 0.0, u.h - deck), top]
}

pub(crate) fn disc(u: &Unit) -> Vec<Block> {
    let r = u.w * 0.5;
    let mut v = Vec::new();
    if u.style == Style::Revolve {
        // A turntable: a dark skirt, the top, a brass edge and a mark to show it turning.
        let skirt = u.h * 0.6;
        let mut b = ring(ARC, (0.0, 0.0), r - 0.04, r, 0.0, 360.0, 0.0, skirt);
        b.finish = Some(Finish { kind: FinishKind::Painted, color: [30, 30, 34] });
        v.push(b);
        v.push(ring(ARC, (0.0, 0.0), r - 0.02, r, 0.0, 360.0, skirt, u.h - skirt));
        let mut e = ring(ARC, (0.0, 0.0), r, 0.03, 0.0, 360.0, skirt, u.h - skirt);
        e.finish = Some(BRASS);
        v.push(e);
        let mut mark = blk(Tool::Box, [0.0, u.h - 0.004, r * 0.7], [0.06, 0.008, r * 0.5]);
        mark.finish = Some(Finish { kind: FinishKind::Painted, color: [226, 196, 70] });
        v.push(mark);
    } else {
        let deck = 0.025f32.min(u.h * 0.3);
        v.push(ring(ARC, (0.0, 0.0), r, r, 0.0, 360.0, 0.0, u.h - deck));
        let mut top = ring(ARC, (0.0, 0.0), r, r, 0.0, 360.0, u.h - deck, deck);
        top.finish = Some(darker(u.finish, 18));
        v.push(top);
    }
    v
}

pub(crate) fn round_ring(u: &Unit) -> Vec<Block> {
    let r = u.w * 0.5;
    vec![ring(ARC, (0.0, 0.0), r, (r * 0.35).max(0.05), 0.0, 360.0, 0.0, u.h)]
}

/// A smooth round block (the plain cylinder tool is too faceted for anything big).
pub(crate) fn drum(u: &Unit, h: f32) -> Block {
    ring(ARC, (0.0, 0.0), u.w * 0.5, u.w * 0.5, 0.0, 360.0, 0.0, h)
}

/// Rail posts and a climbing handrail round a curve.
#[allow(clippy::too_many_arguments)]
pub(crate) fn curved_rail(v: &mut Vec<Block>, c: (f32, f32), r: f32, from: f32, sweep: f32, y0: f32, rise: f32, n: u32) {
    let post_h = 0.9;
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let (x, z) = at(c, r - 0.03, from + sweep * k);
        let mut p = blk(Tool::Cylinder, [x, y0 + rise * k, z], [0.03, post_h, 0.03]);
        p.finish = Some(IRON);
        v.push(p);
    }
    // The rail in quarter turns, so even several turns fit their boxes.
    let parts = ((sweep.abs() / 90.0).ceil() as u32).max(1);
    for i in 0..parts {
        let (a, b) = (i as f32 / parts as f32, (i + 1) as f32 / parts as f32);
        let seg = sweep * (b - a);
        let h = rise * (b - a) + 0.05;
        let mut k = ring(Tool::Helix(0.0, 0.0, 0.05 / h), c, r, 0.06, from + sweep * (a + b) * 0.5, seg, y0 + rise * a + post_h, h);
        k.finish = Some(DARK_WOOD);
        v.push(k);
    }
}

pub(crate) fn curved_stairs(u: &Unit) -> Vec<Block> {
    let n = u.treads.max(1);
    let arc = u.arc.clamp(15.0, 360.0);
    let r = u.d.max(u.w + 0.3);
    let c = centre(r, (r - u.w) / r, arc);
    let (rise, step) = (u.h / n as f32, arc / n as f32);
    // Turning right climbs clockwise seen from above (from the audience's left to their right);
    // turning left climbs the other way round.
    let dir = if u.turn_left { -1.0 } else { 1.0 };
    let from = -dir * arc * 0.5;
    // Once the stair comes round over its own start, the treads stand on posts instead.
    let open = arc > 300.0;
    let mut v = Vec::new();
    for i in 0..n {
        let a = from + dir * step * (i as f32 + 0.5);
        let h = rise * (i + 1) as f32;
        let nose = 0.03f32.min(h * 0.3);
        if open {
            let mut slab = ring(ARC, c, r, u.w, a, step, h - 0.06, 0.06);
            slab.finish = Some(darker(u.finish, 26));
            v.push(slab);
            let (x, z) = at(c, r - u.w * 0.5, a);
            v.push(blk(Tool::Cylinder, [x, 0.0, z], [0.06, h - 0.06, 0.06]));
        } else {
            v.push(ring(ARC, c, r, u.w, a, step, 0.0, h - nose));
            let mut tread = ring(ARC, c, r + 0.02, u.w + 0.04, a, step, h - nose, nose);
            tread.finish = Some(darker(u.finish, 26));
            v.push(tread);
        }
    }
    if u.rail {
        // Right turn: the right-hand rail is on the inside of the curve.
        let (outer_side, inner_side) = if u.turn_left { (1i8, -1i8) } else { (-1, 1) };
        if u.rail_side.has(outer_side) {
            crate::rails::curved_side(&mut v, u, c, r - 0.04, from, dir * arc, n, u.h);
        }
        if u.rail_side.has(inner_side) {
            crate::rails::curved_side(&mut v, u, c, r - u.w + 0.04, from, dir * arc, n, u.h);
        }
    }
    v
}

pub(crate) fn spiral_stairs(u: &Unit) -> Vec<Block> {
    let n = u.treads.max(2);
    let r = u.w * 0.5;
    let arc = u.arc.max(60.0);
    let (rise, step) = (u.h / n as f32, arc / n as f32);
    let dir = if u.turn_left { -1.0 } else { 1.0 };
    let mut pole = blk(Tool::Cylinder, [0.0; 3], [0.12, u.h + if u.rail { 1.0 } else { 0.1 }, 0.12]);
    pole.finish = Some(IRON);
    let mut v = vec![pole];
    for i in 0..n {
        let a = dir * step * (i as f32 + 0.5);
        // Treads overlap a little, like real ones.
        v.push(ring(ARC, (0.0, 0.0), r, r - 0.05, a, (step * 1.2).min(90.0), rise * (i + 1) as f32 - 0.05, 0.05));
    }
    if u.rail {
        // Only the outside has room for a rail.
        crate::rails::curved_side(&mut v, u, (0.0, 0.0), r - 0.04, 0.0, dir * arc, n, u.h);
    }
    v
}

pub(crate) fn vault(u: &Unit) -> Vec<Block> {
    let t = u.wall_t.max(0.06).min(u.w * 0.2);
    let ceiling = u.style == Style::Round;
    let rise = if ceiling { u.h } else { (u.w * 0.5).min(u.h) };
    let spring = u.h - rise;
    let mut v = vec![blk(Tool::Vault(1.0 - 2.0 * t / u.w), [0.0, spring, 0.0], [u.w, rise, u.d])];
    if spring > 0.02 {
        for s in [-1.0, 1.0] {
            v.push(blk(Tool::Box, [s * (u.w - t) * 0.5, 0.0, 0.0], [t, spring, u.d]));
        }
    }
    // Ribs.
    let ribs = ((u.d / 1.4).round() as u32).clamp(2, 8);
    for i in 0..ribs {
        let z = -u.d * 0.5 + 0.06 + (u.d - 0.12) * i as f32 / (ribs - 1) as f32;
        let mut b = blk(Tool::Vault(1.0 - 2.0 * (t + 0.05) / u.w), [0.0, spring, z], [u.w + 0.02, rise + 0.01, 0.12]);
        b.finish = Some(darker(u.finish, 22));
        v.push(b);
    }
    v
}

pub(crate) fn dome(u: &Unit) -> Vec<Block> {
    let r = u.w * 0.5;
    let mut v = Vec::new();
    if u.style == Style::Cupola {
        let base = u.h * 0.08;
        let top = u.h * 0.42;
        let posts = u.h - base - top - u.h * 0.06;
        v.push(ring(ARC, (0.0, 0.0), r, r, 0.0, 360.0, 0.0, base));
        for i in 0..8 {
            let (x, z) = at((0.0, 0.0), r * 0.84, i as f32 * 45.0 + 22.5);
            v.push(blk(Tool::Cylinder, [x, base, z], [r * 0.16, posts, r * 0.16]));
        }
        v.push(ring(ARC, (0.0, 0.0), r, r * 0.35, 0.0, 360.0, base + posts, u.h * 0.06));
        let mut d = ring(Tool::Dome(0.0), (0.0, 0.0), r, r, 0.0, 360.0, base + posts + u.h * 0.06, top - 0.1);
        d.finish = Some(Finish { kind: FinishKind::Metal, color: [92, 132, 118] });
        v.push(d);
        let mut f = blk(Tool::Sphere, [0.0, u.h - 0.14, 0.0], [0.14, 0.14, 0.14]);
        f.finish = Some(BRASS);
        v.push(f);
    } else {
        v.push(ring(Tool::Dome(0.0), (0.0, 0.0), r, r, 0.0, if u.arc > 0.0 { u.arc } else { 360.0 }, 0.0, u.h));
    }
    v
}

pub(crate) fn rotunda(u: &Unit) -> Vec<Block> {
    let r = u.w * 0.5;
    let base = 0.15f32.min(u.h * 0.05);
    let dome_h = (r * 0.8).min(u.h * 0.35);
    let band = u.h * 0.07;
    let col_h = u.h - base - dome_h - band;
    let mut v = vec![ring(ARC, (0.0, 0.0), r, r, 0.0, 360.0, 0.0, base)];
    let n = ((r * 2.0 * std::f32::consts::PI / 1.3).round() as u32).clamp(6, 16);
    let cw = (r * 0.2).clamp(0.12, 0.4);
    for i in 0..n {
        let (x, z) = at((0.0, 0.0), r - cw * 0.7, (i as f32 + 0.5) * 360.0 / n as f32);
        v.push(blk(Tool::Cylinder, [x, base, z], [cw * 1.2, col_h * 0.04, cw * 1.2]));
        v.push(blk(Tool::Taper(0.86), [x, base + col_h * 0.04, z], [cw, col_h * 0.92, cw]));
        v.push(blk(Tool::Box, [x, base + col_h * 0.96, z], [cw * 1.2, col_h * 0.04, cw * 1.2]));
    }
    v.push(ring(ARC, (0.0, 0.0), r, (cw * 1.5).min(r * 0.5), 0.0, 360.0, base + col_h, band));
    v.push(ring(Tool::Dome(0.0), (0.0, 0.0), r * 0.97, r, 0.0, 360.0, base + col_h + band, dome_h));
    v
}

pub(crate) fn truss(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let p = 0.05f32.min(d * 0.2);
    let mut v = Vec::new();
    let bays = ((w / 0.5).round() as u32).clamp(2, 60);
    if u.arc > 0.5 {
        let arc = u.arc.clamp(10.0, 360.0);
        let r = radius(w, arc);
        let c = centre(r, (r - d) / r, arc);
        for y in [0.0, h - p] {
            v.push(ring(ARC, c, r, p, 0.0, arc, y, p));
            v.push(ring(ARC, c, r - d + p, p, 0.0, arc, y, p));
        }
        for i in 0..=bays {
            let a = -arc * 0.5 + arc * i as f32 / bays as f32;
            for rr in [r - p * 0.5, r - d + p * 0.5] {
                let (x, z) = at(c, rr, a);
                v.push(blk(Tool::Cylinder, [x, 0.0, z], [p * 0.6, h, p * 0.6]));
            }
        }
        return v;
    }
    for y in [0.0, h - p] {
        for s in [-1.0, 1.0] {
            v.push(blk(Tool::Roll, [0.0, y, s * (d - p) * 0.5], [w, p, p]));
        }
    }
    let bay = w / bays as f32;
    for i in 0..=bays {
        let x = -w * 0.5 + bay * i as f32;
        for s in [-1.0, 1.0] {
            v.push(blk(Tool::Cylinder, [x.clamp(-w * 0.5 + p, w * 0.5 - p), 0.0, s * (d - p) * 0.5], [p * 0.6, h, p * 0.6]));
            if i < bays {
                // Lacing, zig-zag.
                let mut k = blk(Tool::Slant((p / h).min(0.5)), [x + bay * 0.5, 0.0, s * (d - p) * 0.5], [p * 0.5, h, bay]);
                k.rot = if i % 2 == 0 { 90.0 } else { -90.0 };
                v.push(k);
            }
        }
    }
    v
}
