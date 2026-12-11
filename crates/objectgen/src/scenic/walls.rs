// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Flats, walls, fences and screens.

use super::*;

const PLASTER: Finish = fin(FinishKind::Plaster, [224, 216, 200]);

/// Rows of rough stones up to the height `top(t)` at `t` = 0..1 along the wall.
fn courses(v: &mut V, w: f32, d: f32, f: Finish, top: &dyn Fn(f32) -> f32, max: f32) {
    let rows = fits(max, 0.26, 2, 24);
    let hh = max / rows as f32;
    for r in 0..rows {
        let n = fits(w, 0.5, 2, 30);
        let bw = w / n as f32;
        let shift = if r % 2 == 0 { 0.0 } else { bw * 0.5 };
        for i in 0..=n {
            let (a, b) = ((i as f32 * bw - shift).max(0.0), ((i + 1) as f32 * bw - shift).min(w));
            let mid = (a + b) * 0.5;
            if b - a < 0.02 || hh * (r as f32 + 0.6) > top(mid / w) {
                continue;
            }
            let k = rnd(31, (r * 64 + i) as u32);
            v.push(with(bx(mid - w * 0.5, hh * r as f32, 0.0, b - a - 0.012, hh - 0.012, d * (0.9 + 0.1 * k)), darker(f, (k * 34.0) as u8)));
        }
    }
    // Mortar, so there are no gaps to see through.
    let n = 24;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let y = (top(t).min(max) - 0.13).max(0.02);
        v.push(with(bx((t - 0.5) * w, 0.0, 0.0, w / n as f32, y, d * 0.8), darker(f, 50)));
    }
}
/// Uprights with a gap between them, pointed if asked.
fn pales(v: &mut V, w: f32, h: f32, each: f32, gap: f32, t: f32) {
    for x in across(fits(w, each + gap, 2, 80), (w - each).max(0.0)) {
        let th = (each * 0.7).min(h * 0.3);
        v.push(bx(x, 0.0, 0.0, each, h - th, t));
        v.push(blk(Tool::Gable, [x, h - th, 0.0], [each, th, t]));
    }
}
/// Make everything in a leaf `w` wide, centred on 0, swing about its edge.
pub(super) fn swing_all(k: &mut V, w: f32, side: i8, label: &str) {
    for b in k.iter_mut() {
        // The hinge line, seen from the block itself.
        let (x, z) = turn(side as f32 * w * 0.5 - b.at[0], -b.at[2], -b.rot);
        b.swing = Some(Swing { side, open_deg: 0.0, label: label.into(), pivot: Some([x, 0.0, z]) });
    }
}

