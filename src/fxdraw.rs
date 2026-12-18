// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Drawing the lighting library: multi-cell floods, barn doors, practicals and effects lighting,
//! theatrical effects (silk flames, lasers) and pyrotechnics, which play while their level is
//! up in the scene or a cue, with optional safety zones round the pyro.

use crate::fixtures::{rgb, Barn, Device, Effect};
use crate::math::*;
use crate::mesh::{add_shape, tube, world_box};
use crate::model::*;
use crate::raster::{BeamTri, Geo, Line3, ShadeLight, F_LENS, F_NO_EDGE, NO_BARN};

/// Two directions across a beam pointing along `dir`: right and down (as `raster` uses them).
pub fn across(dir: V3) -> (V3, V3) {
    let u = dir.cross(if dir.y.abs() < 0.9 { v3(0.0, 1.0, 0.0) } else { v3(1.0, 0.0, 0.0) }).norm();
    (u, dir.cross(u).norm())
}

/// A repeatable random number in 0..1.
fn rnd(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77) ^ 0x51ED_270B;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((h ^ (h >> 13)) & 0xFFFF) as f32 / 65536.0
}

fn rgb8(c: [f32; 3]) -> [u8; 3] {
    c.map(|x| (x.clamp(0.0, 1.0) * 255.0) as u8)
}

/// A small glowing cross of two quads (a spark or a flake that shows from any side).
fn spark(g: &mut Geo, at: V3, size: f32, mat: u32, obj: u32) {
    let (a, b, c) = (v3(size, 0.0, 0.0), v3(0.0, size, 0.0), v3(0.0, 0.0, size));
    g.quad(at - a - b, at + a - b, at + a + b, at - a + b, mat, obj);
    g.quad(at - c - b, at + c - b, at + c + b, at - c + b, mat, obj);
}

/// A streak from `a` to `b`, `w` wide.
fn streak(g: &mut Geo, a: V3, b: V3, w: f32, mat: u32, obj: u32) {
    let d = (b - a).norm();
    let side = d.cross(v3(0.0, 1.0, 0.0));
    let side = if side.len() < 0.1 { v3(w, 0.0, 0.0) } else { side.norm() * w };
    let up = d.cross(side).norm() * w;
    g.quad(a - side, a + side, b + side, b - side, mat, obj);
    g.quad(a - up, a + up, b + up, b - up, mat, obj);
}

/// An omni light (a flash, a flame).
fn glow(g: &mut Geo, pos: V3, c: [f32; 3], k: f32) {
    g.lights.push(ShadeLight { pos, dir: v3(0.0, -1.0, 0.0), cos_outer: -1.1, cos_inner: -1.0, color: c.map(|x| x * k), gobo: 0, bu: v3(1.0, 0.0, 0.0), bv: v3(0.0, 0.0, 1.0), tan_half: 1.0, barn: NO_BARN });
}

/// A soft cloud (smoke, haze, a puff).
fn cloud(g: &mut Geo, c: V3, size: f32, colour: [f32; 3], alpha: f32, obj: u32) {
    let m = g.mat(rgb8(colour), 0.0, F_NO_EDGE);
    g.mats[m as usize].alpha = alpha.clamp(0.02, 0.85);
    add_shape(g, Shape::Sphere, &|u: V3| c + v3(u.x * size, (u.y - 0.5) * size * 0.8, u.z * size), m, obj);
}

// ------------------------------------------------------------------ floods and barn doors

