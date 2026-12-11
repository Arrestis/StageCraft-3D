// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Fireplaces, fountains and other things that make a place.

use super::*;
use crate::curves::ring;

const FIRE: Finish = fin(FinishKind::Glass, [255, 140, 40]);
const WATER: Finish = fin(FinishKind::Glass, [110, 170, 200]);
const CRIMSON: Finish = fin(FinishKind::Fabric, [132, 28, 40]);

pub(super) fn build(v: &mut V, u: &Unit) -> bool {
    let (w, d, h) = (u.w, u.d, u.h);
    let r = w * 0.5;
    let light = lighter(u.finish, 18);
    match u.feature.as_str() {
        "fireplace" => {
            let (ow, oh) = (w * 0.5, h * 0.55);
            let side = (w * 0.94 - ow) * 0.5;
            for s in [-1.0, 1.0] {
                let x = s * (ow + side) * 0.5;
                v.push(bx(x, 0.0, -d * 0.1, side, h * 0.88, d * 0.7));
                v.push(with(bx(x, 0.06, d * 0.27, side * 0.6, h * 0.8, 0.06), light));
            }
            v.push(bx(0.0, oh, -d * 0.1, ow, h * 0.88 - oh, d * 0.7));
            v.push(with(bx(0.0, 0.0, -d * 0.42, ow, oh, 0.04), DARK));
            v.push(with(bx(0.0, 0.0, 0.0, w, 0.06, d), darker(u.finish, 30)));
            v.push(with(bx(0.0, h * 0.88, -d * 0.06, w, h * 0.06, d * 0.88), light));
            v.push(with(bx(0.0, h * 0.94, -d * 0.06, w * 1.04, h * 0.06, d * 0.92), light));
            for (x, s) in [(-0.1, 0.8), (0.0, 1.0), (0.1, 0.7)] {
                v.push(glow(with(blk(Tool::Cone, [x * w, 0.14, -d * 0.2], [w * 0.1, oh * 0.5 * s, d * 0.2]), FIRE), 1.0));
            }
            for z in [-0.14, -0.26] {
                v.push(with(blk(Tool::Roll, [0.0, 0.06, z * d], [ow * 0.7, 0.1, 0.1]), DARK_WOOD));
            }
        }
        "mantelpiece" => {
            for s in [-1.0, 1.0] {
                v.push(bx(s * w * 0.42, 0.0, 0.0, w * 0.12, h * 0.8, d * 0.7));
                v.push(bx(s * w * 0.42, 0.0, 0.0, w * 0.15, h * 0.1, d * 0.8));
            }
            v.push(bx(0.0, h * 0.8, 0.0, w * 0.96, h * 0.13, d * 0.75));
            v.push(bx(0.0, h * 0.93, 0.0, w, h * 0.07, d));
        }
        "altar" => {
            v.push(with(bx(0.0, 0.0, 0.0, w, h * 0.1, d), STONE));
            v.push(bx(0.0, h * 0.1, 0.0, w * 0.82, h * 0.8, d * 0.7));
            v.push(with(bx(0.0, h * 0.9, 0.0, w * 0.92, h * 0.1, d * 0.84), light));
            v.push(with(bx(0.0, h, 0.0, w * 0.3, 0.015, d * 0.85), CREAM));
            v.push(with(bx(0.0, h * 0.5, d * 0.43, w * 0.3, h * 0.5, 0.015), CREAM));
            for s in [-1.0, 1.0] {
                v.push(with(cyl(s * w * 0.34, h, 0.0, 0.06, 0.3), CREAM));
                v.push(glow(with(blk(Tool::Cone, [s * w * 0.34, h + 0.3, 0.0], [0.03, 0.08, 0.03]), FIRE), 1.0));
            }
        }
        "pulpit" => {
            let y = h * 0.5;
            lathe(v, 0.0, 0.0, &[(w * 0.28, 0.0), (w * 0.12, h * 0.12), (w * 0.12, h * 0.32), (w * 0.46, y)], None);
            v.push(ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), r, 0.06, 180.0, 270.0, y, h * 0.42));
            v.push(cyl(0.0, y, 0.0, w * 0.96, 0.05));
            v.push(with(ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), w * 0.52, 0.12, 180.0, 270.0, h * 0.92, h * 0.04), DARK_WOOD));
            v.push(with(bx(0.0, h * 0.96, w * 0.45, w * 0.34, 0.05, 0.28), DARK_WOOD));
        }
        "throne" => {
            let s = h * 0.28;
            let back = s * 0.9 + h * 0.5;
            v.push(with(bx(0.0, 0.0, 0.0, w, s * 0.2, d), RED));
            v.push(bx(0.0, s * 0.2, 0.0, w * 0.86, s * 0.7, d * 0.8));
            v.push(with(bx(0.0, s * 0.9, d * 0.04, w * 0.62, s * 0.25, d * 0.7), CRIMSON));
            v.push(bx(0.0, s * 0.9, -d * 0.36, w * 0.8, h * 0.5, d * 0.1));
            v.push(with(bx(0.0, s * 1.3, -d * 0.3, w * 0.56, h * 0.36, 0.04), CRIMSON));
            v.push(blk(Tool::Gable, [0.0, back, -d * 0.36], [w * 0.8, h * 0.16, d * 0.1]));
            for k in [-1.0, 1.0] {
                v.push(bx(k * w * 0.38, s * 0.9, 0.0, w * 0.12, h * 0.16, d * 0.7));
                v.push(with(ball(k * w * 0.38, s * 0.9 + h * 0.14, d * 0.32, w * 0.16), GOLD));
                v.push(with(ball(k * w * 0.36, back, -d * 0.36, w * 0.14), GOLD));
            }
            v.push(with(ball(0.0, h * 0.92, -d * 0.36, h * 0.08), GOLD));
        }
        "wishing well" => {
            let (q, wall) = (w * 0.42, h * 0.32);
            v.push(hoop(q, q * 0.28, 0.0, wall));
            v.push(with(cyl(0.0, 0.0, 0.0, q * 1.5, wall * 0.6), fin(FinishKind::Glass, [30, 50, 66])));
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * q * 0.86, wall * 0.9, 0.0, 0.1, h * 0.8 - wall * 0.9, 0.1), DARK_WOOD));
            }
            v.push(with(blk(Tool::Roll, [0.0, h * 0.62, 0.0], [q * 1.9, 0.12, 0.12]), DARK_WOOD));
            v.push(with(cyl(0.0, h * 0.44, 0.0, 0.02, h * 0.2), CREAM));
            lathe(v, 0.0, 0.0, &[(0.09, h * 0.36), (0.13, h * 0.46)], Some(DOOR));
            v.push(rot(with(blk(Tool::GableShell(0.86), [0.0, h * 0.78, 0.0], [w * 0.9, h * 0.22, w]), TILE), 90.0));
        }
        "fountain" => {
            let rim = h * 0.16;
            v.push(hoop(r, r * 0.14, 0.0, rim));
            v.push(with(cyl(0.0, 0.0, 0.0, w * 0.88, rim * 0.75), WATER));
            turned(v, r, h, &[(0.16, 0.0), (0.14, 0.2), (0.08, 0.28), (0.09, 0.42), (0.46, 0.5), (0.48, 0.53)], None);
            v.push(with(cyl(0.0, h * 0.52, 0.0, r * 0.86, h * 0.015), WATER));
            turned(v, r, h, &[(0.1, 0.53), (0.06, 0.7), (0.24, 0.77), (0.25, 0.79)], None);
            let mut jet = with(blk(Tool::Cone, [0.0, h * 0.78, 0.0], [r * 0.16, h * 0.22, r * 0.16]), WATER);
            jet.opacity = 0.7;
            v.push(jet);
            let mut fall = with(hoop(r * 0.46, 0.015, rim * 0.7, h * 0.52 - rim * 0.7), WATER);
            fall.opacity = 0.3;
            v.push(fall);
        }
        "statue" => {
            let b = h * 0.34;
            v.push(bx(0.0, 0.0, 0.0, w, b * 0.16, w));
            v.push(bx(0.0, b * 0.16, 0.0, w * 0.78, b * 0.7, w * 0.78));
            v.push(bx(0.0, b * 0.86, 0.0, w * 0.9, b * 0.14, w * 0.9));
            // A robed figure with an arm raised.
            let (f, k) = (h - b, w * 0.3);
            let p = [(1.0, 0.0), (0.8, 0.2), (0.62, 0.5), (0.5, 0.58), (0.72, 0.74), (0.64, 0.8), (0.2, 0.83), (0.2, 0.87)].map(|(x, y)| (x * k, b + y * f));
            lathe(v, 0.0, 0.0, &p, Some(light));
            v.push(with(ball(0.0, b + f * 0.86, 0.0, f * 0.14), light));
            v.push(with(bar(k * 0.5, b + f * 0.72, w * 0.46, b + f * 0.9, 0.0, f * 0.07, f * 0.06), light));
            v.push(with(bar(-w * 0.36, b + f * 0.5, -k * 0.5, b + f * 0.72, 0.0, f * 0.07, f * 0.06), light));
        }
        "gravestone" => {
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.12, d));
            v.push(bx(0.0, h * 0.12, 0.0, w * 0.8, h * 0.56, d * 0.5));
            v.push(rot(blk(Tool::Roll, [0.0, h * 0.36, 0.0], [d * 0.5, h * 0.64, w * 0.8]), 90.0));
            for (y, k) in [(0.42, 0.5), (0.54, 0.4)] {
                v.push(with(bx(0.0, h * y, d * 0.26, w * k, h * 0.04, 0.02), darker(u.finish, 40)));
            }
        }
        "tomb" => {
            for (k, y, hh) in [(1.0, 0.0, 0.14), (0.86, 0.14, 0.6), (0.96, 0.74, 0.14)] {
                v.push(bx(0.0, h * y, 0.0, w - (d * (1.0 - k)).min(w * 0.3), h * hh, d * k));
            }
            v.push(with(blk(Tool::Bevel(0.94, 0.8), [0.0, h * 0.88, 0.0], [w * 0.9, h * 0.12, d * 0.8]), light));
            for x in across(fits(w, 0.5, 2, 8), w * 0.72) {
                v.push(with(bx(x, h * 0.22, d * 0.43, w * 0.1, h * 0.42, 0.02), darker(u.finish, 26)));
            }
        }
        "juliet balcony" => {
            let y = h * 0.12;
            let z = d * 0.5 - 0.04;
            let post = (h - y - 0.05).max(0.02);
            v.push(bx(0.0, 0.0, 0.0, w, y, d));
            for x in across(fits(w, 0.13, 4, 40), w - 0.06) {
                v.push(with(cyl(x, y, z, 0.025, post), IRON));
            }
            for s in [-1.0, 1.0] {
                let x = s * (r - 0.03);
                for z in across(fits(d, 0.13, 2, 12), (d - 0.08).max(0.0)) {
                    v.push(with(cyl(x, y, z, 0.025, post), IRON));
                }
                v.push(with(bx(x, h - 0.05, 0.0, 0.05, 0.05, d), IRON));
            }
            v.push(with(bx(0.0, h - 0.05, z, w, 0.05, 0.05), IRON));
        }
        "signpost" => {
            v.push(cyl(0.0, 0.0, 0.0, 0.1, h));
            for (i, s) in [1.0f32, -1.0, 1.0].into_iter().enumerate() {
                let y = h * (0.84 - 0.14 * i as f32);
                v.push(with(bx(s * w * 0.21, y, 0.06, w * 0.42, h * 0.1, 0.03), light));
                // The point on the end.
                v.push(with(bx(s * w * 0.45, y + h * 0.025, 0.06, w * 0.06, h * 0.05, 0.03), light));
            }
            v.push(with(ball(0.0, h - 0.02, 0.0, 0.14), DARK_WOOD));
        }
        "finial" => turned(v, r, h, &[(1.0, 0.0), (0.9, 0.1), (0.4, 0.16), (0.3, 0.26), (0.7, 0.34), (0.95, 0.48), (0.7, 0.62), (0.3, 0.72), (0.4, 0.76), (0.15, 0.82), (0.02, 1.0)], None),
        "urn" => turned(v, r, h, &[(0.5, 0.0), (0.5, 0.06), (0.2, 0.12), (0.2, 0.2), (0.7, 0.36), (0.8, 0.6), (0.6, 0.78), (1.0, 0.92), (1.0, 1.0)], None),
        "crown moulding" => {
            for (k, y) in [(0.35, 0.0), (0.5, 0.2), (0.7, 0.4), (0.85, 0.6), (1.0, 0.8)] {
                v.push(bx(0.0, h * y, -d * 0.5 * (1.0 - k), w, h * 0.21, d * k));
            }
            for x in across(fits(w, h * 0.7, 3, 60), w * 0.97) {
                v.push(with(bx(x, h * 0.2, d * 0.02, h * 0.3, h * 0.2, d * 0.4), darker(u.finish, 12)));
            }
        }
        "skirting board" => {
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.8, d));
            v.push(bx(0.0, h * 0.8, -d * 0.2, w, h * 0.2, d * 0.6));
        }
        "scaffolding" => {
            let levels = fits(h, 2.0, 1, 5);
            let lh = h / (levels as f32 + 0.5);
            let xs: Vec<f32> = across(fits(w, 2.0, 2, 8), w - 0.06).collect();
            let z = d * 0.5 - 0.03;
            for x in &xs {
                for s in [-1.0, 1.0] {
                    v.push(cyl(*x, 0.0, s * z, 0.06, h));
                }
                for l in 1..=levels {
                    v.push(bx(*x, lh * l as f32 - 0.1, 0.0, 0.05, 0.05, d));
                }
            }
            for l in 1..=levels {
                let y = lh * l as f32;
                v.push(with(bx(0.0, y - 0.05, 0.0, w, 0.05, d * 0.9), fin(FinishKind::Wood, [176, 136, 84])));
                for s in [-1.0, 1.0] {
                    v.push(blk(Tool::Roll, [0.0, y - 0.12, s * z], [w, 0.05, 0.05]));
                }
                v.push(blk(Tool::Roll, [0.0, (y + lh * 0.45).min(h - 0.05), -z], [w, 0.05, 0.05]));
                for (i, p) in xs.windows(2).enumerate() {
                    let (a, b) = if (i + l) % 2 == 0 { (y - lh, y - 0.1) } else { (y - 0.1, y - lh) };
                    v.push(bar(p[0], a, p[1], b, -z, 0.05, 0.04));
                }
            }
        }
        "ceiling beams" => {
            for x in across(fits(w, 0.9, 2, 16), (w - 0.18).max(0.0)) {
                v.push(bx(x, 0.0, 0.0, 0.18, h, d));
            }
            for s in [-1.0, 1.0] {
                v.push(bx(0.0, h * 0.2, s * (d * 0.5 - 0.1), w, h * 0.8, 0.2));
            }
        }
        "ships mast" => {
            lathe(v, 0.0, 0.0, &[(0.14, 0.0), (0.07, h)], None);
            for (y, k) in [(0.86, 0.62), (0.34, 1.0)] {
                v.push(blk(Tool::Roll, [0.0, h * y, 0.08], [w * k, 0.1, 0.1]));
            }
            v.push(with(blk(Tool::Bevel(0.66, 1.0), [0.0, h * 0.37, 0.16], [w * 0.92, h * 0.49, 0.03]), CREAM));
            v.push(with(bx(0.2, h * 0.94, 0.0, 0.4, h * 0.05, 0.02), RED));
        }
        _ => return false,
    }
    true
}
