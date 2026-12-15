// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Stair railings: handrails, balusters and newel posts in three styles (traditional turned,
//! modern rail, stage pipe), on either or both sides of straight, curved and spiral stairs.
//!
//! "Left" and "right" are as you walk up. Straight stairs climb towards the back (-z), so their
//! right is the audience's right (+x). Curved stairs turning right climb clockwise seen from
//! above, so their right-hand railing is on the inside of the curve.

use crate::build::*;
use crate::curves::ring;
use crate::recipe::*;

fn with(mut b: Block, f: Finish) -> Block {
    b.finish = Some(f);
    b
}

const PIPE: Finish = Finish { kind: FinishKind::Steel, color: [96, 100, 108] };

/// Finishes of the handrail, the balusters and the newels.
fn finishes(s: RailStyle) -> (Finish, Finish, Finish) {
    match s {
        RailStyle::Turned => (DARK_WOOD, TRIM, DARK_WOOD),
        RailStyle::Modern => (DARK_WOOD, IRON, DARK_WOOD),
        RailStyle::Pipe => (PIPE, PIPE, PIPE),
    }
}

/// One baluster standing at (x, y, z), `h` tall.
fn baluster(v: &mut Vec<Block>, s: RailStyle, x: f32, y: f32, z: f32, h: f32, f: Finish) {
    let h = h.max(0.05);
    match s {
        RailStyle::Turned => {
            // A turned spindle: a vase below, a slim shaft above, square blocks at each end.
            v.push(with(blk(Tool::Box, [x, y, z], [0.045, 0.06f32.min(h * 0.2), 0.045]), f));
            v.push(with(blk(Tool::Taper(1.7), [x, y + 0.06f32.min(h * 0.2), z], [0.05, h * 0.32, 0.05]), f));
            v.push(with(blk(Tool::Taper(0.55), [x, y + 0.06f32.min(h * 0.2) + h * 0.32, z], [0.05, (h * 0.68 - 0.06f32.min(h * 0.2)).max(0.02), 0.05]), f));
        }
        RailStyle::Modern => v.push(with(blk(Tool::Cylinder, [x, y, z], [0.022, h, 0.022]), f)),
        RailStyle::Pipe => v.push(with(blk(Tool::Cylinder, [x, y, z], [0.042, h, 0.042]), f)),
    }
}

/// A newel post standing at (x, y, z), `h` tall.
fn newel(v: &mut Vec<Block>, s: RailStyle, x: f32, y: f32, z: f32, h: f32, f: Finish) {
    match s {
        RailStyle::Pipe => v.push(with(blk(Tool::Cylinder, [x, y, z], [0.05, h, 0.05]), f)),
        RailStyle::Modern => v.push(with(blk(Tool::Box, [x, y, z], [0.09, h, 0.09]), f)),
        RailStyle::Turned => {
            v.push(with(blk(Tool::Box, [x, y, z], [0.11, h - 0.08, 0.11]), f));
            v.push(with(blk(Tool::Box, [x, y + h - 0.1, z], [0.14, 0.04, 0.14]), f));
            v.push(with(blk(Tool::Sphere, [x, y + h - 0.07, z], [0.1, 0.1, 0.1]), f));
        }
    }
}

/// How far apart the posts stand.
fn gap(u: &Unit) -> f32 {
    if u.rail_style == RailStyle::Pipe {
        u.baluster_gap.max(0.9)
    } else {
        u.baluster_gap
    }
}

