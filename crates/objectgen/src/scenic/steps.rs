// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Stairs, ladders, levels and bridges.

use super::*;
use crate::curves::{curved_rail, ring};
use crate::furniture::{rail_blocks, stair_rails};
use crate::kinds::{Base, Style};

const ARC: Tool = Tool::Arc(0.0, 0.0);

/// A straight flight rising to the back, solid down to `under` below its foot.
fn flight(w: f32, h: f32, n: u32, d: f32, under: f32) -> V {
    let n = n.max(1);
    let mut v = vec![blk(Tool::Stairs(n.min(60) as u8), [0.0; 3], [w, h, d])];
    if under > 0.0 {
        v.push(bx(0.0, -under, 0.0, w, under, d));
    }
    let mut u = Unit::new(Base::Stairs);
    (u.w, u.d, u.h, u.treads) = (w, d, h, n);
    v.extend(stair_rails(&u));
    v
}
fn guard(w: f32, iron: bool) -> V {
    rail_blocks(w.max(0.2), 0.95, if iron { Style::Handrail } else { Style::Plain }, if iron { IRON } else { DARK_WOOD })
}
/// A deck on legs with its top at `h`.
fn deck(w: f32, h: f32, d: f32) -> V {
    let t = 0.12f32.min(h * 0.4);
    let mut v = vec![bx(0.0, h - t, 0.0, w, t, d)];
    for x in across(fits(w, 2.0, 2, 8), (w - 0.12).max(0.0)) {
        for s in [-1.0, 1.0] {
            v.push(with(bx(x, 0.0, s * (d * 0.5 - 0.06), 0.1, h - t, 0.1), DARK_WOOD));
        }
    }
    v
}

