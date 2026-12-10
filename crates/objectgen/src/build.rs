// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From a recipe to building blocks. Each block is something Stagecraft's own modelling tools
//! make: nothing here is a ready-made mesh.

use crate::recipe::*;

/// A Stagecraft modelling tool. Every block is this shape stretched to its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Box,
    Cylinder,
    Cone,
    Sphere,
    /// Wedge rising towards the back.
    Ramp,
    /// Solid stairs rising towards the back.
    Stairs(u8),
    /// The panel above a rounded arch.
    ArchTop,
    /// Solid triangular prism: the triangles face front and back.
    Gable,
    /// Two roof slopes over a gable. The number is the inside size as a share of the outside.
    GableShell(f32),
    /// Four-sided roof. The number is the ridge length (front to back) as a share of the depth.
    Hip(f32),
    /// Box with a smaller top: the top's width and depth as a share of the bottom's.
    Bevel(f32, f32),
}

/// How a hinged block swings (see Stagecraft's `Hinge`).
#[derive(Clone, Debug, PartialEq)]
pub struct Swing {
    /// -1 = hinged on its left edge, +1 = right edge.
    pub side: i8,
    pub open_deg: f32,
    pub label: String,
    /// Hinge line from the block's own base centre (None = its edge).
    pub pivot: Option<[f32; 3]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub tool: Tool,
    /// Middle of its base (x, z) and its bottom (y).
    pub at: [f32; 3],
    /// Width, height, depth.
    pub size: [f32; 3],
    /// Turn about the upright axis, degrees.
    pub rot: f32,
    /// None = the object's main finish (its first part's).
    pub finish: Option<Finish>,
    pub swing: Option<Swing>,
}

const TRIM: Finish = Finish { kind: FinishKind::Painted, color: [235, 230, 220] };
const DOOR: Finish = Finish { kind: FinishKind::Timber, color: [120, 70, 40] };
const BRASS: Finish = Finish { kind: FinishKind::Metal, color: [200, 170, 90] };
const DARK_WOOD: Finish = Finish { kind: FinishKind::Timber, color: [92, 60, 38] };

/// Turn a point about the upright axis (the same way Stagecraft turns set pieces).
fn turn(x: f32, z: f32, deg: f32) -> (f32, f32) {
    let (s, c) = deg.to_radians().sin_cos();
    (x * c + z * s, -x * s + z * c)
}

fn blk(tool: Tool, at: [f32; 3], size: [f32; 3]) -> Block {
    Block { tool, at, size: size.map(|s| s.max(0.003)), rot: 0.0, finish: None, swing: None }
}

