// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! A small multi-threaded software renderer: depth-buffered triangles, deferred
//! per-pixel stage lighting (spotlights with soft cones), additive light beams,
//! depth-tested lines, edge outlines and an object-id buffer for picking.

use crate::math::*;
use egui::Color32;
use rayon::prelude::*;

pub const F_DECK_GRID: u32 = 1;
pub const F_HOUSE: u32 = 2;
pub const F_LENS: u32 = 4;
pub const F_NO_EDGE: u32 = 8;

#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub albedo: [f32; 3],
    pub spec: f32,
    pub flags: u32,
    pub emissive: f32,
    /// 1 = solid; lower lets what's behind show through, like gauze.
    pub alpha: f32,
    /// A painted pattern (`model::TexturePattern`), and the block it is painted on: its corner
    /// and its turn, so the pattern moves with it.
    pub pat: u8,
    pub org: V3,
    pub ang: f32,
    /// Two-colour patterns: the second colour (linear) and the pattern's size.
    pub accent: [f32; 3],
    pub pscale: f32,
}

/// Which of a 4 x 4 patch of dots a see-through surface covers.
const WEAVE: [f32; 16] = [0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34];

#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub p: [V3; 3],
    pub n: V3,
    pub mat: u32,
    pub obj: u32,
    pub cull: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Line3 {
    pub a: V3,
    pub b: V3,
    pub color: [u8; 4],
    /// Draw even when hidden behind geometry (faintly).
    pub xray: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct BeamTri {
    pub p: [V3; 3],
    pub w: [f32; 3],
    pub n: V3,
    pub color: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct ShadeLight {
    pub pos: V3,
    pub dir: V3,
    pub cos_outer: f32,
    pub cos_inner: f32,
    pub color: [f32; 3],
    /// Gobo pattern in the beam (0 = none, see `model::GOBOS`).
    pub gobo: u8,
    /// Two directions across the beam, for placing the gobo pattern.
    pub bu: V3,
    pub bv: V3,
    pub tan_half: f32,
    /// Barn doors: the ring's turn (degrees) and how far the beam reaches towards the top,
    /// bottom, left and right door (beam units; `NO_BARN` = no doors).
    pub barn: [f32; 5],
}

/// No barn doors.
pub const NO_BARN: [f32; 5] = [0.0, 9.0, 9.0, 9.0, 9.0];

/// How light or dark a painted pattern is at (u, v) metres across a surface.
pub fn pattern(pat: u8, u: f32, v: f32) -> f32 {
    let hash = |a: f32, b: f32| ((a * 12.9898 + b * 78.233).sin() * 43758.547).fract().abs();
    let blocks = |w: f32, h: f32, gap: f32, line: f32, vary: f32| {
        let row = (v / h).floor();
        let x = u / w + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let (fx, fy) = (x.rem_euclid(1.0) * w, v.rem_euclid(h));
        if fx < gap || fy < gap { line } else { 1.0 - vary * hash(x.floor(), row) }
    };
    match pat {
        1 => blocks(0.24, 0.085, 0.014, 1.45, 0.35),
        2 => {
            let w = 0.14;
            if u.rem_euclid(w) < 0.01 { 0.45 } else { 1.0 - 0.18 * hash((u / w).floor(), 3.0) }
        }
        3 => blocks(0.5, 0.26, 0.016, 0.5, 0.25),
        4 => {
            let d = v.rem_euclid(0.16) / 0.16;
            blocks(0.2, 0.16, 0.008, 0.5, 0.2) * (0.72 + 0.28 * d)
        }
        5 => if u.rem_euclid(0.24) < 0.12 { 1.0 } else { 0.55 },
        6 => if ((u / 0.3).floor() + (v / 0.3).floor()).rem_euclid(2.0) < 1.0 { 1.0 } else { 0.4 },
        7 => {
            // Wallpaper: a repeating leaf.
            let row = (v / 0.36).floor();
            let x = (u / 0.28 + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 }).rem_euclid(1.0) * 2.0 - 1.0;
            let y = (v / 0.36).rem_euclid(1.0) * 2.0 - 1.0;
            let r = x.abs() * 1.3 + y * y;
            if (0.35..0.5).contains(&r) || r < 0.12 { 0.74 } else { 1.0 }
        }
        _ => 1.0,
    }
}

/// The first two-colour pattern (`model::TexturePattern::DamaskPaper`).
pub const PAPER_FIRST: u8 = 8;

/// A two-colour wallpaper at (u, v) metres across a wall (v up from its foot): how much of the
/// accent colour shows (0..1), and a shading factor.
pub fn paper(pat: u8, u: f32, v: f32) -> (f32, f32) {
    let hash = |a: f32, b: f32| ((a * 12.9898 + b * 78.233).sin() * 43758.547).fract().abs();
    let smooth = |a: f32, b: f32| {
        // Value noise, for plaster and age.
        let (ix, iy) = (a.floor(), b.floor());
        let (fx, fy) = (a - ix, b - iy);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let l = |x: f32, y: f32| hash(ix + x, iy + y);
        let top = l(0.0, 0.0) + (l(1.0, 0.0) - l(0.0, 0.0)) * sx;
        let bot = l(0.0, 1.0) + (l(1.0, 1.0) - l(0.0, 1.0)) * sx;
        top + (bot - top) * sy
    };
    let damask = |u: f32, v: f32| {
        // A medallion of curls in a half-drop repeat.
        let (rw, rh) = (0.42, 0.56);
        let row = (v / rh).floor();
        let x = ((u / rw + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 }).rem_euclid(1.0) - 0.5) * 2.0;
        let y = ((v / rh).rem_euclid(1.0) - 0.5) * 2.0;
        let ax = x.abs();
        let body = (ax * 1.4).powi(2) + (y * 1.05).powi(2);
        let curl = ((ax * 7.0 + y * 3.0).sin() * (y * 6.0).cos()).abs();
        let lobe = ((ax - 0.55).powi(2) + (y + 0.35).powi(2)).sqrt();
        if (body < 0.75 && (body > 0.55 || curl > 0.72 || body < 0.08)) || (lobe < 0.18 && lobe > 0.09) { 1.0 } else { 0.0 }
    };
    match pat {
        8 => (damask(u, v), 1.0),
        9 => {
            // Floral: clusters of small round flowers with leaves, scattered on a pale ground.
            let (cw, ch) = (0.26, 0.3);
            let (gx, gy) = ((u / cw).floor(), (v / ch).floor());
            let h = hash(gx, gy);
            let (ox, oy) = (0.3 + 0.4 * h, 0.3 + 0.4 * (h * 7.31).fract());
            let (dx, dy) = ((u / cw - gx - ox) * cw, (v / ch - gy - oy) * ch);
            let r = (dx * dx + dy * dy).sqrt();
            let petals = (dy.atan2(dx) * 5.0).cos() * 0.012 + 0.04;
            let leaf = ((dx - 0.05).powi(2) * 900.0 + (dy + 0.03).powi(2) * 2500.0) < 1.0;
            if r < petals {
                (if r < 0.012 { 0.35 } else { 1.0 }, 1.0)
            } else if leaf {
                (0.55, 0.62)
            } else {
                (0.0, 1.0)
            }
        }
        10 => {
            // Regency stripes: broad, narrow, broad.
            let x = (u / 0.3).rem_euclid(1.0);
            (if x < 0.32 || (0.44..0.5).contains(&x) { 1.0 } else { 0.0 }, 1.0)
        }
        11 => {
            // Brick veneer: the accent is the mortar.
            let row = (v / 0.085).floor();
            let x = u / 0.24 + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
            let (fx, fy) = (x.rem_euclid(1.0) * 0.24, v.rem_euclid(0.085));
            if fx < 0.012 || fy < 0.012 {
                (1.0, 1.0)
            } else {
                (0.0, 1.0 - 0.22 * hash(x.floor(), row))
            }
        }
        12 => {
            // Wainscoting: raised timber panels to dado height, paper above; the accent is wood.
            let dado = 0.95;
            if v > dado + 0.07 {
                (0.0, 1.0)
            } else if v > dado {
                (1.0, 0.82)
            } else if v < 0.14 {
                (1.0, 0.7)
            } else {
                let pw = 0.6;
                let fx = u.rem_euclid(pw);
                let edge = fx < 0.06 || fx > pw - 0.02 || v < 0.2 || v > dado - 0.06;
                let bevel = fx < 0.09 || fx > pw - 0.05 || v < 0.23 || v > dado - 0.09;
                (1.0, if edge { 0.72 } else if bevel { 0.88 } else { 1.0 })
            }
        }
        13 => {
            // Plaster: soft, uneven trowelling.
            let n = smooth(u * 3.0, v * 3.0) * 0.6 + smooth(u * 11.0, v * 11.0) * 0.4;
            (n * 0.8, 1.0)
        }
        14 => {
            // Peeling wallpaper: damask in the accent colour, torn away to bare plaster in
            // patches, with dark edges where it lifts.
            let n = smooth(u * 1.6, v * 1.6) * 0.65 + smooth(u * 6.0, v * 6.0) * 0.35;
            let bare = n > 0.62 || (v < 0.5 && n > 0.5);
            if bare {
                (1.0, if n < 0.66 && n > 0.62 { 0.55 } else { 1.0 })
            } else {
                (damask(u, v) * 0.55, 0.92 - 0.25 * smooth(u * 4.0, v * 0.8) * (1.0 - v.min(2.4) / 2.4))
            }
        }
        15 => {
            // Scenic paint: a scumbled base with a spatter of the accent.
            let n = smooth(u * 2.2, v * 2.2);
            let dot = hash((u * 70.0).floor(), (v * 70.0).floor()) > 0.93;
            (if dot { 0.85 } else { n * 0.45 }, 1.0)
        }
        _ => (0.0, 1.0),
    }
}

