// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Arches, columns and what stands on them.

use super::*;
use crate::curves::ring;

/// A panel with a hole through it: `half(y)` = half the hole's width at height `y`, straight
/// sided below `spring`, ending at `top`.
fn cut(v: &mut V, size: (f32, f32, f32), spring: f32, top: f32, half: &dyn Fn(f32) -> f32) {
    let (w, d, h) = size;
    let mut row = |y: f32, hh: f32, a: f32| {
        let a = a.clamp(0.0, w * 0.5 - 0.02);
        for s in [-1.0, 1.0] {
            v.push(bx(s * (w * 0.5 + a) * 0.5, y, 0.0, w * 0.5 - a, hh, d));
        }
    };
    if spring > 0.01 {
        row(0.0, spring, half(0.0));
    }
    let n = 36;
    let dy = (top - spring.max(0.0)) / n as f32;
    for i in 0..n {
        let y = spring.max(0.0) + dy * i as f32;
        row(y, dy, half(y + dy * 0.5));
    }
    if h > top + 0.002 {
        v.push(bx(0.0, top, 0.0, w, h - top, d));
    }
}

/// A classical column of one of the orders, centred at (x, z) and standing at `y0`.
fn order(v: &mut V, at: [f32; 3], w: f32, h: f32, kind: &str, f: Option<Finish>) {
    let mut k = V::new();
    let b = (w * 0.3).min(h * 0.08);
    let cap = if kind == "corinthian" { (w * 0.95).min(h * 0.2) } else { (w * 0.4).min(h * 0.1) };
    let foot = if kind == "doric" { b * 0.5 } else { b };
    k.push(bx(0.0, 0.0, 0.0, w, foot * 0.55, w));
    k.push(cyl(0.0, foot * 0.55, 0.0, w * 0.95, foot * 0.45));
    let (r1, y) = (w * 0.33, h - cap);
    lathe(&mut k, 0.0, 0.0, &[(r1 * 1.12, foot), (r1, foot + (h * 0.02).min(w * 0.2))], None);
    k.push(cyl(0.0, foot, 0.0, r1 * 2.0, y - foot));
    let dark = darker(f.unwrap_or(STONE), 40);
    for i in 0..14 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 14.0).sin_cos();
        k.push(with(cyl(s * r1, foot + w * 0.25, c * r1, w * 0.055, (y - foot - w * 0.45).max(0.02)), dark));
    }
    match kind {
        "ionic" => {
            lathe(&mut k, 0.0, 0.0, &[(r1, y), (w * 0.42, y + cap * 0.4)], None);
            for s in [-1.0, 1.0] {
                k.push(wheel(s * w * 0.38, y - cap * 0.15, 0.0, w * 0.36, w * 0.9));
                k.push(with(wheel(s * w * 0.38, y - cap * 0.15 + w * 0.11, 0.0, w * 0.14, w * 0.94), dark));
            }
            k.push(bx(0.0, y + cap * 0.4, 0.0, w * 0.8, cap * 0.35, w * 0.86));
            k.push(bx(0.0, h - cap * 0.25, 0.0, w, cap * 0.25, w));
        }
        "corinthian" => {
            lathe(&mut k, 0.0, 0.0, &[(r1, y), (r1, y + cap * 0.5), (w * 0.46, y + cap * 0.88)], None);
            // Two rows of leaves.
            for (row, (yy, rr)) in [(0.02, r1 * 1.02), (0.4, r1 * 1.12)].into_iter().enumerate() {
                for i in 0..8 {
                    let a = (i as f32 + row as f32 * 0.5) * 45.0;
                    let (s, c) = a.to_radians().sin_cos();
                    k.push(rot(blk(Tool::Bevel(0.5, 0.4), [s * rr, y + cap * yy, c * rr], [w * 0.2, cap * 0.42, w * 0.08]), a));
                    k.push(ball(s * rr * 1.16, y + cap * (yy + 0.32), c * rr * 1.16, w * 0.12));
                }
            }
            k.push(bx(0.0, h - cap * 0.12, 0.0, w, cap * 0.12, w));
        }
        _ => {
            lathe(&mut k, 0.0, 0.0, &[(r1, y), (w * 0.47, y + cap * 0.55)], None);
            k.push(bx(0.0, y + cap * 0.55, 0.0, w, cap * 0.45, w));
        }
    }
    for b in k.iter_mut().filter(|b| b.finish.is_none()) {
        b.finish = f;
    }
    v.extend(moved(&k, at[0], at[1], at[2], 0.0));
}

