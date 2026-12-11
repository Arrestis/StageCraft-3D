// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Roofs, towers and small buildings.

use super::arches::colonnade;
use super::*;
use crate::curves::ring;

const THATCH: Finish = fin(FinishKind::Timber, [176, 146, 88]);

/// The point at an angle (degrees from upstage) round a circle.
fn at(r: f32, deg: f32) -> (f32, f32) {
    let (s, c) = deg.to_radians().sin_cos();
    (r * s, -r * c)
}
/// Square posts at the corners.
fn posts(v: &mut V, size: (f32, f32), y: f32, h: f32, t: f32, f: Option<Finish>) {
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let mut p = bx(a * (size.0 - t) * 0.5, y, b * (size.1 - t) * 0.5, t, h, t);
        p.finish = f;
        v.push(p);
    }
}
fn hip(y: f32, w: f32, h: f32, d: f32, f: Finish) -> Block {
    let (a, b, r) = if d >= w { (w, d, 0.0) } else { (d, w, 90.0) };
    rot(with(blk(Tool::Hip(1.0 - a / b), [0.0, y, 0.0], [a, h, b]), f), r)
}
/// Striped cloth sloping down to the front.
fn stripes(v: &mut V, w: f32, y0: f32, y1: f32, d: f32) {
    let n = fits(w, 0.3, 4, 30) | 1;
    let each = w / n as f32;
    for (i, x) in across(n, w - each).enumerate() {
        let f = if i % 2 == 0 { RED } else { CREAM };
        v.push(with(slope(x, y0, y1, 0.0, each, 0.03, d), f));
        v.push(with(bx(x, y0 - 0.16, d * 0.5, each, 0.17, 0.02), f));
    }
}
fn clock(v: &mut V, y: f32, z: f32, s: f32) {
    v.push(with(wheel(0.0, y, z, s, 0.06), DARK));
    v.push(glow(with(wheel(0.0, y + s * 0.05, z + 0.01, s * 0.9, 0.06), CREAM), 0.15));
    v.push(with(bx(0.0, y + s * 0.5, z + 0.05, s * 0.05, s * 0.36, 0.02), DARK));
    v.push(with(bar(0.0, y + s * 0.5, s * 0.22, y + s * 0.62, z + 0.05, s * 0.05, 0.02), DARK));
}
/// A door shape on the front of a tower.
fn tower_door(h: f32, z: f32) -> Block {
    with(bx(0.0, 0.0, z, 0.8f32.min(h * 0.18), 1.9f32.min(h * 0.28), 0.06), DOOR)
}

