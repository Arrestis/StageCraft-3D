// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Trees, bushes, hedges, pot plants, grass, flowers, vines and rocks, built from tapered
//! trunks, leaning branches, clusters of leaves and rough boulders. The same seed always
//! grows the same plant.

use crate::build::*;
use crate::kinds::Style;
use crate::recipe::*;

const SOIL: Finish = Finish { kind: FinishKind::Bark, color: [62, 46, 36] };
const POT: Finish = Finish { kind: FinishKind::Stone, color: [176, 96, 66] };

fn bark(u: &Unit) -> Finish {
    Finish {
        kind: FinishKind::Bark,
        color: match u.style {
            Style::Birch => [214, 210, 200],
            Style::Pine => [96, 70, 52],
            Style::Palm => [140, 112, 82],
            Style::Dead => u.finish.color,
            _ => [92, 70, 52],
        },
    }
}

fn shade(f: Finish, k: f32) -> Finish {
    Finish { kind: f.kind, color: f.color.map(|x| (x as f32 * k).clamp(0.0, 255.0) as u8) }
}

fn with(mut b: Block, f: Finish) -> Block {
    b.finish = Some(f);
    b
}

/// A cluster of leaves: a dark heart with leaves all round it.
fn cluster(v: &mut Vec<Block>, at: [f32; 3], size: [f32; 3], f: Finish, density: f32, seed: u32) {
    let k = 0.74;
    if density > 0.45 {
        v.push(with(blk(Tool::Sphere, [at[0], at[1] + size[1] * (1.0 - k) * 0.5, at[2]], size.map(|s| s * k)), shade(f, 0.62)));
    }
    let area = (size[0] * size[1] + size[1] * size[2] + size[0] * size[2]) / 3.0;
    let n = ((60.0 + 190.0 * area.sqrt()) * density).clamp(16.0, 420.0) as u32;
    v.push(with(blk(Tool::Leaves(n, seed), at, size), f));
    v.push(with(blk(Tool::Leaves(n / 3, seed + 77), at, size.map(|s| s * 0.97)), shade(f, 1.22)));
}

/// A branch from (x0, y0, z0) out to (x1, y1, z1).
fn branch(a: [f32; 3], b: [f32; 3], thick: f32, f: Finish) -> Block {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let run = (dx * dx + dz * dz).sqrt().max(0.001);
    let w = run + thick;
    let mut k = blk(Tool::Limb(0.4, (thick / w).min(1.0)), [(a[0] + b[0]) * 0.5, a[1], (a[2] + b[2]) * 0.5], [w, (b[1] - a[1]).max(0.05), thick]);
    // Branches lean to +x; turn that way.
    k.rot = -dz.atan2(dx).to_degrees();
    with(k, f)
}