/// Lowest and highest corner of a set of blocks (doors shut).
pub fn bounds(blocks: &[Block]) -> ([f32; 3], [f32; 3]) {
    if blocks.is_empty() {
        return ([0.0; 3], [0.0; 3]);
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for b in blocks {
        let (hw, hd) = (b.size[0] * 0.5, b.size[2] * 0.5);
        for (x, z) in [(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)] {
            let (x, z) = turn(x, z, b.rot);
            lo[0] = lo[0].min(b.at[0] + x);
            hi[0] = hi[0].max(b.at[0] + x);
            lo[2] = lo[2].min(b.at[2] + z);
            hi[2] = hi[2].max(b.at[2] + z);
        }
        lo[1] = lo[1].min(b.at[1]);
        hi[1] = hi[1].max(b.at[1] + b.size[1]);
    }
    (lo, hi)
}

/// Build a recipe. The object's base is on the floor (lowest point y = 0) and its front faces +Z.
pub fn build(r: &Recipe) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let Some(main) = r.units.first() else { return out };
    // The first part, in a row if there are several.
    let one = unit_blocks(main);
    let n = main.count.max(1);
    let step = main.w + main.w.max(0.8);
    for i in 0..n {
        let x = (i as f32 - (n - 1) as f32 * 0.5) * step;
        out.extend(moved(&one, x, 0.0, 0.0, 0.0));
    }
    let main_w = main.w + step * (n - 1) as f32;
    let main_top = bounds(&out).1[1];
    // Extra parts.
    let on_top_total: u32 = r.units.iter().skip(1).filter(|u| u.place == Place::OnTop).map(|u| u.count.max(1)).sum();
    let mut on_top_i = 0u32;
    for u in r.units.iter().skip(1) {
        let mut b = unit_blocks(u);
        if u.finish != main.finish {
            for x in b.iter_mut().filter(|x| x.finish.is_none()) {
                x.finish = Some(u.finish);
            }
        }
        let cnt = u.count.max(1);
        // Steps and ramps lead up to the side they are on.
        let leads = matches!(u.base, Base::Stairs | Base::Ramp);
        let spread = |i: u32| (i as f32 - (cnt - 1) as f32 * 0.5) * (u.w + 0.4);
        match u.place {
            Place::OnTop => {
                for _ in 0..cnt {
                    let x = ((on_top_i as f32 + 0.5) / on_top_total.max(1) as f32 - 0.5) * main_w;
                    on_top_i += 1;
                    out.extend(moved(&b, x, main_top, 0.0, 0.0));
                }
            }
            Place::Front | Place::Back => {
                let s = if u.place == Place::Front { 1.0 } else { -1.0 };
                let rot = if leads && s < 0.0 { 180.0 } else { 0.0 };
                for i in 0..cnt {
                    out.extend(moved(&b, spread(i), 0.0, s * (main.d + u.d) * 0.5, rot));
                }
            }
            Place::Left | Place::Right => {
                let s = if u.place == Place::Left { -1.0 } else { 1.0 };
                for i in 0..cnt {
                    if leads {
                        out.extend(moved(&b, s * (main_w + u.d) * 0.5, 0.0, spread(i), 90.0 * s));
                    } else if u.base == Base::Wall && main.base == Base::Wall {
                        // A return: a side wall coming forward from the end of the main wall.
                        out.extend(moved(&b, s * (main_w - u.d) * 0.5, 0.0, (main.d + u.w) * 0.5, -90.0 * s));
                    } else {
                        let x = s * ((main_w + u.w) * 0.5 + i as f32 * (u.w + 0.2));
                        out.extend(moved(&b, x, 0.0, 0.0, 0.0));
                    }
                }
            }
            Place::Corners => {
                // On the corners of a platform; just outside the corners of anything taller.
                let on = main.base == Base::Platform || main.h <= 1.2;
                let (x, z, y) = if on { ((main_w - u.w) * 0.5, (main.d - u.d) * 0.5, main_top) } else { ((main_w + u.w) * 0.5, (main.d + u.d) * 0.5, 0.0) };
                for (sx, sz) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    out.extend(moved(&b, sx * x, y, sz * z, 0.0));
                }
            }
            Place::Beside => {
                for _ in 0..cnt {
                    let x = bounds(&out).1[0] - bounds(&b).0[0] + 0.3;
                    out.extend(moved(&b, x, 0.0, 0.0, 0.0));
                }
            }
        }
    }
    // Grounded: the lowest point stands on the floor.
    let lo = bounds(&out).0[1];
    for b in out.iter_mut() {
        b.at[1] -= lo;
    }
    out
}

fn moved(b: &[Block], x: f32, y: f32, z: f32, rot: f32) -> Vec<Block> {
    b.iter()
        .map(|k| {
            let mut k = k.clone();
            let (a, c) = turn(k.at[0], k.at[2], rot);
            k.at = [a + x, k.at[1] + y, c + z];
            k.rot += rot;
            k
        })
        .collect()
}