/// A multi-cell flood (cyc, ground row, batten) or a single flood: a box facing its beam with a
/// lens for each cell, and a pool of light from each cell in its own colour and level.
#[allow(clippy::too_many_arguments)]
pub fn cells_flood(g: &mut Geo, l: &Light, pos: V3, dir: V3, size: (f32, f32, f32), n: u8, body: u32, obj: u32, lit: bool, work: bool, half: f32) {
    let (w, h, d) = size;
    // Wide side across: right is horizontal, up is square to the beam.
    let right = dir.cross(v3(0.0, 1.0, 0.0));
    let right = if right.len() < 0.1 { v3(1.0, 0.0, 0.0) } else { right.norm() };
    let up = right.cross(dir).norm();
    let corner = |x: f32, y: f32, z: f32| pos + right * (x * w * 0.5) + up * (y * h * 0.5) + dir * (z * d * 0.5);
    let c = |a: [f32; 3]| corner(a[0], a[1], a[2]);
    let faces: [[[f32; 3]; 4]; 5] = [
        [[-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0]],
        [[-1.0, 1.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]],
        [[-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, -1.0, 1.0], [-1.0, -1.0, 1.0]],
        [[-1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, 1.0, 1.0], [-1.0, -1.0, 1.0]],
        [[1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0], [1.0, -1.0, 1.0]],
    ];
    for f in faces {
        g.quad(c(f[0]), c(f[1]), c(f[2]), c(f[3]), body, obj);
    }
    let n = n.max(1) as usize;
    for i in 0..n {
        let cell = l.cells.get(i).copied().unwrap_or(crate::fixtures::Cell { level: 1.0, color: [1.0; 3] });
        let col = [l.color[0] * cell.color[0], l.color[1] * cell.color[1], l.color[2] * cell.color[2]];
        let lev = l.intensity * cell.level;
        let x0 = -1.0 + 2.0 * i as f32 / n as f32 + 0.06;
        let x1 = -1.0 + 2.0 * (i + 1) as f32 / n as f32 - 0.06;
        let lens = if lit && !work && lev > 0.01 { g.mat_emissive(rgb8(col), 1.5 * lev, F_LENS | F_NO_EDGE) } else { g.mat([70, 70, 74], 0.6, 0) };
        let z = 1.01;
        g.quad(corner(x0, -0.8, z), corner(x1, -0.8, z), corner(x1, 0.8, z), corner(x0, 0.8, z), lens, obj);
        if lit && lev > 0.01 {
            let at = pos + right * ((x0 + x1) * 0.25 * w) + dir * (d * 0.5);
            let k = lev * 2.4 / n as f32 * 1.6;
            let (bu, bv) = across(dir);
            g.lights.push(ShadeLight { pos: at, dir, cos_outer: half.cos(), cos_inner: (half * 0.4).cos(), color: col.map(|x| x * k), gobo: 0, bu, bv, tan_half: half.tan().max(1e-3), barn: NO_BARN });
        }
    }
}

/// Barn doors on the front of a round lantern: a ring that turns, and four doors hinged on it.
pub fn barn_doors(g: &mut Geo, front: V3, dir: V3, rad: f32, b: &Barn, mat: u32, obj: u32) {
    let (bu, bv) = across(dir);
    let (sn, cs) = b.rot.to_radians().sin_cos();
    let uw = bu * cs + bv * sn;
    let vw = bu * -sn + bv * cs;
    let r = rad * 1.12;
    let len = rad * 1.35;
    // The ring.
    for k in 0..12 {
        let a0 = k as f32 / 12.0 * std::f32::consts::TAU;
        let a1 = (k + 1) as f32 / 12.0 * std::f32::consts::TAU;
        let p0 = front + uw * (r * a0.cos()) + vw * (r * a0.sin());
        let p1 = front + uw * (r * a1.cos()) + vw * (r * a1.sin());
        streak(g, p0, p1, 0.008, mat, obj);
    }
    // Top (-v), bottom (+v), left (-u), right (+u).
    for (i, (side, along)) in [(vw * -1.0, uw), (vw, uw), (uw * -1.0, vw), (uw, vw)].into_iter().enumerate() {
        let theta = b.doors[i].clamp(0.0, 90.0).to_radians();
        let hinge = front + side * r;
        let flap = dir * theta.cos() - side * theta.sin();
        let half = if i < 2 { r } else { r * 0.8 };
        let (a, c) = (hinge - along * half, hinge + along * half);
        g.quad(a, c, c + flap * len, a + flap * len, mat, obj);
    }
}

/// The edge of a beam trimmed by barn doors (or round, without them): points round the end.
pub fn beam_edge(b: Option<&Barn>, k: usize, n: usize) -> (f32, f32) {
    let a = k as f32 / n as f32 * std::f32::consts::TAU;
    match b {
        Some(b) => b.trim(a),
        None => (a.cos(), a.sin()),
    }
}