/// How much light a gobo lets through at (s, t) across the beam (-1..1 = beam edge).
pub fn gobo_mask(gobo: u8, s: f32, t: f32) -> f32 {
    if gobo >= 100 {
        // Through a prism: three pictures, spread out.
        let m = |a: f32| {
            let (x, y) = a.to_radians().sin_cos();
            gobo_mask(gobo - 100, (s - 0.3 * x) * 1.8, (t - 0.3 * y) * 1.8) * if ((s - 0.3 * x).powi(2) + (t - 0.3 * y).powi(2)) < 0.31 { 1.0 } else { 0.0 }
        };
        return (m(0.0) + m(120.0) + m(240.0)).min(1.0);
    }
    let lit = |x: bool| if x { 1.0 } else { 0.02 };
    match gobo {
        7 => lit(s.abs() < 0.62 && t.abs() < 0.62 && s.abs() > 0.04 && t.abs() > 0.04),
        8 => lit(s.abs() < 0.46 && t > -0.75 && (t < 0.2 || s * s + (t - 0.2).powi(2) < 0.2116) && s.abs() > 0.035 && (t + 0.25).abs() > 0.035),
        9 => lit(s.abs() < 0.34 && t.abs() < 0.8 && !(s > 0.2 && s < 0.27 && t.abs() < 0.04) && !(s.abs() < 0.2 && s.abs() > 0.17 && (t - 0.35).abs() < 0.28)),
        10 => lit((s.abs() < 0.11 && t.abs() < 0.8) || ((t - 0.28).abs() < 0.11 && s.abs() < 0.5)),
        1 => {
            // Leaf breakup: overlapping blobs.
            let a = (s * 9.0 + (t * 5.0).sin() * 1.6).sin() * (t * 8.0 + (s * 6.0).sin() * 1.4).sin();
            let b = (s * 17.0 - t * 4.0).sin() * (t * 15.0 + s * 3.0).cos();
            if a + b * 0.45 > 0.15 {
                1.0
            } else {
                0.08
            }
        }
        2 => {
            // Window: four panes with a frame.
            if s.abs() < 0.06 || t.abs() < 0.06 || s.abs() > 0.72 || t.abs() > 0.72 {
                0.03
            } else {
                1.0
            }
        }
        3 => {
            // Stars: scattered bright points.
            let cs = 0.16;
            let (gx, gy) = ((s / cs).floor(), (t / cs).floor());
            let h = ((gx * 12.9898 + gy * 78.233).sin() * 43758.547).fract().abs();
            let (ox, oy) = (0.25 + 0.5 * h, 0.25 + 0.5 * (h * 7.13).fract());
            let dx = s / cs - gx - ox;
            let dy = t / cs - gy - oy;
            if dx * dx + dy * dy < 0.045 && h > 0.25 {
                1.0
            } else {
                0.02
            }
        }
        4 => {
            // Water ripple.
            let r = (s * s + t * t).sqrt();
            let a = t.atan2(s);
            0.25 + 0.75 * (0.5 + 0.5 * (r * 26.0 + (a * 5.0).sin() * 1.5).sin()).powf(2.0)
        }
        5 => {
            // Venetian blinds.
            if (t * 7.0).rem_euclid(1.0) < 0.55 {
                1.0
            } else {
                0.04
            }
        }
        6 => {
            // Dots.
            let cs = 0.22;
            let dx = (s / cs).rem_euclid(1.0) - 0.5;
            let dy = (t / cs).rem_euclid(1.0) - 0.5;
            if dx * dx + dy * dy < 0.09 {
                1.0
            } else {
                0.03
            }
        }
        _ => 1.0,
    }
}