/// A row of columns and a beam across the top (colonnades and porticos).
pub(super) fn colonnade(w: f32, h: f32, d: f32, n: usize) -> V {
    let (base, ent) = (0.12f32.min(h * 0.06), h * 0.12);
    let cw = (d * 0.8).min(w / n as f32 * 0.5).min(h * 0.16);
    let mut v = vec![bx(0.0, 0.0, 0.0, w, base, d)];
    for x in across(n, w - cw * 1.1) {
        order(&mut v, [x, base, 0.0], cw, h - base - ent, "doric", None);
    }
    v.push(bx(0.0, h - ent, 0.0, w, ent * 0.7, d * 0.9));
    v.push(bx(0.0, h - ent * 0.3, 0.0, w + 0.1, ent * 0.3, d + 0.08));
    v
}

/// Broken stones lying about.
pub(super) fn rubble(w: f32, d: f32, n: u32, size: f32) -> V {
    (0..n)
        .map(|i| {
            let s = size * (0.5 + 0.7 * rnd(17, i * 3));
            let (x, z) = ((rnd(17, i * 3 + 1) - 0.5) * (w - s).max(0.0), (rnd(17, i * 3 + 2) - 0.5) * (d - s).max(0.0));
            rot(with(blk(Tool::Rock(i + 3), [x, 0.0, z], [s, s * 0.7, s * 0.9]), darker(STONE, (i * 7 % 24) as u8)), i as f32 * 41.0)
        })
        .collect()
}