/// The ShadeLight barn numbers for doors that are on.
pub fn barn_numbers(b: Option<&Barn>) -> [f32; 5] {
    match b {
        Some(b) => {
            let l = b.limits();
            [b.rot, l[0], l[1], l[2], l[3]]
        }
        None => NO_BARN,
    }
}

// ------------------------------------------------------------------ practicals and effects lighting

/// Neon signs, strobes, UV bars and mirror balls.
pub fn practical_fx(g: &mut Geo, l: &Light, pos: V3, dir: V3, obj: u32, work: bool, t: f32, body: u32) {
    let on = l.intensity > 0.01 && !work;
    match l.kind {
        LightKind::Neon => {
            // A word-shaped wiggle of glowing tube on a dark back board.
            let right = dir.cross(v3(0.0, 1.0, 0.0)).norm();
            let up = v3(0.0, 1.0, 0.0);
            world_box(g, pos - right * 0.6 - up * 0.25 - dir * 0.03, pos + right * 0.6 + up * 0.25, body, obj);
            let m = if on { g.mat_emissive(rgb8(l.color), 2.0 * l.intensity, F_LENS | F_NO_EDGE) } else { g.mat(rgb8(l.color.map(|c| c * 0.5)), 0.3, 0) };
            let mut last = None;
            for i in 0..=24 {
                let x = -0.5 + i as f32 / 24.0;
                let p = pos + right * x + up * (0.12 * (x * 19.0).sin()) + dir * 0.03;
                if let Some(q) = last {
                    streak(g, q, p, 0.012, m, obj);
                }
                last = Some(p);
            }
            if on {
                glow(g, pos + dir * 0.3, l.color, 0.3 * l.intensity);
            }
        }
        LightKind::Strobe => {
            let flash = on && (t * 8.0).fract() < 0.18;
            tube(g, pos - dir * 0.05, pos + dir * 0.08, 0.16, 4, body, obj, None);
            let m = if flash { g.mat_emissive([255, 255, 255], 4.0, F_LENS | F_NO_EDGE) } else { g.mat([60, 62, 66], 0.6, 0) };
            let (u, v) = across(dir);
            let f = pos + dir * 0.081;
            g.quad(f - u * 0.15 - v * 0.08, f + u * 0.15 - v * 0.08, f + u * 0.15 + v * 0.08, f - u * 0.15 + v * 0.08, m, obj);
            if flash {
                glow(g, pos + dir * 0.5, [1.0, 1.0, 1.0], 3.0 * l.intensity);
            }
        }
        LightKind::Blacklight => {
            let (u, _) = across(dir);
            tube(g, pos - u * 0.6, pos + u * 0.6, 0.05, 8, body, obj, None);
            let m = if on { g.mat_emissive([120, 40, 255], 2.0 * l.intensity, F_LENS | F_NO_EDGE) } else { g.mat([60, 40, 90], 0.4, 0) };
            tube(g, pos - u * 0.55 + dir * 0.04, pos + u * 0.55 + dir * 0.04, 0.025, 6, m, obj, None);
            if on {
                g.lights.push(ShadeLight { pos, dir, cos_outer: 0.5f32.cos() * 0.6, cos_inner: 0.9, color: [0.25 * l.intensity, 0.08 * l.intensity, 0.6 * l.intensity], gobo: 0, bu: v3(1.0, 0.0, 0.0), bv: v3(0.0, 0.0, 1.0), tan_half: 1.0, barn: NO_BARN });
            }
        }
        LightKind::MirrorBall => {
            // A faceted ball hanging on its chain, turning, scattering dots of light.
            let c = pos - v3(0.0, 0.4, 0.0);
            tube(g, pos, c + v3(0.0, 0.2, 0.0), 0.006, 4, body, obj, None);
            let m = g.mat([210, 214, 222], 0.9, 0);
            add_shape(g, Shape::Sphere, &|u: V3| c + v3(u.x * 0.4, (u.y - 0.5) * 0.4, u.z * 0.4), m, obj);
            if on {
                let dm = g.mat_emissive(rgb8(l.color), 2.0 * l.intensity, F_LENS | F_NO_EDGE);
                for i in 0..40 {
                    let a = rnd(i, 1) * std::f32::consts::TAU + t * 0.6;
                    let e = (rnd(i, 2) - 0.5) * 1.6;
                    let d = v3(a.cos() * e.cos(), e.sin() - 0.3, a.sin() * e.cos()).norm();
                    spark(g, c + d * 0.24, 0.012, dm, obj);
                    g.beams.push(BeamTri { p: [c, c + d * 6.0, c + d * 6.0 + v3(0.02, 0.02, 0.0)], w: [0.5, 0.2, 0.2], n: d.cross(v3(0.0, 1.0, 0.0)).norm(), color: l.color.map(|x| x * 0.4 * l.intensity) });
                }
            }
        }
        _ => {}
    }
}