#[derive(Default)]
pub struct Geo {
    pub tris: Vec<Tri>,
    pub mats: Vec<Mat>,
    pub lines: Vec<Line3>,
    pub beams: Vec<BeamTri>,
    pub lights: Vec<ShadeLight>,
}

impl Geo {
    pub fn mat(&mut self, rgb: [u8; 3], spec: f32, flags: u32) -> u32 {
        self.mats.push(Mat {
            albedo: [srgb_to_lin(rgb[0]), srgb_to_lin(rgb[1]), srgb_to_lin(rgb[2])],
            spec,
            flags,
            emissive: 0.0,
            alpha: 1.0,
            pat: 0,
            org: V3::ZERO,
            ang: 0.0,
            accent: [0.0; 3],
            pscale: 1.0,
        });
        (self.mats.len() - 1) as u32
    }
    pub fn mat_emissive(&mut self, rgb: [u8; 3], emissive: f32, flags: u32) -> u32 {
        let m = self.mat(rgb, 0.0, flags);
        self.mats[m as usize].emissive = emissive;
        m
    }
    pub fn tri(&mut self, a: V3, b: V3, c: V3, mat: u32, obj: u32) {
        let n = (b - a).cross(c - a).norm();
        self.tris.push(Tri { p: [a, b, c], n, mat, obj, cull: false });
    }
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, mat: u32, obj: u32) {
        self.tri(a, b, c, mat, obj);
        self.tri(a, c, d, mat, obj);
    }
    /// One-sided quad, visible only from the side `n` points to.
    pub fn quad_one_sided(&mut self, a: V3, b: V3, c: V3, d: V3, n: V3, mat: u32, obj: u32) {
        self.tris.push(Tri { p: [a, b, c], n, mat, obj, cull: true });
        self.tris.push(Tri { p: [a, c, d], n, mat, obj, cull: true });
    }
    pub fn line(&mut self, a: V3, b: V3, color: [u8; 4]) {
        self.lines.push(Line3 { a, b, color, xray: false });
    }
}

pub fn srgb_to_lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn lin_to_srgb_u8(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as u8
}

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub eye: V3,
    pub target: V3,
    pub fov: f32,
    pub ortho: bool,
    pub ortho_h: f32,
}

pub struct CamMats {
    pub vp: M4,
    pub inv_vp: M4,
    pub near: f32,
    pub far: f32,
    pub ortho: bool,
    pub eye: V3,
    pub forward: V3,
}

