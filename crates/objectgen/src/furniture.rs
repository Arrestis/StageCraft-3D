// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Furniture and props, and the levels that aren't plain boxes: wagons, balconies, rails.

use crate::build::*;
use crate::curves::{radius, ring};
use crate::kinds::Style;
use crate::recipe::*;

const ARC: Tool = Tool::Arc(0.0, 0.0);

fn with(mut b: Block, f: Finish) -> Block {
    b.finish = Some(f);
    b
}
fn bx(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> Block {
    blk(Tool::Box, [x, y, z], [w, h, d])
}

/// Four legs at the corners.
fn legs(v: &mut Vec<Block>, w: f32, d: f32, h: f32, t: f32, f: Finish) {
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        v.push(with(bx(sx * (w - t) * 0.5, 0.0, sz * (d - t) * 0.5, t, h, t), f));
    }
}

pub(crate) fn table(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = Vec::new();
    match u.style {
        Style::Round => {
            let t = 0.04f32.min(h * 0.2);
            v.push(ring(ARC, (0.0, 0.0), w * 0.5, w, 0.0, 360.0, h - t, t));
            v.push(with(blk(Tool::Taper(0.7), [0.0; 3], [w * 0.16, h - t, w * 0.16]), DARK_WOOD));
            v.push(with(blk(Tool::Taper(0.5), [0.0; 3], [w * 0.5, h * 0.08, w * 0.5]), DARK_WOOD));
        }
        Style::Workbench => {
            let t = 0.08f32.min(h * 0.2);
            v.push(bx(0.0, h - t, 0.0, w, t, d));
            legs(&mut v, w - 0.08, d - 0.08, h - t, 0.1f32.min(w * 0.2), DARK_WOOD);
            v.push(bx(0.0, h * 0.18, 0.0, w - 0.16, 0.04, d - 0.16));
            v.push(with(bx(w * 0.38, h - t - 0.06, d * 0.5 + 0.04, 0.16, 0.16, 0.12), IRON));
        }
        _ => {
            let top = 0.04f32.min(h * 0.3);
            v.push(bx(0.0, h - top, 0.0, w, top, d));
            legs(&mut v, w - 0.04, d - 0.04, h - top, 0.06f32.min(w.min(d) * 0.25), DARK_WOOD);
        }
    }
    v
}

pub(crate) fn desk(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = vec![bx(0.0, h - 0.04, 0.0, w, 0.04, d)];
    let pw = (w * 0.28).min(0.45);
    for s in [-1.0, 1.0] {
        let x = s * (w * 0.5 - pw * 0.5 - 0.02);
        v.push(bx(x, 0.0, 0.0, pw, h - 0.04, d - 0.06));
        for i in 0..3 {
            let dh = (h - 0.1) / 3.0;
            v.push(with(bx(x, 0.04 + dh * i as f32, d * 0.5 - 0.03, pw - 0.04, dh - 0.02, 0.02), lighter(u.finish, 16)));
            v.push(with(bx(x, 0.04 + dh * (i as f32 + 0.45), d * 0.5 - 0.01, 0.1, 0.02, 0.02), BRASS));
        }
    }
    v.push(bx(0.0, h * 0.35, -d * 0.5 + 0.05, w - 2.0 * pw, h * 0.6, 0.02));
    v
}

