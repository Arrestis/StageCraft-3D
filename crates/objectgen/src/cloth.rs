// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Backdrops, cycloramas, scrims, curtains, legs, borders and battens.

use crate::build::*;
use crate::curves::{radius, ring};
use crate::kinds::Style;
use crate::recipe::*;

const PIPE: f32 = 0.05;
const PIPE_FINISH: Finish = Finish { kind: FinishKind::Steel, color: [70, 74, 82] };

fn paint(color: [u8; 3]) -> Finish {
    Finish { kind: FinishKind::Canvas, color }
}

/// A colour part of the way between two others.
fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}

/// The sky colours of a painted cloth, bottom to top.
fn sky(style: Style) -> Option<[[u8; 3]; 3]> {
    Some(match style {
        Style::Sky => [[232, 226, 214], [150, 196, 226], [58, 112, 182]],
        Style::Landscape => [[244, 222, 184], [176, 204, 220], [86, 140, 196]],
        Style::Forest => [[198, 212, 178], [150, 178, 150], [92, 132, 118]],
        Style::City => [[236, 148, 96], [142, 92, 128], [38, 42, 88]],
        _ => return None,
    })
}

/// Cloth between two heights, flat or wrapped round.
struct Sheet {
    w: f32,
    arc: f32,
    thick: f32,
}

impl Sheet {
    fn strip(&self, y: f32, h: f32) -> Block {
        if self.arc > 0.5 {
            let r = radius(self.w, self.arc);
            let mut b = ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), r, self.thick, 0.0, self.arc, y, h);
            b.at[2] = 0.0;
            b
        } else {
            blk(Tool::Box, [0.0, y, 0.0], [self.w, h, self.thick])
        }
    }
    /// The pipe along the top, or the weight in the bottom hem.
    fn pipe(&self, y: f32, d: f32) -> Block {
        let mut b = if self.arc > 0.5 {
            let r = radius(self.w, self.arc) + (d - self.thick) * 0.5;
            let mut b = ring(Tool::Arc(0.0, 0.0), (0.0, 0.0), r, d, 0.0, self.arc, y, d);
            b.at[2] = 0.0;
            b
        } else {
            blk(Tool::Roll, [0.0, y, 0.0], [self.w, d, d])
        };
        b.finish = Some(PIPE_FINISH);
        b
    }
}

pub(crate) fn backdrop(u: &Unit) -> Vec<Block> {
    let arc = if u.arc > 0.5 { u.arc.clamp(20.0, 300.0) } else { 0.0 };
    let s = Sheet { w: u.w, arc, thick: 0.02 };
    let (hem, top) = (0.04, (u.h - PIPE).max(0.2));
    let mut v = vec![s.pipe(top, PIPE)];
    let cloth = top - hem;
    match sky(u.style) {
        Some([a, b, c]) => {
            let n = 18;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let col = if t < 0.5 { blend(a, b, t * 2.0) } else { blend(b, c, t * 2.0 - 1.0) };
                let mut k = s.strip(hem + cloth * i as f32 / n as f32, cloth / n as f32);
                k.finish = Some(paint(col));
                v.push(k);
            }
        }
        None => v.push(s.strip(hem, cloth)),
    }
    let opacity = if u.style == Style::Scrim { u.opacity.min(0.9) } else { u.opacity };
    for k in v.iter_mut().skip(1) {
        k.opacity = opacity;
    }
    if arc <= 0.0 {
        scenery(&mut v, u, hem, cloth);
    }
    if u.style == Style::Stars && arc <= 0.0 {
        let n = ((u.w * cloth * 5.0 * u.density) as u32).clamp(20, 600);
        let mut st = blk(Tool::Stars(n, u.seed + 1), [0.0, hem, 0.0], [u.w * 0.98, cloth, 0.03]);
        st.finish = Some(Finish { kind: FinishKind::Glass, color: [255, 250, 232] });
        st.glow = 2.6;
        v.push(st);
    } else if u.style == Style::Stars {
        // Wrapped round: a patch of stars on each stretch of the curve.
        let r = radius(u.w, arc);
        let mid = v[1].size[2] * 0.5;
        let parts = ((arc / 12.0).ceil() as u32).max(2);
        for i in 0..parts {
            let a = -arc * 0.5 + arc * (i as f32 + 0.5) / parts as f32;
            let (sn, cs) = a.to_radians().sin_cos();
            let w = 2.0 * r * (arc / parts as f32 * 0.5).to_radians().sin();
            let rr = r - 0.06;
            let mut st = blk(Tool::Stars(((w * cloth * 5.0 * u.density) as u32).clamp(6, 200), u.seed + i), [rr * sn, hem, r - rr * cs - mid], [w * 0.95, cloth, 0.02]);
            st.rot = -a;
            st.finish = Some(Finish { kind: FinishKind::Glass, color: [255, 250, 232] });
            st.glow = 2.6;
            v.push(st);
        }
    }
    let mut chain = s.pipe(0.0, hem);
    chain.finish = Some(u.finish);
    v.push(chain);
    v
}

