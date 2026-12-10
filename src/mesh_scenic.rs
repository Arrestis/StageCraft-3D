// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Curved, cloth and natural shapes in unit space (x, z in -0.5..0.5, y in 0..1), placed by a
//! transform. Every shape fills its unit box, so a part's size is exactly how big it looks.

use crate::math::*;
use crate::raster::Geo;
use stagecraft_objectgen::arc_box;
use std::f32::consts::PI;

type Xf<'a> = &'a dyn Fn(V3) -> V3;

/// A repeatable random number in 0..1.
fn rnd(seed: u32, i: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ i.wrapping_mul(0x85EB_CA77) ^ 0x27D4_EB2F;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFF_FFFF) as f32 / 0x100_0000 as f32
}

/// How many flat pieces make a smooth curve.
fn segments(sweep: f32) -> usize {
    ((sweep.abs() / 4.0).ceil() as usize).clamp(2, 96)
}

/// Points on a ring sector that fills the unit box: `at(angle, radius)` gives (x, z), with the
/// angle in degrees from upstage and the radius as a share of the outside radius.
fn sector_map(inner: f32, sweep: f32) -> impl Fn(f32, f32) -> (f32, f32) {
    let (hw, z0, z1) = arc_box(inner, sweep);
    move |deg: f32, r: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        (r * s / (2.0 * hw), (-r * c - z0) / (z1 - z0).max(1e-4) - 0.5)
    }
}

/// A ring sector (curved wall, curved platform, disc, tread). `low(t)` and `high(t)` are its
/// bottom and top at `t` = 0..1 round the sweep.
fn sector(g: &mut Geo, xf: Xf, inner: f32, sweep: f32, low: &dyn Fn(f32) -> f32, high: &dyn Fn(f32) -> f32, mat: u32, obj: u32) {
    let sweep = sweep.abs().clamp(0.5, 360.0);
    let at = sector_map(inner, sweep);
    let n = segments(sweep);
    let pt = |t: f32, r: f32, y: f32| {
        let (x, z) = at((t - 0.5) * sweep, r);
        xf(v3(x, y, z))
    };
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (la, lb, ha, hb) = (low(a), low(b), high(a), high(b));
        g.quad(pt(a, 1.0, la), pt(b, 1.0, lb), pt(b, 1.0, hb), pt(a, 1.0, ha), mat, obj);
        if inner > 0.001 {
            g.quad(pt(a, inner, la), pt(b, inner, lb), pt(b, inner, hb), pt(a, inner, ha), mat, obj);
            g.quad(pt(a, inner, ha), pt(b, inner, hb), pt(b, 1.0, hb), pt(a, 1.0, ha), mat, obj);
            g.quad(pt(a, inner, la), pt(b, inner, lb), pt(b, 1.0, lb), pt(a, 1.0, la), mat, obj);
        } else {
            g.tri(pt(a, 0.0, ha), pt(b, 1.0, hb), pt(a, 1.0, ha), mat, obj);
            g.tri(pt(a, 0.0, la), pt(b, 1.0, lb), pt(a, 1.0, la), mat, obj);
        }
    }
    if sweep < 359.9 {
        for t in [0.0, 1.0] {
            g.quad(pt(t, inner, low(t)), pt(t, 1.0, low(t)), pt(t, 1.0, high(t)), pt(t, inner, high(t)), mat, obj);
        }
    }
}

pub fn arc(g: &mut Geo, xf: Xf, inner: f32, sweep: f32, mat: u32, obj: u32) {
    sector(g, xf, inner, sweep, &|_| 0.0, &|_| 1.0, mat, obj);
}

