// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Building plans for set pieces: one printable A3 sheet per piece with a plan, a front and a
//! side elevation drawn to a standard scale (third-angle projection), overall dimensions, a 3D
//! view and a parts / cut list, plus a contents sheet when there is more than one piece.

use crate::inspector::scaled_parts;
use crate::math::*;
use crate::model::*;
use crate::pdf::{Doc, Font, Image, Page};
use crate::raster::{self, Cam, Geo, Settings};

const W: f32 = 1190.55; // A3 landscape, points
const H: f32 = 841.89;
const M: f32 = 24.0; // border
const TB_H: f32 = 78.0; // title block height
const PT_PER_M: f32 = 72.0 / 0.0254;
const SCALES: [f32; 11] = [1.0, 2.0, 5.0, 10.0, 15.0, 20.0, 25.0, 50.0, 75.0, 100.0, 200.0];

/// What goes in every sheet's title block.
pub struct PlanInfo {
    pub project: String,
    pub venue: String,
    pub scene: String,
    pub company: String,
    pub feet: bool,
}

/// One piece to draw and how many of it the scene uses.
struct Sheet {
    piece: Piece,
    qty: usize,
}

/// Pieces that need building: everything but the scale figures, identical pieces counted once.
fn sheets(pieces: &[Piece]) -> Vec<Sheet> {
    let mut out: Vec<Sheet> = Vec::new();
    for p in pieces.iter().filter(|p| !p.name.starts_with("Actor")) {
        let same = |q: &Piece| q.name == p.name && q.parts == p.parts && (0..3).all(|i| (q.size[i] - p.size[i]).abs() < 0.0005);
        match out.iter_mut().find(|s| same(&s.piece)) {
            Some(s) => s.qty += 1,
            None => out.push(Sheet { piece: p.clone(), qty: 1 }),
        }
    }
    out
}

fn len_txt(m: f32, feet: bool) -> String {
    if feet {
        crate::scene::fmt_len(m, true)
    } else {
        format!("{:.0}", (m * 1000.0).round())
    }
}