pub(crate) fn counter(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let top = 0.05f32.min(h * 0.2);
    let dark = darker(u.finish, 30);
    let mut v = Vec::new();
    if u.arc > 0.5 {
        // Bulging towards the audience.
        let arc = u.arc.clamp(15.0, 330.0);
        let r = radius(w, arc).max(d + 0.1);
        let mut put = |rr: f32, t: f32, y: f32, hh: f32, f: Option<Finish>| {
            let mut b = ring(ARC, (0.0, 0.0), rr, t, 0.0, arc, y, hh);
            b.finish = f;
            v.push(b);
        };
        if u.style == Style::Bench {
            put(r, d, h - top, top, None);
            put(r - 0.04, 0.05, 0.0, h - top, Some(DARK_WOOD));
            put(r - d + 0.09, 0.05, 0.0, h - top, Some(DARK_WOOD));
        } else {
            put(r - 0.06, d - 0.12, 0.08, h - top - 0.08, None);
            put(r - 0.1, d - 0.2, 0.0, 0.08, Some(dark));
            put(r, d, h - top, top, Some(dark));
            if u.style == Style::Bar {
                put(r + 0.02, 0.04, 0.16, 0.04, Some(BRASS));
            }
        }
        let z = bounds(&v);
        let mid = (z.0[2] + z.1[2]) * 0.5;
        return moved(&moved(&v, 0.0, 0.0, -mid, 0.0), 0.0, 0.0, 0.0, 180.0);
    }
    match u.style {
        Style::Bench => {
            v.push(bx(0.0, h - top, 0.0, w, top, d));
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * (w * 0.5 - 0.14), 0.0, 0.0, 0.06, h - top, d * 0.86), DARK_WOOD));
            }
            v.push(with(bx(0.0, h * 0.35, 0.0, w - 0.3, 0.05, 0.04), DARK_WOOD));
        }
        _ => {
            v.push(with(bx(0.0, 0.0, 0.0, w - 0.1, 0.08, d - 0.16), dark));
            v.push(bx(0.0, 0.08, 0.0, w - 0.06, h - top - 0.08, d - 0.1));
            v.push(with(bx(0.0, h - top, 0.0, w, top, d), dark));
            // Panels on the front.
            let n = ((w / 0.6).round() as u32).max(1);
            for i in 0..n {
                let x = -w * 0.5 + 0.03 + (w - 0.06) * (i as f32 + 0.5) / n as f32;
                v.push(with(bx(x, h * 0.2, d * 0.5 - 0.045, (w - 0.06) / n as f32 - 0.14, h * 0.6, 0.02), lighter(u.finish, 14)));
            }
            if u.style == Style::Bar {
                v.push(with(blk(Tool::Roll, [0.0, 0.16, d * 0.5 + 0.08], [w - 0.1, 0.045, 0.045]), BRASS));
                for s in [-1.0, 0.0, 1.0] {
                    v.push(with(bx(s * (w * 0.5 - 0.2), 0.16, d * 0.5 + 0.02, 0.03, 0.03, 0.14), BRASS));
                }
            }
        }
    }
    v
}

pub(crate) fn chair(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = Vec::new();
    match u.style {
        Style::Stool => {
            let t = 0.04f32.min(h * 0.2);
            v.push(ring(ARC, (0.0, 0.0), w * 0.5, w, 0.0, 360.0, h - t, t));
            legs(&mut v, w * 0.72, w * 0.72, h - t, 0.04, DARK_WOOD);
            v.push(with(ring(ARC, (0.0, 0.0), w * 0.4, 0.025, 0.0, 360.0, h * 0.3, 0.025), DARK_WOOD));
        }
        Style::Armchair => upholstered(&mut v, u, 1),
        _ => {
            let seat = h * 0.5;
            v.push(bx(0.0, seat - 0.04, 0.0, w, 0.04, d));
            let t = 0.04f32.min(w * 0.12);
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * (w - t) * 0.5, 0.0, (d - t) * 0.5, t, seat - 0.04, t), DARK_WOOD));
                v.push(with(bx(s * (w - t) * 0.5, 0.0, -(d - t) * 0.5, t, h, t), DARK_WOOD));
            }
            for i in 0..3 {
                v.push(bx(0.0, seat + (h - seat) * (0.2 + 0.3 * i as f32), -(d - t) * 0.5, w - 2.0 * t, (h - seat) * 0.14, 0.025));
            }
        }
    }
    v
}

fn upholstered(v: &mut Vec<Block>, u: &Unit, seats: u32) {
    let (w, d, h) = (u.w, u.d, u.h);
    let (leg, seat) = (0.08f32.min(h * 0.1), h * 0.5);
    let arm = (w * 0.16).min(0.2);
    let back = d * 0.24;
    legs(v, w - 0.08, d - 0.08, leg, 0.06, DARK_WOOD);
    v.push(bx(0.0, leg, back * 0.5, w - 2.0 * arm, seat - leg - 0.1, d - back));
    v.push(bx(0.0, leg, -(d - back) * 0.5, w, h - leg - 0.06, back));
    v.push(with(blk(Tool::Roll, [0.0, h - 0.14, -(d - back) * 0.5], [w, 0.14, back]), darker(u.finish, 6)));
    for s in [-1.0, 1.0] {
        v.push(bx(s * (w - arm) * 0.5, leg, 0.0, arm, h * 0.62 - leg, d));
    }
    let cw = (w - 2.0 * arm) / seats as f32;
    for i in 0..seats {
        let x = -(w - 2.0 * arm) * 0.5 + cw * (i as f32 + 0.5);
        v.push(with(blk(Tool::Bevel(0.94, 0.94), [x, seat - 0.1, back * 0.5], [cw - 0.015, 0.14, d - back]), lighter(u.finish, 14)));
    }
}