fn unit_blocks(u: &Unit) -> Vec<Block> {
    let mut v = Vec::new();
    let (w, d, h) = (u.w, u.d, u.h);
    let bevelled = u.bevel > 0.001 && matches!(u.base, Base::Box | Base::Platform);
    let body_h = if bevelled { (h - u.bevel).max(0.01) } else { h };
    match u.base {
        Base::Box if u.is_shell() => shell(&mut v, u, body_h),
        Base::Box => v.push(blk(Tool::Box, [0.0; 3], [w, body_h, d])),
        Base::Wall => wall(&mut v, w, h, d, 0.0, 0.0, &u.openings.iter().collect::<Vec<_>>()),
        Base::Arch => {
            let pier = (w * 0.16).clamp(0.05, 0.4);
            let mut o = Opening::new(OpeningKind::Doorway, Face::Front);
            o.arched = true;
            o.w = (w - 2.0 * pier).max(0.05);
            o.h = (h - pier.min(h * 0.2)).max(0.05);
            wall(&mut v, w, h, d, 0.0, 0.0, &[&o]);
        }
        Base::Platform => {
            let deck = 0.025f32.min(body_h * 0.3);
            v.push(blk(Tool::Box, [0.0; 3], [w, body_h - deck, d]));
            let mut top = blk(Tool::Box, [0.0, body_h - deck, 0.0], [w, deck, d]);
            top.finish = Some(Finish { kind: u.finish.kind, color: u.finish.color.map(|x| x.saturating_sub(18)) });
            v.push(top);
        }
        Base::Stairs => v.push(blk(Tool::Stairs(u.treads.clamp(1, 60) as u8), [0.0; 3], [w, h, d])),
        Base::Ramp => v.push(blk(Tool::Ramp, [0.0; 3], [w, h, d])),
        Base::Cylinder => v.push(blk(Tool::Cylinder, [0.0; 3], [w, h, d])),
        Base::Cone => v.push(blk(Tool::Cone, [0.0; 3], [w, h, d])),
        Base::Sphere => v.push(blk(Tool::Sphere, [0.0; 3], [w, h, d])),
        Base::Column => {
            // Square base, round foot, shaft, round neck, square top.
            let b = (w * 0.35).min(h * 0.1);
            v.push(blk(Tool::Box, [0.0; 3], [w, b * 0.6, d]));
            v.push(blk(Tool::Cylinder, [0.0, b * 0.6, 0.0], [w * 0.92, b * 0.4, d * 0.92]));
            v.push(blk(Tool::Cylinder, [0.0, b, 0.0], [w * 0.74, h - 2.0 * b, d * 0.74]));
            v.push(blk(Tool::Cylinder, [0.0, h - b, 0.0], [w * 0.92, b * 0.4, d * 0.92]));
            v.push(blk(Tool::Box, [0.0, h - b * 0.6, 0.0], [w, b * 0.6, d]));
        }
        Base::Table => {
            let top = 0.04f32.min(h * 0.3);
            let leg = 0.06f32.min(w.min(d) * 0.25);
            v.push(blk(Tool::Box, [0.0, h - top, 0.0], [w, top, d]));
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let mut l = blk(Tool::Box, [sx * (w * 0.5 - leg * 0.8), 0.0, sz * (d * 0.5 - leg * 0.8)], [leg, h - top, leg]);
                l.finish = Some(DARK_WOOD);
                v.push(l);
            }
        }
        Base::Crate => {
            let e = (w.min(d).min(h) * 0.12).min(0.08);
            let i = e * 0.35;
            v.push(blk(Tool::Box, [0.0, i, 0.0], [w - 2.0 * i, h - 2.0 * i, d - 2.0 * i]));
            let mut edge = |at: [f32; 3], size: [f32; 3]| {
                let mut b = blk(Tool::Box, at, size);
                b.finish = Some(Finish { kind: u.finish.kind, color: u.finish.color.map(|x| x.saturating_sub(34)) });
                v.push(b);
            };
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                edge([sx * (w - e) * 0.5, 0.0, sz * (d - e) * 0.5], [e, h, e]);
            }
            for y in [0.0, h - e] {
                for s in [-1.0, 1.0] {
                    edge([0.0, y, s * (d - e) * 0.5], [w - 2.0 * e, e, e]);
                    edge([s * (w - e) * 0.5, y, 0.0], [e, e, d - 2.0 * e]);
                }
            }
        }
        Base::Frame => {
            let p = (w.min(h) * 0.12).clamp(0.02, 0.2).min(w * 0.4);
            for s in [-1.0, 1.0] {
                v.push(blk(Tool::Box, [s * (w - p) * 0.5, 0.0, 0.0], [p, h, d]));
            }
            v.push(blk(Tool::Box, [0.0, h - p, 0.0], [w - 2.0 * p, p, d]));
            // Tall frames are portals you walk through; small ones have a bottom rail.
            if h < 1.8 {
                v.push(blk(Tool::Box, [0.0; 3], [w - 2.0 * p, p, d]));
            }
        }
    }
    if bevelled {
        let b = h - body_h;
        v.push(blk(Tool::Bevel((1.0 - 2.0 * b / w).max(0.05), (1.0 - 2.0 * b / d).max(0.05)), [0.0, body_h, 0.0], [w, b, d]));
    }
    if let Some(r) = &u.roof {
        roof(&mut v, w, d, h, r, u.base);
    }
    v
}