/// The piece's own triangles, standing at the origin and not turned.
fn piece_geometry(p: &Piece) -> (Geo, V3, V3) {
    let mut g = Geo::default();
    crate::scene::piece_geo(&mut g, p, V3::ZERO, 0.0, crate::scene::OBJ_PIECE, false);
    let mut lo = v3(f32::MAX, f32::MAX, f32::MAX);
    let mut hi = v3(f32::MIN, f32::MIN, f32::MIN);
    for t in &g.tris {
        for q in t.p {
            lo = v3(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
            hi = v3(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
        }
    }
    if g.tris.is_empty() {
        lo = V3::ZERO;
        hi = v3(1.0, 1.0, 1.0);
    }
    (g, lo, hi)
}

/// Draws the piece with `cam` into a w x h picture on white paper, as a JPEG.
fn view_jpeg(g: &Geo, cam: &Cam, drawn: bool, w: usize, h: usize) -> Image {
    let st = Settings { work_mode: true, grid: false, grid_step: 1.0, selected: 0, flagged: Vec::new(), house_lights: 1.0, show_beams: false, outlines: true, haze: 0.0, plan: drawn };
    let mut fb = raster::Frame::new();
    raster::render(g, cam, &st, w, h, &mut fb);
    let mut rgb = Vec::with_capacity(fb.w * fb.h * 3);
    for (i, c) in fb.color.iter().enumerate() {
        if fb.tri.get(i).copied().unwrap_or(u32::MAX) == u32::MAX {
            rgb.extend_from_slice(&[255, 255, 255]);
        } else {
            rgb.extend_from_slice(&[c.r(), c.g(), c.b()]);
        }
    }
    let mut jpeg = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 92);
    let _ = image::ImageEncoder::write_image(enc, &rgb, fb.w as u32, fb.h as u32, image::ExtendedColorType::Rgb8);
    Image { jpeg, w: fb.w as u32, h: fb.h as u32 }
}

/// A dimension line from a to b (paper points) with end ticks, extension lines back to the
/// object at `ext` (along the normal) and the measurement written beside it.
fn dim(pg: &mut Page, a: (f32, f32), b: (f32, f32), label: &str, vertical: bool) {
    pg.pen(0.5, 0.15);
    pg.line(a.0, a.1, b.0, b.1);
    for p in [a, b] {
        pg.line(p.0 - 3.0, p.1 - 3.0, p.0 + 3.0, p.1 + 3.0);
        if vertical {
            pg.line(p.0 - 5.0, p.1, p.0 + 5.0, p.1);
        } else {
            pg.line(p.0, p.1 - 5.0, p.0, p.1 + 5.0);
        }
    }
    let (mut mx, mut my) = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
    let lw = crate::pdf::width(label, Font::Bold, 8.0);
    let span = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    if span < lw + 16.0 {
        // Too short to write inside: write it just past the far end.
        if vertical {
            my = b.1.max(a.1) + 8.0 + lw * 0.5;
        } else {
            mx = b.0.max(a.0) + 8.0 + lw * 0.5;
        }
    }
    if vertical {
        pg.fill_rect(mx - 6.5, my - crate::pdf::width(label, Font::Bold, 8.0) * 0.5 - 2.0, 9.0, crate::pdf::width(label, Font::Bold, 8.0) + 4.0, [1.0, 1.0, 1.0]);
        pg.text_up(mx + 3.0, my, label, Font::Bold, 8.0, 0.0);
    } else {
        let w = crate::pdf::width(label, Font::Bold, 8.0);
        pg.fill_rect(mx - w * 0.5 - 2.0, my - 2.5, w + 4.0, 9.0, [1.0, 1.0, 1.0]);
        pg.text_mid(mx, my - 0.5, label, Font::Bold, 8.0, 0.0);
    }
}

fn frame_and_title(pg: &mut Page, info: &PlanInfo, title: &str, sub: &str, scale: &str, sheet: usize, of: usize) {
    pg.pen(1.4, 0.0);
    pg.rect(M, M, W - 2.0 * M, H - 2.0 * M);
    pg.rect(M, M, W - 2.0 * M, TB_H);
    // Title block cells.
    let cells = [M, M + 300.0, M + 640.0, M + 900.0, W - M];
    pg.pen(0.7, 0.0);
    for x in &cells[1..4] {
        pg.line(*x, M, *x, M + TB_H);
    }
    let top = M + TB_H;
    let small = |pg: &mut Page, x: f32, y: f32, s: &str| pg.text(x + 8.0, y, s, Font::Regular, 7.0, 0.35);
    let company = if info.company.trim().is_empty() { "Stagecraft 3D" } else { info.company.trim() };
    small(pg, cells[0], top - 13.0, "PRODUCTION");
    pg.text(cells[0] + 8.0, top - 28.0, &info.project, Font::Bold, 12.0, 0.0);
    pg.text(cells[0] + 8.0, top - 43.0, &format!("{}  ·  {}", info.venue, info.scene), Font::Regular, 8.5, 0.1);
    pg.text(cells[0] + 8.0, top - 66.0, company, Font::Regular, 8.5, 0.1);
    small(pg, cells[1], top - 13.0, "DRAWING");
    pg.text(cells[1] + 8.0, top - 32.0, title, Font::Bold, 16.0, 0.0);
    pg.text(cells[1] + 8.0, top - 50.0, sub, Font::Regular, 8.5, 0.1);
    pg.text(cells[1] + 8.0, top - 66.0, "Building plan · third-angle projection", Font::Regular, 7.5, 0.35);
    small(pg, cells[2], top - 13.0, "SCALE ON A3");
    pg.text(cells[2] + 8.0, top - 32.0, scale, Font::Bold, 14.0, 0.0);
    let units = if info.feet { "Dimensions in feet and inches" } else { "All dimensions in millimetres" };
    pg.text(cells[2] + 8.0, top - 50.0, units, Font::Regular, 8.0, 0.1);
    pg.text(cells[2] + 8.0, top - 66.0, "Check every size before cutting.", Font::Regular, 7.5, 0.35);
    small(pg, cells[3], top - 13.0, "SHEET");
    pg.text(cells[3] + 8.0, top - 32.0, &format!("{sheet} of {of}"), Font::Bold, 14.0, 0.0);
    pg.text(cells[3] + 8.0, top - 50.0, &format!("Date  {}", crate::pdf::today()), Font::Regular, 8.0, 0.1);
    pg.text(cells[3] + 8.0, top - 66.0, "Drawn with Stagecraft 3D", Font::Regular, 7.5, 0.35);
}

/// One line of the cut list: identical parts counted together.
struct Row {
    /// 0 = a part as modelled, 1 = suggested framing / sheet material.
    section: u8,
    what: String,
    size: [f32; 3],
    material: String,
    qty: usize,
}

fn parts_rows(p: &Piece) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for q in scaled_parts(p) {
        let what = match q.shape {
            Shape::Stairs(n) => format!("Stairs, {n} treads"),
            Shape::Box => box_name(q.size).to_string(),
            s => s.label().to_string(),
        };
        let material = short(q.material.unwrap_or(p.material).label());
        add_row(&mut rows, 0, what, q.size, material, 1);
    }
    let timber = "Timber 70×35";
    for f in framing(p) {
        let (long, across) = (f.h, f.w);
        let inner = (across - 2.0 * STUD).max(0.0);
        let (side, end, mid, skin) = if f.axis == 1 { ("Deck frame: side", "Deck frame: end", "Deck frame: joist", "Deck top: ply sheet") } else { ("Flat frame: stile", "Flat frame: rail", "Flat frame: toggle", "Flat skin: ply sheet") };
        add_row(&mut rows, 1, side.into(), [STUD, long, STUD_D], timber.into(), 2);
        add_row(&mut rows, 1, end.into(), [inner, STUD, STUD_D], timber.into(), 2);
        if f.toggles > 0 {
            add_row(&mut rows, 1, mid.into(), [inner, STUD, STUD_D], timber.into(), f.toggles);
        }
        let sheets = |a: f32, b: f32| ((a / 1.2 - 0.001).ceil() * (b / 2.4 - 0.001).ceil()) as usize;
        let n = sheets(across, long).min(sheets(long, across)).max(1);
        let thick = if f.axis == 1 { 0.018 } else { 0.006 };
        add_row(&mut rows, 1, skin.into(), [1.2, 2.4, thick], "Plywood".into(), n);
    }
    rows
}