pub(crate) fn tree(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let (wood, leaf, dens, seed) = (bark(u), u.finish, u.density, u.seed);
    let r = |i: u32| rnd(seed, i);
    let mut v = Vec::new();
    let thick = (h * 0.075).clamp(0.06, 0.6);
    match u.style {
        Style::Pine => {
            v.push(with(blk(Tool::Taper(0.5), [0.0; 3], [thick * 0.9, h * 0.5, thick * 0.9]), wood));
            let n = 5;
            for i in 0..n {
                let t = i as f32 / n as f32;
                let cw = w * (1.0 - t * 0.78);
                let y = h * (0.12 + 0.15 * i as f32);
                let ch = (h * 0.3).min(h - y);
                v.push(with(blk(Tool::Cone, [0.0, y, 0.0], [cw * 0.9, ch, cw * 0.9]), shade(leaf, 0.72 + 0.07 * i as f32)));
                // Needles round the skirt of each layer.
                let count = (cw * 120.0 * dens).clamp(20.0, 320.0) as u32;
                v.push(with(blk(Tool::Leaves(count, seed + i), [0.0, y, 0.0], [cw, ch * 0.5, cw]), shade(leaf, 0.95 + 0.06 * i as f32)));
            }
        }
        Style::Palm => {
            let lean = w * 0.06;
            v.push(branch([-lean, 0.0, 0.0], [lean, h * 0.82, 0.0], thick * 0.8, wood));
            let y = h * 0.68;
            let n = (17.0 * dens.clamp(0.4, 2.0)) as u32;
            v.push(with(blk(Tool::Blades(n, 1.0), [lean, y, 0.0], [w, h - y, d]), leaf));
            v.push(with(blk(Tool::Blades(n, 0.8), [lean, y + (h - y) * 0.15, 0.0], [w * 0.8, (h - y) * 0.85, d * 0.8]), shade(leaf, 1.2)));
            for i in 0..3 {
                let a = i as f32 * 2.1;
                v.push(with(blk(Tool::Sphere, [lean + 0.12 * a.cos(), h * 0.74, 0.12 * a.sin()], [0.16, 0.18, 0.16]), SOIL));
            }
        }
        Style::Dead => {
            v.push(with(blk(Tool::Taper(0.45), [0.0; 3], [thick * 1.2, h * 0.5, thick * 1.2]), wood));
            for i in 0..7 {
                let a = (i as f32 + r(i) * 0.6) * 0.9 + r(9) * 6.0;
                let (ca, sa) = (a.cos(), a.sin());
                let y0 = h * (0.28 + 0.2 * r(i + 20));
                let reach = 0.5 * (0.55 + 0.45 * r(i + 30));
                let tip = [ca * w * reach * 0.8, y0 + h * (0.2 + 0.2 * r(i + 40)), sa * d * reach * 0.8];
                v.push(branch([ca * thick * 0.2, y0, sa * thick * 0.2], tip, thick * 0.5, wood));
                // Twigs.
                for j in 0..2 {
                    let b = a + if j == 0 { 0.6 } else { -0.5 };
                    let end = [(tip[0] + b.cos() * w * 0.12).clamp(-w * 0.5, w * 0.5), (tip[1] + h * (0.12 + 0.14 * r(i * 2 + j + 60))).min(h), (tip[2] + b.sin() * d * 0.12).clamp(-d * 0.5, d * 0.5)];
                    v.push(branch(tip, end, thick * 0.22, wood));
                }
            }
            v.push(branch([0.0, h * 0.48, 0.0], [w * 0.1, h, d * 0.05], thick * 0.5, wood));
        }
        _ => {
            let slim = u.style == Style::Birch;
            let willow = u.style == Style::Willow;
            let th = h * if slim { 0.8 } else { 0.5 };
            let tw = if slim { thick * 0.65 } else { thick * 1.2 };
            v.push(with(blk(Tool::Taper(if slim { 0.5 } else { 0.6 }), [0.0; 3], [tw, th, tw]), wood));
            if slim {
                for i in 0..5 {
                    v.push(with(blk(Tool::Cylinder, [0.0, th * (0.1 + 0.16 * i as f32), 0.0], [tw * (1.0 - 0.09 * i as f32), 0.03, tw * (1.0 - 0.09 * i as f32)]), Finish { kind: FinishKind::Bark, color: [54, 50, 48] }));
                }
            } else {
                // Roots flare, branches spread.
                v.push(with(blk(Tool::Taper(0.5), [0.0; 3], [tw * 1.7, h * 0.07, tw * 1.7]), wood));
            }
            let canopy_y = h * if slim { 0.34 } else { 0.4 };
            let ch = h - canopy_y;
            let n = 6;
            for i in 0..n {
                let a = (i as f32 + 0.4 * r(i)) / n as f32 * std::f32::consts::TAU;
                let (ca, sa) = (a.cos(), a.sin());
                let s = 0.42 + 0.14 * r(i + 10);
                let (cw, cd) = (w * s, d * s);
                let (x, z) = (ca * (w - cw) * 0.5, sa * (d - cd) * 0.5);
                let y = canopy_y + ch * (0.06 + 0.3 * r(i + 20));
                if !slim {
                    v.push(branch([ca * tw * 0.2, th * 0.72, sa * tw * 0.2], [x * 0.75, (y + ch * 0.2).max(th * 0.8), z * 0.75], tw * 0.4, wood));
                }
                cluster(&mut v, [x, y, z], [cw, (ch * 0.46).min(h - y), cd], shade(leaf, 0.88 + 0.22 * r(i + 30)), dens, seed + i);
                if willow {
                    // Trailing branches, nearly to the ground.
                    for j in 0..3 {
                        let b = a + (j as f32 - 1.0) * 0.34;
                        let (bx, bz) = (b.cos() * (w - 0.3) * 0.5, b.sin() * (d - 0.3) * 0.5);
                        let low = h * (0.1 + 0.16 * r(i * 3 + j + 50));
                        let top = y + ch * 0.2;
                        v.push(with(blk(Tool::Leaves((60.0 * dens) as u32 + 10, seed + i * 3 + j + 200), [bx, low, bz], [0.26, (top - low).max(0.2), 0.26]), shade(leaf, 0.95 + 0.25 * r(i * 3 + j + 70))));
                    }
                }
            }
            // The crown.
            let cw = w * 0.62;
            cluster(&mut v, [0.0, h - ch * 0.62, 0.0], [cw, ch * 0.62, d * 0.62], leaf, dens, seed + 40);
        }
    }
    v
}