pub(crate) fn sofa(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = Vec::new();
    if u.style == Style::Pew {
        let seat = h * 0.47;
        v.push(bx(0.0, seat - 0.04, 0.04, w - 0.1, 0.04, d - 0.12));
        v.push(bx(0.0, seat * 0.4, -d * 0.5 + 0.05, w - 0.1, h - seat * 0.4, 0.04));
        for s in [-1.0, 1.0] {
            v.push(with(bx(s * (w - 0.05) * 0.5, 0.0, 0.0, 0.05, h * 0.68, d), darker(u.finish, 18)));
            v.push(with(bx(s * (w - 0.05) * 0.5, h * 0.6, -d * 0.35, 0.05, h * 0.4, d * 0.3), darker(u.finish, 18)));
        }
    } else {
        upholstered(&mut v, u, ((w / 0.75).round() as u32).clamp(1, 6));
    }
    v
}

pub(crate) fn bed(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let seat = (h * 0.5).min(0.55);
    let sheet = Finish { kind: FinishKind::Fabric, color: [232, 228, 218] };
    let quilt = Finish { kind: FinishKind::Fabric, color: [112, 84, 104] };
    let mut v = Vec::new();
    legs(&mut v, w - 0.06, d - 0.18, seat * 0.5, 0.08, DARK_WOOD);
    v.push(bx(0.0, seat * 0.4, 0.0, w, seat * 0.2, d));
    v.push(bx(0.0, 0.0, -d * 0.5 + 0.03, w, h, 0.06));
    v.push(bx(0.0, 0.0, d * 0.5 - 0.03, w, seat * 1.15, 0.06));
    v.push(with(bx(0.0, seat * 0.6, 0.0, w - 0.06, seat * 0.35, d - 0.14), sheet));
    v.push(with(bx(0.0, seat * 0.62, d * 0.12, w - 0.02, seat * 0.38, d * 0.68), quilt));
    for s in [-1.0, 1.0] {
        v.push(with(blk(Tool::Bevel(0.8, 0.7), [s * w * 0.24, seat * 0.95, -d * 0.5 + 0.28], [w * 0.4, 0.12, 0.34]), sheet));
    }
    v
}

pub(crate) fn shelves(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let t = 0.03;
    let mut v = vec![bx(0.0, 0.0, -d * 0.5 + 0.01, w, h, 0.02)];
    for s in [-1.0, 1.0] {
        v.push(bx(s * (w - t) * 0.5, 0.0, 0.0, t, h, d));
    }
    let n = ((h / 0.36).round() as u32).max(2);
    let colours = [[132, 52, 48], [54, 82, 112], [96, 108, 66], [150, 122, 70], [84, 60, 92], [60, 60, 64]];
    for i in 0..=n {
        let y = (h - t) * i as f32 / n as f32;
        v.push(bx(0.0, y, 0.0, w - 2.0 * t, t, d));
        if i < n {
            // Rows of books, with gaps.
            let room = (h - t) / n as f32 - t;
            let mut x = -w * 0.5 + t + 0.01;
            let mut k = 0;
            while x < w * 0.5 - t - 0.12 && k < 14 {
                let s = i * 20 + k;
                let bw = 0.09 + 0.12 * rnd(u.seed, s);
                if x + bw > w * 0.5 - t {
                    break;
                }
                if rnd(u.seed, s + 500) > 0.18 {
                    let f = Finish { kind: FinishKind::Fabric, color: colours[(rnd(u.seed, s + 900) * 6.0) as usize % 6] };
                    v.push(with(bx(x + bw * 0.5, y + t, -d * 0.06, bw * 0.96, room * (0.62 + 0.28 * rnd(u.seed, s + 300)), d * 0.66), f));
                }
                x += bw;
                k += 1;
            }
        }
    }
    v
}