fn add_row(rows: &mut Vec<Row>, section: u8, what: String, size: [f32; 3], material: String, qty: usize) {
    let size = size.map(|v| (v * 1000.0).round() / 1000.0);
    match rows.iter_mut().find(|r| r.section == section && r.what == what && r.material == material && r.size == size) {
        Some(r) => r.qty += qty,
        None => rows.push(Row { section, what, size, material, qty }),
    }
}

fn short(label: &str) -> String {
    label.split(" /").next().unwrap_or(label).to_string()
}

/// A plain block named by its proportions, the way a builder would call it.
fn box_name(sz: [f32; 3]) -> &'static str {
    let mut v = sz;
    v.sort_by(|a, b| a.total_cmp(b));
    if v[0] <= 0.1 && v[1] >= 0.3 {
        if sz[1] == v[0] { "Board / top" } else { "Panel" }
    } else if v[1] <= 0.13 && v[2] >= 0.25 {
        if sz[1] == v[2] { "Leg / post" } else { "Rail / batten" }
    } else {
        "Block"
    }
}

const STUD: f32 = 0.07; // 70 x 35 timber, laid flat
const STUD_D: f32 = 0.035;
const TOGGLE_GAP: f32 = 0.9;

/// A flat (thin front to back, or side to side) or a deck (thin top) that would be built as a
/// timber frame with a ply skin.
struct Frame {
    /// The thin direction: 0 = x, 1 = y (a deck), 2 = z (a flat facing the front).
    axis: usize,
    /// Size across (the rails' direction) and long (the stiles' direction), metres.
    w: f32,
    h: f32,
    toggles: usize,
    /// Lower-left corner on the face (x, y for a front-facing flat).
    at: (f32, f32),
}