pub(crate) fn stump(u: &Unit) -> Vec<Block> {
    let (w, h) = (u.w, u.h);
    let mut v = vec![blk(Tool::Taper(0.78), [0.0; 3], [w, h * 0.35, w]), blk(Tool::Taper(0.95), [0.0, h * 0.3, 0.0], [w * 0.8, h * 0.68, w * 0.8])];
    v.push(with(blk(Tool::Cylinder, [0.0, h * 0.97, 0.0], [w * 0.7, h * 0.03, w * 0.7]), Finish { kind: FinishKind::Timber, color: [190, 150, 102] }));
    v
}

pub(crate) fn log(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = vec![blk(Tool::Roll, [0.0; 3], [w * 0.98, h, d])];
    v.push(with(blk(Tool::Roll, [0.0, h * 0.06, 0.0], [w, h * 0.88, d * 0.88]), Finish { kind: FinishKind::Timber, color: [186, 146, 98] }));
    v.push(branch([w * 0.15, h * 0.5, 0.0], [w * 0.28, h * 1.25, d * 0.2], h * 0.22, u.finish));
    v
}

pub(crate) fn bush(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = Vec::new();
    let n = ((w / d).round() as u32 * 2 + 2).clamp(3, 9);
    for i in 0..n {
        let t = if n == 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
        let s = 0.62 + 0.3 * rnd(u.seed, i);
        let cw = (w / (n as f32 * 0.42)).min(w * 0.7);
        let x = (t - 0.5) * (w - cw);
        let z = (rnd(u.seed, i + 20) - 0.5) * d * 0.3;
        cluster(&mut v, [x, 0.0, z], [cw, h * s, (d * 0.8).min(d - 2.0 * z.abs())], shade(u.finish, 0.85 + 0.3 * rnd(u.seed, i + 40)), u.density, u.seed + i);
    }
    cluster(&mut v, [0.0, h * 0.12, 0.0], [w * 0.6, h * 0.88, d * 0.8], u.finish, u.density, u.seed + 60);
    v
}

pub(crate) fn hedge(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let core = with(blk(Tool::Box, [0.0; 3], [w * 0.96, h * 0.97, d * 0.9]), shade(u.finish, 0.6));
    let n = ((2.0 * w * h + 2.0 * d * h + w * d) * 110.0 * u.density).clamp(60.0, 1400.0) as u32;
    vec![core, blk(Tool::LeafBox(n, u.seed + 3), [0.0; 3], [w, h, d]), with(blk(Tool::LeafBox(n / 3, u.seed + 9), [0.0; 3], [w, h, d]), shade(u.finish, 1.25))]
}

fn pot(v: &mut Vec<Block>, w: f32, h: f32) {
    v.push(with(blk(Tool::Taper(1.4), [0.0; 3], [w, h, w]), POT));
    v.push(with(blk(Tool::Cylinder, [0.0, h * 0.86, 0.0], [w * 1.08, h * 0.14, w * 1.08]), POT));
    v.push(with(blk(Tool::Cylinder, [0.0, h * 0.97, 0.0], [w * 0.92, h * 0.04, w * 0.92]), SOIL));
}

pub(crate) fn topiary(u: &Unit) -> Vec<Block> {
    let (w, h) = (u.w, u.h);
    let mut v = Vec::new();
    let pot_h = h * 0.24;
    pot(&mut v, w * 0.62, pot_h);
    let ball = w.min(h * 0.46);
    let y = h - ball;
    v.push(with(blk(Tool::Cylinder, [0.0, pot_h, 0.0], [0.05, (y - pot_h + ball * 0.2).max(0.05), 0.05]), bark(u)));
    cluster(&mut v, [0.0, y, 0.0], [ball, ball, ball], u.finish, u.density * 1.6, u.seed);
    if y - pot_h > ball * 0.8 {
        cluster(&mut v, [0.0, pot_h + 0.04, 0.0], [ball * 0.7, ball * 0.6, ball * 0.7], u.finish, u.density * 1.4, u.seed + 5);
    }
    v
}