pub(crate) fn cabinet(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let base = 0.08f32.min(h * 0.1);
    let t = 0.02;
    let mut v = vec![with(bx(0.0, 0.0, 0.0, w - 0.06, base, d - 0.06), DARK_WOOD), bx(0.0, base, -t * 0.5, w, h - base - 0.03, d - t), bx(0.0, h - 0.03, 0.0, w + 0.04, 0.03, d + 0.04)];
    // Two doors that open.
    let lw = w * 0.5 - 0.02;
    for s in [-1.0f32, 1.0] {
        let x = s * w * 0.25;
        let z = d * 0.5 - t * 0.5;
        let label = if s < 0.0 { "Left door" } else { "Right door" };
        let swing = |pivot| Some(Swing::new(s as i8, 0.0, label, pivot));
        let mut door = with(bx(x, base + 0.02, z, lw, h - base - 0.07, t), lighter(u.finish, 12));
        door.swing = swing(None);
        v.push(door);
        let du = -s * (lw * 0.5 - 0.06);
        let mut knob = with(bx(x + du, h * 0.5, z + 0.02, 0.03, 0.08, 0.03), BRASS);
        knob.swing = swing(Some([s * lw * 0.5 - du, 0.0, -0.02]));
        v.push(knob);
    }
    v
}

pub(crate) fn barrel(u: &Unit) -> Vec<Block> {
    let (w, h) = (u.w, u.h);
    let k = 0.82;
    let mut v = vec![blk(Tool::Taper(1.0 / k), [0.0; 3], [w, h * 0.5, w]), blk(Tool::Taper(k), [0.0, h * 0.5, 0.0], [w, h * 0.5, w])];
    for (y, s) in [(0.06, 0.89), (0.3, 0.98), (0.64, 0.98), (0.88, 0.89)] {
        v.push(with(blk(Tool::Cylinder, [0.0, h * y, 0.0], [w * s, h * 0.06, w * s]), IRON));
    }
    v.push(with(blk(Tool::Cylinder, [0.0, h - 0.008, 0.0], [w * 0.74, 0.012, w * 0.74]), darker(u.finish, 24)));
    v
}

pub(crate) fn chest(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let body = h * 0.62;
    let mut v = vec![bx(0.0, 0.0, 0.0, w, body, d)];
    for s in [-1.0, 0.0, 1.0] {
        v.push(with(bx(s * (w * 0.5 - 0.06), 0.0, 0.0, 0.05, body, d + 0.02), IRON));
    }
    // The lid lifts about its back edge.
    let mut lid = with(blk(Tool::Bevel(0.94, 0.6), [0.0, body, 0.0], [w, h - body, d]), lighter(u.finish, 10));
    lid.swing = Some(Swing::new(0, 0.0, "Lid", None));
    v.push(lid);
    let mut lock = with(bx(0.0, body - 0.1, d * 0.5 + 0.01, 0.1, 0.12, 0.03), BRASS);
    lock.swing = None;
    v.push(lock);
    v
}

// ------------------------------------------------------------------ levels and rails

pub(crate) fn wagon(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let wheel = (h * 0.5).min(0.15);
    let deck = 0.025;
    let mut v = vec![bx(0.0, wheel, 0.0, w, (h - wheel - deck).max(0.03), d), with(bx(0.0, h - deck, 0.0, w, deck, d), darker(u.finish, 18))];
    let n = ((w / 1.2).round() as u32 + 1).max(2);
    for i in 0..n {
        let x = -w * 0.5 + 0.12 + (w - 0.24) * i as f32 / (n - 1) as f32;
        for s in [-1.0, 1.0] {
            v.push(with(blk(Tool::Roll, [x, 0.0, s * (d * 0.5 - 0.12)], [0.05, wheel, wheel]), IRON));
        }
    }
    v
}

/// A deck on legs.
pub(crate) fn legged_deck(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let deck = 0.1f32.min(h * 0.4);
    let steel = Finish { kind: FinishKind::Steel, color: [150, 154, 160] };
    let mut v = vec![with(bx(0.0, h - deck, 0.0, w, deck - 0.02, d), steel), bx(0.0, h - 0.02, 0.0, w - 0.02, 0.02, d - 0.02)];
    let n = ((w / 1.3).round() as u32 + 1).max(2);
    for i in 0..n {
        let x = -w * 0.5 + 0.06 + (w - 0.12) * i as f32 / (n - 1) as f32;
        for s in [-1.0, 1.0] {
            v.push(with(blk(Tool::Cylinder, [x, 0.0, s * (d * 0.5 - 0.06)], [0.05, h - deck, 0.05]), steel));
        }
    }
    v
}