impl Cam {
    pub fn up(&self) -> V3 {
        let f = (self.target - self.eye).norm();
        if f.y.abs() > 0.995 {
            v3(0.0, 0.0, -1.0)
        } else {
            v3(0.0, 1.0, 0.0)
        }
    }
    pub fn mats(&self, aspect: f32) -> CamMats {
        let view = M4::look_at(self.eye, self.target, self.up());
        let (near, far) = if self.ortho { (0.1, 400.0) } else { (0.08, 400.0) };
        let proj = if self.ortho {
            M4::ortho(self.ortho_h, aspect, near, far)
        } else {
            M4::perspective(self.fov, aspect, near, far)
        };
        let vp = proj.mul(&view);
        CamMats {
            inv_vp: vp.inverse(),
            vp,
            near,
            far,
            ortho: self.ortho,
            eye: self.eye,
            forward: (self.target - self.eye).norm(),
        }
    }
}

impl CamMats {
    pub fn unproject(&self, ndc_x: f32, ndc_y: f32, ndc_z: f32) -> V3 {
        let r = self.inv_vp.transform4(v3(ndc_x, ndc_y, ndc_z));
        let w = if r[3].abs() < 1e-12 { 1e-12 } else { r[3] };
        v3(r[0] / w, r[1] / w, r[2] / w)
    }
    /// Ray through a pixel (in render-buffer pixels).
    pub fn ray(&self, px: f32, py: f32, w: f32, h: f32) -> (V3, V3) {
        let nx = px / w * 2.0 - 1.0;
        let ny = 1.0 - py / h * 2.0;
        let a = self.unproject(nx, ny, -1.0);
        let b = self.unproject(nx, ny, 1.0);
        (a, (b - a).norm())
    }
    /// Project a world point to buffer pixels; None if behind the camera.
    pub fn project(&self, p: V3, w: f32, h: f32) -> Option<(f32, f32, f32)> {
        let c = self.vp.transform4(p);
        if c[3] <= 1e-4 {
            return None;
        }
        let x = c[0] / c[3];
        let y = c[1] / c[3];
        let z = c[2] / c[3];
        Some(((x + 1.0) * 0.5 * w, (1.0 - y) * 0.5 * h, z))
    }
    pub fn lin_depth(&self, z_ndc: f32) -> f32 {
        if self.ortho {
            (z_ndc + 1.0) * 0.5 * (self.far - self.near) + self.near
        } else {
            2.0 * self.far * self.near / ((self.far + self.near) - z_ndc * (self.far - self.near))
        }
    }
}

pub struct Settings {
    pub work_mode: bool,
    pub grid: bool,
    pub grid_step: f32,
    pub selected: u32,
    pub flagged: Vec<u32>,
    pub house_lights: f32,
    pub show_beams: bool,
    pub outlines: bool,
    /// Haze in the air (0..1): beams show up more strongly.
    pub haze: f32,
    /// Looking straight down: draw it like a drawn ground plan (paper, dark linework,
    /// flat fills) rather than a lit photograph of the stage.
    pub plan: bool,
}

pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub depth: Vec<f32>,
    pub tri: Vec<u32>,
    pub color: Vec<Color32>,
    accum: Vec<[f32; 3]>,
    pub tri_obj: Vec<u32>,
}

impl Frame {
    pub fn new() -> Self {
        Frame { w: 0, h: 0, depth: vec![], tri: vec![], color: vec![], accum: vec![], tri_obj: vec![] }
    }
    pub fn pick(&self, x: usize, y: usize) -> u32 {
        if x >= self.w || y >= self.h {
            return 0;
        }
        let t = self.tri[y * self.w + x];
        if t == u32::MAX {
            0
        } else {
            self.tri_obj.get(t as usize).copied().unwrap_or(0)
        }
    }
}

#[derive(Clone, Copy)]
struct SVert {
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Clone, Copy)]
struct STri {
    v: [SVert; 3],
    id: u32,
    w: [f32; 3],
    min_y: i32,
    max_y: i32,
}

const BAND: usize = 8;

fn clip_poly(poly: &[([f32; 4], f32)]) -> Vec<([f32; 4], f32)> {
    // Clip against the near plane z + w >= 0 (with a tiny margin).
    let mut out = Vec::with_capacity(5);
    let n = poly.len();
    for i in 0..n {
        let (a, aw) = poly[i];
        let (b, bw) = poly[(i + 1) % n];
        let da = a[2] + a[3] - 1e-5;
        let db = b[2] + b[3] - 1e-5;
        if da >= 0.0 {
            out.push((a, aw));
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            let mut c = [0.0; 4];
            for k in 0..4 {
                c[k] = a[k] + (b[k] - a[k]) * t;
            }
            out.push((c, aw + (bw - aw) * t));
        }
    }
    out
}

