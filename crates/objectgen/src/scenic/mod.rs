// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Named pieces of architecture ("switchback stairs", "mansard roof", "portico"). Each is made
//! of ordinary blocks and fills the width, depth and height it is given.

mod arches;
mod details;
mod doors;
mod roofs;
mod steps;
mod walls;

use crate::build::*;
use crate::recipe::*;

type V = Vec<Block>;

const fn fin(kind: FinishKind, color: [u8; 3]) -> Finish {
    Finish { kind, color }
}
const STONE: Finish = fin(FinishKind::Stone, [160, 155, 145]);
const GLASS: Finish = fin(FinishKind::Glass, [170, 205, 225]);
const TILE: Finish = fin(FinishKind::Painted, [122, 62, 50]);
const DARK: Finish = fin(FinishKind::Painted, [28, 26, 26]);
const GOLD: Finish = fin(FinishKind::Metal, [204, 168, 80]);
const RED: Finish = fin(FinishKind::Painted, [170, 44, 44]);
const CREAM: Finish = fin(FinishKind::Canvas, [236, 226, 204]);

fn bx(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> Block {
    blk(Tool::Box, [x, y, z], [w, h, d])
}
fn cyl(x: f32, y: f32, z: f32, dia: f32, h: f32) -> Block {
    blk(Tool::Cylinder, [x, y, z], [dia, h, dia])
}
fn ball(x: f32, y: f32, z: f32, dia: f32) -> Block {
    blk(Tool::Sphere, [x, y, z], [dia, dia, dia])
}
fn with(mut b: Block, f: Finish) -> Block {
    b.finish = Some(f);
    b
}
fn rot(mut b: Block, deg: f32) -> Block {
    b.rot = deg;
    b
}
fn glow(mut b: Block, g: f32) -> Block {
    b.glow = g;
    b
}
/// A straight bar between two points seen from the front, `t` thick and `deep` front to back.
fn bar(x0: f32, y0: f32, x1: f32, y1: f32, z: f32, t: f32, deep: f32) -> Block {
    let ((x0, y0), (x1, y1)) = if x0 <= x1 { ((x0, y0), (x1, y1)) } else { ((x1, y1), (x0, y0)) };
    let (mx, lo) = ((x0 + x1) * 0.5, y0.min(y1));
    let (dx, dy) = (x1 - x0, (y1 - y0).abs());
    if dx < 0.01 {
        return bx(mx, lo, z, t, dy.max(t), deep);
    }
    if dy < 0.005 {
        return bx(mx, lo, z, dx, t, deep);
    }
    let h = dy + t;
    rot(blk(Tool::Slant(t / h), [mx, lo, z], [deep, h, dx]), if y1 > y0 { -90.0 } else { 90.0 })
}
/// A bar rising to the back: from height `y0` at the front edge to `y1` at the back.
fn slope(x: f32, y0: f32, y1: f32, z: f32, w: f32, t: f32, d: f32) -> Block {
    let h = (y1 - y0).max(0.01) + t;
    blk(Tool::Slant(t / h), [x, y0, z], [w, h, d])
}
/// A round plate facing the audience.
fn wheel(x: f32, y: f32, z: f32, dia: f32, thick: f32) -> Block {
    rot(blk(Tool::Roll, [x, y, z], [thick, dia, dia]), 90.0)
}
/// Something turned on a lathe: (radius, height) from the bottom up.
fn lathe(v: &mut V, x: f32, z: f32, pts: &[(f32, f32)], f: Option<Finish>) {
    for p in pts.windows(2) {
        let ((r0, y0), (r1, y1)) = (p[0], p[1]);
        let m = r0.max(r1).max(0.005);
        if y1 - y0 < 0.002 {
            continue;
        }
        let mut b = blk(Tool::Taper((r1 / r0.max(0.004)).clamp(0.02, 20.0)), [x, y0, z], [2.0 * m, y1 - y0, 2.0 * m]);
        b.finish = f;
        v.push(b);
    }
}
/// The same, with radius and height as shares of `r` and `h`.
fn turned(v: &mut V, r: f32, h: f32, pts: &[(f32, f32)], f: Option<Finish>) {
    let p: Vec<(f32, f32)> = pts.iter().map(|(a, b)| (a * r, b * h)).collect();
    lathe(v, 0.0, 0.0, &p, f);
}
/// A wall with openings, facing the audience at depth `z`.
fn wall_at(v: &mut V, z: f32, w: f32, h: f32, t: f32, os: &[Opening]) {
    let mut k = Vec::new();
    wall(&mut k, w, h, t, 0.0, 0.0, &os.iter().collect::<Vec<_>>(), false);
    v.extend(moved(&k, 0.0, 0.0, z, 0.0));
}
fn hole(kind: OpeningKind, x: f32, sill: f32, w: f32, h: f32) -> Opening {
    let mut o = Opening::new(kind, Face::Front);
    (o.x, o.sill, o.w, o.h) = (x, sill, w.max(0.05), h.max(0.05));
    o
}
fn arched(mut o: Opening) -> Opening {
    o.arched = true;
    o
}
/// Evenly spaced places across a width: `n` of them, the first and last on the ends.
fn across(n: usize, w: f32) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| if n < 2 { 0.0 } else { (i as f32 / (n - 1) as f32 - 0.5) * w })
}
/// How many of something `each` long fit in a length.
fn fits(len: f32, each: f32, lo: usize, hi: usize) -> usize {
    ((len / each.max(0.01)).round() as usize).clamp(lo, hi)
}
/// A full ring standing on the floor plan: outside radius, thickness, bottom, height.
fn hoop(r: f32, thick: f32, y: f32, h: f32) -> Block {
    crate::curves::ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), r, thick, 0.0, 360.0, y, h)
}
/// The treads of a flight `h` high, unless the recipe says.
fn treads(u: &Unit) -> u32 {
    if u.treads > 0 {
        u.treads.min(60)
    } else {
        usual_treads(u)
    }
}