pub(super) fn build(v: &mut V, u: &Unit) -> bool {
    let (w, d, h) = (u.w, u.d, u.h);
    match u.feature.as_str() {
        "door flat" => wall_at(v, 0.0, w, h, d, &[hole(OpeningKind::Door, 0.0, 0.0, 0.85f32.min(w * 0.7), 2.05f32.min(h * 0.86))]),
        "window flat" => wall_at(v, 0.0, w, h, d, &[hole(OpeningKind::Window, 0.0, h * 0.35, w * 0.55, h * 0.45)]),
        "arch flat" => wall_at(v, 0.0, w, h, d, &[arched(hole(OpeningKind::Doorway, 0.0, 0.0, w * 0.66, h * 0.86))]),
        "corner wall" => {
            v.push(bx(0.0, 0.0, -d * 0.5 + 0.04, w, h, 0.08));
            v.push(bx(-w * 0.5 + 0.04, 0.0, 0.04, 0.08, h, (d - 0.08).max(0.02)));
        }
        "jogged wall" => {
            let n = 4;
            let each = w / n as f32;
            for i in 0..n {
                let z = if i % 2 == 0 { -1.0 } else { 1.0 } * (d * 0.5 - 0.04);
                v.push(bx((i as f32 + 0.5) * each - w * 0.5, 0.0, z, each, h, 0.08));
                if i > 0 {
                    v.push(bx(i as f32 * each - w * 0.5, 0.0, 0.0, 0.08, h, d));
                }
            }
        }
        "folding screen" => {
            let n = 4;
            let each = w / n as f32;
            let a = (d / each).min(0.8).asin().to_degrees().max(8.0);
            let len = each / a.to_radians().cos();
            for i in 0..n {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                let edge = |x: f32, y: f32, ww: f32, hh: f32| with(bx(x, y, 0.0, ww, hh, 0.05), DARK_WOOD);
                let k = [bx(0.0, 0.08, 0.0, len - 0.04, h - 0.12, 0.02), edge(0.0, h - 0.06, len, 0.06), edge(0.0, 0.06, len, 0.06), edge(-len * 0.5 + 0.02, 0.0, 0.04, h), edge(len * 0.5 - 0.02, 0.0, 0.04, h)];
                v.extend(moved(&k, (i as f32 + 0.5) * each - w * 0.5, 0.0, 0.0, s * a));
            }
        }
        "periaktos" => {
            // A three-sided turning piece, a different picture on each face.
            let out = w * 0.2887;
            for (i, f) in [u.finish, fin(FinishKind::Canvas, [120, 160, 200]), fin(FinishKind::Canvas, [98, 134, 84])].into_iter().enumerate() {
                v.extend(moved(&[with(bx(0.0, 0.08, out - 0.02, w, h - 0.08, 0.04), f)], 0.0, 0.0, 0.0, i as f32 * 120.0));
            }
            v.push(with(cyl(0.0, 0.0, 0.0, w * 0.5, 0.08), DARK));
        }
        "ground row" => {
            let n = 90;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let y = h * (0.55 + 0.28 * (t * 7.0).sin() + 0.16 * (t * 17.0 + 1.0).sin()).clamp(0.12, 1.0);
                v.push(bx((t - 0.5) * w, 0.0, 0.0, w / n as f32 + 0.002, y, d));
            }
        }
        "half wall" => {
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.94, d));
            v.push(with(bx(0.0, h * 0.94, 0.0, w + 0.06, h * 0.06, d + 0.06), TRIM));
        }
        "drystone wall" => courses(v, w, d, u.finish, &|_| h + 1.0, h),
        "ruined wall" => {
            courses(v, w, d, u.finish, &|t| h * (0.35 + 0.65 * (1.0 - t).powf(0.7) * (0.8 + 0.2 * (t * 23.0).sin())), h);
            v.extend(moved(&super::arches::rubble(w * 0.6, d * 3.0, 6, 0.35), w * 0.15, 0.0, d, 0.0));
        }
        "castle wall" => {
            let top = (h * 0.18).min(0.7);
            courses(v, w, d, u.finish, &|_| h, h - top);
            let n = fits(w, top * 2.0, 2, 24);
            let each = w / (2 * n - 1) as f32;
            for x in across(n, w - each) {
                v.push(bx(x, h - top, 0.0, each, top, d));
            }
        }
        "tudor wall" => {
            v.push(with(bx(0.0, 0.0, 0.0, w, h, d * 0.7), PLASTER));
            let t = (w.min(h) * 0.06).clamp(0.03, 0.2);
            for y in [0.0, h * 0.5 - t * 0.5, h - t] {
                v.push(with(bx(0.0, y, 0.0, w, t, d), DARK_WOOD));
            }
            let xs: Vec<f32> = across(fits(w, 0.9, 3, 14), w - t).collect();
            for x in &xs {
                v.push(with(bx(*x, 0.0, 0.0, t, h, d), DARK_WOOD));
            }
            for (i, p) in xs.windows(2).enumerate() {
                let y = if i % 2 == 0 { 0.0 } else { h - t };
                v.push(with(bar(p[0], y, p[1], h * 0.5, 0.0, t, d * 0.95), DARK_WOOD));
            }
        }
        "library wall" => {
            v.push(bx(0.0, 0.0, 0.0, w, h, d));
            let n = fits(w, 0.8, 1, 16);
            let each = w / n as f32;
            for i in 0..n {
                let x = (i as f32 + 0.5) * each - w * 0.5;
                for (y, hh) in [(0.08, 0.26), (0.4, 0.5)] {
                    v.push(with(bx(x, h * y, d * 0.5, each * 0.8, h * hh, 0.02), darker(u.finish, 24)));
                    v.push(with(bx(x, h * (y + 0.03), d * 0.5 + 0.01, each * 0.66, h * (hh - 0.06), 0.03), lighter(u.finish, 10)));
                }
            }
            for (y, hh) in [(0.0, 0.05), (0.36, 0.025), (0.96, 0.04)] {
                v.push(with(bx(0.0, h * y, 0.0, w + 0.01, h * hh, d + 0.08), darker(u.finish, 14)));
            }
        }
        "stud wall" => {
            let t = 0.06;
            for y in [0.0, h * 0.5, h - t] {
                v.push(bx(0.0, y, 0.0, w, t, d));
            }
            for x in across(fits(w, 0.6, 2, 30), w - t) {
                v.push(bx(x, 0.0, 0.0, t, h, d));
            }
        }
        "shoji screen" => {
            let mut paper = with(bx(0.0, 0.0, 0.0, w, h, 0.012), CREAM);
            paper.opacity = 0.75;
            v.push(paper);
            let t = 0.05;
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w - t) * 0.5, 0.0, 0.0, t, h, d));
            }
            for y in [0.0, h - t] {
                v.push(bx(0.0, y, 0.0, w, t, d));
            }
            for x in across(fits(w, 0.35, 3, 24), w - t) {
                v.push(bx(x, 0.0, 0.0, 0.02, h, 0.03));
            }
            let m = fits(h, 0.35, 3, 12);
            for i in 1..m {
                v.push(bx(0.0, h * i as f32 / m as f32, 0.0, w, 0.02, 0.03));
            }
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.16, 0.03));
        }
        "log cabin wall" => {
            let n = fits(h, 0.24, 3, 24);
            let t = h / n as f32;
            for i in 0..n {
                let len = w + if i % 2 == 0 { 0.2 } else { 0.0 };
                v.push(with(blk(Tool::Roll, [0.0, i as f32 * t, 0.0], [len, t, t.max(d)]), darker(u.finish, (rnd(3, i as u32) * 24.0) as u8)));
            }
        }
        "palisade" => {
            let n = fits(w, 0.2, 3, 60);
            let t = (w / n as f32).min(h * 0.4);
            for (i, x) in across(n, w - t).enumerate() {
                let hh = h * (0.92 + 0.08 * rnd(8, i as u32));
                let f = darker(u.finish, (rnd(4, i as u32) * 26.0) as u8);
                v.push(with(cyl(x, 0.0, 0.0, t, hh - t), f));
                v.push(with(blk(Tool::Cone, [x, hh - t, 0.0], [t, t, t]), f));
            }
            for y in [0.25, 0.7] {
                v.push(with(bx(0.0, h * y, t * 0.5, w, 0.08, 0.05), DARK_WOOD));
            }
        }
        "picket fence" => {
            pales(v, w, h, 0.09, 0.07, 0.025);
            for y in [0.22, 0.7] {
                v.push(bx(0.0, h * y, -0.04, w, 0.07, 0.04));
            }
        }
        "farm fence" => {
            for x in across(fits(w, 1.8, 2, 20), w - 0.12) {
                v.push(bx(x, 0.0, 0.0, 0.12, h, 0.12));
            }
            for y in [0.25, 0.53, 0.8] {
                v.push(bx(0.0, h * y, 0.07, w, 0.11, 0.04));
            }
        }
        "iron fence" => {
            for x in across(fits(w, 0.14, 3, 90), w - 0.04) {
                v.push(cyl(x, 0.0, 0.0, 0.025, h * 0.92));
                v.push(blk(Tool::Cone, [x, h * 0.92, 0.0], [0.05, h * 0.08, 0.05]));
            }
            for y in [0.12, 0.82] {
                v.push(bx(0.0, h * y, 0.0, w, 0.04, 0.03));
            }
        }
        "chain link fence" => {
            let mut m = bx(0.0, 0.0, 0.0, w, h, 0.006);
            m.opacity = 0.16;
            v.push(m);
            let n = fits(w, 0.35, 3, 40);
            let each = w / n as f32;
            let rows = fits(h, each, 1, 12);
            for i in 0..n {
                let x = -w * 0.5 + each * i as f32;
                for r in 0..rows {
                    let (y0, y1) = (h * r as f32 / rows as f32, h * (r + 1) as f32 / rows as f32 - 0.012);
                    v.push(bar(x, y0, x + each, y1, 0.0, 0.012, 0.01));
                    v.push(bar(x, y1, x + each, y0, 0.0, 0.012, 0.01));
                }
            }
            for x in across(fits(w, 2.0, 2, 14), w - 0.06) {
                v.push(cyl(x, 0.0, 0.0, 0.06, h + 0.06));
            }
            v.push(blk(Tool::Roll, [0.0, h, 0.0], [w, 0.05, 0.05]));
        }
        "trellis" => {
            let t = 0.025;
            for x in across(fits(w, 0.22, 2, 40), w - t) {
                v.push(bx(x, 0.0, 0.0, t, h, t));
            }
            let m = fits(h, 0.22, 2, 30);
            for i in 0..m {
                v.push(bx(0.0, (h - t) * i as f32 / (m - 1) as f32, t, w, t, t));
            }
        }
        "garden gate" => {
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.06);
                v.push(bx(x, 0.0, 0.0, 0.12, h, 0.12));
                v.push(blk(Tool::Hip(0.0), [x, h, 0.0], [0.16, 0.1, 0.16]));
            }
            let lw = (w - 0.28).max(0.1);
            let mut k = V::new();
            pales(&mut k, lw, h * 0.86, 0.09, 0.05, 0.03);
            for y in [0.15, 0.6] {
                k.push(bx(0.0, h * y, -0.03, lw, 0.08, 0.03));
            }
            swing_all(&mut k, lw, -1, "Gate");
            v.extend(moved(&k, 0.0, 0.05, 0.0, 0.0));
        }
        "iron gates" => {
            let dd = d.max(0.3);
            for s in [-1.0, 1.0] {
                let x = s * (w * 0.5 - 0.2);
                v.push(with(bx(x, 0.0, 0.0, 0.4, h * 0.88, dd), STONE));
                v.push(with(bx(x, h * 0.88, 0.0, 0.5, 0.1, dd + 0.1), lighter(STONE, 16)));
                v.push(with(ball(x, h * 0.88 + 0.1, 0.0, 0.32), lighter(STONE, 16)));
            }
            let lw = ((w - 0.84) * 0.5).max(0.2);
            for s in [-1.0f32, 1.0] {
                let mut k = V::new();
                let n = fits(lw, 0.13, 3, 24);
                for (i, x) in across(n, lw - 0.03).enumerate() {
                    let t = i as f32 / (n - 1) as f32;
                    // Taller towards the middle.
                    let up = if s < 0.0 { t } else { 1.0 - t };
                    let hh = h * (0.72 + 0.22 * up * up);
                    k.push(cyl(x, 0.05, 0.0, 0.025, hh));
                    k.push(with(blk(Tool::Cone, [x, hh + 0.05, 0.0], [0.06, 0.12, 0.06]), GOLD));
                }
                for y in [0.1, 0.4, 0.66] {
                    k.push(bx(0.0, h * y, 0.0, lw, 0.04, 0.03));
                }
                swing_all(&mut k, lw, s as i8, if s < 0.0 { "Left gate" } else { "Right gate" });
                v.extend(moved(&k, s * (lw + 0.02) * 0.5, 0.0, 0.0, 0.0));
            }
        }
        "beamed ceiling" => {
            v.push(bx(0.0, h - 0.06, 0.0, w, 0.06, d));
            for z in across(fits(d, 0.9, 2, 14), d - 0.16) {
                v.push(with(bx(0.0, h - 0.22, z, w, 0.16, 0.16), DARK_WOOD));
            }
            for s in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    v.push(with(bx(s * (w * 0.5 - 0.06), 0.0, z * (d * 0.5 - 0.06), 0.12, h - 0.06, 0.12), DARK_WOOD));
                }
            }
        }
        _ => return false,
    }
    true
}