/// A rail `w` long and `h` high, along the front of wherever it's put.
pub(crate) fn rail_blocks(w: f32, h: f32, style: Style, f: Finish) -> Vec<Block> {
    let mut v = Vec::new();
    if style == Style::Handrail {
        let t = 0.045;
        v.push(with(blk(Tool::Roll, [0.0, h - t, 0.0], [w, t, t]), f));
        v.push(with(blk(Tool::Roll, [0.0, h * 0.5, 0.0], [w, t * 0.8, t * 0.8]), f));
        let n = ((w / 1.2).round() as u32 + 1).max(2);
        for i in 0..n {
            let x = -w * 0.5 + t * 0.5 + (w - t) * i as f32 / (n - 1) as f32;
            v.push(with(blk(Tool::Cylinder, [x, 0.0, 0.0], [t, h - t * 0.5, t]), f));
        }
    } else {
        let t = 0.08;
        v.push(with(bx(0.0, h - 0.07, 0.0, w, 0.07, t + 0.02), f));
        v.push(with(bx(0.0, 0.06, 0.0, w, 0.06, t), f));
        for s in [-1.0, 1.0] {
            v.push(with(bx(s * (w - 0.12) * 0.5, 0.0, 0.0, 0.12, h + 0.06, 0.12), f));
        }
        let room = w - 0.24;
        let n = ((room / 0.16).round() as u32).max(1);
        for i in 0..n {
            let x = -room * 0.5 + room * (i as f32 + 0.5) / n as f32;
            let bh = h - 0.19;
            v.push(with(blk(Tool::Taper(0.55), [x, 0.12 + bh * 0.4, 0.0], [0.07, bh * 0.6, 0.07]), f));
            v.push(with(blk(Tool::Taper(1.6), [x, 0.12, 0.0], [0.07, bh * 0.4, 0.07]), f));
        }
    }
    v
}

pub(crate) fn rail(u: &Unit) -> Vec<Block> {
    if u.style == Style::Parapet {
        return vec![bx(0.0, 0.0, 0.0, u.w, u.h - 0.1, u.d * 0.8), with(bx(0.0, u.h - 0.1, 0.0, u.w + 0.04, 0.1, u.d), lighter(u.finish, 14))];
    }
    rail_blocks(u.w, u.h, u.style, u.finish)
}

pub(crate) fn balcony(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let deck = 0.16f32.min(h * 0.2);
    let mut v = vec![bx(0.0, h - deck, 0.0, w, deck, d), with(bx(0.0, h - deck - 0.02, d * 0.5 - 0.01, w + 0.04, deck + 0.04, 0.04), TRIM)];
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        v.push(with(bx(sx * (w * 0.5 - 0.08), 0.0, sz * (d * 0.5 - 0.08), 0.12, h - deck, 0.12), DARK_WOOD));
    }
    let wood = DARK_WOOD;
    v.extend(moved(&rail_blocks(w, 0.95, Style::Plain, wood), 0.0, h, d * 0.5 - 0.07, 0.0));
    for s in [-1.0, 1.0] {
        v.extend(moved(&rail_blocks((d - 0.14).max(0.3), 0.95, Style::Plain, wood), s * (w * 0.5 - 0.07), h, 0.0, 90.0));
    }
    v
}

/// Handrails up both sides of a straight flight.
pub(crate) fn stair_rails(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = Vec::new();
    let n = u.treads.max(1);
    let rise = h / n as f32;
    let up = 0.86;
    for s in [-1.0, 1.0] {
        let x = s * (w * 0.5 - 0.04);
        let mut r = blk(Tool::Slant(0.06 / (h - rise + 0.06)), [x, rise + up, 0.0], [0.06, h - rise + 0.06, d]);
        r.finish = Some(DARK_WOOD);
        v.push(r);
        for i in 0..n {
            let k = (i as f32 + 0.5) / n as f32;
            v.push(with(blk(Tool::Cylinder, [x, rise * (i + 1) as f32, d * (0.5 - k)], [0.03, (rise + up + (h - rise) * k + 0.02 - rise * (i + 1) as f32).max(0.1), 0.03]), IRON));
        }
        v.push(with(bx(x, 0.0, d * 0.5 - 0.05, 0.09, rise + up + 0.16, 0.09), DARK_WOOD));
        v.push(with(bx(x, h, -d * 0.5 + 0.05, 0.09, up + 0.16, 0.09), DARK_WOOD));
    }
    v
}