/// How many treads one of these usually has at its height.
pub(crate) fn usual_treads(u: &Unit) -> u32 {
    match u.feature.as_str() {
        "bleachers" | "amphitheatre steps" => (u.h / 0.3).round().clamp(2.0, 10.0) as u32,
        "ziggurat" => 5,
        _ => (u.h / 0.18).round().clamp(2.0, 40.0) as u32,
    }
}

/// Has a number of treads that can be changed.
pub fn has_treads(name: &str) -> bool {
    matches!(
        name,
        "l shaped stairs" | "switchback stairs" | "t shaped stairs" | "double stairs" | "horseshoe stairs" | "grand staircase" | "winder stairs" | "helical stairs" | "floating stairs" | "paddle stairs" | "escape stairs" | "bleachers" | "amphitheatre steps" | "ziggurat"
    )
}

/// Build one by name. `false` if there's no such thing.
pub(crate) fn build_into(v: &mut V, u: &Unit) -> bool {
    steps::build(v, u) || arches::build(v, u) || walls::build(v, u) || doors::build(v, u) || roofs::build(v, u) || details::build(v, u)
}

pub(crate) fn blocks(u: &Unit) -> V {
    let mut v = V::new();
    if !build_into(&mut v, u) || v.is_empty() {
        v = vec![bx(0.0, 0.0, 0.0, u.w, u.h, u.d)];
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::TERMS;

    /// Every named piece has a builder, and fills roughly the size it's given.
    #[test]
    fn every_named_piece_is_really_built() {
        let mut bad = Vec::new();
        for (i, t) in TERMS.iter().enumerate().filter(|(_, t)| t.base.is_named()) {
            let mut u = Unit::of_term(i);
            assert_eq!(u.feature, t.words[0]);
            for k in [1.0, 0.4, 2.0] {
                let mut x = u.clone();
                (x.w, x.d, x.h) = (u.w * k, u.d * k, u.h * k);
                let mut v = V::new();
                if !build_into(&mut v, &x) || v.is_empty() {
                    bad.push(format!("{}: not built", t.words[0]));
                    break;
                }
                let (lo, hi) = bounds(&v);
                let got = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
                // Rails, rubble and trim stick out a little.
                if k == 1.0 && (got[0] < x.w * 0.6 || got[0] > x.w * 3.0 + 0.6 || got[1] < x.h * 0.7 || got[1] > x.h + 1.3 || got[2] > x.d * 2.2 + 1.2 || lo[1] < -0.2) {
                    bad.push(format!("{}: asked {:?}, got {got:?} from {}", t.words[0], [x.w, x.h, x.d], lo[1]));
                }
                if v.iter().any(|b| b.size.iter().chain(b.at.iter()).any(|s| !s.is_finite())) {
                    bad.push(format!("{}: broken at {k}", t.words[0]));
                }
            }
            // Very small sizes never panic.
            (u.w, u.d, u.h) = (0.05, 0.05, 0.05);
            build_into(&mut V::new(), &u);
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