impl Frame {
    /// Rectangles (two corners) of each frame member on the face.
    fn members(&self) -> Vec<((f32, f32), (f32, f32))> {
        let (x0, y0) = self.at;
        let (x1, y1) = (x0 + self.w, y0 + self.h);
        let mut v = vec![((x0, y0), (x0 + STUD, y1)), ((x1 - STUD, y0), (x1, y1)), ((x0 + STUD, y0), (x1 - STUD, y0 + STUD)), ((x0 + STUD, y1 - STUD), (x1 - STUD, y1))];
        for k in 1..=self.toggles {
            let y = y0 + self.h * k as f32 / (self.toggles + 1) as f32 - STUD * 0.5;
            v.push(((x0 + STUD, y), (x1 - STUD, y + STUD)));
        }
        v
    }
}

fn framing(p: &Piece) -> Vec<Frame> {
    let mut out = Vec::new();
    for q in scaled_parts(p) {
        let m = q.material.unwrap_or(p.material);
        if q.shape != Shape::Box || !matches!(m, Material::PaintedWood | Material::Timber | Material::Stone) {
            continue;
        }
        let straight = (q.rot.rem_euclid(90.0)).min(90.0 - q.rot.rem_euclid(90.0)) < 1.0;
        let sz = q.size;
        let thin = (0..3).min_by(|&a, &b| sz[a].total_cmp(&sz[b])).unwrap_or(2);
        if !straight || sz[thin] > 0.15 || (0..3).filter(|&i| i != thin).any(|i| sz[i] < 0.6) {
            continue;
        }
        let quarter = (q.rot.rem_euclid(180.0) - 90.0).abs() < 1.0;
        // Across and along the face, as built.
        let (w, h, axis) = match thin {
            1 => (sz[0].min(sz[2]), sz[0].max(sz[2]), 1),
            0 => (sz[2], sz[1], if quarter { 2 } else { 0 }),
            _ => (sz[0], sz[1], if quarter { 0 } else { 2 }),
        };
        let toggles = ((h / TOGGLE_GAP).ceil() as usize).saturating_sub(1);
        out.push(Frame { axis, w, h, toggles, at: (q.offset[0] - w * 0.5, q.offset[1]) });
    }
    out
}

/// Draws rows `from..` of the cut list in the box; returns where it stopped.
fn parts_table(pg: &mut Page, rows: &[Row], from: usize, x: f32, y_top: f32, w: f32, y_bottom: f32, feet: bool) -> usize {
    pg.text(x, y_top - 12.0, if from == 0 { "PARTS / CUT LIST" } else { "PARTS / CUT LIST (continued)" }, Font::Bold, 10.0, 0.0);
    let cols = [x, x + 18.0, x + w * 0.44, x + w * 0.555, x + w * 0.67, x + w * 0.785, x + w - 16.0];
    let head = ["#", "Part", "Width", "Height", "Depth", "Material", "Qty"];
    let mut y = y_top - 30.0;
    pg.fill_rect(x - 3.0, y - 4.0, w + 6.0, 13.0, [0.88, 0.88, 0.86]);
    for (i, h) in head.iter().enumerate() {
        pg.text(cols[i], y, h, Font::Bold, 7.5, 0.0);
    }
    y -= 14.0;
    let mut i = from;
    while i < rows.len() && y > y_bottom + 10.0 {
        let r = &rows[i];
        if r.section == 1 && (i == from || rows[i - 1].section == 0) {
            y -= 4.0;
            pg.text(cols[1], y, "Suggested framing and sheet material (70×35 timber, toggles at 900 max.)", Font::Bold, 7.5, 0.25);
            y -= 13.0;
        }
        if (i - from) % 2 == 1 {
            pg.fill_rect(x - 3.0, y - 3.5, w + 6.0, 12.0, [0.95, 0.95, 0.94]);
        }
        pg.text(cols[0], y, &(i + 1).to_string(), Font::Regular, 7.5, 0.2);
        pg.text(cols[1], y, &r.what, Font::Regular, 7.5, 0.0);
        for k in 0..3 {
            pg.text(cols[2 + k], y, &len_txt(r.size[k], feet), Font::Regular, 7.5, 0.0);
        }
        pg.text(cols[5], y, &r.material, Font::Regular, 7.5, 0.0);
        pg.text(cols[6], y, &r.qty.to_string(), Font::Bold, 7.5, 0.0);
        y -= 12.0;
        i += 1;
    }
    if i < rows.len() {
        pg.text(x, y_bottom, &format!("{} more parts on the next sheet…", rows.len() - i), Font::Regular, 7.5, 0.35);
    } else {
        pg.text(x, y.min(y_bottom + 30.0).max(y_bottom), "Sizes are each part's outside box, as built in Stagecraft 3D.", Font::Regular, 7.0, 0.4);
    }
    i
}