fn setup(
    p: [V3; 3],
    wts: [f32; 3],
    id: u32,
    cm: &CamMats,
    w: f32,
    h: f32,
    out: &mut Vec<STri>,
) {
    let c: Vec<([f32; 4], f32)> = (0..3).map(|i| (cm.vp.transform4(p[i]), wts[i])).collect();
    let all_in = c.iter().all(|(v, _)| v[2] + v[3] >= 1e-5);
    let poly = if all_in { c } else { clip_poly(&c) };
    if poly.len() < 3 {
        return;
    }
    let sv: Vec<(SVert, f32)> = poly
        .iter()
        .map(|(v, wt)| {
            let iw = 1.0 / v[3].max(1e-6);
            (
                SVert { x: (v[0] * iw + 1.0) * 0.5 * w, y: (1.0 - v[1] * iw) * 0.5 * h, z: v[2] * iw },
                *wt,
            )
        })
        .collect();
    for i in 1..sv.len() - 1 {
        let tri = [sv[0], sv[i], sv[i + 1]];
        let min_x = tri.iter().map(|t| t.0.x).fold(f32::MAX, f32::min);
        let max_x = tri.iter().map(|t| t.0.x).fold(f32::MIN, f32::max);
        let min_y = tri.iter().map(|t| t.0.y).fold(f32::MAX, f32::min);
        let max_y = tri.iter().map(|t| t.0.y).fold(f32::MIN, f32::max);
        if max_x < 0.0 || min_x > w || max_y < 0.0 || min_y > h {
            continue;
        }
        out.push(STri {
            v: [tri[0].0, tri[1].0, tri[2].0],
            w: [tri[0].1, tri[1].1, tri[2].1],
            id,
            min_y: min_y.floor().max(0.0) as i32,
            max_y: max_y.ceil().min(h - 1.0) as i32,
        });
    }
}

/// Visit every pixel centre covered by `t` inside rows [y0, y1).
#[inline]
fn raster_tri<F: FnMut(usize, usize, f32, f32, f32)>(t: &STri, wi: usize, y0: usize, y1: usize, mut f: F) {
    let [a, b, c] = t.v;
    let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if area.abs() < 1e-9 {
        return;
    }
    let inv = 1.0 / area;
    let min_x = a.x.min(b.x).min(c.x).floor().max(0.0) as usize;
    let max_x = (a.x.max(b.x).max(c.x).ceil() as i64).min(wi as i64 - 1);
    if max_x < 0 {
        return;
    }
    let max_x = max_x as usize;
    let ys = (t.min_y.max(y0 as i32)) as usize;
    let ye = (t.max_y.min(y1 as i32 - 1)).max(-1);
    if ye < ys as i32 {
        return;
    }
    for y in ys..=(ye as usize) {
        let py = y as f32 + 0.5;
        // Find the x span on this row to avoid testing the whole box.
        let mut xs = max_x as f32 + 1.0;
        let mut xe = min_x as f32 - 1.0;
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.y <= py && q.y > py) || (q.y <= py && p.y > py) {
                let x = p.x + (py - p.y) / (q.y - p.y) * (q.x - p.x);
                xs = xs.min(x);
                xe = xe.max(x);
            }
        }
        if xe < xs {
            continue;
        }
        let sx = ((xs - 0.5).ceil().max(min_x as f32)) as usize;
        let ex_f = (xe - 0.5).floor().min(max_x as f32);
        if ex_f < sx as f32 {
            continue;
        }
        let ex = ex_f as usize;
        for x in sx..=ex {
            let px = x as f32 + 0.5;
            let w0 = ((b.x - px) * (c.y - py) - (b.y - py) * (c.x - px)) * inv;
            let w1 = ((c.x - px) * (a.y - py) - (c.y - py) * (a.x - px)) * inv;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                continue;
            }
            f(x, y, w0, w1, w2);
        }
    }
}

fn bin(stris: &[STri], bands: usize) -> Vec<Vec<u32>> {
    let mut bins: Vec<Vec<u32>> = vec![Vec::new(); bands];
    for (i, t) in stris.iter().enumerate() {
        let b0 = (t.min_y.max(0) as usize) / BAND;
        let b1 = ((t.max_y.max(0) as usize) / BAND).min(bands - 1);
        for b in bins.iter_mut().take(b1 + 1).skip(b0) {
            b.push(i as u32);
        }
    }
    bins
}