/// The curved panel above a rounded arch.
pub fn arc_arch(g: &mut Geo, xf: Xf, inner: f32, sweep: f32, mat: u32, obj: u32) {
    let low = |t: f32| (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0).sqrt();
    // Finer than the curve alone needs, so the arch is round too: do it in slices.
    let n = 5;
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let at = sector_map(inner, sweep);
        let m = 6;
        let pt = |t: f32, r: f32, y: f32| {
            let (x, z) = at((t - 0.5) * sweep, r);
            xf(v3(x, y, z))
        };
        for j in 0..m {
            let (t0, t1) = (a + (b - a) * j as f32 / m as f32, a + (b - a) * (j + 1) as f32 / m as f32);
            let (l0, l1) = (low(t0), low(t1));
            for r in [1.0, inner] {
                g.quad(pt(t0, r, l0), pt(t1, r, l1), pt(t1, r, 1.0), pt(t0, r, 1.0), mat, obj);
            }
            g.quad(pt(t0, inner, l0), pt(t1, inner, l1), pt(t1, 1.0, l1), pt(t0, 1.0, l0), mat, obj);
            g.quad(pt(t0, inner, 1.0), pt(t1, inner, 1.0), pt(t1, 1.0, 1.0), pt(t0, 1.0, 1.0), mat, obj);
        }
    }
}

/// A ring sector that climbs as it goes round (a spiral handrail). A negative sweep climbs the
/// other way; `thick` = its own height as a share of the whole.
pub fn helix(g: &mut Geo, xf: Xf, inner: f32, sweep: f32, thick: f32, mat: u32, obj: u32) {
    let up = move |t: f32| (if sweep < 0.0 { 1.0 - t } else { t }) * (1.0 - thick);
    sector(g, xf, inner, sweep, &up, &|t| up(t) + thick, mat, obj);
}

pub fn dome(g: &mut Geo, xf: Xf, sweep: f32, mat: u32, obj: u32) {
    let sweep = sweep.abs().clamp(10.0, 360.0);
    let at = sector_map(0.0, sweep);
    let (n, m) = ((sweep / 7.5).ceil() as usize, 12usize);
    let pt = |i: usize, j: usize| {
        let el = j as f32 / m as f32 * PI * 0.5;
        let (x, z) = at((i as f32 / n as f32 - 0.5) * sweep, el.cos());
        xf(v3(x, el.sin(), z))
    };
    for i in 0..n {
        for j in 0..m {
            if j + 1 == m {
                g.tri(pt(i, j), pt(i + 1, j), pt(i, m), mat, obj);
            } else {
                g.quad(pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1), mat, obj);
            }
        }
    }
}

/// Half a barrel lying front to back; `k` = its hollow as a share of the whole (0 = solid).
pub fn vault(g: &mut Geo, xf: Xf, k: f32, mat: u32, obj: u32) {
    let n = 28;
    let pt = |i: usize, r: f32, z: f32| {
        let a = i as f32 / n as f32 * PI;
        xf(v3(-0.5 * r * a.cos(), r * a.sin(), z))
    };
    for i in 0..n {
        for r in [1.0, k] {
            g.quad(pt(i, r, 0.5), pt(i + 1, r, 0.5), pt(i + 1, r, -0.5), pt(i, r, -0.5), mat, obj);
        }
        for z in [0.5, -0.5] {
            g.quad(pt(i, k, z), pt(i + 1, k, z), pt(i + 1, 1.0, z), pt(i, 1.0, z), mat, obj);
        }
    }
}

/// The panel above a pointed arch.
pub fn gothic_top(g: &mut Geo, xf: Xf, mat: u32, obj: u32) {
    let n = 20;
    let low = |x: f32| (1.0 - (x.abs() + 0.5).powi(2)).max(0.0).sqrt() / 0.75f32.sqrt();
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 - 0.5, (i + 1) as f32 / n as f32 - 0.5);
        let p = |x: f32, y: f32, z: f32| xf(v3(x, y.min(1.0), z));
        for z in [0.5, -0.5] {
            g.quad(p(a, low(a), z), p(b, low(b), z), p(b, 1.0, z), p(a, 1.0, z), mat, obj);
        }
        g.quad(p(a, low(a), 0.5), p(b, low(b), 0.5), p(b, low(b), -0.5), p(a, low(a), -0.5), mat, obj);
    }
    let c = |x: f32, y: f32, z: f32| xf(v3(x, y, z));
    g.quad(c(-0.5, 1.0, 0.5), c(0.5, 1.0, 0.5), c(0.5, 1.0, -0.5), c(-0.5, 1.0, -0.5), mat, obj);
    for x in [-0.5, 0.5] {
        g.quad(c(x, 0.0, 0.5), c(x, 1.0, 0.5), c(x, 1.0, -0.5), c(x, 0.0, -0.5), mat, obj);
    }
}