// ------------------------------------------------------------------ theatrical effects and pyro

/// How far through its show an effect is: 0..1 while it plays, None between plays.
fn phase(e: &Effect, t: f32, seed: u32) -> Option<f32> {
    let dur = e.duration.max(0.15);
    let period = dur + 1.2;
    let k = (t + rnd(seed, 9) * period) % period;
    (k < dur).then(|| k / dur)
}

/// Silk flames, lasers and every pyrotechnic and stage-effect device: the housing, and the
/// effect itself while its level is up.
#[allow(clippy::too_many_arguments)]
pub fn effect(g: &mut Geo, l: &Light, li: usize, pos: V3, target: V3, obj: u32, work: bool, t: f32, zones: bool, deck_y: f32) {
    let Some(e) = &l.effect else { return };
    let dark = g.mat([34, 34, 38], 0.3, 0);
    let steel = g.mat([96, 98, 106], 0.5, 0);
    let firing = l.intensity > 0.01 && !work;
    let col = if e.device == Device::Laser { laser_colour(e, t) } else { rgb(&e.colour) };
    let seed = li as u32 * 7919 + 13;
    let up = v3(0.0, 1.0, 0.0);
    let base = v3(pos.x, if e.device == Device::Airburst { pos.y } else { deck_y.max(pos.y - 0.3).min(pos.y) }, pos.z);
    // The housing.
    match e.device {
        Device::SilkFlames => world_box(g, base - v3(0.3, 0.0, 0.3), base + v3(0.3, 0.25, 0.3), dark, obj),
        Device::Laser => world_box(g, pos - v3(0.18, 0.08, 0.18), pos + v3(0.18, 0.08, 0.18), dark, obj),
        Device::Airburst => {
            add_shape(g, Shape::Sphere, &|u: V3| pos + v3(u.x * 0.12, (u.y - 0.5) * 0.12, u.z * 0.12), dark, obj);
            tube(g, pos, pos + up * 0.8, 0.004, 4, steel, obj, None);
        }
        Device::FlameProjector | Device::Fireball | Device::Co2Jet => {
            world_box(g, base - v3(0.2, 0.0, 0.2), base + v3(0.2, 0.3, 0.2), steel, obj);
            tube(g, base + up * 0.3, base + up * 0.42, 0.05, 8, dark, obj, None);
        }
        Device::Confetti => {
            world_box(g, base - v3(0.15, 0.0, 0.15), base + v3(0.15, 0.12, 0.15), dark, obj);
            let d = (target - base).norm();
            let d = if d.y < 0.3 { (d + up).norm() } else { d };
            tube(g, base + up * 0.1, base + up * 0.1 + d * 0.6, 0.07, 10, steel, obj, None);
        }
        Device::LineRocket => {
            world_box(g, pos - v3(0.05, 0.05, 0.05), pos + v3(0.05, 0.05, 0.05), dark, obj);
            g.lines.push(Line3 { a: pos, b: target, color: [140, 140, 150, 200], xray: false });
        }
        Device::Squib | Device::Microdet => world_box(g, base - v3(0.03, 0.0, 0.03), base + v3(0.03, 0.02, 0.03), dark, obj),
        _ => {
            // Pots, mortars and spark machines: a small canister on a base plate.
            world_box(g, base - v3(0.12, 0.0, 0.12), base + v3(0.12, 0.02, 0.12), steel, obj);
            tube(g, base + up * 0.02, base + up * 0.2, 0.05, 10, dark, obj, None);
        }
    }
    if zones {
        let (r, h) = e.device.clearance(e);
        if r > 0.0 {
            safety_zone(g, v3(base.x, deck_y, base.z), r, h, e.device.is_pyro());
        }
    }
    if !firing && !matches!(e.device, Device::SilkFlames) {
        return;
    }
    let lev = l.intensity.max(0.05);
    let m_col = g.mat_emissive(rgb8(col), 2.4 * lev, F_LENS | F_NO_EDGE);
    let top = base + up * 0.2;
    let grav = 9.8;
    match e.device {
        Device::SilkFlames => {
            // Silk tongues fluttering on a fan, lit from inside.
            let m = g.mat_emissive(rgb8(col), if firing { 1.8 * lev } else { 0.15 }, F_LENS | F_NO_EDGE);
            for i in 0..7 {
                let a = i as f32 / 7.0 * std::f32::consts::TAU;
                let flick = 0.75 + 0.25 * (t * 9.0 + i as f32 * 1.7).sin();
                let foot = base + up * 0.25 + v3(a.cos() * 0.15, 0.0, a.sin() * 0.15);
                let tip = foot + up * (e.height.max(0.4) * flick) + v3((t * 5.0 + i as f32).sin() * 0.08, 0.0, (t * 4.0 + i as f32).cos() * 0.08);
                let side = v3(-a.sin(), 0.0, a.cos()) * 0.12;
                g.tri(foot - side, foot + side, tip, m, obj);
            }
            if firing {
                glow(g, base + up * 0.6, col, 0.8 * lev);
            }
        }
        Device::Laser => {
            // A fan of thin beams to the target, sweeping.
            let d0 = (target - pos).norm();
            let side = d0.cross(up).norm();
            let len = (target - pos).len().max(2.0) * 1.2;
            for i in 0..9 {
                let k = (i as f32 / 8.0 - 0.5) * 0.6 + (t * 0.8).sin() * 0.15;
                let d = (d0 + side * k).norm();
                let end = pos + d * len;
                let w = side * 0.012;
                g.beams.push(BeamTri { p: [pos, end - w, end + w], w: [1.0, 1.0, 1.0], n: d.cross(side).norm(), color: col.map(|x| x * 3.0 * lev) });
            }
        }
        Device::Gerb | Device::ColdSpark => {
            if let Some(_p) = phase(e, t, seed) {
                // A fountain of sparks falling back.
                for i in 0..90 {
                    let age = (t * 1.4 + rnd(i, seed)) % 1.0;
                    let v0 = (2.0 * grav * e.height.max(0.5)).sqrt() * (0.75 + 0.25 * rnd(i, 3));
                    let a = rnd(i, 4) * std::f32::consts::TAU;
                    let spread = 0.12 + 0.1 * rnd(i, 5);
                    let tt = age * v0 / grav * 1.6;
                    let p = top + v3(a.cos() * spread * v0 * tt, v0 * tt - 0.5 * grav * tt * tt, a.sin() * spread * v0 * tt);
                    if p.y > base.y {
                        spark(g, p, 0.018, m_col, obj);
                    }
                }
                glow(g, top + up * 0.5, col, 0.9 * lev);
            }
        }
        Device::Mine | Device::Comet | Device::LineRocket => {
            if let Some(p) = phase(e, t, seed) {
                let n = if e.device == Device::Mine { 60 } else { 1 };
                for i in 0..n {
                    let (dx, dz) = if n == 1 { (0.0, 0.0) } else { ((rnd(i, 6) - 0.5) * 0.7, (rnd(i, 7) - 0.5) * 0.7) };
                    let (from, to) = if e.device == Device::LineRocket { (pos, target) } else { (top, top + v3(dx * e.height, e.height, dz * e.height)) };
                    let head = from + (to - from) * p.min(1.0);
                    let tail = from + (to - from) * (p - 0.25).max(0.0);
                    let glit = e.colour == "Glitter" && rnd(i, (t * 20.0) as u32) > 0.5;
                    if !glit {
                        streak(g, tail, head, 0.015, m_col, obj);
                    }
                    for k in 0..6 {
                        spark(g, tail + (head - tail) * (k as f32 / 6.0) + v3(rnd(k, i) - 0.5, 0.0, rnd(i, k) - 0.5) * 0.1, 0.02, m_col, obj);
                    }
                }
                glow(g, top + up * (e.height * p * 0.5), col, 1.2 * lev);
            }
        }
        Device::Airburst => {
            if let Some(p) = phase(e, t, seed) {
                let r = 0.4 + 2.2 * p;
                let smoke = e.colour == "Smoke";
                let confetti = e.colour == "Confetti";
                for i in 0..80 {
                    let a = rnd(i, 1) * std::f32::consts::TAU;
                    let el = (rnd(i, 2) - 0.5) * std::f32::consts::PI;
                    let d = v3(a.cos() * el.cos(), el.sin(), a.sin() * el.cos());
                    let at = pos + d * r - up * (p * p * 1.5);
                    if smoke {
                        if i % 8 == 0 {
                            cloud(g, at, 0.5 + p, [0.7, 0.7, 0.72], 0.25 * (1.0 - p), obj);
                        }
                    } else if confetti {
                        let cm = g.mat(rgb8(rgb(["Red", "Gold", "Blue", "Green", "Pink", "Silver"][i as usize % 6])), 0.4, F_NO_EDGE);
                        spark(g, at, 0.025, cm, obj);
                    } else if !(e.colour == "Glitter" && rnd(i, (t * 18.0) as u32) > 0.5) {
                        spark(g, at, 0.02, m_col, obj);
                    }
                }
                if !smoke {
                    glow(g, pos, col, 2.0 * (1.0 - p) * lev);
                }
            }
        }
        Device::FlashPot | Device::Maroon | Device::Microdet | Device::Squib => {
            if let Some(p) = phase(e, t, seed) {
                let size = match e.device {
                    Device::Maroon => 0.3 + 0.25 * crate::fixtures::MAROONS.iter().position(|x| *x == e.colour).unwrap_or(2) as f32,
                    Device::FlashPot => 0.9,
                    Device::Squib => 0.2,
                    _ => 0.12,
                };
                let c = if e.device == Device::FlashPot { col } else { [1.0, 0.9, 0.7] };
                if p < 0.4 {
                    let m = g.mat_emissive(rgb8(c), 4.0 * lev, F_LENS | F_NO_EDGE);
                    let s = size * (0.4 + p * 2.0);
                    add_shape(g, Shape::Sphere, &|u: V3| top + v3(u.x * s, (u.y - 0.5) * s, u.z * s), m, obj);
                    glow(g, top + up * 0.3, c, 6.0 * size * lev);
                }
                cloud(g, top + up * (0.2 + p * size * 2.0), size * (0.6 + p * 1.5), [0.75, 0.75, 0.77], 0.35 * (1.0 - p), obj);
                if e.device == Device::Squib && e.blood_pack {
                    let bm = g.mat([150, 10, 14], 0.6, F_NO_EDGE);
                    for i in 0..24 {
                        let d = v3(rnd(i, 1) - 0.5, rnd(i, 2) * 0.8, rnd(i, 3) - 0.2).norm();
                        spark(g, top + d * (0.1 + p * 0.6) - up * (p * p * 0.4), 0.015, bm, obj);
                    }
                }
            }
        }
        Device::SmokePuff | Device::Cookies => {
            let long = e.device == Device::Cookies;
            if let Some(p) = phase(e, t, seed) {
                let n = if long { 6 } else { 3 };
                for i in 0..n {
                    let k = ((p + i as f32 / n as f32) % 1.0).max(0.02);
                    let c = top + up * (k * e.height) + v3((i as f32 * 2.1).sin() * 0.2 * k, 0.0, (i as f32 * 1.3).cos() * 0.2 * k);
                    cloud(g, c, 0.4 + 1.2 * k, col, 0.55 * (1.0 - k) * lev, obj);
                }
            }
        }
        Device::FlameProjector | Device::Fireball => {
            if let Some(p) = phase(e, t, seed) {
                let mtip = g.mat_emissive(rgb8(col), 3.0 * lev, F_LENS | F_NO_EDGE);
                let nozzle = base + up * 0.42;
                if e.device == Device::FlameProjector {
                    // A roaring column, flickering.
                    for i in 0..10 {
                        let k = i as f32 / 10.0;
                        let wob = (t * 14.0 + i as f32).sin() * 0.06;
                        let c = nozzle + up * (k * e.height) + v3(wob, 0.0, -wob);
                        let s = 0.25 + 0.5 * k;
                        add_shape(g, Shape::Sphere, &|u: V3| c + v3(u.x * s, (u.y - 0.5) * s * 1.6, u.z * s), mtip, obj);
                    }
                } else {
                    // A ball of fire rolling up and away.
                    let c = nozzle + up * (p * e.height);
                    let s = 0.6 + p * 2.0;
                    add_shape(g, Shape::Sphere, &|u: V3| c + v3(u.x * s, (u.y - 0.5) * s, u.z * s), mtip, obj);
                    cloud(g, c + up * s * 0.5, s * 1.2, [0.2, 0.2, 0.22], 0.3 * p, obj);
                }
                glow(g, nozzle + up * (e.height * 0.4), col, 8.0 * lev);
            }
        }
        Device::Co2Jet => {
            if let Some(p) = phase(e, t, seed) {
                for i in 0..12 {
                    let k = i as f32 / 12.0;
                    let c = base + up * (0.42 + k * e.height * (0.6 + 0.4 * p.min(1.0)));
                    cloud(g, c, 0.2 + 0.7 * k, [0.95, 0.96, 1.0], 0.45 * (1.0 - k * 0.7) * lev, obj);
                }
            }
        }
        Device::Confetti => {
            if let Some(p) = phase(e, t, seed) {
                let d0 = (target - base).norm();
                let d0 = if d0.y < 0.3 { (d0 + up).norm() } else { d0 };
                let rainbow = e.colour == "Rainbow";
                for i in 0..120 {
                    let spread = v3(rnd(i, 1) - 0.5, rnd(i, 2) - 0.5, rnd(i, 3) - 0.5) * 0.5;
                    let d = (d0 + spread).norm();
                    let tt = p * e.duration;
                    let v0 = (2.0 * grav * e.height.max(1.0)).sqrt();
                    let fall = (tt - 0.6).max(0.0);
                    let at = base + up * 0.4 + d * (v0 * tt.min(0.6) + 0.4 * fall) - up * (fall * fall * 1.2 * 0.5) + v3((tt * 3.0 + i as f32).sin() * 0.1 * fall, 0.0, 0.0);
                    if at.y < base.y {
                        continue;
                    }
                    let c = if rainbow { rgb(["Red", "Orange", "Yellow", "Green", "Blue", "Purple"][i as usize % 6]) } else { col };
                    let m = if e.metallic { g.mat_emissive(rgb8(c), 0.6, F_NO_EDGE) } else { g.mat(rgb8(c), 0.2, F_NO_EDGE) };
                    spark(g, at, 0.02, m, obj);
                }
            }
        }
    }
}

