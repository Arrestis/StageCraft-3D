// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Doors and windows that stand on their own.

use super::walls::swing_all;
use super::*;
use crate::curves::ring;

const LEAD: Finish = fin(FinishKind::Steel, [46, 48, 54]);
const PANES: [[u8; 3]; 6] = [[186, 52, 54], [52, 92, 176], [226, 178, 62], [64, 138, 84], [122, 70, 148], [88, 156, 190]];

/// Jambs and a head round an opening.
fn frame(v: &mut V, w: f32, h: f32, d: f32, t: f32) {
    for s in [-1.0, 1.0] {
        v.push(bx(s * (w - t) * 0.5, 0.0, 0.0, t, h, d));
    }
    v.push(bx(0.0, h - t, 0.0, w - 2.0 * t, t, d));
}
fn glass(x: f32, y: f32, z: f32, w: f32, h: f32) -> Block {
    with(bx(x, y, z, w, h, 0.012), GLASS)
}

pub(super) fn build(v: &mut V, u: &Unit) -> bool {
    let (w, d, h) = (u.w, u.d, u.h);
    let t = (w * 0.07).clamp(0.02, 0.12).min(h * 0.1);
    let (iw, ih) = (w - 2.0 * t, h - 2.0 * t);
    match u.feature.as_str() {
        "stable door" => {
            frame(v, w, h, d, t);
            let lw = iw - 0.02;
            let lh = (h - t) * 0.5 - 0.015;
            for (i, label) in ["Bottom door", "Top door"].into_iter().enumerate() {
                let dark = darker(DOOR, 20);
                let mut k = vec![with(bx(0.0, 0.0, 0.0, lw, lh, 0.045), DOOR)];
                for y in [0.1, 0.8] {
                    k.push(with(bx(0.0, lh * y, 0.03, lw * 0.92, lh * 0.08, 0.03), dark));
                }
                k.push(with(bar(-lw * 0.42, lh * 0.15, lw * 0.42, lh * 0.75, 0.03, 0.08, 0.025), dark));
                k.push(with(bx(lw * 0.5 - 0.1, lh * 0.5, 0.04, 0.03, 0.12, 0.06), IRON));
                swing_all(&mut k, lw, -1, label);
                v.extend(moved(&k, 0.0, 0.01 + i as f32 * (lh + 0.01), 0.0, 0.0));
            }
        }
        "saloon doors" => {
            frame(v, w, h, d, t);
            let lw = iw * 0.5 - 0.01;
            for s in [-1.0f32, 1.0] {
                let lh = h * 0.45;
                let mut k: V = [-1.0, 1.0].map(|e| with(bx(e * (lw - 0.06) * 0.5, 0.0, 0.0, 0.06, lh, 0.04), DOOR)).into();
                k.extend([0.0, 0.48, 0.92].map(|y| with(bx(0.0, lh * y, 0.0, lw, lh * 0.08, 0.04), DOOR)));
                for i in 0..10 {
                    k.push(with(bx(0.0, lh * (0.06 + 0.088 * i as f32), 0.0, (lw - 0.1).max(0.02), lh * 0.055, 0.02), lighter(DOOR, 22)));
                }
                swing_all(&mut k, lw, s as i8, if s < 0.0 { "Left door" } else { "Right door" });
                v.extend(moved(&k, s * (lw + 0.01) * 0.5, h * 0.28, 0.0, 0.0));
            }
        }
        "revolving door" => {
            let top = h * 0.12;
            for s in [-1.0, 1.0] {
                v.push(with(ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), w * 0.5, 0.03, s * 90.0, 80.0, 0.0, h - top), GLASS));
            }
            v.push(cyl(0.0, h - top, 0.0, w, top));
            v.push(with(cyl(0.0, 0.0, 0.0, w, 0.03), DARK));
            v.push(with(cyl(0.0, 0.0, 0.0, 0.08, h - top), BRASS));
            for a in [25.0, 115.0] {
                v.push(rot(with(bx(0.0, 0.03, 0.0, w * 0.94, h - top - 0.03, 0.012), GLASS), a));
                for (y, hh) in [(0.03, 0.2), (h - top - 0.1, 0.1), (h * 0.45, 0.04)] {
                    v.push(rot(bx(0.0, y, 0.0, w * 0.94, hh, 0.04), a));
                }
            }
        }
        "sliding doors" => {
            frame(v, w, h, d, t);
            let pw = iw * 0.52;
            for (s, z) in [(-1.0, 0.03), (1.0, -0.03)] {
                let x = s * (iw - pw) * 0.5;
                v.push(glass(x, 0.0, z, pw, h - t));
                for e in [-1.0, 1.0] {
                    v.push(bx(x + e * (pw - 0.06) * 0.5, 0.0, z, 0.06, h - t, 0.04));
                }
                for y in [0.0, h - t - 0.08] {
                    v.push(bx(x, y, z, pw, 0.08, 0.04));
                }
            }
        }
        "barn door" => {
            let (pw, ph, x) = (w * 0.62, h * 0.86, -w * 0.1);
            let n = fits(pw, 0.16, 3, 20);
            let dark = darker(u.finish, 26);
            let mut k: V = across(n, pw - pw / n as f32).map(|x| bx(x, 0.0, 0.0, pw / n as f32 - 0.008, ph, 0.04)).collect();
            for y in [0.02, 0.46, 0.92] {
                k.push(with(bx(0.0, ph * y, 0.03, pw, ph * 0.06, 0.03), dark));
            }
            k.push(with(bar(-pw * 0.46, ph * 0.08, pw * 0.46, ph * 0.42, 0.03, 0.1, 0.025), dark));
            k.push(with(bar(-pw * 0.46, ph * 0.86, pw * 0.46, ph * 0.52, 0.03, 0.1, 0.025), dark));
            v.extend(moved(&k, x, 0.03, 0.0, 0.0));
            v.push(with(bx(0.0, h * 0.95, -0.02, w, h * 0.03, 0.04), IRON));
            for e in [-0.35, 0.35] {
                v.push(with(bx(x + pw * e, h * 0.82, 0.04, 0.05, h * 0.15, 0.03), IRON));
                v.push(with(wheel(x + pw * e, h * 0.96, 0.02, h * 0.04, 0.05), IRON));
            }
        }
        "garage door" => {
            frame(v, w, h, d, t);
            let n = fits(h, 0.45, 3, 8);
            let each = (h - t) / n as f32;
            for i in 0..n {
                v.push(with(bx(0.0, each * i as f32, -0.02, iw, each - 0.015, 0.05), lighter(u.finish, 22)));
                for x in across(4, w * 0.66) {
                    let f = if i + 1 == n { GLASS } else { lighter(u.finish, 8) };
                    v.push(with(bx(x, each * (i as f32 + 0.2), 0.01, w * 0.18, each * 0.6, 0.03), f));
                }
            }
        }
        "castle door" => {
            let (ow, oh) = (w * 0.66, h * 0.86);
            wall_at(v, 0.0, w, h, d, &[arched(hole(OpeningKind::Doorway, 0.0, 0.0, ow, oh))]);
            let lw = ow * 0.5 - 0.005;
            for s in [-1.0f32, 1.0] {
                let n = 4;
                let mut k: V = across(n, lw - lw / n as f32).map(|x| with(bx(x, 0.0, 0.0, lw / n as f32 - 0.006, oh, 0.05), DOOR)).collect();
                for y in [0.15, 0.5] {
                    k.push(with(bx(0.0, oh * y, 0.03, lw * 0.94, oh * 0.04, 0.02), IRON));
                    k.extend(across(4, lw * 0.8).map(|x| with(ball(x, oh * y + 0.015, 0.04, 0.05), IRON)));
                }
                k.push(with(wheel(-s * lw * 0.36, oh * 0.4, 0.05, 0.14, 0.03), IRON));
                swing_all(&mut k, lw, s as i8, if s < 0.0 { "Left door" } else { "Right door" });
                // Behind the arch, so its square top is hidden until it opens.
                v.extend(moved(&k, s * (lw + 0.005) * 0.5, 0.0, -d * 0.5 - 0.03, 0.0));
            }
        }
        "trap door" => {
            v.push(with(bx(0.0, 0.0, 0.0, w, 0.01, d), DARK));
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w - t) * 0.5, 0.0, 0.0, t, h, d));
                v.push(bx(0.0, 0.0, s * (d - t) * 0.5, iw, h, t));
            }
            let mut lid = bx(0.0, h - 0.04f32.min(h * 0.3), 0.0, iw - 0.01, 0.04f32.min(h * 0.3), (d - 2.0 * t - 0.01).max(0.05));
            lid.swing = Some(Swing { side: 0, open_deg: 70.0, label: "Trap door".into(), pivot: None });
            v.push(lid);
        }
        "cell door" => {
            frame(v, w, h, d, t);
            let lw = iw - 0.02;
            let mut k: V = across(fits(lw, 0.12, 3, 40), lw - 0.03).map(|x| cyl(x, 0.02, 0.0, 0.03, h - t - 0.04)).collect();
            for y in [0.02, 0.45, 0.94] {
                k.push(bx(0.0, (h - t) * y, 0.0, lw, (h - t) * 0.03, 0.03));
            }
            k.push(with(bx(lw * 0.5 - 0.1, h * 0.45, 0.02, 0.16, 0.2, 0.06), DARK));
            swing_all(&mut k, lw, -1, "Cell door");
            v.extend(k);
        }
        "bay window" => {
            let side = (d / 0.866).min(w * 0.6);
            let mid = (w - side).max(w * 0.3);
            let (sill, head) = (h * 0.28, h * 0.86);
            let face = |len: f32| {
                let mut k = V::new();
                wall(&mut k, len, h * 0.92, 0.08, 0.0, 0.0, &[&hole(OpeningKind::Window, 0.0, sill, len * 0.84, head - sill)], false);
                k
            };
            v.extend(moved(&face(mid), 0.0, 0.0, d * 0.5 - 0.04, 0.0));
            for s in [-1.0, 1.0] {
                v.extend(moved(&face(side), s * (mid * 0.5 + side * 0.25), 0.0, -0.02, s * 60.0));
            }
            // A sloping top and a seat inside.
            let mut top = with(ring(Tool::Arc(0.0, 0.0), (0.0, -d * 0.5), w * 0.52, w * 0.52, 180.0, 180.0, h * 0.92, h * 0.05), TILE);
            top.at[2] = 0.03;
            top.size[2] = d + 0.1;
            v.push(top);
            v.push(with(bx(0.0, sill - 0.05, 0.0, mid, 0.05, d * 0.8), TRIM));
        }
        "bow window" => {
            let mut k = Unit::new(crate::kinds::Base::CurvedWall);
            (k.w, k.h, k.d, k.arc, k.convex) = (w, h, 0.08, 100.0, true);
            let run = k.run();
            k.openings = (0..5).map(|i| hole(OpeningKind::Window, (i as f32 - 2.0) * run * 0.19, h * 0.3, run * 0.15, h * 0.55)).collect();
            v.extend(crate::curves::curved_wall(&k));
        }
        "sash window" => {
            frame(v, w, h, d, t);
            v.push(bx(0.0, 0.0, 0.02, w + 0.1, t, d + 0.08));
            let ph = ih * 0.5;
            for (i, z) in [(0, 0.02), (1, -0.02)] {
                let y = t + ph * i as f32;
                v.push(glass(0.0, y, z, iw, ph));
                for (yy, hh) in [(y, 0.05), (y + ph - 0.05, 0.05), (y + ph * 0.5, 0.02)] {
                    v.push(bx(0.0, yy, z, iw, hh, 0.04));
                }
                for x in across(4, iw - 0.03) {
                    v.push(bx(x, y, z, 0.025, ph, 0.035));
                }
            }
        }
        "leaded window" => {
            frame(v, w, h, d, t);
            v.push(bx(0.0, 0.0, 0.0, w, t, d + 0.06));
            v.push(glass(0.0, t, 0.0, iw, ih));
            let (n, m) = (fits(iw, 0.22, 2, 10), fits(ih, 0.3, 2, 12));
            let (cw, ch) = (iw / n as f32, ih / m as f32);
            for i in 0..n {
                for j in 0..m {
                    let (x, y) = (-iw * 0.5 + cw * i as f32, t + ch * j as f32);
                    v.push(with(bar(x, y, x + cw, y + ch - 0.014, 0.0, 0.014, 0.02), LEAD));
                    v.push(with(bar(x, y + ch - 0.014, x + cw, y, 0.0, 0.014, 0.02), LEAD));
                }
            }
        }
        "stained glass window" => {
            let rise = (iw * 0.8).min(ih * 0.4);
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w - t) * 0.5, 0.0, 0.0, t, h, d));
            }
            v.push(bx(0.0, 0.0, 0.0, iw, t, d));
            v.push(bx(0.0, h - t, 0.0, iw, t, d));
            v.push(blk(Tool::GothicTop, [0.0, h - t - rise, 0.0], [iw, rise, d]));
            let (n, m) = (fits(iw, 0.24, 3, 7), fits(ih, 0.3, 4, 12));
            let (cw, ch) = (iw / n as f32, ih / m as f32);
            for i in 0..n {
                for j in 0..m {
                    // The same left and right, like a real one.
                    let m = i.min(n - 1 - i);
                    let k = m * 2 + j + (m * j) % 5;
                    let p = bx(-iw * 0.5 + cw * (i as f32 + 0.5), t + ch * j as f32, 0.0, cw - 0.015, ch - 0.015, 0.015);
                    v.push(glow(with(p, fin(FinishKind::Glass, PANES[k % 6])), 0.35));
                }
            }
        }
        "lancet window" => {
            let iw = w * 0.5;
            let (y0, y1) = (h * 0.14, h * 0.9);
            let rise = (iw * 0.9).min(h * 0.4);
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w + iw) * 0.25, 0.0, 0.0, (w - iw) * 0.5, h, d));
            }
            v.push(bx(0.0, 0.0, 0.0, iw, y0, d));
            v.push(bx(0.0, y1, 0.0, iw, h - y1, d));
            v.push(blk(Tool::GothicTop, [0.0, y1 - rise, 0.0], [iw, rise, d]));
            v.push(glass(0.0, y0, 0.0, iw, y1 - y0));
            v.push(with(bx(0.0, y0, 0.0, 0.03, y1 - y0, 0.04), LEAD));
        }
        "arrow slit" => {
            let g = (w * 0.1).clamp(0.02, 0.16);
            let (y0, y1) = (h * 0.28, h * 0.8);
            let (cy, arm) = (h * 0.56, g * 2.6);
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w + g) * 0.25, 0.0, 0.0, (w - g) * 0.5, cy, d));
                v.push(bx(s * (w + arm) * 0.25, cy, 0.0, (w - arm) * 0.5, g, d));
                v.push(bx(s * (w + g) * 0.25, cy + g, 0.0, (w - g) * 0.5, h - cy - g, d));
            }
            v.push(bx(0.0, 0.0, 0.0, g, y0, d));
            v.push(bx(0.0, y1, 0.0, g, h - y1, d));
        }
        "fanlight" => {
            v.push(blk(Tool::ArchTop, [0.0, 0.0, 0.0], [w, h, d]));
            v.push(glass(0.0, 0.0, -0.02, w * 0.98, h));
            for a in [-60f32, -30.0, 0.0, 30.0, 60.0] {
                let (s, c) = a.to_radians().sin_cos();
                v.push(with(bar(0.0, 0.0, s * w * 0.49, c * h * 0.95, 0.0, 0.025, 0.04), TRIM));
            }
            v.push(with(bx(0.0, 0.0, 0.0, w, 0.05f32.min(h * 0.2), d + 0.04), TRIM));
        }
        "picture window" => {
            frame(v, w, h, d, t);
            v.push(bx(0.0, 0.0, 0.02, w + 0.1, t, d + 0.1));
            v.push(glass(0.0, t, 0.0, iw, ih));
            for s in [-1.0, 1.0] {
                v.push(bx(s * w * 0.28, t, 0.0, t * 0.6, ih, d * 0.7));
            }
        }
        "shop front" => {
            let dw = 0.95f32.min(w * 0.3);
            let side = (w - dw) * 0.5;
            let (sill, head) = (h * 0.2, h * 0.76);
            let pane = |s: f32| hole(OpeningKind::Window, s * (w - side) * 0.5, sill, side * 0.84, head - sill);
            wall_at(v, 0.0, w, h, d, &[hole(OpeningKind::Door, 0.0, 0.0, dw, head), pane(-1.0), pane(1.0)]);
            v.push(with(bx(0.0, h * 0.8, d * 0.5 + 0.03, w * 0.94, h * 0.14, 0.06), CREAM));
            v.push(with(bx(0.0, h * 0.95, 0.0, w + 0.1, h * 0.05, d + 0.2), TRIM));
        }
        "window seat" => {
            let s = 0.4f32.min(h * 0.3);
            v.push(bx(0.0, 0.0, 0.0, w, s, d));
            v.push(with(bx(0.0, s, 0.0, w * 0.96, 0.1, d * 0.96), fin(FinishKind::Fabric, [134, 84, 92])));
            wall_at(v, -d * 0.5 + 0.04, w, h, 0.08, &[hole(OpeningKind::Window, 0.0, h * 0.38, w * 0.8, h * 0.5)]);
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w * 0.5 - 0.05), 0.0, 0.0, 0.1, h, d));
            }
        }
        "skylight" => {
            let y = h * 0.3;
            for s in [-1.0, 1.0] {
                v.push(bx(s * (w - t) * 0.5, 0.0, 0.0, t, y, d));
                v.push(bx(0.0, 0.0, s * (d - t) * 0.5, w, y, t));
            }
            v.push(with(blk(Tool::Hip(0.5), [0.0, y, 0.0], [w, h - y, d]), GLASS));
            v.push(bx(0.0, h - 0.03, 0.0, 0.05, 0.05, d * 0.5));
        }
        _ => return false,
    }
    true
}