/// A square panel with a round hole through it (rose windows).
pub fn round_hole(g: &mut Geo, xf: Xf, mat: u32, obj: u32) {
    let n = 48;
    let hole = |i: usize| {
        let a = i as f32 / n as f32 * 2.0 * PI;
        (0.47 * a.cos(), 0.5 + 0.47 * a.sin())
    };
    let edge = |i: usize| {
        let a = i as f32 / n as f32 * 2.0 * PI;
        let k = 0.5 / a.cos().abs().max(a.sin().abs());
        (k * a.cos(), 0.5 + k * a.sin())
    };
    for i in 0..n {
        let (h0, h1, e0, e1) = (hole(i), hole(i + 1), edge(i), edge(i + 1));
        let p = |q: (f32, f32), z: f32| xf(v3(q.0, q.1, z));
        for z in [0.5, -0.5] {
            g.quad(p(h0, z), p(h1, z), p(e1, z), p(e0, z), mat, obj);
        }
        g.quad(p(h0, 0.5), p(h1, 0.5), p(h1, -0.5), p(h0, -0.5), mat, obj);
    }
}

/// A round post whose top is `k` times as wide as its bottom.
pub fn taper(g: &mut Geo, xf: Xf, k: f32, mat: u32, obj: u32) {
    let (b, t) = if k <= 1.0 { (0.5, 0.5 * k) } else { (0.5 / k, 0.5) };
    tube(g, 24, &|a, y| xf(v3((b + (t - b) * y) * a.cos(), y, (b + (t - b) * y) * a.sin())), mat, obj);
}

/// A leaning branch: from the low left of its box to the top right. `k` = how much thinner it
/// is at the top; `rx` = its thickness as a share of its width.
pub fn limb(g: &mut Geo, xf: Xf, k: f32, rx: f32, mat: u32, obj: u32) {
    let (r0, r1) = (rx * 0.5, rx * 0.5 * k);
    tube(
        g,
        10,
        &|a, y| {
            let x = -0.5 + r0 + (1.0 - r0 - r1) * y;
            let s = 1.0 + (k - 1.0) * y;
            xf(v3(x + (r0 + (r1 - r0) * y) * a.cos(), y, 0.5 * s * a.sin()))
        },
        mat,
        obj,
    );
}

fn tube(g: &mut Geo, n: usize, at: &dyn Fn(f32, f32) -> V3, mat: u32, obj: u32) {
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 * 2.0 * PI, (i + 1) as f32 / n as f32 * 2.0 * PI);
        g.quad(at(a, 0.0), at(b, 0.0), at(b, 1.0), at(a, 1.0), mat, obj);
        if i > 0 && i + 1 < n {
            for y in [0.0, 1.0] {
                g.tri(at(0.0, y), at(a, y), at(b, y), mat, obj);
            }
        }
    }
}

/// A round bar lying left to right (pipes, logs, rollers).
pub fn roll(g: &mut Geo, xf: Xf, mat: u32, obj: u32) {
    tube(g, 16, &|a, t| xf(v3(t - 0.5, 0.5 + 0.5 * a.cos(), 0.5 * a.sin())), mat, obj);
}

/// A bar rising to the back (stair rails); `t` = its own thickness as a share of its height.
pub fn slant(g: &mut Geo, xf: Xf, t: f32, mat: u32, obj: u32) {
    crate::mesh::unit_box(g, &|p| xf(v3(p.x, (0.5 - p.z) * (1.0 - t) + p.y * t, p.z)), v3(-0.5, 0.0, -0.5), v3(0.5, 1.0, 0.5), mat, obj);
}

/// Pleated cloth: `n` folds across, hanging from the top and fuller at the bottom.
pub fn drape(g: &mut Geo, xf: Xf, n: f32, mat: u32, obj: u32) {
    let steps = ((n.max(0.5) * 8.0) as usize).clamp(4, 720);
    let at = |i: usize, y: f32| {
        let t = i as f32 / steps as f32;
        let full = 1.0 - 0.45 * y;
        xf(v3(t - 0.5, y, 0.5 * full * (t * n * 2.0 * PI).sin()))
    };
    for i in 0..steps {
        g.quad(at(i, 0.0), at(i + 1, 0.0), at(i + 1, 0.55), at(i, 0.55), mat, obj);
        g.quad(at(i, 0.55), at(i + 1, 0.55), at(i + 1, 1.0), at(i, 1.0), mat, obj);
    }
}