/// A hollow box: four walls (cut for doors and windows) and a top.
fn shell(v: &mut Vec<Block>, u: &Unit, h: f32) {
    let (w, d, t) = (u.w, u.d, u.wall_t);
    let gone = |f: Face| u.open.contains(&f) || (!f.is_wall() && u.openings.iter().any(|o| o.face == f));
    let on = |f: Face| -> Vec<&Opening> { u.openings.iter().filter(|o| o.face == f).collect() };
    let top_on = u.roof.is_none() && u.bevel <= 0.001 && !gone(Face::Top);
    let wall_h = if top_on { (h - t).max(0.02) } else { h };
    if !gone(Face::Front) {
        wall(v, w, wall_h, t, 0.0, (d - t) * 0.5, &on(Face::Front));
    }
    if !gone(Face::Back) {
        wall(v, w, wall_h, t, 180.0, (d - t) * 0.5, &on(Face::Back));
    }
    // Side walls run between the front and back walls that are there.
    let z1 = d * 0.5 - if gone(Face::Front) { 0.0 } else { t };
    let z0 = -d * 0.5 + if gone(Face::Back) { 0.0 } else { t };
    let (len, mid) = ((z1 - z0).max(0.01), (z0 + z1) * 0.5);
    for (f, rot) in [(Face::Left, -90.0), (Face::Right, 90.0)] {
        if gone(f) {
            continue;
        }
        // Openings are measured from the middle of the whole side; this wall's middle is at `mid`.
        let shift = if f == Face::Left { -mid } else { mid };
        let os: Vec<Opening> = on(f)
            .into_iter()
            .map(|o| {
                let mut o = o.clone();
                o.w = o.w.min(len - 0.02).max(0.01);
                let room = ((len - o.w) * 0.5).max(0.0);
                o.x = (o.x + shift).clamp(-room, room);
                o
            })
            .collect();
        let mut side = Vec::new();
        wall(&mut side, len, wall_h, t, rot, (w - t) * 0.5, &os.iter().collect::<Vec<_>>());
        for b in side.iter_mut() {
            b.at[2] += mid;
        }
        v.extend(side);
    }
    if top_on {
        v.push(blk(Tool::Box, [0.0, h - t, 0.0], [w, t, d]));
    }
}