/// Pages for one piece: the drawing sheet, then any cut-list continuation sheets.
fn piece_pages(doc: &mut Doc, sh: &Sheet, info: &PlanInfo) -> Vec<Drawn> {
    let p = &sh.piece;
    let (g, lo, hi) = piece_geometry(p);
    let (sw, sh_, sd) = ((hi.x - lo.x).max(0.01), (hi.y - lo.y).max(0.01), (hi.z - lo.z).max(0.01));
    let c = (lo + hi) * 0.5;
    // Drawing area for the three orthographic views (left), 3D view + cut list on the right.
    let (ax0, ay0, ax1, ay1) = (M + 10.0, M + TB_H + 10.0, 790.0, H - M - 10.0);
    let gap = 62.0;
    let s_max = ((ax1 - ax0 - 2.5 * gap) / (sw + sd)).min((ay1 - ay0 - 2.5 * gap) / (sh_ + sd));
    let n = SCALES.iter().copied().find(|n| PT_PER_M / n <= s_max).unwrap_or(500.0);
    let s = PT_PER_M / n;
    let (fw, fh, sdw, pdh) = (sw * s, sh_ * s, sd * s, sd * s);
    let total_w = fw + gap + sdw;
    let total_h = fh + gap + pdh;
    let fx = ax0 + gap * 0.9 + ((ax1 - ax0 - gap * 0.9) - total_w).max(0.0) * 0.5;
    let fy = ay0 + gap * 0.7 + ((ay1 - ay0 - gap * 0.7) - total_h).max(0.0) * 0.5;
    let (sx, sy) = (fx + fw + gap, fy);
    let (px, py) = (fx, fy + fh + gap);
    let pad = 5.0; // paper points of white round each view
    let px_per_pt = 3.0f32.min(2200.0 / (fw.max(fh).max(sdw) + 2.0 * pad));
    let draw_view = |doc: &mut Doc, pg: &mut Page, eye_dir: V3, bx: f32, by: f32, bw: f32, bh: f32| {
        let (wp, hp) = (bw + 2.0 * pad, bh + 2.0 * pad);
        let (w, h) = (((wp * px_per_pt) as usize).max(8), ((hp * px_per_pt) as usize).max(8));
        let cam = Cam { eye: c + eye_dir * 60.0, target: c, fov: 30.0, ortho: true, ortho_h: hp / s * 0.5 };
        let k = doc.add_image(view_jpeg(&g, &cam, true, w, h));
        pg.image(k, bx - pad, by - pad, wp, hp);
    };
    let mut pg = Page::default();
    draw_view(doc, &mut pg, v3(0.0, 0.0, 1.0), fx, fy, fw, fh);
    draw_view(doc, &mut pg, v3(1.0, 0.0, 0.0), sx, sy, sdw, fh);
    draw_view(doc, &mut pg, v3(0.0, 1.0, 0.0), px, py, fw, pdh);
    let feet = info.feet;
    // View names under each view, dimensions round them.
    let name = |pg: &mut Page, x: f32, y: f32, t: &str| {
        pg.text_mid(x, y, t, Font::Bold, 9.0, 0.0);
    };
    name(&mut pg, fx + fw * 0.5, fy - 44.0, "FRONT ELEVATION (as the audience sees it)");
    name(&mut pg, sx + sdw * 0.5, sy - 44.0, "SIDE ELEVATION (from stage left)");
    name(&mut pg, px + fw * 0.5, py + pdh + 16.0, "PLAN (from above, front at the bottom)");
    dim(&mut pg, (fx, fy - 20.0), (fx + fw, fy - 20.0), &len_txt(sw, feet), false);
    dim(&mut pg, (fx - 20.0, fy), (fx - 20.0, fy + fh), &len_txt(sh_, feet), true);
    dim(&mut pg, (sx, sy - 20.0), (sx + sdw, sy - 20.0), &len_txt(sd, feet), false);
    dim(&mut pg, (px - 20.0, py), (px - 20.0, py + pdh), &len_txt(sd, feet), true);
    if sdw > 50.0 {
        pg.text_mid(sx, sy - 31.0, "front", Font::Regular, 6.5, 0.4);
        pg.text_mid(sx + sdw, sy - 31.0, "back", Font::Regular, 6.5, 0.4);
    }
    // Hidden framing behind flats that face the front, dashed.
    pg.pen(0.45, 0.25);
    pg.dash(3.0, 2.0);
    for f in framing(p) {
        if f.axis != 2 {
            continue;
        }
        let to = |wx: f32, wy: f32| (fx + (wx - lo.x) * s, fy + (wy - lo.y) * s);
        for (a, b) in f.members() {
            let (p0, p1) = (to(a.0, a.1), to(b.0, b.1));
            pg.rect(p0.0, p0.1, p1.0 - p0.0, p1.1 - p0.1);
        }
    }
    pg.dash(0.0, 0.0);
    // Thin centre lines through the plan and front.
    pg.pen(0.3, 0.55);
    pg.dash(6.0, 2.0);
    let cxp = fx + (0.0 - lo.x) * s;
    if (0.0..=sw).contains(&(0.0 - lo.x)) {
        pg.line(cxp, fy - 8.0, cxp, py + pdh + 8.0);
        pg.text_mid(cxp, py + pdh + 27.0, "CL", Font::Regular, 6.5, 0.4);
    }
    pg.dash(0.0, 0.0);
    // 3D view, top right.
    let (ix0, ix1, iy1) = (812.0, W - M - 12.0, H - M - 12.0);
    let iw = ix1 - ix0;
    let ih = 250.0;
    let diag = (hi - lo).len().max(0.1);
    let dir = v3(0.75, 0.62, 1.0).norm();
    let cam = Cam { eye: c + dir * 60.0, target: c, fov: 30.0, ortho: true, ortho_h: diag * 0.55 };
    let k = doc.add_image(view_jpeg(&g, &cam, false, (iw * 2.5) as usize, (ih * 2.5) as usize));
    pg.image(k, ix0, iy1 - ih, iw, ih);
    pg.pen(0.5, 0.6);
    pg.rect(ix0, iy1 - ih, iw, ih);
    pg.text(ix0 + 6.0, iy1 - 12.0, "3D VIEW (not to scale)", Font::Bold, 8.0, 0.2);
    // Facts about the piece.
    let mut y = iy1 - ih - 18.0;
    let fact = |pg: &mut Page, y: &mut f32, k: &str, v: &str| {
        pg.text(ix0, *y, k, Font::Regular, 8.0, 0.35);
        pg.text(ix0 + 90.0, *y, v, Font::Bold, 8.5, 0.0);
        *y -= 13.0;
    };
    let unit = if feet { "" } else { " mm" };
    fact(&mut pg, &mut y, "Overall size", &format!("{} W  ×  {} H  ×  {} D{unit}", len_txt(sw, feet), len_txt(sh_, feet), len_txt(sd, feet)));
    fact(&mut pg, &mut y, "Main finish", &format!("{}  (colour #{:02X}{:02X}{:02X})", p.material.label(), p.color[0], p.color[1], p.color[2]));
    fact(&mut pg, &mut y, "Make", &format!("{}  (used {} time{} in this scene)", sh.qty, sh.qty, if sh.qty == 1 { "" } else { "s" }));
    if !p.category.is_empty() {
        fact(&mut pg, &mut y, "Kind", &p.category);
    }
    // Cut list below the facts.
    let rows = parts_rows(p);
    let mut next = parts_table(&mut pg, &rows, 0, ix0, y - 4.0, iw, M + TB_H + 14.0, feet);
    let sub = format!("{} W × {} H × {} D{unit}  ·  quantity {}", len_txt(sw, feet), len_txt(sh_, feet), len_txt(sd, feet), sh.qty);
    let scale = format!("1 : {n}");
    let title = p.name.clone();
    let mut pages = vec![pg];
    while next < rows.len() {
        let mut pg = Page::default();
        let x0 = M + 20.0;
        let colw = (W - 2.0 * M - 60.0) / 2.0;
        next = parts_table(&mut pg, &rows, next, x0, H - M - 14.0, colw, M + TB_H + 14.0, feet);
        if next < rows.len() {
            next = parts_table(&mut pg, &rows, next, x0 + colw + 20.0, H - M - 14.0, colw, M + TB_H + 14.0, feet);
        }
        pages.push(pg);
    }
    pages
        .into_iter()
        .enumerate()
        .map(|(i, pg)| {
            let t = if i == 0 { title.clone() } else { format!("{title} – parts (continued)") };
            Drawn { page: pg, title: t, sub: sub.clone(), scale: scale.clone() }
        })
        .collect()
}