/// Cloth looped up in `n` scallops.
pub fn swag(g: &mut Geo, xf: Xf, n: u32, mat: u32, obj: u32) {
    let n = n.max(1);
    let (across, down) = (14usize, 6usize);
    for k in 0..n {
        let at = |i: usize, j: usize| {
            let (u, d) = (i as f32 / across as f32, j as f32 / down as f32);
            let x = (k as f32 + u) / n as f32 - 0.5;
            let sag = 4.0 * u * (1.0 - u);
            let y = 1.0 - d * (0.22 + 0.78 * sag);
            let ripple = if j % 2 == 0 { 0.5 } else { -0.2 };
            xf(v3(x, y, ripple * (0.3 + 0.7 * sag)))
        };
        for i in 0..across {
            for j in 0..down {
                g.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1), mat, obj);
            }
        }
    }
}

/// `n` tiny squares scattered over the front (stars, lit windows).
pub fn stars(g: &mut Geo, xf: Xf, n: u32, seed: u32, mat: u32, obj: u32) {
    // Their size on the real thing, whatever the sheet's size.
    let (o, ex, ey) = (xf(V3::ZERO), xf(v3(1.0, 0.0, 0.0)), xf(v3(0.0, 1.0, 0.0)));
    let (w, h) = ((ex - o).len().max(0.01), (ey - o).len().max(0.01));
    for i in 0..n {
        let s = 0.014 + 0.02 * rnd(seed, i * 3 + 2).powi(3);
        let (sx, sy) = (s / w, s / h);
        let x = (rnd(seed, i * 3) - 0.5) * (1.0 - 2.0 * sx);
        let y = 0.02 + 0.96 * rnd(seed, i * 3 + 1);
        let p = |a: f32, b: f32| xf(v3(x + a * sx, y + b * sy, 0.5));
        g.quad(p(-1.0, 0.0), p(0.0, -1.0), p(1.0, 0.0), p(0.0, 1.0), mat, obj);
    }
}