/// One wall, `len` long, `h` high and `t` thick, standing `out` from the middle and facing
/// `rot` (0 = front, 180 = back, -90 = left, 90 = right), with openings cut through it.
fn wall(v: &mut Vec<Block>, len: f32, h: f32, t: f32, rot: f32, out: f32, openings: &[&Opening]) {
    // A block at `u` along the wall and `y` up.
    let put = |tool: Tool, u: f32, y: f32, size: [f32; 3]| -> Block {
        let (x, z) = turn(u, out, rot);
        let mut b = blk(tool, [x, y, z], size);
        b.rot = rot;
        b
    };
    let mut os: Vec<&Opening> = openings.to_vec();
    os.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut cur = -len * 0.5;
    for o in &os {
        let u0 = (o.x - o.w * 0.5).max(cur);
        let u1 = (o.x + o.w * 0.5).min(len * 0.5);
        if u1 - u0 < 0.01 {
            continue;
        }
        let (uw, um) = (u1 - u0, (u0 + u1) * 0.5);
        if u0 - cur > 0.002 {
            v.push(put(Tool::Box, (cur + u0) * 0.5, 0.0, [u0 - cur, h, t]));
        }
        cur = u1;
        let (y0, y1) = (o.sill.min(h), (o.sill + o.h).min(h));
        if y0 > 0.002 {
            v.push(put(Tool::Box, um, 0.0, [uw, y0, t]));
        }
        if h - y1 > 0.002 {
            v.push(put(Tool::Box, um, y1, [uw, h - y1, t]));
        }
        // Rounded top: the arch panel fills the corners of the opening.
        let rise = if o.arched { (uw * 0.5).min((y1 - y0) * 0.6) } else { 0.0 };
        if rise > 0.0 {
            v.push(put(Tool::ArchTop, um, y1 - rise, [uw, rise, t]));
        }
        let clear = y1 - rise;
        let mut f = 0.0;
        if o.frame {
            f = 0.05f32.min(uw * 0.12);
            let deep = t + 0.04;
            let mut trim = |u: f32, y: f32, size: [f32; 3]| {
                let mut b = put(Tool::Box, u, y, size);
                b.finish = Some(TRIM);
                v.push(b);
            };
            for s in [-1.0, 1.0] {
                trim(um + s * (uw - f) * 0.5, y0, [f, clear - y0, deep]);
            }
            if rise <= 0.0 {
                trim(um, y1 - f, [uw - 2.0 * f, f, deep]);
            }
            if o.kind == OpeningKind::Window {
                trim(um, y0, [uw - 2.0 * f, f, deep + 0.03]);
            }
        }
        let inner_w = uw - 2.0 * f;
        let head = if rise > 0.0 { 0.0 } else { f };
        match o.kind {
            OpeningKind::Door => {
                let leaf_h = (clear - head - y0 - 0.01).max(0.05);
                let lt = 0.04f32.min(t.max(0.02));
                let n = if o.double { 2 } else { 1 };
                let lw = (inner_w / n as f32 - 0.006).max(0.02);
                for k in 0..n {
                    let side: i8 = if k == 0 { -1 } else { 1 };
                    let s = side as f32;
                    let lu = if n == 1 { um } else { um + s * inner_w * 0.25 };
                    let label = if n == 1 { "Door" } else if k == 0 { "Left door" } else { "Right door" };
                    let mut leaf = put(Tool::Box, lu, y0 + 0.005, [lw, leaf_h, lt]);
                    leaf.finish = Some(o.finish.unwrap_or(DOOR));
                    leaf.swing = Some(Swing { side, open_deg: o.open_deg, label: label.into(), pivot: None });
                    v.push(leaf);
                    // The handle swings with the leaf.
                    let du = -s * (lw * 0.5 - 0.07f32.min(lw * 0.2));
                    let mut handle = put(Tool::Box, lu + du, y0 + (leaf_h * 0.5).min(1.0), [0.03, 0.1f32.min(leaf_h * 0.1), lt + 0.08]);
                    handle.finish = Some(BRASS);
                    handle.swing = Some(Swing { side, open_deg: o.open_deg, label: label.into(), pivot: Some([s * lw * 0.5 - du, 0.0, 0.0]) });
                    v.push(handle);
                }
            }
            OpeningKind::Window => {
                let (gy, gh) = (y0 + f, (clear - y0 - f - head).max(0.02));
                let mut g = put(Tool::Box, um, gy, [inner_w, gh, 0.012]);
                g.finish = Some(o.finish.filter(|x| x.kind == FinishKind::Glass).unwrap_or(Finish::of(FinishKind::Glass)));
                v.push(g);
                let bar = 0.025f32.min(inner_w * 0.1);
                for (by, bw, bh) in [(gy, bar, gh), (gy + gh * 0.5 - bar * 0.5, inner_w, bar)] {
                    let mut b = put(Tool::Box, um, by, [bw, bh, 0.03]);
                    b.finish = Some(TRIM);
                    v.push(b);
                }
            }
            OpeningKind::Curtain => {
                let n = ((inner_w / 0.1).ceil() as usize).clamp(2, 40);
                let p = inner_w / n as f32;
                for k in 0..n {
                    let mut b = put(Tool::Cylinder, um - inner_w * 0.5 + p * (k as f32 + 0.5), y0, [p * 1.1, y1 - y0, p * 0.8]);
                    b.finish = Some(o.finish.unwrap_or(Finish::of(FinishKind::Curtain)));
                    v.push(b);
                }
            }
            OpeningKind::Doorway | OpeningKind::Cutout => {}
        }
    }
    if len * 0.5 - cur > 0.002 {
        v.push(put(Tool::Box, (cur + len * 0.5) * 0.5, 0.0, [len * 0.5 - cur, h, t]));
    }
}