pub fn render(geo: &Geo, cam: &Cam, st: &Settings, w: usize, h: usize, fb: &mut Frame) -> CamMats {
    let w = w.max(16);
    let h = h.max(16);
    let n = w * h;
    if fb.w != w || fb.h != h {
        fb.w = w;
        fb.h = h;
        fb.depth = vec![0.0; n];
        fb.tri = vec![0; n];
        fb.color = vec![Color32::BLACK; n];
        fb.accum = vec![[0.0; 3]; n];
    }
    let cm = cam.mats(w as f32 / h as f32);
    let (wf, hf) = (w as f32, h as f32);

    // ---- Geometry setup ----
    let mut stris = Vec::with_capacity(geo.tris.len());
    for (i, t) in geo.tris.iter().enumerate() {
        if t.cull {
            let to_eye = if cm.ortho { -cm.forward } else { cm.eye - t.p[0] };
            if t.n.dot(to_eye) <= 0.0 {
                continue;
            }
        }
        setup(t.p, [0.0; 3], i as u32, &cm, wf, hf, &mut stris);
    }
    fb.tri_obj = geo.tris.iter().map(|t| t.obj).collect();
    let bands = (h + BAND - 1) / BAND;
    let bins = bin(&stris, bands);

    // ---- Depth + id pass ----
    fb.depth
        .par_chunks_mut(w * BAND)
        .zip(fb.tri.par_chunks_mut(w * BAND))
        .enumerate()
        .for_each(|(bi, (dch, tch))| {
            dch.fill(f32::MAX);
            tch.fill(u32::MAX);
            let y0 = bi * BAND;
            let y1 = (y0 + BAND).min(h);
            for &ti in &bins[bi] {
                let t = &stris[ti as usize];
                let (za, zb, zc) = (t.v[0].z, t.v[1].z, t.v[2].z);
                let alpha = geo.mats[geo.tris[t.id as usize].mat as usize].alpha;
                raster_tri(t, w, y0, y1, |x, y, b0, b1, b2| {
                    let z = za * b0 + zb * b1 + zc * b2;
                    let idx = (y - y0) * w + x;
                    if z < dch[idx] && (alpha >= 1.0 || WEAVE[(y % 4) * 4 + x % 4] < alpha) {
                        dch[idx] = z;
                        tch[idx] = t.id;
                    }
                });
            }
        });

    // ---- Beam pass (additive, depth tested) ----
    // Cones seen from straight above are big discs that bury a ground plan: no beams there.
    let have_beams = st.show_beams && !st.plan && !geo.beams.is_empty();
    if have_beams {
        let mut btris = Vec::with_capacity(geo.beams.len());
        for (i, b) in geo.beams.iter().enumerate() {
            setup(b.p, b.w, i as u32, &cm, wf, hf, &mut btris);
        }
        let bbins = bin(&btris, bands);
        let depth = &fb.depth;
        let strength = if st.work_mode { 0.05 } else { 0.11 } * (1.0 + 2.5 * st.haze);
        fb.accum.par_chunks_mut(w * BAND).enumerate().for_each(|(bi, ach)| {
            for a in ach.iter_mut() {
                *a = [0.0; 3];
            }
            let y0 = bi * BAND;
            let y1 = (y0 + BAND).min(h);
            for &ti in &bbins[bi] {
                let t = &btris[ti as usize];
                let bt = &geo.beams[t.id as usize];
                let centre = bt.p[0] * (1.0 / 3.0) + bt.p[1] * (1.0 / 3.0) + bt.p[2] * (1.0 / 3.0);
                let vdir = if cm.ortho { -cm.forward } else { (cm.eye - centre).norm() };
                let facing = bt.n.dot(vdir).abs().powf(1.5) * strength;
                let (za, zb, zc) = (t.v[0].z, t.v[1].z, t.v[2].z);
                raster_tri(t, w, y0, y1, |x, y, b0, b1, b2| {
                    let z = za * b0 + zb * b1 + zc * b2;
                    let gi = y * w + x;
                    if z < depth[gi] {
                        let wt = (t.w[0] * b0 + t.w[1] * b1 + t.w[2] * b2) * facing;
                        let a = &mut ach[(y - y0) * w + x];
                        a[0] += bt.color[0] * wt;
                        a[1] += bt.color[1] * wt;
                        a[2] += bt.color[2] * wt;
                    }
                });
            }
        });
    }

    // ---- Shading pass ----
    let depth = &fb.depth;
    let tri = &fb.tri;
    let accum = &fb.accum;
    let tris = &geo.tris;
    let mats = &geo.mats;
    let lights = &geo.lights;
    let key = v3(0.35, 0.9, 0.45).norm();
    let sel = st.selected;
    let flagged = &st.flagged;
    let is_flag = |o: u32| o != 0 && flagged.binary_search(&o).is_ok();
    // See-through surfaces have no outline (it would be drawn round every thread).
    let gauze_at = |i: usize| tri[i] != u32::MAX && mats[tris[tri[i] as usize].mat as usize].alpha < 1.0;
    let obj_at = |i: usize| -> u32 {
        let t = tri[i];
        if t == u32::MAX {
            0
        } else {
            tris[t as usize].obj
        }
    };
    let world_at = |x: usize, y: usize| -> V3 {
        let i = y * w + x;
        let nx = (x as f32 + 0.5) / wf * 2.0 - 1.0;
        let ny = 1.0 - (y as f32 + 0.5) / hf * 2.0;
        cm.unproject(nx, ny, depth[i])
    };
    let ambient = 0.02 + st.house_lights * 0.25;
    fb.color.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let i = y * w + x;
            let ti = tri[i];
            let mut col;
            if ti == u32::MAX {
                let t = y as f32 / hf;
                col = if st.plan {
                    // Paper at the drawing board, a shade darker towards the bottom.
                    [0.70 - 0.05 * t, 0.685 - 0.05 * t, 0.64 - 0.045 * t]
                } else if st.work_mode {
                    [0.035 + 0.03 * (1.0 - t), 0.04 + 0.035 * (1.0 - t), 0.055 + 0.05 * (1.0 - t)]
                } else {
                    [0.004, 0.004, 0.008]
                };
            } else {
                let t = &tris[ti as usize];
                let m = &mats[t.mat as usize];
                let p = world_at(x, y);
                let vdir = if cm.ortho { -cm.forward } else { (cm.eye - p).norm() };
                let mut nrm = t.n;
                if nrm.dot(vdir) < 0.0 {
                    nrm = -nrm;
                }
                let mut alb = m.albedo;
                if m.pat > 0 {
                    let (q, n) = ((p - m.org).rot_y(-m.ang), nrm.rot_y(-m.ang));
                    let (u, v) = if n.y.abs() > 0.8 { (q.x, q.z) } else if n.x.abs() > n.z.abs() { (q.z, q.y) } else { (q.x, q.y) };
                    if m.pat >= PAPER_FIRST {
                        // Wallpaper: a mix of the two colours, with a little shading.
                        let (k, shade) = paper(m.pat, u / m.pscale, v / m.pscale);
                        for i in 0..3 {
                            alb[i] = (alb[i] * (1.0 - k) + m.accent[i] * k) * shade;
                        }
                    } else {
                        let k = pattern(m.pat, u, v);
                        for c in alb.iter_mut() {
                            *c *= k;
                        }
                    }
                }
                if st.grid && (m.flags & F_DECK_GRID) != 0 && nrm.y > 0.5 {
                    let step = st.grid_step;
                    let lw = 0.012 + 0.0015 * (p - cm.eye).len().min(40.0);
                    let fx = (p.x / step).round() * step - p.x;
                    let fz = (p.z / step).round() * step - p.z;
                    let mut line = 0.0f32;
                    if fx.abs() < lw || fz.abs() < lw {
                        line = 0.35;
                    }
                    let major = step * 5.0;
                    let mx = (p.x / major).round() * major - p.x;
                    let mz = (p.z / major).round() * major - p.z;
                    if mx.abs() < lw * 1.4 || mz.abs() < lw * 1.4 {
                        line = 0.55;
                    }
                    let mut tint = [1.0, 1.0, 1.0];
                    if p.x.abs() < lw * 1.6 && ((p.z * 2.0).rem_euclid(1.0) < 0.6) {
                        line = 0.9;
                        tint = [1.0, 0.75, 0.25];
                    }
                    if p.z.abs() < lw * 1.6 {
                        line = 0.9;
                        tint = [1.0, 0.75, 0.25];
                    }
                    if line > 0.0 {
                        // On paper the grid is pencil-dark; in the 3D views it is bright.
                        let (ink, line) = if st.plan { (0.04, (line * 1.3).min(0.9)) } else { (0.5, line) };
                        for k in 0..3 {
                            alb[k] = alb[k] * (1.0 - line) + ink * tint[k] * line;
                        }
                    }
                }
                if st.plan {
                    // A drawn ground plan: flat, pale fills in each object's own colour, so
                    // furniture and scenery read as shapes on paper, not as a lit photo.
                    let paper = [0.62, 0.605, 0.565];
                    let k = (0.68 + 0.14 * nrm.y.max(0.0)).min(0.9);
                    col = [
                        alb[0] * k + paper[0] * (1.0 - k),
                        alb[1] * k + paper[1] * (1.0 - k),
                        alb[2] * k + paper[2] * (1.0 - k),
                    ];
                } else if st.work_mode {
                    let diff = 0.42 + 0.14 * nrm.y + 0.5 * nrm.dot(key).max(0.0) + 0.1 * nrm.dot(vdir).max(0.0);
                    let hv = (key + vdir).norm();
                    let sp = m.spec * nrm.dot(hv).max(0.0).powf(28.0) * 0.6;
                    col = [alb[0] * diff + sp, alb[1] * diff * 0.99 + sp, alb[2] * diff * 0.97 + sp];
                    if m.emissive > 0.0 {
                        for k in 0..3 {
                            col[k] += alb[k] * m.emissive * 0.4;
                        }
                    }
                } else {
                    let amb = if (m.flags & F_HOUSE) != 0 { ambient * 2.5 } else { ambient };
                    col = [alb[0] * amb, alb[1] * amb, alb[2] * amb];
                    for l in lights.iter() {
                        let lv = l.pos - p;
                        let d2 = lv.dot(lv);
                        let d = d2.sqrt();
                        let ld = lv / d;
                        let ndl = nrm.dot(ld);
                        if ndl <= 0.0 {
                            continue;
                        }
                        let ca = -ld.dot(l.dir);
                        if ca <= l.cos_outer {
                            continue;
                        }
                        let mut spot = smoothstep(l.cos_outer, l.cos_inner, ca);
                        if l.gobo > 0 {
                            let k = 1.0 / (ca * l.tan_half);
                            spot *= gobo_mask(l.gobo, -ld.dot(l.bu) * k, -ld.dot(l.bv) * k);
                        }
                        if l.barn[1] < 8.0 || l.barn[2] < 8.0 || l.barn[3] < 8.0 || l.barn[4] < 8.0 {
                            // Barn doors: shadow outside the doors, with a slightly soft edge.
                            let k = 1.0 / (ca * l.tan_half);
                            let (s, t) = (-ld.dot(l.bu) * k, -ld.dot(l.bv) * k);
                            let (sn, cs) = l.barn[0].to_radians().sin_cos();
                            let (u, v) = (s * cs + t * sn, -s * sn + t * cs);
                            let edge = |x: f32| smoothstep(-0.05, 0.05, x);
                            spot *= edge(v + l.barn[1]) * edge(l.barn[2] - v) * edge(u + l.barn[3]) * edge(l.barn[4] - u);
                        }
                        let att = 26.0 / (6.0 + d2);
                        let k = ndl * spot * att;
                        let hv = (ld + vdir).norm();
                        let sp = m.spec * nrm.dot(hv).max(0.0).powf(32.0) * spot * att;
                        col[0] += (alb[0] * k + sp) * l.color[0];
                        col[1] += (alb[1] * k + sp) * l.color[1];
                        col[2] += (alb[2] * k + sp) * l.color[2];
                    }
                    if m.emissive > 0.0 {
                        for k in 0..3 {
                            col[k] += alb[k] * m.emissive;
                        }
                    }
                }
                // Edge outlines.
                if st.outlines && (m.flags & F_NO_EDGE) == 0 {
                    let mut edge = false;
                    let o = t.obj;
                    for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                        if nx >= w || ny >= h {
                            continue;
                        }
                        let j = ny * w + nx;
                        let tj = tri[j];
                        if tj == u32::MAX {
                            edge = true;
                            break;
                        }
                        let t2 = &tris[tj as usize];
                        if mats[t2.mat as usize].alpha < 1.0 {
                            continue;
                        }
                        if t2.obj != o {
                            edge = true;
                            break;
                        }
                        let mut n2 = t2.n;
                        if n2.dot(vdir) < 0.0 {
                            n2 = -n2;
                        }
                        if n2.dot(nrm) < 0.9 {
                            edge = true;
                            break;
                        }
                        let p2 = world_at(nx, ny);
                        let dist = (p - cm.eye).len();
                        if (p2 - p).dot(nrm).abs() > 0.004 * dist + 0.01 {
                            edge = true;
                            break;
                        }
                    }
                    if edge {
                        let f = if st.plan {
                            0.30
                        } else if st.work_mode {
                            0.45
                        } else {
                            0.7
                        };
                        for c in col.iter_mut() {
                            *c *= f;
                        }
                    }
                }
            }
            if have_beams {
                let a = accum[i];
                col[0] += a[0];
                col[1] += a[1];
                col[2] += a[2];
            }
            if !st.work_mode && !st.plan {
                for c in col.iter_mut() {
                    *c = 1.0 - (-*c * 1.1).exp();
                }
            }
            // Selection & warning highlights.
            let o = obj_at(i);
            if sel != 0 || !flagged.is_empty() {
                let me_sel = sel != 0 && o == sel;
                let me_flag = is_flag(o);
                let mut sel_edge = false;
                let mut flag_edge = false;
                let gauze = gauze_at(i);
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (2, 0), (0, 2), (-2, 0), (0, -2)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let ni = ny as usize * w + nx as usize;
                    if gauze || gauze_at(ni) {
                        continue;
                    }
                    let on = obj_at(ni);
                    if sel != 0 && ((on == sel) != me_sel) {
                        sel_edge = true;
                    }
                    if (is_flag(on)) != me_flag && (me_flag || is_flag(on)) {
                        flag_edge = true;
                    }
                }
                if me_sel {
                    col[0] = col[0] * 0.85 + 0.12;
                    col[1] = col[1] * 0.85 + 0.06;
                    col[2] *= 0.85;
                }
                if flag_edge {
                    col = [0.95, 0.08, 0.06];
                }
                if sel_edge {
                    col = [1.0, 0.55, 0.05];
                }
            }
            row[x] = Color32::from_rgb(lin_to_srgb_u8(col[0]), lin_to_srgb_u8(col[1]), lin_to_srgb_u8(col[2]));
        }
    });

    // ---- Lines (depth tested) ----
    for l in &geo.lines {
        draw_line(fb, &cm, l);
    }
    cm
}