pub(super) fn build(v: &mut V, u: &Unit) -> bool {
    let (w, d, h) = (u.w, u.d, u.h);
    let size = (w, d, h);
    let pier = (w * 0.17).clamp(0.02, 0.5).min(w * 0.3);
    let r = (w * 0.5 - pier).max(0.02);
    let top = h - (h * 0.12).min(0.4);
    let light = lighter(u.finish, 16);
    match u.feature.as_str() {
        "horseshoe arch" => {
            let r = r.min(top * 0.42);
            let cy = top - r;
            let neck = r * 0.76;
            let spring = cy - (r * r - neck * neck).sqrt();
            cut(v, size, spring, top, &|y| if y <= spring { neck } else { (r * r - (y - cy).powi(2)).max(0.0).sqrt() });
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * (w * 0.5 + neck) * 0.5, spring - 0.12, 0.0, w * 0.5 - neck + 0.08, 0.12, d + 0.08), light));
            }
        }
        "ogee arch" => {
            let spring = top - (r * 1.5).min(top * 0.55);
            cut(v, size, spring, top, &|y| {
                let t = ((y - spring) / (top - spring)).clamp(0.0, 1.0);
                r * (1.0 - t * t * (3.0 - 2.0 * t))
            });
        }
        "trefoil arch" => {
            let rise = (r * 1.6).min(top * 0.6);
            let spring = top - rise;
            cut(v, size, spring, top, &|y| {
                if y <= spring {
                    return r * 0.72;
                }
                let y = (y - spring) / (rise / 1.6);
                let lobe = |cx: f32, cy: f32, rr: f32| {
                    let q = rr * rr - (y - cy).powi(2);
                    if q > 0.0 { cx + q.sqrt() } else { 0.0 }
                };
                r * lobe(0.45, 0.45, 0.52).max(lobe(0.0, 1.05, 0.55))
            });
        }
        "tudor arch" => {
            let spring = top - (r * 0.65).min(top * 0.4);
            cut(v, size, spring, top, &|y| {
                let t = ((y - spring) / (top - spring)).clamp(0.0, 1.0);
                r * if t < 0.5 { 1.0 - 0.3 * (t / 0.5).powi(2) } else { 1.4 * (1.0 - t) }
            });
        }
        "segmental arch" => {
            let s = (r * 0.45).min(top * 0.4);
            let big = (r * r + s * s) / (2.0 * s);
            let spring = top - s;
            cut(v, size, spring, top, &|y| if y <= spring { r } else { (big * big - (big - s + (y - spring)).powi(2)).max(0.0).sqrt() });
        }
        "parabolic arch" => cut(v, size, 0.0, top, &|y| r * (1.0 - y / top).max(0.0).sqrt()),
        "moon gate" => {
            let s = w.min(h) * 0.82;
            let y0 = (h - s) * 0.3;
            for k in [-1.0, 1.0] {
                v.push(bx(k * (w + s) * 0.25, 0.0, 0.0, (w - s) * 0.5, h, d));
            }
            v.push(bx(0.0, 0.0, 0.0, s, y0, d));
            v.push(bx(0.0, y0 + s, 0.0, s, h - y0 - s, d));
            v.push(blk(Tool::RoundHole, [0.0, y0, 0.0], [s, s, d]));
            v.push(with(bx(0.0, h, 0.0, w + 0.16, 0.1, d + 0.2), fin(FinishKind::Stone, [72, 76, 84])));
        }
        "torii gate" => {
            let p = (w * 0.08).clamp(0.03, 0.35);
            for s in [-1.0, 1.0] {
                v.push(cyl(s * w * 0.34, 0.0, 0.0, p, h * 0.92));
                v.push(with(cyl(s * w * 0.34, 0.0, 0.0, p * 1.3, h * 0.07), DARK));
            }
            v.push(bx(0.0, h * 0.7, 0.0, w * 0.82, h * 0.06, p * 0.7));
            v.push(bx(0.0, h * 0.76, 0.0, p * 0.8, h * 0.13, p * 0.5));
            v.push(bx(0.0, h * 0.89, 0.0, w * 0.94, h * 0.05, p));
            v.push(with(bx(0.0, h * 0.94, 0.0, w, h * 0.06, d), DARK));
        }
        "triumphal arch" => {
            let (body, a) = (h * 0.74, w * 0.32);
            let small = |x: f32| arched(hole(OpeningKind::Doorway, x * w, 0.0, a * 0.5, body * 0.55));
            wall_at(v, 0.0, w * 0.96, body, d * 0.8, &[arched(hole(OpeningKind::Doorway, 0.0, 0.0, a, body * 0.88)), small(-0.34), small(0.34)]);
            for x in [-0.46, -0.215, 0.215, 0.46] {
                order(v, [x * w, 0.0, d * 0.42], (w * 0.06).min(d * 0.4), body, "ionic", Some(light));
            }
            v.push(with(bx(0.0, body, 0.0, w, h * 0.06, d + 0.1), light));
            v.push(bx(0.0, h * 0.8, 0.0, w * 0.92, h * 0.16, d * 0.8));
            v.push(with(bx(0.0, h * 0.83, d * 0.4, w * 0.5, h * 0.1, 0.05), darker(u.finish, 26)));
            v.push(with(bx(0.0, h * 0.96, 0.0, w, h * 0.04, d), light));
        }
        "arcade" | "loggia" => {
            let n = fits(w, h * 0.55, 2, 10);
            let each = w / n as f32;
            let os: Vec<Opening> = (0..n).map(|i| arched(hole(OpeningKind::Doorway, (i as f32 + 0.5) * each - w * 0.5, 0.0, each * 0.72, h * 0.8))).collect();
            let deep = u.feature == "loggia";
            let t = if deep { 0.25f32.min(d * 0.3) } else { d };
            let z = (d - t) * 0.5;
            wall_at(v, z, w, h, t, &os);
            v.push(with(bx(0.0, h * 0.94, z, w + 0.06, h * 0.06, t + 0.1), light));
            if deep {
                v.push(bx(0.0, 0.0, -d * 0.5 + 0.04, w, h, 0.08));
                v.push(with(bx(0.0, h, 0.0, w + 0.1, 0.1, d + 0.1), TILE));
                for s in [-1.0, 1.0] {
                    v.push(bx(s * (w * 0.5 - 0.06), 0.0, 0.0, 0.12, h, d - 2.0 * t));
                }
            }
        }
        "palladian arch" => {
            let side = |x: f32| hole(OpeningKind::Doorway, x * w, 0.0, w * 0.17, h * 0.58);
            wall_at(v, 0.0, w, h, d * 0.7, &[arched(hole(OpeningKind::Doorway, 0.0, 0.0, w * 0.4, h * 0.88)), side(-0.345), side(0.345)]);
            for x in [-0.46, -0.23, 0.23, 0.46] {
                order(v, [x * w, 0.0, d * 0.4], w * 0.055, h * 0.58, "doric", Some(light));
            }
            for s in [-1.0, 1.0] {
                v.push(with(bx(s * w * 0.35, h * 0.58, 0.0, w * 0.3, h * 0.05, d + 0.06), light));
            }
        }
        "ruined arch" => {
            let r = r.min(h * 0.45);
            let cy = h * 0.95 - r;
            let n = 18;
            for s in [-1.0f32, 1.0] {
                let stop = if s < 0.0 { 1.0 } else { 0.45 };
                for i in 0..n {
                    let k = i as f32 / n as f32;
                    if k >= stop {
                        break;
                    }
                    let y = h * 0.95 * k;
                    let inner = if y < cy { r } else { (r * r - (y - cy).powi(2)).max(0.0).sqrt() };
                    let edge = w * 0.5 - rnd(5, i) * w * 0.03 - (y - cy).max(0.0) * 0.5;
                    if edge > inner + 0.03 {
                        v.push(with(bx(s * (inner + edge) * 0.5, y, 0.0, edge - inner, h * 0.95 / n as f32, d), darker(u.finish, (rnd(9, i + 40) * 26.0) as u8)));
                    }
                }
            }
            v.extend(rubble(w * 0.9, d * 1.6, 7, w * 0.14));
        }
        "trilithon" => {
            for s in [-1.0, 1.0] {
                v.push(blk(Tool::Bevel(0.86, 0.8), [s * w * 0.36, 0.0, 0.0], [w * 0.28, h * 0.8, d]));
            }
            v.push(blk(Tool::Bevel(0.94, 0.9), [0.0, h * 0.8, 0.0], [w, h * 0.2, d]));
        }
        "colonnade" => v.extend(colonnade(w, h, d, fits(w, h * 0.5, 2, 14))),
        "doric column" => order(v, [0.0; 3], w, h, "doric", None),
        "ionic column" => order(v, [0.0; 3], w, h, "ionic", None),
        "corinthian column" => order(v, [0.0; 3], w, h, "corinthian", None),
        "twisted column" => {
            let b = h * 0.07;
            v.push(bx(0.0, 0.0, 0.0, w, b, w));
            let n = 44;
            let each = (h - 2.0 * b) / n as f32;
            for i in 0..n {
                let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU * 3.0).sin_cos();
                v.push(cyl(s * w * 0.13, b + each * i as f32, c * w * 0.13, w * 0.6, each * 1.05));
            }
            v.push(bx(0.0, h - b, 0.0, w, b, w));
        }
        "half column" => {
            let b = h * 0.06;
            v.push(bx(0.0, 0.0, 0.0, w, b, d));
            v.push(bx(0.0, h - b, 0.0, w, b, d));
            let mut a = ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), w * 0.42, w * 0.42, 180.0, 180.0, b, h - 2.0 * b);
            a.at[2] = 0.0;
            a.size[2] = d * 0.9;
            v.push(a);
        }
        "broken column" => {
            v.push(bx(0.0, 0.0, 0.0, w, w * 0.2, w));
            lathe(v, 0.0, 0.0, &[(w * 0.46, w * 0.2), (w * 0.46, w * 0.3), (w * 0.38, w * 0.34), (w * 0.35, h * 0.9)], None);
            v.push(blk(Tool::Rock(9), [w * 0.03, h * 0.82, 0.0], [w * 0.72, h * 0.18, w * 0.68]));
            v.push(rot(blk(Tool::Roll, [w * 1.2, 0.0, w * 0.25], [w * 1.1, w * 0.66, w * 0.66]), 20.0));
            v.extend(rubble(w * 2.4, w * 2.0, 5, w * 0.35));
        }
        "obelisk" => {
            let b = h * 0.12;
            v.push(bx(0.0, 0.0, 0.0, w, b * 0.5, w));
            v.push(bx(0.0, b * 0.5, 0.0, w * 0.85, b * 0.5, w * 0.85));
            v.push(blk(Tool::Bevel(0.62, 0.62), [0.0, b, 0.0], [w * 0.62, h * 0.78, w * 0.62]));
            v.push(with(blk(Tool::Hip(0.0), [0.0, b + h * 0.78, 0.0], [w * 0.385, h * 0.1, w * 0.385]), GOLD));
        }
        "pier" => {
            let b = (w * 0.3).min(h * 0.1);
            v.push(bx(0.0, 0.0, 0.0, w, b, d));
            v.push(bx(0.0, b, 0.0, w * 0.82, h - 2.0 * b, d * 0.82));
            v.push(bx(0.0, h - b, 0.0, w, b, d));
        }
        "buttress" => {
            // Three stages, each stepped back with a sloping top.
            for (y0, hh, dd, next) in [(0.0, 0.42, 1.0, 0.7), (0.5, 0.28, 0.7, 0.4), (0.86, 0.06, 0.4, 0.0)] {
                let y = h * (y0 + hh);
                let step = d * (dd - next);
                v.push(bx(0.0, h * y0, -d * 0.5 + d * dd * 0.5, w, h * hh, d * dd));
                v.push(with(blk(Tool::Ramp, [0.0, y, -d * 0.5 + d * next + step * 0.5], [w * 1.04, h * 0.08, step]), light));
                if next > 0.0 {
                    v.push(bx(0.0, y, -d * 0.5 + d * next * 0.5, w, h * 0.08, d * next));
                }
            }
        }
        "flying buttress" => {
            let p = d * 0.22;
            let z = (d - p) * 0.5;
            v.push(bx(0.0, 0.0, z, w, h * 0.72, p));
            v.push(with(blk(Tool::Hip(0.0), [0.0, h * 0.72, z], [w, h * 0.16, p]), light));
            v.push(slope(0.0, h * 0.5, h * 0.86, -p * 0.5, w * 0.7, h * 0.14, d - p));
            v.push(bx(0.0, 0.0, -d * 0.5 + 0.06, w, h, 0.12));
            // The curve under the flyer.
            let n = 10;
            for i in 0..n {
                let k = (i as f32 + 0.5) / n as f32;
                let drop = h * 0.3 * (k - 0.4).powi(2);
                v.push(bx(0.0, h * (0.5 + 0.36 * k) - drop, d * 0.5 - p - (d - p) * k, w * 0.6, drop + 0.03, (d - p) / n as f32));
            }
        }
        _ => return false,
    }
    true
}