pub(super) fn build(v: &mut V, u: &Unit) -> bool {
    let (w, d, h) = (u.w, u.d, u.h);
    let n = treads(u).max(2);
    let (lo, hi) = (n.div_ceil(2), (n / 2).max(1));
    // Height of the half landing, and of the flight above it.
    let hl = h * lo as f32 / (lo + hi) as f32;
    let hu = h - hl;
    let fw = (w.min(d) * 0.42).clamp(0.25, 1.4).min(w * 0.6).min(d * 0.6);
    let (go, rise) = (d / n as f32, h / n as f32);
    match u.feature.as_str() {
        "l shaped stairs" => {
            let (x, z) = (-(w - fw) * 0.5, -(d - fw) * 0.5);
            v.extend(moved(&flight(fw, hl, lo, d - fw, 0.0), x, 0.0, fw * 0.5, 0.0));
            v.push(bx(x, 0.0, z, fw, hl, fw));
            v.extend(moved(&flight(fw, hu, hi, w - fw, hl), fw * 0.5, hl, z, -90.0));
        }
        "switchback stairs" => {
            let fw = w * 0.47;
            let ld = (d * 0.3).max(0.1);
            v.push(bx(0.0, 0.0, -(d - ld) * 0.5, w, hl, ld));
            v.extend(moved(&guard(w, false), 0.0, hl, -d * 0.5 + 0.05, 0.0));
            v.extend(moved(&flight(fw, hl, lo, d - ld, 0.0), -(w - fw) * 0.5, 0.0, ld * 0.5, 0.0));
            v.extend(moved(&flight(fw, hu, hi, d - ld, hl), (w - fw) * 0.5, hl, ld * 0.5, 180.0));
        }
        "t shaped stairs" => {
            let (cw, ld) = (w * 0.34, d * 0.4);
            let (side, z) = ((w - cw) * 0.5, -(d - ld) * 0.5);
            v.extend(moved(&flight(cw, hl, lo, d - ld, 0.0), 0.0, 0.0, ld * 0.5, 0.0));
            v.push(bx(0.0, 0.0, z, cw, hl, ld));
            for s in [-1.0, 1.0] {
                v.extend(moved(&flight(ld, hu, hi, side, hl), s * (cw + side) * 0.5, hl, z, -90.0 * s));
            }
        }
        "double stairs" => {
            let (cw, run) = (w * 0.26, w * 0.37);
            v.push(bx(0.0, 0.0, 0.0, cw, h, d));
            v.extend(moved(&guard(cw, false), 0.0, h, d * 0.5 - 0.06, 0.0));
            for s in [-1.0, 1.0] {
                v.extend(moved(&flight(d, h, n, run, 0.0), s * (cw + run) * 0.5, 0.0, 0.0, 90.0 * s));
            }
        }
        "horseshoe stairs" => {
            let (r, thick) = (w * 0.5, w * 0.24);
            let step = 110.0 / n as f32;
            for s in [-1.0f32, 1.0] {
                for i in 0..n {
                    let mid = 140.0 - step * (i as f32 + 0.5);
                    v.push(ring(ARC, (0.0, 0.0), r, thick, s * mid, step * 1.02, 0.0, rise * (i + 1) as f32));
                }
                curved_rail(v, (0.0, 0.0), r, s * 140.0, -s * 110.0, rise, h - rise, n);
            }
            v.push(ring(ARC, (0.0, 0.0), r, thick, 0.0, 60.0, 0.0, h));
            curved_rail(v, (0.0, 0.0), r, -30.0, 60.0, h, 0.001, 6);
        }
        "grand staircase" => {
            let top = w * 0.58;
            let carpet = fin(FinishKind::Fabric, [132, 28, 40]);
            for i in 0..n {
                let k = (1.0 - i as f32 / (n as f32 * 0.5)).max(0.0);
                let (y, z) = (rise * (i + 1) as f32, d * 0.5 - go * (i as f32 + 0.5));
                v.push(bx(0.0, 0.0, z, top + (w - top) * k * k, y, go));
                v.push(with(bx(0.0, y, z, top * 0.5, 0.012, go), carpet));
                v.push(with(bx(0.0, y - rise, z + go * 0.5 + 0.006, top * 0.5, rise, 0.012), darker(carpet, 14)));
            }
            // Balustrades, from a third of the way up.
            let z0 = d * 0.5 - d * 0.3;
            let len = z0 + d * 0.5;
            for s in [-1.0, 1.0] {
                let x = s * (top * 0.5 - 0.08);
                v.push(with(slope(x, h * 0.3 + 0.8, h + 0.8, z0 - len * 0.5, 0.12, 0.1, len), DARK_WOOD));
                for i in 0..n {
                    let k = (i as f32 + 0.5) / n as f32;
                    let foot = h * (0.3 + 0.7 * k);
                    lathe(v, x, z0 - len * k, &[(0.03, foot - 0.1), (0.05, foot + 0.2), (0.025, foot + 0.6), (0.04, foot + 0.82)], Some(TRIM));
                }
                v.push(with(bx(x, 0.0, z0 + 0.02, 0.2, h * 0.3 + 1.1, 0.2), DARK_WOOD));
                v.push(with(ball(x, h * 0.3 + 1.1, z0 + 0.02, 0.22), GOLD));
                v.push(with(bx(x, h, -d * 0.5 + 0.08, 0.16, 1.0, 0.16), DARK_WOOD));
            }
        }
        "winder stairs" => {
            let m = n.max(5) - 3;
            let (a, b) = (m.div_ceil(2), (m / 2).max(1));
            let rise = h / (a + b + 3) as f32;
            v.extend(moved(&flight(fw, rise * a as f32, a, d - fw, 0.0), -(w - fw) * 0.5, 0.0, fw * 0.5, 0.0));
            for i in 0..3 {
                v.push(ring(ARC, (-w * 0.5 + fw, -d * 0.5 + fw), fw, fw, -75.0 + 30.0 * i as f32, 30.5, 0.0, rise * (a + 1 + i) as f32));
            }
            let y = rise * (a + 3) as f32;
            v.extend(moved(&flight(fw, rise * b as f32, b, w - fw, y), fw * 0.5, y, -(d - fw) * 0.5, -90.0));
        }
        "helical stairs" => {
            let (r, arc) = (w * 0.5, 300.0);
            let step = arc / n as f32;
            for i in 0..n {
                let mid = 160.0 - step * (i as f32 + 0.5);
                v.push(ring(ARC, (0.0, 0.0), r, r * 0.55, mid, step * 1.15, rise * (i as f32 + 0.6), rise * 0.4));
            }
            // A curved string and a rail along both edges.
            for rr in [r, r * 0.5] {
                for q in 0..4 {
                    let hh = (h - rise) / 4.0 + 0.2;
                    v.push(ring(Tool::Helix(0.0, 0.0, 0.2 / hh), (0.0, 0.0), rr, 0.05, 160.0 - arc * (q as f32 + 0.5) / 4.0, -arc / 4.0, (h - rise) * q as f32 / 4.0, hh));
                }
                curved_rail(v, (0.0, 0.0), rr, 160.0, -arc, rise, h - rise, n);
            }
        }
        "spiral ramp" => {
            let (r, arc) = (w * 0.5, 360.0);
            for q in 0..8 {
                let hh = h / 8.0 + 0.12;
                v.push(ring(Tool::Helix(0.0, 0.0, 0.12 / hh), (0.0, 0.0), r, r * 0.5, 180.0 - arc * (q as f32 + 0.5) / 8.0, -arc / 8.0, h * q as f32 / 8.0, hh));
            }
            v.push(with(cyl(0.0, 0.0, 0.0, r * 0.9, h + 0.12), darker(u.finish, 24)));
            curved_rail(v, (0.0, 0.0), r, 180.0, -arc, 0.12, h, 20);
        }
        "floating stairs" => {
            for i in 0..n {
                v.push(bx(0.0, rise * (i + 1) as f32 - 0.06, d * 0.5 - go * (i as f32 + 0.5), w, 0.06, go * 1.12));
            }
            v.push(with(slope(0.0, 0.0, (h - 0.3).max(0.05), 0.0, 0.14, 0.22, d), IRON));
        }
        "paddle stairs" => {
            for i in 0..n {
                let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                v.push(bx(s * w * 0.24, rise * (i + 1) as f32 - 0.05, d * 0.5 - go * (i as f32 + 0.5), w * 0.46, 0.05, go * 2.0));
            }
            for s in [-1.0, 1.0] {
                v.push(with(slope(s * w * 0.49, 0.0, h - 0.2, 0.0, 0.05, 0.2, d), DARK_WOOD));
                v.push(with(slope(s * w * 0.49, 0.85, h + 0.65, 0.0, 0.05, 0.06, d), DARK_WOOD));
            }
        }
        "ladder" => {
            for s in [-1.0, 1.0] {
                v.push(slope(s * (w * 0.5 - 0.03), 0.0, h - 0.12, 0.0, 0.05, 0.12, d));
            }
            let m = fits(h, 0.3, 3, 40);
            for i in 1..m {
                let k = i as f32 / m as f32;
                v.push(blk(Tool::Roll, [0.0, (h - 0.12) * k, d * (0.5 - k)], [w - 0.06, 0.045, 0.045]));
            }
        }
        "stepladder" => {
            let m = fits(h, 0.28, 2, 16);
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.03);
                v.push(slope(x, 0.0, h - 0.1, d * 0.25, 0.05, 0.1, d * 0.5));
                v.push(rot(slope(x, 0.0, h - 0.1, -d * 0.25, 0.04, 0.1, d * 0.5), 180.0));
            }
            for i in 1..=m {
                let k = i as f32 / m as f32;
                v.push(bx(0.0, (h - 0.04) * k - 0.02, d * 0.5 * (1.0 - k), w - 0.06, 0.04, 0.12));
            }
        }
        "ships ladder" => {
            let m = fits(h, 0.24, 3, 30);
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.03);
                v.push(slope(x, 0.0, h - 0.2, 0.0, 0.05, 0.2, d));
                v.push(with(slope(x, 0.8, h + 0.6, 0.0, 0.04, 0.06, d), IRON));
                for k in [0.1, 0.5, 0.9] {
                    v.push(with(cyl(x, h * k, d * (0.5 - k), 0.03, 0.8), IRON));
                }
            }
            for i in 1..=m {
                let k = i as f32 / m as f32;
                v.push(bx(0.0, h * k - 0.04, d * (0.5 - k) + 0.05, w - 0.08, 0.04, 0.18));
            }
        }
        "escape stairs" => {
            let ld = (d * 0.3).clamp(0.2, 1.2).min(d * 0.6);
            let run = d - ld;
            let go = run / n as f32;
            let z = -(d - ld) * 0.5;
            for i in 0..n {
                v.push(bx(0.0, rise * (i + 1) as f32 - 0.04, d * 0.5 - go * (i as f32 + 0.5), w - 0.1, 0.04, go));
            }
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.03);
                v.push(with(slope(x, 0.0, h - 0.2, ld * 0.5, 0.05, 0.2, run), DARK_WOOD));
                v.push(with(slope(x, 0.95, h + 0.9, ld * 0.5, 0.04, 0.06, run), IRON));
                v.push(with(cyl(x, 0.0, d * 0.5 - 0.04, 0.04, 1.0), IRON));
                v.extend(moved(&guard(ld, true), x, h, z, 90.0));
            }
            v.extend(moved(&deck(w, h, ld), 0.0, 0.0, z, 0.0));
        }
        "fire escape" => {
            let levels = fits(h, 2.6, 2, 4);
            let each = h / levels as f32;
            for l in 1..=levels {
                let y = each * l as f32;
                v.push(bx(0.0, y - 0.06, 0.0, w, 0.06, d));
                v.extend(moved(&guard(w, true), 0.0, y, d * 0.5 - 0.03, 0.0));
                for s in [-1.0, 1.0] {
                    v.extend(moved(&guard(d, true), s * (w * 0.5 - 0.03), y, 0.0, 90.0));
                }
                let s = if l % 2 == 0 { 1.0 } else { -1.0 };
                let (a, b) = (s * w * 0.4, -s * w * 0.3);
                for z in [d * 0.05, d * 0.4] {
                    v.push(bar(a, y - each, b, y - 0.1, z, 0.12, 0.04));
                }
                for i in 1..10 {
                    let k = i as f32 / 10.0;
                    v.push(bx(a + (b - a) * k, y - each + (each - 0.1) * k, d * 0.22, 0.2, 0.03, d * 0.35));
                }
            }
            for s in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    v.push(bx(s * (w * 0.5 - 0.04), 0.0, z * (d * 0.5 - 0.04), 0.06, h, 0.06));
                }
            }
        }
        "stoop" => {
            let m = ((h / 0.18).round() as u32).max(1);
            let top = d * 0.4;
            let run = d - top;
            let z = -(d - top) * 0.5;
            v.push(bx(0.0, 0.0, z, w, h, top));
            if m > 1 {
                v.push(blk(Tool::Stairs((m - 1).min(40) as u8), [0.0, 0.0, top * 0.5], [w, h * (m - 1) as f32 / m as f32, run]));
            }
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.06);
                v.push(with(slope(x, 0.9, h + 0.85, top * 0.5, 0.04, 0.05, run), IRON));
                v.push(with(cyl(x, 0.0, d * 0.5 - 0.06, 0.06, 1.0), IRON));
                v.push(with(ball(x, 1.0, d * 0.5 - 0.06, 0.1), IRON));
                v.extend(moved(&guard(top, true), x, h, z, 90.0));
            }
        }
        "bleachers" => {
            for i in 0..n {
                let (y, z) = (rise * (i + 1) as f32, d * 0.5 - go * i as f32);
                v.push(bx(0.0, 0.0, z - go * 0.5, w, y, go));
                v.push(with(bx(0.0, y - 0.03, z - 0.03, w + 0.01, 0.04, 0.06), lighter(u.finish, 30)));
            }
        }
        "amphitheatre steps" => {
            // Half rounds, squashed to the depth asked for.
            let k = d / (w * 0.5);
            for i in 0..n {
                let r = w * 0.5 * (1.0 - 0.7 * i as f32 / n as f32);
                let mut b = ring(ARC, (0.0, 0.0), r, r, 180.0, 180.0, 0.0, rise * (i + 1) as f32);
                b.at[2] = b.at[2] * k - d * 0.5;
                b.size[2] *= k;
                v.push(b);
            }
        }
        "ziggurat" => {
            for i in 0..n {
                let k = 1.0 - 0.75 * i as f32 / n as f32;
                v.push(bx(0.0, rise * i as f32, 0.0, w * k, rise, d * k));
            }
            // A stair up the front.
            let z = d * (0.5 + 0.375 / n as f32 - 0.1875) + 0.02;
            v.push(with(blk(Tool::Stairs((n * 3).min(40) as u8), [0.0, 0.0, z], [w * 0.2, h, d * 0.375]), lighter(u.finish, 16)));
        }
        "landing" => {
            v.extend(deck(w, h, d));
            v.extend(moved(&guard(w, false), 0.0, h, -d * 0.5 + 0.06, 0.0));
        }
        "catwalk" => {
            v.extend(deck(w, h, d));
            for s in [-1.0, 1.0] {
                v.extend(moved(&guard(w, true), 0.0, h, s * (d * 0.5 - 0.05), 0.0));
            }
        }
        "mezzanine" => {
            let sw = 0.9f32.min(w * 0.3);
            let dw = w - sw;
            let x = -sw * 0.5;
            v.extend(moved(&deck(dw, h, d), x, 0.0, 0.0, 0.0));
            v.extend(moved(&guard(dw, false), x, h, d * 0.5 - 0.06, 0.0));
            v.extend(moved(&guard(d, false), x - dw * 0.5 + 0.06, h, 0.0, 90.0));
            let m = (h / 0.2).round().max(2.0) as u32;
            let run = d.max(m as f32 * 0.2);
            v.extend(moved(&flight(sw, h, m, run, 0.0), dw * 0.5, 0.0, (run - d) * 0.5, 0.0));
        }
        "footbridge" => {
            let m = 14;
            let up = (h - 1.0).max(h * 0.4);
            let f = |i: usize| up * (i as f32 / m as f32 * std::f32::consts::PI).sin();
            let dark = darker(u.finish, 30);
            for i in 0..m {
                let (xa, xb) = ((i as f32 / m as f32 - 0.5) * w, ((i + 1) as f32 / m as f32 - 0.5) * w);
                v.push(bar(xa, f(i), xb, f(i + 1), 0.0, 0.14, d));
                for s in [-1.0, 1.0] {
                    let z = s * (d * 0.5 - 0.04);
                    v.push(with(bar(xa, f(i) + 0.85, xb, f(i + 1) + 0.85, z, 0.07, 0.07), dark));
                    v.push(with(bx(xa, f(i) + 0.1, z, 0.06, 0.78, 0.06), dark));
                    if i + 1 == m {
                        v.push(with(bx(xb, f(m) + 0.1, z, 0.06, 0.78, 0.06), dark));
                    }
                }
            }
        }
        "drawbridge" => {
            let t = 0.1;
            let m = fits(w, 0.25, 3, 24);
            for x in across(m, w - w / m as f32) {
                v.push(with(bx(x, 0.0, d * 0.06, w / m as f32 - 0.012, t, d * 0.88), DARK_WOOD));
            }
            for z in [-0.2, 0.15, 0.42] {
                v.push(with(bx(0.0, t, z * d, w, 0.03, 0.12), IRON));
            }
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w * 0.5 + 0.2), 0.0, -d * 0.44, 0.4, h, d * 0.12));
                v.push(with(slope(s * w * 0.47, t, h * 0.8, d * 0.02, 0.04, 0.05, d * 0.8), IRON));
            }
            v.push(bx(0.0, h * 0.82, -d * 0.44, w + 0.8, h * 0.18, d * 0.12));
        }
        "gangway" => {
            let up = (h - 0.12).max(0.05);
            v.push(slope(0.0, 0.0, up, 0.0, w, 0.12, d));
            let m = fits(d, 0.4, 2, 40);
            for i in 0..m {
                let k = (i as f32 + 0.5) / m as f32;
                v.push(with(bx(0.0, up * k + 0.1, d * (0.5 - k), w, 0.04, 0.05), DARK_WOOD));
            }
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.04);
                v.push(with(slope(x, 0.9, h + 0.75, 0.0, 0.05, 0.06, d), fin(FinishKind::Wood, [186, 150, 100])));
                for k in [0.02, 0.34, 0.66, 0.98] {
                    v.push(with(cyl(x, up * k, d * (0.5 - k), 0.05, 1.0), IRON));
                }
            }
        }
        "jetty" => {
            let m = fits(w, 0.2, 4, 60);
            for x in across(m, w - w / m as f32) {
                v.push(bx(x, h - 0.06, 0.0, w / m as f32 - 0.015, 0.06, d));
            }
            for x in across(fits(w, 1.4, 2, 10), w - 0.2) {
                for s in [-1.0, 1.0] {
                    v.push(with(cyl(x, 0.0, s * (d * 0.5 - 0.02), 0.18, h + 0.35), DARK_WOOD));
                }
            }
        }
        "newel post" => {
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.25, w));
            lathe(v, 0.0, 0.0, &[(w * 0.4, h * 0.25), (w * 0.25, h * 0.4), (w * 0.4, h * 0.65), (w * 0.3, h * 0.7)], None);
            v.push(bx(0.0, h * 0.7, 0.0, w, h * 0.14, w));
            v.push(with(ball(0.0, h * 0.84, 0.0, h * 0.16), darker(u.finish, 20)));
        }
        _ => return false,
    }
    true
}