pub(crate) fn potted(u: &Unit) -> Vec<Block> {
    let (w, h) = (u.w, u.h);
    let pot_h = h * 0.32;
    let mut v = Vec::new();
    pot(&mut v, w * 0.55, pot_h);
    v.push(blk(Tool::Blades((18.0 * u.density) as u32 + 4, 0.55), [0.0, pot_h * 0.9, 0.0], [w, h - pot_h * 0.9, w]));
    cluster(&mut v, [0.0, pot_h, 0.0], [w * 0.7, (h - pot_h) * 0.72, w * 0.7], u.finish, u.density * 0.4, u.seed);
    v
}

pub(crate) fn fern(u: &Unit) -> Vec<Block> {
    let n = (26.0 * u.density) as u32 + 6;
    vec![blk(Tool::Blades(n, 0.95), [0.0; 3], [u.w, u.h, u.d]), with(blk(Tool::Blades(n, 0.7), [0.0; 3], [u.w * 0.72, u.h * 0.96, u.d * 0.72]), shade(u.finish, 1.25))]
}

pub(crate) fn grass(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = vec![with(blk(Tool::Cylinder, [0.0; 3], [w * 0.96, 0.02, d * 0.96]), shade(u.finish, 0.6))];
    let n = ((w * d * 110.0 * u.density) as u32).clamp(30, 360);
    v.push(blk(Tool::Blades(n, 0.0), [0.0; 3], [w, h, d]));
    v.push(with(blk(Tool::Blades(n, 0.1), [0.0; 3], [w * 0.94, h * 0.86, d * 0.94]), shade(u.finish, 1.22)));
    if u.style == Style::Reeds {
        let n = (9.0 * u.density) as u32 + 2;
        for i in 0..n {
            let a = rnd(u.seed, i) * std::f32::consts::TAU;
            let r = 0.42 * rnd(u.seed, i + 30).sqrt();
            let (x, z) = (a.cos() * w * r, a.sin() * d * r);
            let y = h * (0.62 + 0.2 * rnd(u.seed, i + 60));
            v.push(with(blk(Tool::Cylinder, [x, 0.0, z], [0.012, y, 0.012]), u.finish));
            v.push(with(blk(Tool::Cylinder, [x, y, z], [0.045, (h * 0.16).min(h - y), 0.045]), Finish { kind: FinishKind::Bark, color: [98, 62, 38] }));
        }
    }
    v
}

pub(crate) fn flowers(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let box_h = (h * 0.4).min(0.2);
    let mut v = Vec::new();
    let wood = Finish { kind: FinishKind::Timber, color: [122, 88, 58] };
    for s in [-1.0, 1.0] {
        v.push(with(blk(Tool::Box, [0.0, 0.0, s * (d - 0.03) * 0.5], [w, box_h, 0.03]), wood));
        v.push(with(blk(Tool::Box, [s * (w - 0.03) * 0.5, 0.0, 0.0], [0.03, box_h, d - 0.06]), wood));
    }
    v.push(with(blk(Tool::Box, [0.0, 0.0, 0.0], [w - 0.06, box_h * 0.85, d - 0.06]), SOIL));
    let n = ((w * d * 240.0 * u.density) as u32).clamp(30, 400);
    v.push(with(blk(Tool::LeafBox(n, u.seed), [0.0, box_h * 0.8, 0.0], [w - 0.06, h * 0.45, d - 0.06]), u.finish));
    for (i, c) in [[214, 74, 84], [236, 196, 80], [226, 150, 190], [240, 238, 232], [134, 104, 186]].into_iter().enumerate() {
        let k = (n / 9).max(5);
        v.push(with(blk(Tool::LeafBox(k, u.seed + 20 + i as u32), [0.0, h * 0.5, 0.0], [w - 0.1, h * 0.5, d - 0.1]), Finish { kind: FinishKind::Foliage, color: c }));
    }
    v
}