/// Railings up a straight flight (`Tool::Stairs`, front at +z, climbing to the back).
pub(crate) fn straight(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let n = u.treads.max(1);
    let rise = h / n as f32;
    let run = d / n as f32;
    let up = u.rail_h;
    let (rail_f, bal_f, newel_f) = finishes(u.rail_style);
    let mut v = Vec::new();
    for side in [-1i8, 1] {
        if !u.rail_side.has(side) {
            continue;
        }
        let x = side as f32 * (w * 0.5 - 0.045);
        // The handrail (and a knee rail for pipe), sloping with the nosings.
        let rails: &[f32] = if u.rail_style == RailStyle::Pipe { &[1.0, 0.5] } else { &[1.0] };
        for k in rails {
            let t = if u.rail_style == RailStyle::Turned { 0.075 } else { 0.06 };
            let rh = h - rise + t;
            let mut r = blk(Tool::Slant(t / rh), [x, rise + up * k, 0.0], [t, rh, d]);
            r.finish = Some(rail_f);
            v.push(r);
        }
        // Balusters, standing on the treads, up to the rail.
        let count = ((d / gap(u)).ceil() as u32).max(n.min(2));
        for i in 0..count {
            let f = (i as f32 + 0.5) / count as f32;
            let z = d * 0.5 - d * f;
            let tread = ((d * f / run).floor() as u32).min(n - 1);
            let base = rise * (tread + 1) as f32;
            let line = rise + (h - rise) * f + up;
            baluster(&mut v, u.rail_style, x, base, z, line - base, bal_f);
        }
        if u.newels || u.rail_style == RailStyle::Pipe {
            newel(&mut v, u.rail_style, x, 0.0, d * 0.5 - run * 0.5, rise + up + 0.14, newel_f);
            newel(&mut v, u.rail_style, x, h, -d * 0.5 + 0.06, up + 0.14, newel_f);
        }
    }
    v
}

/// The point at an angle round a curve.
fn at(c: (f32, f32), r: f32, deg: f32) -> (f32, f32) {
    let (s, k) = deg.to_radians().sin_cos();
    (c.0 + r * s, c.1 - r * k)
}

/// One railing round a curve of radius `r` about `c`, from angle `from` through `sweep`
/// (negative = anticlockwise), on `n` treads rising `h` in all.
pub(crate) fn curved_side(v: &mut Vec<Block>, u: &Unit, c: (f32, f32), r: f32, from: f32, sweep: f32, n: u32, h: f32) {
    let n = n.max(1);
    let rise = h / n as f32;
    let up = u.rail_h;
    let (rail_f, bal_f, newel_f) = finishes(u.rail_style);
    // The rail in quarter turns, so even several turns fit their boxes.
    let rails: &[f32] = if u.rail_style == RailStyle::Pipe { &[1.0, 0.5] } else { &[1.0] };
    let parts = ((sweep.abs() / 90.0).ceil() as u32).max(1);
    let t = if u.rail_style == RailStyle::Turned { 0.07 } else { 0.055 };
    for k in rails {
        for i in 0..parts {
            let (a, b) = (i as f32 / parts as f32, (i + 1) as f32 / parts as f32);
            let seg = sweep * (b - a);
            let hh = (h - rise) * (b - a) + t;
            let mut s = ring(Tool::Helix(0.0, 0.0, t / hh), c, r + t * 0.5, t, from + sweep * (a + b) * 0.5, seg, rise + (h - rise) * a + up * k, hh);
            s.finish = Some(rail_f);
            v.push(s);
        }
    }
    let len = r * sweep.abs().to_radians();
    let count = ((len / gap(u)).ceil() as u32).max(2);
    for i in 0..count {
        let f = (i as f32 + 0.5) / count as f32;
        let (x, z) = at(c, r, from + sweep * f);
        let tread = ((f * n as f32).floor() as u32).min(n - 1);
        let base = rise * (tread + 1) as f32;
        let line = rise + (h - rise) * f + up;
        baluster(v, u.rail_style, x, base, z, line - base, bal_f);
    }
    if u.newels || u.rail_style == RailStyle::Pipe {
        let step = sweep / n as f32;
        let (x, z) = at(c, r, from + step * 0.5);
        newel(v, u.rail_style, x, 0.0, z, rise + up + 0.14, newel_f);
        let (x, z) = at(c, r, from + sweep - step * 0.3);
        newel(v, u.rail_style, x, h, z, up + 0.14, newel_f);
    }
}