/// Painted shapes on the cloth.
fn scenery(v: &mut Vec<Block>, u: &Unit, y: f32, h: f32) {
    let w = u.w;
    let z = 0.014;
    let mut put = |tool: Tool, x: f32, yy: f32, bw: f32, bh: f32, layer: f32, color: [u8; 3], glow: f32| {
        // Nothing hangs over the edge of the cloth.
        let (l, r) = ((x - bw * 0.5).max(-w * 0.5), (x + bw * 0.5).min(w * 0.5));
        if r - l < 0.02 || (tool != Tool::Box && r - l < bw - 0.01) {
            return;
        }
        let mut b = blk(tool, [(l + r) * 0.5, y + yy, z + layer * 0.006], [r - l, bh.min(h - yy).max(0.01), 0.012]);
        b.finish = Some(paint(color));
        b.glow = glow;
        v.push(b);
    };
    let r = |i: u32| rnd(u.seed, i);
    match u.style {
        Style::Sky | Style::Landscape => {
            let top = if u.style == Style::Sky { 0.42 } else { 0.62 };
            for i in 0..5 {
                let (cx, cy) = ((r(i * 4) - 0.5) * w * 0.8, h * (top + (0.9 - top) * r(i * 4 + 1)));
                let cw = w * (0.1 + 0.1 * r(i * 4 + 2));
                for (k, dx) in [-0.3, 0.0, 0.32].iter().enumerate() {
                    let s = if k == 1 { 1.0 } else { 0.62 };
                    put(Tool::Sphere, cx + dx * cw, cy, cw * 0.62 * s, cw * 0.2 * s, k as f32 * 0.4, [246, 246, 244], 0.0);
                }
            }
            if u.style == Style::Landscape {
                for (k, (c, ht)) in [([126, 152, 168], 0.42), ([112, 146, 110], 0.3), ([84, 118, 70], 0.18)].into_iter().enumerate() {
                    put(Tool::Box, 0.0, 0.0, w, h * ht * 0.35, 1.0 + k as f32, c, 0.0);
                    for i in 0..4 {
                        let hw = w * (0.34 + 0.2 * r(40 + i + 9 * k as u32));
                        let x = (i as f32 / 3.0 - 0.5) * (w - hw);
                        put(Tool::Dome(360.0), x, h * ht * 0.3, hw, h * ht * (0.4 + 0.35 * r(60 + i + 9 * k as u32)), 1.0 + k as f32, c, 0.0);
                    }
                }
            }
        }
        Style::Forest => {
            for (k, (c, trunk, n, ht)) in [([120, 152, 122], [128, 136, 118], 13u32, 0.62), ([78, 112, 78], [86, 82, 66], 10, 0.76), ([44, 74, 50], [54, 44, 36], 8, 0.92)].into_iter().enumerate() {
                let k32 = k as u32 * 50;
                put(Tool::Box, 0.0, 0.0, w, h * (0.16 - 0.04 * k as f32), 1.0 + 2.0 * k as f32, blend(c, [30, 44, 30], 0.15), 0.0);
                for i in 0..n {
                    let x = ((i as f32 + 0.2 + 0.6 * r(k32 + i)) / n as f32 - 0.5) * w * 0.96;
                    let th = h * ht * (0.75 + 0.25 * r(k32 + i + 20));
                    let tw = w / n as f32 * 0.16;
                    put(Tool::Box, x, 0.0, tw, th * 0.8, 1.0 + 2.0 * k as f32, trunk, 0.0);
                    let cw = w / n as f32 * 1.15;
                    for j in 0..3 {
                        let f = j as f32;
                        put(Tool::Gable, x, th * (0.24 + 0.22 * f), cw * (1.0 - 0.24 * f), th * 0.36, 2.0 + 2.0 * k as f32, blend(c, [210, 220, 190], 0.05 * f), 0.0);
                    }
                }
            }
        }
        Style::City => {
            for (k, (c, n, ht)) in [([92, 70, 108], 14u32, 0.62), ([54, 46, 82], 11, 0.5), ([28, 28, 50], 9, 0.36)].into_iter().enumerate() {
                let k32 = 200 + k as u32 * 50;
                for i in 0..n {
                    let bw = w / n as f32;
                    let x = ((i as f32 + 0.5) / n as f32 - 0.5) * w;
                    let bh = h * ht * (0.45 + 0.55 * r(k32 + i));
                    let l = 1.0 + 2.0 * k as f32;
                    put(Tool::Box, x, 0.0, bw * 1.01, bh, l, c, 0.0);
                    if r(k32 + i + 25) > 0.75 {
                        put(Tool::Box, x, bh, bw * 0.06, bh * 0.14, l, c, 0.0);
                    }
                    let lit = ((bw * bh * 5.0 * u.density) as u32).clamp(3, 40);
                    put(Tool::Stars(lit, u.seed + k32 + i), x, bh * 0.06, bw * 0.8, bh * 0.86, l + 1.2, [255, 214, 130], 1.2);
                }
            }
        }
        _ => {}
    }
}