pub(crate) fn vine(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let wood = Finish { kind: FinishKind::Bark, color: [84, 66, 48] };
    let mut v = Vec::new();
    let n = ((w / 0.28).round() as u32).clamp(2, 24);
    for i in 0..n {
        let x0 = ((i as f32 + 0.5) / n as f32 - 0.5) * w * 0.94;
        let top = h * (0.6 + 0.4 * rnd(u.seed, i));
        let lean = (rnd(u.seed, i + 30) - 0.5) * w / n as f32;
        v.push(branch([x0, 0.0, -d * 0.2], [(x0 + lean).clamp(-w * 0.48, w * 0.48), top * 0.95, -d * 0.2], 0.03, wood));
        // Leaves all the way up, in short lengths so they follow the stem.
        let k = ((top / 0.5).ceil() as u32).clamp(1, 10);
        for j in 0..k {
            let y = top * j as f32 / k as f32;
            let x = x0 + lean * (j as f32 + 0.5) / k as f32;
            let lw = (w / n as f32 * 1.5).min(w - 2.0 * x.abs()).max(0.08);
            v.push(with(blk(Tool::Leaves((44.0 * u.density) as u32 + 6, u.seed + i * 31 + j), [x, y, 0.0], [lw, top / k as f32 * 1.15, d]), shade(u.finish, 0.85 + 0.4 * rnd(u.seed, i * 9 + j + 50))));
        }
    }
    v
}

pub(crate) fn hanging(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = vec![with(blk(Tool::Roll, [0.0, h - 0.06, 0.0], [w, 0.04, 0.04]), Finish { kind: FinishKind::Bark, color: [84, 66, 48] })];
    let n = ((w / 0.24).round() as u32).clamp(2, 30);
    cluster(&mut v, [0.0, h * 0.78, 0.0], [w, h * 0.22, d], u.finish, u.density, u.seed);
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 - 0.5) * (w - 0.2);
        let len = h * (0.35 + 0.6 * rnd(u.seed, i));
        let z = (rnd(u.seed, i + 40) - 0.5) * d * 0.5;
        v.push(with(blk(Tool::Leaves((46.0 * u.density) as u32 + 8, u.seed + i + 90), [x, h - len, z], [0.18, len, 0.18]), shade(u.finish, 0.85 + 0.4 * rnd(u.seed, i + 70))));
    }
    v
}

pub(crate) fn rocks(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let mut v = vec![blk(Tool::Rock(u.seed + 1), [-w * 0.06, 0.0, -d * 0.04], [w * 0.88, h, d * 0.9])];
    v.push(with(blk(Tool::Rock(u.seed + 5), [w * 0.3, 0.0, d * 0.28], [w * 0.4, h * 0.45, d * 0.44]), shade(u.finish, 0.92)));
    v.push(with(blk(Tool::Rock(u.seed + 8), [-w * 0.34, 0.0, d * 0.32], [w * 0.26, h * 0.28, d * 0.32]), shade(u.finish, 1.06)));
    v
}

pub(crate) fn cliff(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let r = |i: u32| rnd(u.seed, i);
    let mut v = Vec::new();
    // Ledges of rock, each set back from the one below.
    let layers = ((h / 0.7).round() as u32).clamp(2, 7);
    for k in 0..layers {
        let t = k as f32 / layers as f32;
        let lh = h / layers as f32;
        let n = ((w / 1.0) as u32).clamp(2, 8);
        for i in 0..n {
            let bw = (w / n as f32 * 1.45).min(w);
            let x = ((i as f32 + 0.5) / n as f32 - 0.5) * w * (1.0 - 0.2 * t);
            let bw = bw.min(w - 2.0 * x.abs()).max(w * 0.2);
            let bd = d * (1.0 - 0.45 * t) * (0.8 + 0.2 * r(k * 10 + i));
            let y = (h * t - lh * 0.25).max(0.0);
            let bh = (lh * (1.25 + 0.25 * r(k * 10 + i + 100))).min(h - y);
            v.push(with(blk(Tool::Rock(u.seed + k * 10 + i), [x.clamp(-(w - bw) * 0.5, (w - bw) * 0.5), y, (-d + bd) * 0.5], [bw, bh, bd]), shade(u.finish, 0.86 + 0.24 * r(k * 10 + i + 200))));
        }
    }
    v
}