fn roof(v: &mut Vec<Block>, w: f32, d: f32, y: f32, r: &Roof, base: Base) {
    let ov = r.overhang;
    let pitch = r.pitch.max(1.0).to_radians();
    let m = pitch.tan();
    let (rw, rd) = (w + 2.0 * ov, d + 2.0 * ov);
    let mut tiles = |b: Block| {
        let mut b = b;
        b.finish = Some(r.finish);
        v.push(b);
    };
    match r.kind {
        RoofKind::Gable => {
            // `a` = the span the triangle covers, `b` = the length of the ridge.
            let (a, b, rot) = if r.ridge_across { (d, w, 90.0) } else { (w, d, 0.0) };
            // The slopes sit on top: their underside passes through the top edges of the walls.
            let inner = a * 0.5 + ov;
            let outer = inner + r.thick / pitch.cos() / m;
            let mut s = blk(Tool::GableShell(inner / outer), [0.0, y - ov * m, 0.0], [2.0 * outer, outer * m, b + 2.0 * ov]);
            s.rot = rot;
            tiles(s);
            // The triangle of wall under them, in the walls' own finish.
            let mut g = blk(Tool::Gable, [0.0, y, 0.0], [a, a * 0.5 * m, b]);
            g.rot = rot;
            v.push(g);
        }
        RoofKind::Hip | RoofKind::Pyramid => {
            let (short, long, rot) = if rd >= rw { (rw, rd, 0.0) } else { (rd, rw, 90.0) };
            let ridge = if r.kind == RoofKind::Pyramid { 0.0 } else { 1.0 - short / long };
            tiles(blk(Tool::Box, [0.0, y, 0.0], [rw, r.thick, rd]));
            let mut h = blk(Tool::Hip(ridge), [0.0, y + r.thick, 0.0], [short, short * 0.5 * m, long]);
            h.rot = rot;
            tiles(h);
        }
        RoofKind::Flat => tiles(blk(if base.is_round() { Tool::Cylinder } else { Tool::Box }, [0.0, y, 0.0], [rw, r.thick, rd])),
        RoofKind::Sloped => {
            tiles(blk(Tool::Box, [0.0, y, 0.0], [rw, r.thick, rd]));
            tiles(blk(Tool::Ramp, [0.0, y + r.thick, 0.0], [rw, rd * m, rd]));
        }
        RoofKind::Cone => tiles(blk(Tool::Cone, [0.0, y, 0.0], [rw, rw.min(rd) * 0.5 * m, rd])),
    }
}