pub(crate) fn curtain(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let top = (h - 0.06).max(0.1);
    let mut v = Vec::new();
    let mut track = blk(Tool::Box, [0.0, top, 0.0], [w, 0.06, 0.06]);
    track.finish = Some(PIPE_FINISH);
    v.push(track);
    // Pleats: fuller curtains have more and deeper folds.
    let folds = |w: f32| (w * 3.2 * u.pleats.max(0.15)).max(1.0);
    let cloth = |x: f32, w: f32| {
        let mut b = blk(if u.pleats > 0.05 { Tool::Drape(folds(w)) } else { Tool::Box }, [x, 0.0, 0.0], [w, top, if u.pleats > 0.05 { d } else { 0.02 }]);
        b.opacity = u.opacity;
        b
    };
    if u.style == Style::Traveler {
        // Two halves, drawn partly apart.
        let half = w * 0.36;
        for s in [-1.0, 1.0] {
            v.push(cloth(s * (w - half) * 0.5, half));
        }
    } else {
        v.push(cloth(0.0, w));
    }
    v
}

pub(crate) fn border(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let top = (h - PIPE).max(0.1);
    let mut pipe = blk(Tool::Roll, [0.0, top, 0.0], [w, PIPE, PIPE]);
    pipe.finish = Some(PIPE_FINISH);
    let mut v = vec![pipe];
    let gold = Finish { kind: FinishKind::Fabric, color: [204, 168, 80] };
    match u.style {
        Style::Swag => {
            let n = ((w / 1.4).round() as u32).max(1);
            let mut b = blk(Tool::Swag(n), [0.0, h * 0.12, 0.0], [w, top - h * 0.12, d]);
            b.opacity = u.opacity;
            v.push(b);
            // A tail at each end and between the loops.
            for i in 0..=n {
                let x = (-w * 0.5 + w * i as f32 / n as f32).clamp(-w * 0.5 + 0.1, w * 0.5 - 0.1);
                v.push(blk(Tool::Drape(2.0), [x, 0.0, 0.02], [0.2, top, d * 0.9]));
            }
        }
        _ => {
            let hem = if u.style == Style::Valance { 0.1f32.min(h * 0.15) } else { 0.0 };
            let mut b = blk(if u.pleats > 0.05 { Tool::Drape((w * 3.2 * u.pleats).max(1.0)) } else { Tool::Box }, [0.0, hem, 0.0], [w, top - hem, if u.pleats > 0.05 { d } else { 0.02 }]);
            b.opacity = u.opacity;
            v.push(b);
            if hem > 0.0 {
                // A gold fringe.
                let mut f = blk(Tool::Drape((w * 3.2 * u.pleats.max(0.2)).max(1.0)), [0.0, 0.0, 0.0], [w, hem, d * 1.02]);
                f.finish = Some(gold);
                v.push(f);
            }
        }
    }
    v
}

pub(crate) fn batten(u: &Unit) -> Vec<Block> {
    let mut v = vec![blk(Tool::Roll, [0.0; 3], [u.w, u.h, u.h])];
    // The lines it hangs on.
    let n = ((u.w / 2.5).round() as u32).max(2);
    for i in 0..n {
        let x = -u.w * 0.5 + u.w * (i as f32 + 0.5) / n as f32;
        let mut l = blk(Tool::Cylinder, [x, u.h * 0.5, 0.0], [0.012, 1.4, 0.012]);
        l.finish = Some(PIPE_FINISH);
        v.push(l);
    }
    v
}