pub(super) fn build(v: &mut V, u: &Unit) -> bool {
    let (w, d, h) = (u.w, u.d, u.h);
    let r = w * 0.5;
    let light = lighter(u.finish, 16);
    match u.feature.as_str() {
        "gambrel roof" => {
            v.push(blk(Tool::Bevel(0.6, 1.0), [0.0; 3], [w, h * 0.6, d]));
            v.push(blk(Tool::Gable, [0.0, h * 0.6, 0.0], [w * 0.6, h * 0.4, d]));
            v.push(with(bx(0.0, 0.0, d * 0.5, w * 0.94, 0.08, 0.05), TRIM));
            for s in [-1.0f32, 1.0] {
                v.push(with(bar(s * w * 0.5, 0.0, s * w * 0.3, h * 0.57, d * 0.5, 0.08, 0.05), TRIM));
                v.push(with(bar(s * w * 0.3, h * 0.55, 0.0, h * 0.95, d * 0.5, 0.08, 0.05), TRIM));
            }
        }
        "mansard roof" => {
            v.push(blk(Tool::Bevel(0.78, 0.78), [0.0, 0.0, 0.0], [w, h * 0.7, d]));
            v.push(with(bx(0.0, h * 0.7, 0.0, w * 0.8, h * 0.05, d * 0.8), TRIM));
            v.push(hip(h * 0.75, w * 0.78, h * 0.25, d * 0.78, darker(u.finish, 12)));
            let (dw, dh) = ((w * 0.16).min(0.7), h * 0.48);
            for x in across(fits(w, 1.6, 1, 6), w * 0.55) {
                v.push(with(bx(x, h * 0.1, d * 0.43, dw, dh, d * 0.12), TRIM));
                v.push(with(bx(x, h * 0.16, d * 0.49, dw * 0.7, dh * 0.75, 0.02), GLASS));
                v.push(blk(Tool::Gable, [x, h * 0.1 + dh, d * 0.43], [dw * 1.2, h * 0.12, d * 0.14]));
            }
        }
        "butterfly roof" => {
            let t = 0.14f32.min(h * 0.3);
            for s in [-1.0f32, 1.0] {
                v.push(bar(0.0, 0.0, s * r, h - t, 0.0, t, d));
            }
            v.push(with(bx(0.0, 0.0, 0.0, 0.2, t + 0.04, d + 0.06), darker(u.finish, 30)));
        }
        "saltbox roof" => {
            // Short and steep on one side, long and low on the other.
            let a = w * 0.32;
            v.push(rot(blk(Tool::Ramp, [(a - w) * 0.5, 0.0, 0.0], [d, h, a]), -90.0));
            v.push(rot(blk(Tool::Ramp, [a * 0.5, 0.0, 0.0], [d, h, w - a]), 90.0));
        }
        "sawtooth roof" => {
            let n = fits(w, h * 1.4, 2, 8);
            let each = w / n as f32;
            for i in 0..n {
                let x = (i as f32 + 0.5) * each - r;
                v.push(rot(blk(Tool::Ramp, [x, 0.0, 0.0], [d, h, each]), -90.0));
                v.push(with(bx(x + each * 0.5, h * 0.15, 0.0, 0.03, h * 0.7, d * 0.9), GLASS));
            }
        }
        "thatched roof" => {
            v.push(blk(Tool::GableShell(0.72), [0.0; 3], [w, h * 0.94, d]));
            v.push(with(blk(Tool::Gable, [0.0, 0.0, 0.0], [w * 0.7, h * 0.66, d * 0.9]), darker(u.finish, 60)));
            v.push(with(rot(blk(Tool::Roll, [0.0, h * 0.8, 0.0], [d * 1.02, h * 0.2, h * 0.2]), 90.0), darker(u.finish, 30)));
        }
        "spire" => {
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.12, w));
            v.push(blk(Tool::Hip(0.0), [0.0, h * 0.12, 0.0], [w * 0.92, h * 0.8, w * 0.92]));
            v.push(with(ball(0.0, h * 0.89, 0.0, h * 0.04), GOLD));
            v.push(with(cyl(0.0, h * 0.9, 0.0, 0.03, h * 0.1), GOLD));
        }
        "onion dome" => {
            turned(v, r, h, &[(0.72, 0.0), (0.74, 0.08), (0.92, 0.16), (1.0, 0.27), (0.97, 0.37), (0.82, 0.48), (0.56, 0.6), (0.32, 0.7), (0.15, 0.8), (0.06, 0.9)], None);
            v.push(with(ball(0.0, h * 0.88, 0.0, h * 0.06), GOLD));
            v.push(with(cyl(0.0, h * 0.9, 0.0, 0.03, h * 0.1), GOLD));
        }
        "chimney" => {
            v.push(bx(0.0, 0.0, 0.0, w * 0.84, h * 0.72, d * 0.84));
            v.push(bx(0.0, h * 0.72, 0.0, w, h * 0.08, d));
            let n = fits(w, 0.4, 1, 4);
            let p = (w / n as f32 * 0.7).min(d * 0.6);
            for x in across(n, (w - p) * 0.8) {
                lathe(v, x, 0.0, &[(p * 0.5, h * 0.8), (p * 0.36, h * 0.97), (p * 0.42, h)], Some(fin(FinishKind::Brick, [186, 104, 76])));
            }
        }
        "dormer" => {
            wall_at(v, d * 0.5 - 0.04, w * 0.9, h * 0.62, 0.08, &[hole(OpeningKind::Window, 0.0, h * 0.08, w * 0.6, h * 0.48)]);
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w * 0.45 - 0.03), 0.0, 0.0, 0.06, h * 0.62, d));
            }
            v.push(blk(Tool::Gable, [0.0, h * 0.62, 0.0], [w * 0.9, h * 0.33, d]));
            v.push(with(blk(Tool::GableShell(0.86), [0.0, h * 0.6, 0.0], [w, h * 0.4, d * 1.08]), TILE));
        }
        "pediment" => {
            v.push(blk(Tool::Gable, [0.0, h * 0.2, 0.0], [w * 0.92, h * 0.72, d * 0.7]));
            v.push(bx(0.0, 0.0, 0.0, w, h * 0.2, d));
            v.push(with(blk(Tool::GableShell(0.82), [0.0, h * 0.2, 0.0], [w, h * 0.8, d]), light));
            v.push(with(wheel(0.0, h * 0.34, d * 0.36, h * 0.28, 0.06), lighter(u.finish, 24)));
        }
        "portico" => {
            let (step, ped) = (h * 0.07, h * 0.2);
            for i in 0..3 {
                let k = 1.0 - 0.04 * i as f32;
                v.push(bx(0.0, step * i as f32 / 3.0, 0.0, w * k, step / 3.0, d * k));
            }
            let ch = h - step - ped;
            let (cw, cd) = (w * 0.86, d * 0.8);
            let row = 0.5f32.min(cd * 0.4);
            for s in [-1.0, 1.0] {
                v.extend(moved(&colonnade(cw, ch, row, fits(w, 1.1, 4, 8)), 0.0, step, s * (cd - row) * 0.5, 0.0));
            }
            v.push(bx(0.0, h - ped - ch * 0.12, 0.0, cw, ch * 0.12, cd));
            v.push(blk(Tool::Gable, [0.0, h - ped, 0.0], [cw, ped * 0.9, cd]));
            v.push(with(blk(Tool::GableShell(0.84), [0.0, h - ped, 0.0], [cw * 1.08, ped, cd * 1.08]), light));
        }
        "porch" => {
            let (deck, roof) = (h * 0.07, h * 0.22);
            v.push(bx(0.0, 0.0, 0.0, w, deck, d));
            v.push(bx(0.0, 0.0, d * 0.5 + 0.14, w * 0.3, deck * 0.5, 0.28));
            let ph = h - deck - roof;
            let z = d * 0.5 - 0.1;
            for x in across(fits(w, 1.5, 2, 8), w - 0.14) {
                v.push(with(bx(x, deck, z, 0.1, ph, 0.1), TRIM));
            }
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * w * 0.33, deck + 0.75, z, w * 0.3, 0.06, 0.06), TRIM));
                for x in across(fits(w * 0.3, 0.14, 2, 20), w * 0.28) {
                    v.push(with(bx(s * w * 0.33 + x, deck, z, 0.03, 0.75, 0.03), TRIM));
                }
                v.push(with(bx(s * (r - 0.07), deck, -d * 0.5 + 0.06, 0.1, ph, 0.1), TRIM));
            }
            v.push(with(bx(0.0, deck + ph - 0.12, z, w, 0.12, 0.12), TRIM));
            v.push(with(slope(0.0, deck + ph, h - 0.07, 0.05, w + 0.2, 0.07, d + 0.2), TILE));
        }
        "awning" => {
            stripes(v, w, h * 0.4, h - 0.04, d);
            for s in [-1.0, 1.0] {
                v.push(with(slope(s * w * 0.48, h * 0.1, h * 0.4, 0.0, 0.03, 0.03, d), IRON));
            }
        }
        "gazebo" => {
            let (deck, roof) = (h * 0.07, h * 0.3);
            v.push(with(cyl(0.0, 0.0, 0.0, w, deck), darker(u.finish, 40)));
            let half = 22.5f32.to_radians();
            for i in 0..8 {
                let a = 45.0 * i as f32;
                let (x, z) = at(r * 0.88, a + 22.5);
                v.push(rot(bx(x, deck, z, 0.1, h - deck - roof, 0.1), -a - 22.5));
                // Rails all round but the front.
                if i != 4 {
                    let (x, z) = at(r * 0.88 * half.cos(), a);
                    let len = 2.0 * r * 0.88 * half.sin();
                    let mut k = vec![bx(0.0, deck + 0.75, 0.0, len, 0.06, 0.06)];
                    k.extend(across(5, len * 0.8).map(|x| bx(x, deck, 0.0, 0.03, 0.75, 0.03)));
                    v.extend(moved(&k, x, 0.0, z, -a));
                }
            }
            v.push(cyl(0.0, h - roof - 0.1, 0.0, w * 0.94, 0.1));
            v.push(with(blk(Tool::Cone, [0.0, h - roof, 0.0], [w * 1.06, roof * 0.92, w * 1.06]), TILE));
            v.push(with(ball(0.0, h - roof * 0.14, 0.0, roof * 0.16), GOLD));
        }
        "pergola" => {
            posts(v, (w * 0.92, d * 0.9), 0.0, h * 0.88, 0.14, None);
            for s in [-1.0, 1.0] {
                v.push(bx(0.0, h * 0.88, s * (d * 0.45 - 0.07), w, h * 0.06, 0.08));
            }
            for x in across(fits(w, 0.4, 3, 24), w * 0.94) {
                v.push(bx(x, h * 0.94, 0.0, 0.06, h * 0.06, d));
            }
            for (i, x) in across(4, w * 0.8).enumerate() {
                v.push(with(blk(Tool::Leaves(90, i as u32 + 2), [x, h * 0.86, -d * 0.2], [w * 0.3, h * 0.2, d * 0.5]), fin(FinishKind::Foliage, [78, 122, 58])));
            }
        }
        "market stall" => {
            posts(v, (w * 0.92, d * 0.8), 0.0, h * 0.7, 0.07, Some(DARK_WOOD));
            v.push(bx(0.0, 0.0, d * 0.22, w * 0.9, h * 0.36, d * 0.36));
            v.push(with(bx(0.0, h * 0.36, d * 0.22, w * 0.96, 0.05, d * 0.44), DARK_WOOD));
            stripes(v, w, h * 0.72, h - 0.04, d);
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * w * 0.43, 0.0, -d * 0.36, 0.07, h * 0.94, 0.07), DARK_WOOD));
            }
        }
        "marquee" => {
            posts(v, (w, d), 0.0, h * 0.62, 0.07, Some(TRIM));
            v.push(bx(0.0, h * 0.54, d * 0.5, w, h * 0.1, 0.02));
            v.push(hip(h * 0.62, w, h * 0.34, d, u.finish));
            for s in [-1.0, 1.0] {
                v.push(blk(Tool::Drape(8.0), [s * w * 0.42, 0.0, d * 0.48], [w * 0.14, h * 0.6, 0.1]));
                v.push(bx(s * (r - 0.02), 0.0, 0.0, 0.02, h * 0.62, d * 0.96));
            }
            v.push(bx(0.0, 0.0, -d * 0.5 + 0.02, w, h * 0.62, 0.02));
            v.push(with(cyl(0.0, h * 0.9, 0.0, 0.03, h * 0.1), GOLD));
        }
        "tepee" => {
            v.push(blk(Tool::Cone, [0.0; 3], [w, h * 0.9, w]));
            for s in [-1.0f32, 1.0] {
                for z in [-0.1, 0.06] {
                    v.push(with(bar(s * w * 0.02, h * 0.82, -s * w * 0.09, h * 0.98, z * w * 0.3, 0.04, 0.04), DARK_WOOD));
                }
            }
            v.push(with(blk(Tool::Gable, [0.0, 0.0, w * 0.4], [w * 0.28, h * 0.45, w * 0.18]), darker(u.finish, 120)));
            v.push(with(hoop(w * 0.505, 0.02, 0.0, 0.07), RED));
        }
        "pavilion" => {
            v.push(with(bx(0.0, 0.0, 0.0, w, h * 0.06, d), STONE));
            posts(v, (w * 0.9, d * 0.9), h * 0.06, h * 0.6, 0.18, None);
            v.push(bx(0.0, h * 0.62, 0.0, w * 0.94, h * 0.06, d * 0.94));
            v.push(hip(h * 0.68, w, h * 0.32, d, TILE));
        }
        "greenhouse" => {
            let e = h * 0.62;
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * r, 0.0, 0.0, 0.02, e, d), GLASS));
                v.push(with(bx(0.0, 0.0, s * d * 0.5, w, e, 0.02), GLASS));
            }
            v.push(with(blk(Tool::GableShell(0.96), [0.0, e, 0.0], [w, h - e, d]), GLASS));
            for z in across(fits(d, 0.8, 2, 8), d) {
                for s in [-1.0f32, 1.0] {
                    v.push(bx(s * r, 0.0, z, 0.06, e, 0.06));
                    v.push(bar(s * r, e, 0.0, h - 0.06, z, 0.06, 0.06));
                }
            }
            for z in [-d * 0.5, d * 0.5] {
                for x in across(fits(w, 0.6, 3, 8), w) {
                    v.push(bx(x, 0.0, z, 0.04, e, 0.04));
                }
                v.push(bx(0.0, e - 0.06, z, w, 0.06, 0.06));
                v.push(bx(0.0, 0.0, z, w, 0.12, 0.08));
            }
        }
        "thatched hut" => {
            let e = h * 0.48;
            // Round walls with a gap at the front for a way in.
            v.push(ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), w * 0.36, 0.1, 0.0, 300.0, 0.0, e));
            v.push(with(blk(Tool::Cone, [0.0, e * 0.8, 0.0], [w, h - e * 0.8, w]), THATCH));
            v.push(with(blk(Tool::Cone, [0.0, e * 1.15, 0.0], [w * 0.72, h * 1.02 - e * 1.15, w * 0.72]), darker(THATCH, 20)));
        }
        "bell tower" => {
            let (s, b) = (h * 0.5, h * 0.22);
            v.push(bx(0.0, 0.0, 0.0, w * 0.9, s, d * 0.9));
            for y in [0.35, 0.68] {
                v.push(with(bx(0.0, s * y, d * 0.45, w * 0.12, s * 0.16, 0.02), DARK));
            }
            v.push(with(bx(0.0, s, 0.0, w, h * 0.03, d), light));
            posts(v, (w * 0.88, d * 0.88), s + h * 0.03, b, w * 0.16, None);
            for k in [-1.0, 1.0] {
                v.push(blk(Tool::ArchTop, [0.0, s + h * 0.03 + b * 0.5, k * (d * 0.44 - w * 0.08)], [w * 0.56, b * 0.5, w * 0.16]));
            }
            let (y, q) = (s + h * 0.06, w * 0.2);
            lathe(v, 0.0, 0.0, &[(q, y), (q * 0.7, y + b * 0.2), (q * 0.55, y + b * 0.45), (q * 0.2, y + b * 0.6)], Some(GOLD));
            v.push(with(cyl(0.0, y + b * 0.5, 0.0, 0.04, b * 0.4), DARK));
            let y = s + h * 0.03 + b;
            v.push(with(bx(0.0, y, 0.0, w, h * 0.03, d), light));
            v.push(hip(y + h * 0.03, w * 0.96, h - y - h * 0.03, d * 0.96, TILE));
        }
        "clock tower" => {
            let s = h * 0.74;
            v.push(bx(0.0, 0.0, 0.0, w * 0.9, s, d * 0.9));
            v.push(with(bx(0.0, 0.0, 0.0, w, h * 0.06, d), darker(u.finish, 20)));
            clock(v, s - w * 0.85, d * 0.45, w * 0.7);
            v.push(with(bx(0.0, s, 0.0, w, h * 0.03, d), light));
            v.push(hip(s + h * 0.03, w * 0.94, h * 0.23, d * 0.94, TILE));
            v.push(tower_door(h, d * 0.48));
        }
        "lighthouse" => {
            let k = |j: usize| r * (1.0 - 0.42 * j as f32 / 5.0);
            for i in 0..5 {
                let y = |j: usize| h * 0.72 * j as f32 / 5.0;
                lathe(v, 0.0, 0.0, &[(k(i), y(i)), (k(i + 1), y(i + 1))], Some(if i % 2 == 0 { CREAM } else { RED }));
            }
            v.push(with(cyl(0.0, h * 0.72, 0.0, w * 0.86, h * 0.025), IRON));
            v.push(with(hoop(w * 0.42, 0.03, h * 0.8, 0.04), IRON));
            for i in 0..10 {
                let (x, z) = at(w * 0.41, 36.0 * i as f32);
                v.push(with(cyl(x, h * 0.74, z, 0.03, h * 0.07), IRON));
            }
            v.push(with(cyl(0.0, h * 0.745, 0.0, w * 0.46, h * 0.13), GLASS));
            v.push(glow(with(cyl(0.0, h * 0.75, 0.0, w * 0.2, h * 0.1), fin(FinishKind::Glass, [255, 226, 140])), 1.0));
            v.push(with(blk(Tool::Cone, [0.0, h * 0.875, 0.0], [w * 0.56, h * 0.1, w * 0.56]), RED));
            v.push(with(ball(0.0, h * 0.965, 0.0, h * 0.035), IRON));
        }
        "windmill" => {
            let (body, t) = (w * 0.46, h * 0.62);
            lathe(v, 0.0, 0.0, &[(body * 0.5, 0.0), (body * 0.34, t)], None);
            v.push(with(blk(Tool::Dome(360.0), [0.0, t, 0.0], [body * 0.76, body * 0.4, body * 0.76]), DARK_WOOD));
            let (cy, z) = (t + body * 0.1, body * 0.5);
            let l = (h - cy).min(r) * 0.98;
            v.push(with(rot(blk(Tool::Roll, [0.0, cy - 0.06, z * 0.6], [z, 0.12, 0.12]), 90.0), IRON));
            let q = l * 0.9;
            for (a, b) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                v.push(with(bar(0.0, cy, a * q, cy + b * q, z, 0.07, 0.05), DARK_WOOD));
                let mut s = with(bar(a * q * 0.25, cy + b * q * 0.25 - l * 0.16, a * q, cy + b * q - l * 0.16, z + 0.02, l * 0.2, 0.02), CREAM);
                s.opacity = 0.9;
                v.push(s);
            }
            v.push(tower_door(h, body * 0.49));
        }
        "minaret" => {
            turned(v, r, h, &[(0.9, 0.0), (0.9, 0.06), (0.62, 0.08), (0.52, 0.56), (1.0, 0.62), (1.0, 0.68), (0.5, 0.69), (0.46, 0.82), (0.6, 0.84)], None);
            turned(v, r, h, &[(0.6, 0.84), (0.62, 0.87), (0.4, 0.92), (0.1, 0.97), (0.02, 1.0)], Some(GOLD));
        }
        "pagoda" => {
            let n = fits(h, 1.3, 3, 5);
            let each = h * 0.9 / n as f32;
            for i in 0..n {
                let k = 1.0 - 0.5 * i as f32 / n as f32;
                let y = each * i as f32;
                v.push(bx(0.0, y, 0.0, w * k * 0.66, each * 0.75, d * k * 0.66));
                v.push(with(bx(0.0, y + each * 0.1, d * k * 0.33, w * k * 0.2, each * 0.45, 0.02), DARK));
                v.push(with(bx(0.0, y + each * 0.58, 0.0, w * k * 0.98, 0.05, d * k * 0.98), GOLD));
                v.push(hip(y + each * 0.58 + 0.04, w * k, each * 0.42, d * k, fin(FinishKind::Painted, [44, 66, 62])));
            }
            v.push(with(cyl(0.0, h * 0.84, 0.0, 0.05, h * 0.16), GOLD));
        }
        "castle tower" => {
            let m = (h * 0.1).min(0.5);
            lathe(v, 0.0, 0.0, &[(r * 0.9, 0.0), (r * 0.82, h * 0.78), (r, h * 0.82), (r, h - m)], None);
            let n = fits(r * 6.28, m * 1.6, 6, 16);
            for i in 0..n {
                let each = 360.0 / n as f32;
                v.push(ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), r, r * 0.22, each * i as f32, each * 0.55, h - m, m));
            }
            for y in [0.25, 0.55] {
                v.push(with(bx(0.0, h * y, r * 0.8, 0.12, h * 0.12, r * 0.16), DARK));
            }
        }
        "watchtower" => {
            let (deck, roof) = (h * 0.5, h * 0.22);
            posts(v, (w * 0.9, d * 0.9), 0.0, h - roof, 0.12, None);
            for z in [-1.0, 1.0] {
                v.push(bar(-w * 0.42, 0.0, w * 0.42, deck - 0.1, z * d * 0.42, 0.1, 0.06));
                v.push(bar(-w * 0.42, deck - 0.1, w * 0.42, 0.0, z * d * 0.42, 0.1, 0.05));
            }
            v.push(bx(0.0, deck, 0.0, w, 0.1, d));
            for z in [-1.0, 1.0] {
                v.push(bx(0.0, deck + 0.1, z * d * 0.45, w * 0.9, h * 0.13, 0.04));
                v.push(bx(z * w * 0.45, deck + 0.1, 0.0, 0.04, h * 0.13, d * 0.9));
                v.push(slope(z * 0.22, 0.0, deck, d * 0.5 + 0.25, 0.05, 0.12, 0.5));
            }
            v.push(hip(h - roof, w * 1.1, roof, d * 1.1, TILE));
            for i in 1..8 {
                let k = i as f32 / 8.0;
                v.push(bx(0.0, deck * k, d * 0.5 + 0.5 - 0.5 * k, 0.44, 0.04, 0.05));
            }
        }
        _ => return false,
    }
    true
}