/// One leaf: a bent diamond at `c`, about `s` across (in the box's own units).
fn leaf(g: &mut Geo, xf: Xf, c: V3, s: V3, seed: u32, i: u32, mat: u32, obj: u32) {
    let (a, b) = (rnd(seed, i * 7 + 3) * 2.0 * PI, (rnd(seed, i * 7 + 4) - 0.35) * 1.6);
    let dir = v3(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
    let side = v3(-a.sin(), 0.35 * (rnd(seed, i * 7 + 5) - 0.5), a.cos());
    let m = |v: V3| {
        let p = v3(c.x + v.x * s.x, c.y + v.y * s.y, c.z + v.z * s.z);
        xf(v3(p.x.clamp(-0.5, 0.5), p.y.clamp(0.0, 1.0), p.z.clamp(-0.5, 0.5)))
    };
    let mid = v3(0.0, 0.18, 0.0);
    let (tip, tail, l, r) = (m(dir), m(-dir), m(mid + side * 0.55), m(mid - side * 0.55));
    g.tri(tail, l, tip, mat, obj);
    g.tri(tail, tip, r, mat, obj);
}

/// The size of a leaf about `s` metres long in a shape's own units.
fn leaf_size(xf: Xf, s: f32) -> V3 {
    let o = xf(V3::ZERO);
    let k = |e: V3| (s / (xf(e) - o).len().max(0.01)).min(0.35);
    v3(k(v3(1.0, 0.0, 0.0)), k(v3(0.0, 1.0, 0.0)), k(v3(0.0, 0.0, 1.0)))
}

/// A ball of `n` leaves.
pub fn leaves(g: &mut Geo, xf: Xf, n: u32, seed: u32, mat: u32, obj: u32) {
    let s = leaf_size(xf, 0.13);
    for i in 0..n {
        let (u, a) = (rnd(seed, i * 7) * 2.0 - 1.0, rnd(seed, i * 7 + 1) * 2.0 * PI);
        let r = 0.5 * (0.72 + 0.28 * rnd(seed, i * 7 + 2));
        let k = (1.0 - u * u).sqrt();
        leaf(g, xf, v3(r * k * a.cos(), 0.5 + r * u, r * k * a.sin()), s, seed, i, mat, obj);
    }
}

/// A clipped box of `n` leaves (hedges).
pub fn leaf_box(g: &mut Geo, xf: Xf, n: u32, seed: u32, mat: u32, obj: u32) {
    let s = leaf_size(xf, 0.075);
    for i in 0..n {
        let (a, b) = (rnd(seed, i * 7) - 0.5, rnd(seed, i * 7 + 1));
        let c = match (rnd(seed, i * 7 + 2) * 5.0) as u32 {
            0 => v3(a, b, -0.46),
            1 | 2 => v3(a, b, 0.46),
            3 => v3(a, 0.95, b - 0.5),
            _ => v3(if a > 0.0 { 0.47 } else { -0.47 }, b, a * 2.0 - a.signum() * 0.5),
        };
        leaf(g, xf, c, s, seed, i, mat, obj);
    }
}

/// `n` blades or fronds growing from the middle; `curl` 0 = upright, 1 = arching right over.
pub fn blades(g: &mut Geo, xf: Xf, n: u32, curl: f32, mat: u32, obj: u32) {
    let seed = 11;
    for i in 0..n {
        let a = (i as f32 + rnd(seed, i * 5)) / n as f32 * 2.0 * PI;
        let (ca, sa) = (a.cos(), a.sin());
        let tall = 0.65 + 0.35 * rnd(seed, i * 5 + 1);
        let root = (1.0 - curl) * 0.46 * rnd(seed, i * 5 + 2).sqrt();
        let lean = root + (0.5 - root) * (0.25 + 0.75 * curl.max(0.3)) * (0.7 + 0.3 * rnd(seed, i * 5 + 3));
        let at = |t: f32| {
            let r = root + (lean - root) * t;
            // Arching fronds come over the top and down again.
            let y = tall * (t * (1.0 + 2.0 * curl) - curl * 2.35 * t * t);
            // Fronds are widest part way along; grass just tapers.
            let w = if curl > 0.2 { (t * (1.0 - t) * 4.0).max(0.0).powf(0.7).max(0.12 * (1.0 - t)) } else { 1.0 - t };
            (v3(ca * r, y.max(0.0), sa * r), w)
        };
        let half = 0.012 + 0.03 * curl;
        let side = v3(-sa, 0.0, ca) * half;
        let steps = if curl > 0.2 { 7 } else { 4 };
        for k in 0..steps {
            let ((p, w0), (q, w1)) = (at(k as f32 / steps as f32), at((k + 1) as f32 / steps as f32));
            let c = |v: V3| xf(v3(v.x.clamp(-0.5, 0.5), v.y.clamp(0.0, 1.0), v.z.clamp(-0.5, 0.5)));
            g.quad(c(p - side * w0), c(p + side * w0), c(q + side * w1), c(q - side * w1), mat, obj);
        }
    }
}

/// A rough boulder with a flat bottom.
pub fn rock(g: &mut Geo, xf: Xf, seed: u32, mat: u32, obj: u32) {
    let (la, lo) = (7usize, 11usize);
    let pt = |i: usize, j: usize| {
        let j = j % lo;
        let th = i as f32 / la as f32 * PI;
        let ph = (j as f32 + 0.5 * (i % 2) as f32) / lo as f32 * 2.0 * PI;
        let key = if i == 0 || i == la { (i * 100) as u32 } else { (i * 100 + j) as u32 };
        let r = 0.5 * (0.74 + 0.26 * rnd(seed, key));
        // Squarer than a ball, and sat down into the floor.
        let f = |v: f32| v.signum() * v.abs().powf(0.8);
        let y = 0.36 + r * f(th.cos()) * 1.28;
        xf(v3((r * f(th.sin()) * f(ph.cos()) * 1.04).clamp(-0.5, 0.5), y.clamp(0.0, 1.0), (r * f(th.sin()) * f(ph.sin()) * 1.04).clamp(-0.5, 0.5)))
    };
    for i in 0..la {
        for j in 0..lo {
            let (a, b, c, d) = (pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1));
            if i > 0 {
                g.tri(a, c, d, mat, obj);
            }
            if i + 1 < la {
                g.tri(a, b, c, mat, obj);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extent(f: &dyn Fn(&mut Geo)) -> (V3, V3) {
        let mut g = Geo::default();
        g.mat([1, 2, 3], 0.0, 0);
        f(&mut g);
        assert!(!g.tris.is_empty());
        let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
        for p in g.tris.iter().flat_map(|t| t.p) {
            assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
            lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        (lo, hi)
    }

    #[test]
    fn every_shape_fills_its_box_and_no_more() {
        let id: Xf = &|p| p;
        for sweep in [30.0, 90.0, 180.0, 270.0, 360.0] {
            for inner in [0.0, 0.5, 0.95] {
                let (lo, hi) = extent(&|g| arc(g, id, inner, sweep, 0, 1));
                assert!((lo.x + 0.5).abs() < 0.01 && (hi.x - 0.5).abs() < 0.01 && (lo.z + 0.5).abs() < 0.01 && (hi.z - 0.5).abs() < 0.01, "arc {inner} {sweep}: {lo:?} {hi:?}");
                assert!(lo.y == 0.0 && hi.y == 1.0);
            }
        }
        let inside = |name: &str, f: &dyn Fn(&mut Geo)| {
            let (lo, hi) = extent(f);
            assert!(lo.x > -0.501 && lo.y > -0.001 && lo.z > -0.501 && hi.x < 0.501 && hi.y < 1.001 && hi.z < 0.501, "{name}: {lo:?} {hi:?}");
            assert!(hi.y - lo.y > 0.5, "{name} is tall enough: {lo:?} {hi:?}");
        };
        inside("arch", &|g| arc_arch(g, id, 0.9, 40.0, 0, 1));
        inside("helix", &|g| helix(g, id, 0.9, -180.0, 0.1, 0, 1));
        inside("dome", &|g| dome(g, id, 360.0, 0, 1));
        inside("half dome", &|g| dome(g, id, 180.0, 0, 1));
        inside("vault", &|g| vault(g, id, 0.9, 0, 1));
        inside("gothic", &|g| gothic_top(g, id, 0, 1));
        inside("rose", &|g| round_hole(g, id, 0, 1));
        inside("taper", &|g| taper(g, id, 0.5, 0, 1));
        inside("pot", &|g| taper(g, id, 1.5, 0, 1));
        inside("limb", &|g| limb(g, id, 0.5, 0.2, 0, 1));
        inside("roll", &|g| roll(g, id, 0, 1));
        inside("slant", &|g| slant(g, id, 0.1, 0, 1));
        inside("drape", &|g| drape(g, id, 8.0, 0, 1));
        inside("swag", &|g| swag(g, id, 3, 0, 1));
        inside("stars", &|g| stars(g, id, 50, 1, 0, 1));
        inside("leaves", &|g| leaves(g, id, 60, 1, 0, 1));
        inside("hedge", &|g| leaf_box(g, id, 60, 1, 0, 1));
        inside("blades", &|g| blades(g, id, 20, 0.0, 0, 1));
        inside("rock", &|g| rock(g, id, 3, 0, 1));
        let (_, hi) = extent(&|g| blades(g, id, 12, 1.0, 0, 1));
        assert!(hi.y <= 1.0);
    }

    #[test]
    fn curves_are_smooth() {
        // No two neighbouring faces of a 90 degree wall turn by more than a few degrees.
        assert!(90.0 / segments(90.0) as f32 <= 5.0 && 360.0 / segments(360.0) as f32 <= 5.0);
        let mut g = Geo::default();
        g.mat([1, 2, 3], 0.0, 0);
        arc(&mut g, &|p| v3(p.x * 4.0, p.y * 3.0, p.z * 1.2), 0.97, 90.0, 0, 1);
        // The outside faces join edge to edge: every outside corner is shared.
        let outside: Vec<V3> = g.tris.iter().filter(|t| t.n.y.abs() < 0.01).flat_map(|t| t.p).filter(|p| p.y == 0.0).collect();
        for p in &outside {
            assert!(outside.iter().filter(|q| (**q - *p).len() < 1e-4).count() > 1, "a gap at {p:?}");
        }
    }
}