/// A grand piano `u.w` long (keyboard to tail) and `u.d` wide, keys stage right and the straight
/// side upstage so the lid opens to the audience. The lid stands open as far as `u.swing_deg`
/// (below 0 = full stick, 38°; half stick is 15°; 0 is closed), with a music desk, three pedals
/// on a lyre, three legs, and a bench at the keys if `u.bench`.
pub(crate) fn grand_piano(u: &Unit) -> Vec<Block> {
    let (len, w) = (u.w.max(1.0), u.d.max(0.9));
    let case_f = u.finish;
    let inside = Finish { kind: FinishKind::Wood, color: [150, 104, 44] };
    let ivory = Finish { kind: FinishKind::Painted, color: [240, 238, 230] };
    let ebony = Finish { kind: FinishKind::Painted, color: [22, 22, 24] };
    let brass = Finish { kind: FinishKind::Metal, color: [196, 160, 84] };
    let lid_deg = if u.swing_deg < 0.0 { 38.0 } else { u.swing_deg.min(45.0) };
    let (leg, case, top) = (0.62, 0.3, 0.92);
    let z0 = -w * 0.5;
    let keybed = 0.32;
    // How deep the case is from the keys (t = 0) to the tail (t = 1): straight upstage, curved
    // round to the tail on the audience side.
    let deep = |t: f32| if t < 0.35 { w } else { w * (1.0 - 0.55 * ((t - 0.35) / 0.65).powf(1.5)) };
    let body = len - keybed;
    let x_keys = -len * 0.5;
    let mut v = Vec::new();
    let n = 16;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = x_keys + keybed + body * t;
        let sl = body / n as f32 + 0.002;
        let d = deep(t);
        v.push(with(bx(x, leg, z0 + d * 0.5, sl, case, d), case_f));
        v.push(with(bx(x, leg + case - 0.02, z0 + d * 0.5, sl, 0.015, (d - 0.08).max(0.05)), inside));
        // The lid, hinged along the straight side upstage.
        let mut l = with(bx(x, top - 0.005, z0 + d * 0.5, sl, 0.025, d + 0.02), case_f);
        l.swing = Some(Swing { max_deg: 45.0, ..Swing::new(0, lid_deg, "Lid", Some([0.0, 0.0, -(d + 0.02) * 0.5])) });
        v.push(l);
    }
    // The keyboard and its cheeks, facing stage right.
    v.push(with(bx(x_keys + keybed * 0.5, leg, 0.0, keybed, 0.12, w), case_f));
    for s in [-1.0, 1.0] {
        v.push(with(bx(x_keys + keybed * 0.5, leg, s * (w * 0.5 - 0.04), keybed, 0.22, 0.08), case_f));
    }
    let kw = w - 0.2;
    v.push(with(bx(x_keys + 0.09, leg + 0.12, 0.0, 0.15, 0.022, kw), ivory));
    let black = 36;
    for i in 0..black {
        let z = -kw * 0.5 + kw * (i as f32 + 0.5) / black as f32;
        // Two, then three, in each octave.
        if matches!(i % 7, 2 | 6) {
            continue;
        }
        v.push(with(bx(x_keys + 0.12, leg + 0.142, z, 0.09, 0.014, kw / black as f32 * 0.55), ebony));
    }
    // Fallboard open, and the music desk.
    v.push(with(bx(x_keys + keybed - 0.04, leg + 0.12, 0.0, 0.02, 0.1, kw), case_f));
    let mut desk = with(bx(x_keys + keybed + 0.06, top, 0.0, 0.025, 0.24, w * 0.45), case_f);
    desk.rot = 0.0;
    v.push(desk);
    // Three legs, and the pedals on their lyre.
    for (x, z) in [(x_keys + 0.2, w * 0.5 - 0.12), (x_keys + 0.2, -w * 0.5 + 0.12), (len * 0.5 - 0.3, z0 + 0.25)] {
        v.push(with(blk(Tool::Taper(1.5), [x, 0.0, z], [0.14, leg, 0.14]), case_f));
    }
    v.push(with(bx(x_keys + 0.24, 0.05, 0.0, 0.05, leg - 0.05, 0.18), case_f));
    v.push(with(bx(x_keys + 0.2, 0.02, 0.0, 0.06, 0.03, 0.3), case_f));
    for z in [-0.08, 0.0, 0.08] {
        v.push(with(bx(x_keys + 0.14, 0.06, z, 0.13, 0.015, 0.03), brass));
    }
    if u.bench {
        // A bench at the keys, the player facing stage left.
        let bxp = x_keys - 0.42;
        v.push(with(bx(bxp, 0.42, 0.0, 0.38, 0.07, 0.78), case_f));
        v.push(with(bx(bxp, 0.49, 0.0, 0.34, 0.03, 0.72), Finish { kind: FinishKind::Fabric, color: [40, 30, 30] }));
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            v.push(with(blk(Tool::Taper(0.8), [bxp + sx * 0.15, 0.0, sz * 0.34], [0.05, 0.42, 0.05]), case_f));
        }
    }
    v
}