fn draw_line(fb: &mut Frame, cm: &CamMats, l: &Line3) {
    let (w, h) = (fb.w as f32, fb.h as f32);
    let mut a = cm.vp.transform4(l.a);
    let mut b = cm.vp.transform4(l.b);
    let da = a[2] + a[3];
    let db = b[2] + b[3];
    if da < 1e-4 && db < 1e-4 {
        return;
    }
    if da < 1e-4 || db < 1e-4 {
        let t = (1e-4 - da) / (db - da);
        let c: [f32; 4] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
        if da < 1e-4 {
            a = c;
        } else {
            b = c;
        }
    }
    let to_s = |c: [f32; 4]| -> (f32, f32, f32) {
        let iw = 1.0 / c[3];
        ((c[0] * iw + 1.0) * 0.5 * w, (1.0 - c[1] * iw) * 0.5 * h, c[2] * iw)
    };
    let (x0, y0, z0) = to_s(a);
    let (x1, y1, z1) = to_s(b);
    let steps = ((x1 - x0).abs().max((y1 - y0).abs()).ceil() as usize).clamp(1, 6000);
    let alpha = l.color[3] as f32 / 255.0;
    let lc = [l.color[0] as f32, l.color[1] as f32, l.color[2] as f32];
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let y = y0 + (y1 - y0) * t;
        if x < 0.0 || y < 0.0 || x >= w || y >= h {
            continue;
        }
        let z = z0 + (z1 - z0) * t;
        let i = y as usize * fb.w + x as usize;
        let ld = cm.lin_depth(z);
        let sd = cm.lin_depth(fb.depth[i].min(1.0));
        let hidden = fb.depth[i] < f32::MAX && ld > sd + 0.03 + ld * 0.006;
        let a = if hidden {
            if l.xray {
                alpha * 0.25
            } else {
                continue;
            }
        } else {
            alpha
        };
        let c = fb.color[i];
        let mix = |o: u8, n: f32| -> u8 { (o as f32 * (1.0 - a) + n * a) as u8 };
        fb.color[i] = Color32::from_rgb(mix(c.r(), lc[0]), mix(c.g(), lc[1]), mix(c.b(), lc[2]));
    }
}