/// A sheet waiting for its title block (sheet numbers are known only at the end).
struct Drawn {
    page: Page,
    title: String,
    sub: String,
    scale: String,
}

/// The whole PDF for these pieces (one or many).
pub fn plans_pdf(pieces: &[Piece], info: &PlanInfo) -> Vec<u8> {
    let list = sheets(pieces);
    let title = format!("Building plans – {}", info.project);
    let mut doc = Doc::new(W, H, &title);
    let with_cover = list.len() > 1;
    let mut drawn: Vec<Drawn> = Vec::new();
    let mut firsts = Vec::new();
    for sh in &list {
        firsts.push(drawn.len() + 1 + usize::from(with_cover));
        drawn.extend(piece_pages(&mut doc, sh, info));
    }
    let total = drawn.len() + usize::from(with_cover);
    for (i, mut d) in drawn.into_iter().enumerate() {
        frame_and_title(&mut d.page, info, &d.title, &d.sub, &d.scale, i + 1 + usize::from(with_cover), total);
        doc.pages.push(d.page);
    }
    if with_cover {
        let mut pg = Page::default();
        pg.text(M + 30.0, H - M - 50.0, "Building plans", Font::Bold, 28.0, 0.0);
        pg.text(M + 30.0, H - M - 74.0, &format!("{}  ·  {}  ·  {}", info.project, info.venue, info.scene), Font::Regular, 12.0, 0.2);
        let mut y = H - M - 112.0;
        pg.fill_rect(M + 27.0, y - 4.0, 700.0, 14.0, [0.88, 0.88, 0.86]);
        for (x, t) in [(M + 30.0, "Sheet"), (M + 80.0, "Set piece"), (M + 420.0, "Overall size (W × H × D)"), (M + 640.0, "Qty")] {
            pg.text(x, y, t, Font::Bold, 9.0, 0.0);
        }
        y -= 17.0;
        for (i, sh) in list.iter().enumerate() {
            if y < M + TB_H + 20.0 {
                break;
            }
            let (_, lo, hi) = piece_geometry(&sh.piece);
            let d = hi - lo;
            pg.text(M + 30.0, y, &firsts[i].to_string(), Font::Regular, 9.0, 0.0);
            pg.text(M + 80.0, y, &sh.piece.name, Font::Bold, 9.0, 0.0);
            pg.text(M + 420.0, y, &format!("{} × {} × {}", len_txt(d.x, info.feet), len_txt(d.y, info.feet), len_txt(d.z, info.feet)), Font::Regular, 9.0, 0.0);
            pg.text(M + 640.0, y, &sh.qty.to_string(), Font::Regular, 9.0, 0.0);
            y -= 14.0;
        }
        pg.text(M + 30.0, M + TB_H + 22.0, "Each sheet shows the piece's plan, front and side to a standard scale, its overall sizes and a list of the parts it is built from.", Font::Regular, 8.5, 0.35);
        frame_and_title(&mut pg, info, "Contents", &format!("{} set pieces to build", list.len()), "–", 1, total);
        doc.pages.insert(0, pg);
    }
    if doc.pages.is_empty() {
        let mut pg = Page::default();
        pg.text(M + 30.0, H * 0.5, "There are no set pieces to draw in this scene.", Font::Bold, 16.0, 0.0);
        frame_and_title(&mut pg, info, "No set pieces", "", "–", 1, 1);
        doc.pages.push(pg);
    }
    doc.bytes()
}