/// A laser's colour now: red, green, blue, or RGB mixing round the colours.
fn laser_colour(e: &Effect, t: f32) -> [f32; 3] {
    if e.colour == "RGB" {
        let h = (t * 0.25).fract() * 3.0;
        let k = h.fract();
        match h as u32 {
            0 => [1.0 - k, k, 0.0],
            1 => [0.0, 1.0 - k, k],
            _ => [k, 0.0, 1.0 - k],
        }
    } else {
        rgb(&e.colour)
    }
}

/// A dashed circle on the floor and its height envelope: keep clear.
pub fn safety_zone(g: &mut Geo, at: V3, r: f32, h: f32, pyro: bool) {
    let c = if pyro { [255, 70, 50, 255] } else { [255, 190, 60, 255] };
    let n = 48;
    for i in (0..n).step_by(2) {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        for y in [0.02, h] {
            g.lines.push(Line3 { a: at + v3(a0.cos() * r, y, a0.sin() * r), b: at + v3(a1.cos() * r, y, a1.sin() * r), color: c, xray: true });
        }
    }
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2;
        let p = at + v3(a.cos() * r, 0.0, a.sin() * r);
        g.lines.push(Line3 { a: p, b: p + v3(0.0, h, 0.0), color: c, xray: true });
    }
}