impl crate::app::App {
    fn plan_info(&self) -> PlanInfo {
        let pr = &self.project;
        PlanInfo {
            project: pr.name.clone(),
            venue: pr.venue.name.clone(),
            scene: pr.scenes.get(pr.current).map(|s| s.name.clone()).unwrap_or_default(),
            company: self.prefs.company.clone(),
            feet: self.feet,
        }
    }

    /// Building plans as a PDF: one piece (`Some(index)`) or every piece in this scene.
    pub fn export_plans(&mut self, only: Option<usize>, now: f64) {
        let pieces: Vec<Piece> = match only {
            Some(i) => self.state().pieces.get(i).cloned().into_iter().collect(),
            None => self.state().pieces.clone(),
        };
        let stem = match only {
            Some(_) => pieces.first().map(|p| p.name.clone()).unwrap_or_default(),
            None => format!("{} - {}", self.project.name, self.plan_info().scene),
        };
        let file = format!("{} building plans.pdf", stem.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "-"));
        let Some(path) = rfd::FileDialog::new().add_filter("PDF drawing", &["pdf"]).set_file_name(file).save_file() else { return };
        let bytes = plans_pdf(&pieces, &self.plan_info());
        match std::fs::write(&path, bytes) {
            Ok(_) => self.notify(format!("Building plans saved: {}", path.display()), now),
            Err(e) => self.notify(format!("Could not save the building plans: {e}"), now),
        }
    }

    /// For test runs: write the plans without asking where.
    pub fn write_plans_to(&self, only: Option<usize>, path: &str) {
        let pieces: Vec<Piece> = match only {
            Some(i) => self.state().pieces.get(i).cloned().into_iter().collect(),
            None => self.state().pieces.clone(),
        };
        if let Err(e) = std::fs::write(path, plans_pdf(&pieces, &self.plan_info())) {
            eprintln!("Could not write plans: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_for_the_sample_scene_make_a_pdf() {
        let v = crate::venues::presets().into_iter().next().expect("a venue");
        let pr = crate::sample::sample_project(v);
        let pieces = pr.scenes[0].state.pieces.clone();
        let info = PlanInfo { project: "Test".into(), venue: "Venue".into(), scene: "Scene".into(), company: String::new(), feet: false };
        let pdf = plans_pdf(&pieces, &info);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        let txt = String::from_utf8_lossy(&pdf);
        assert!(txt.contains("PARTS / CUT LIST"));
        // A wall gets framing suggestions.
        let wall = pieces.iter().find(|p| p.name.contains("wall")).expect("a wall");
        assert!(parts_rows(wall).iter().any(|r| r.section == 1));
        // Feet and inches work too.
        let pdf = plans_pdf(&pieces[..1], &PlanInfo { feet: true, ..info });
        assert!(pdf.len() > 1000);
    }
}
