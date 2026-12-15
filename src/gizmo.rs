// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The drag handles round the selected set piece: arrows to move it, squares to push and pull
//! its sides and top, and a ring handle to turn it.

use crate::app::*;
use crate::math::*;
use crate::model::*;
use crate::raster::CamMats;
use crate::scene::*;
use crate::textobj;
use egui::{Color32, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Handle {
    MoveX,
    MoveY,
    MoveZ,
    Turn,
    /// Push or pull a face: 0 = width, 1 = height, 2 = depth, and which end.
    Size(usize, f32),
}

impl Handle {
    fn color(self) -> Color32 {
        match self {
            Handle::MoveX => Color32::from_rgb(235, 92, 80),
            Handle::MoveY => Color32::from_rgb(110, 205, 100),
            Handle::MoveZ => Color32::from_rgb(90, 150, 245),
            Handle::Turn => Color32::from_rgb(245, 205, 80),
            Handle::Size(..) => Color32::WHITE,
        }
    }
    fn tip(self) -> &'static str {
        match self {
            Handle::MoveX => "Move across the stage",
            Handle::MoveY => "Raise or lower",
            Handle::MoveZ => "Move up or downstage",
            Handle::Turn => "Drag round to turn it left or right (Shift snaps)",
            Handle::Size(1, _) => "Push or pull the top",
            Handle::Size(0, _) => "Push or pull this side",
            Handle::Size(..) => "Push or pull this side (front to back)",
        }
    }
}

/// A handle on screen: where it is, where its stalk starts and how many pixels one metre is
/// in its direction.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub handle: Handle,
    pub at: Pos2,
    from: Pos2,
    dir: Vec2,
}

/// A handle being dragged.
pub struct Grab {
    pub idx: usize,
    handle: Handle,
    start: Piece,
    base: V3,
    from: Pos2,
    dir: Vec2,
    turn0: f32,
}

/// Where the 3D view is on screen.
#[derive(Clone, Copy)]
pub struct Port {
    pub rect: Rect,
    /// Picture pixels per screen point.
    pub scale: f32,
    pub w: f32,
    pub h: f32,
}

impl Port {
    fn project(&self, cm: &CamMats, p: V3) -> Option<Pos2> {
        cm.project(p, self.w, self.h).filter(|q| q.2 < 1.0).map(|(x, y, _)| Pos2::new(self.rect.min.x + x / self.scale, self.rect.min.y + y / self.scale))
    }
    /// Where the mouse points on a level plane.
    fn floor(&self, cm: &CamMats, p: Pos2, y: f32) -> Option<V3> {
        let (o, d) = cm.ray((p.x - self.rect.min.x) * self.scale, (p.y - self.rect.min.y) * self.scale, self.w, self.h);
        let t = (y - o.y) / d.y;
        (d.y.abs() > 1e-5 && t > 0.0).then(|| o + d * t)
    }
}

impl App {
    /// The selected piece, if it can be handled (not locked, hinged to another or in Show Mode).
    fn handled(&self) -> Option<usize> {
        let idx = (self.sel & !OBJ_MASK) as usize;
        if !self.show_handles || self.show_rt.show_mode || self.sel & OBJ_MASK != OBJ_PIECE {
            return None;
        }
        self.state().pieces.get(idx).filter(|p| !p.locked && p.visible && p.hinged_to.is_none()).map(|_| idx)
    }

    /// The handles of the selected piece, where they are on screen now.
    pub fn handle_spots(&self, cm: &CamMats, port: &Port) -> Vec<Spot> {
        let Some(idx) = self.handled() else { return Vec::new() };
        let p = &self.state().pieces[idx];
        let (base, rot) = piece_world(p, &self.project.venue, &self.disp, &self.state().battens);
        let [w, h, d] = p.size;
        let ex = v3(1.0, 0.0, 0.0).rot_y(rot);
        let ez = v3(0.0, 0.0, 1.0).rot_y(rot);
        let up = v3(0.0, 1.0, 0.0);
        let mid = base + up * (h * 0.5);
        let reach = |e: V3| (ex.dot(e) * w * 0.5).abs() + (ez.dot(e) * d * 0.5).abs();
        let (wx, wz) = (v3(1.0, 0.0, 0.0), v3(0.0, 0.0, 1.0));
        let mut v = Vec::new();
        let mut add = |handle: Handle, from: V3, at: V3, dir: V3| {
            let (Some(a), Some(b)) = (port.project(cm, from), port.project(cm, at)) else { return };
            let Some(c) = port.project(cm, at + dir * 0.1) else { return };
            let dir = (c - b) * 10.0;
            // Pointing straight at the camera: there is nothing to drag along.
            if handle != Handle::Turn && dir.length() < 9.0 {
                return;
            }
            v.push(Spot { handle, at: b, from: a, dir });
        };
        let flown = p.flown_on.is_some();
        for s in [1.0f32, -1.0] {
            for (axis, e, half) in [(0, ex * s, w * 0.5), (2, ez * s, d * 0.5)] {
                let at = mid + e * half;
                // Only the faces you can see.
                let to_eye = if cm.ortho { -cm.forward } else { cm.eye - at };
                if cm.forward.y.abs() > 0.99 || e.dot(to_eye) > 0.0 {
                    add(Handle::Size(axis, s), mid, at, e);
                }
            }
        }
        if !flown {
            add(Handle::Size(1, 1.0), mid, base + up * h, up);
            add(Handle::MoveY, base + up * h, base + up * (h + 0.55), up);
            add(Handle::MoveZ, base, base + wz * (reach(wz) + 0.55), wz);
        }
        add(Handle::MoveX, base, base + wx * (reach(wx) + 0.55), wx);
        add(Handle::Turn, base, base + ex * (w * 0.5 + 0.35) + ez * (d * 0.5 + 0.35), ex);
        v
    }

    /// The turning ring round the selected piece's foot, on screen.
    pub fn turn_ring(&self, cm: &CamMats, port: &Port) -> Vec<Pos2> {
        let Some(idx) = self.handled() else { return Vec::new() };
        let p = &self.state().pieces[idx];
        let (base, rot) = piece_world(p, &self.project.venue, &self.disp, &self.state().battens);
        let [w, _, d] = p.size;
        let ex = v3(1.0, 0.0, 0.0).rot_y(rot);
        let ez = v3(0.0, 0.0, 1.0).rot_y(rot);
        let r = (ex * (w * 0.5 + 0.35) + ez * (d * 0.5 + 0.35)).len();
        (0..=64)
            .filter_map(|i| {
                let a = i as f32 / 64.0 * std::f32::consts::TAU;
                port.project(cm, base + v3(a.cos() * r, 0.02, a.sin() * r))
            })
            .collect()
    }

    /// Start dragging the handle under the mouse, if there is one.
    pub fn grab_handle(&self, cm: &CamMats, port: &Port, pos: Pos2) -> Option<Grab> {
        let idx = self.handled()?;
        let spots = self.handle_spots(cm, port);
        let near_ring = |pos: Pos2| {
            let ring = self.turn_ring(cm, port);
            ring.windows(2).any(|w| {
                let (a, b) = (w[0], w[1]);
                let ab = b - a;
                let t = ((pos - a).dot(ab) / ab.length_sq().max(1e-3)).clamp(0.0, 1.0);
                (a + ab * t).distance(pos) < 6.0
            })
        };
        let spot = spots
            .iter()
            .filter(|s| s.at.distance(pos) < 11.0)
            .min_by(|a, b| a.at.distance(pos).total_cmp(&b.at.distance(pos)))
            .cloned()
            // Anywhere on the ring turns it too.
            .or_else(|| spots.iter().find(|s| s.handle == Handle::Turn && near_ring(pos)).cloned())?;
        let start = self.state().pieces[idx].clone();
        let (base, _) = piece_world(&start, &self.project.venue, &self.disp, &self.state().battens);
        let turn0 = port.floor(cm, pos, base.y).map(|h| (h - base).x.atan2((h - base).z)).unwrap_or(0.0);
        Some(Grab { idx, handle: spot.handle, start, base, from: pos, dir: spot.dir, turn0 })
    }

    pub fn drag_handle(&mut self, g: &Grab, cm: &CamMats, port: &Port, pos: Pos2) {
        if g.idx >= self.state().pieces.len() {
            return;
        }
        let step = |x: f32, s: f32, on: bool| if on { (x / s).round() * s } else { x };
        let (snap, grid) = (self.snap, self.snap_step);
        // Metres dragged along the handle's own direction.
        let by = (pos - g.from).dot(g.dir) / g.dir.length_sq().max(1.0);
        match g.handle {
            Handle::MoveX | Handle::MoveZ => {
                let mut t = g.base;
                if g.handle == Handle::MoveX {
                    t.x = step(t.x + by, grid, snap);
                } else {
                    t.z = step(t.z + by, grid, snap);
                }
                if g.start.flown_on.is_some() {
                    self.state_mut().pieces[g.idx].pos[0] = t.x;
                } else {
                    self.set_piece_world_xz(g.idx, t.x, t.z);
                }
            }
            Handle::MoveY => self.state_mut().pieces[g.idx].pos[1] = step(g.start.pos[1] + by, (grid * 0.2).max(0.01), snap).max(-3.0),
            Handle::Turn => {
                let Some(h) = port.floor(cm, pos, g.base.y) else { return };
                let a = (h - g.base).x.atan2((h - g.base).z);
                // Shift (or Snap) turns in steps.
                let shift = self.held_shift;
                self.state_mut().pieces[g.idx].rot = step(deg_wrap(g.start.rot + (a - g.turn0).to_degrees()), self.rot_step, snap || shift);
            }
            Handle::Size(axis, sign) => {
                let want = step(g.start.size[axis] + by, 0.05, snap).max(0.03);
                let p = textobj::push_pull(&g.start, axis, sign, want - g.start.size[axis]);
                self.state_mut().pieces[g.idx] = p;
            }
        }
    }

    /// Draw the handles over the 3D view, with a tip by the mouse.
    pub fn paint_handles(&self, painter: &egui::Painter, cm: &CamMats, port: &Port, mouse: Option<Pos2>, grab: Option<&Grab>) {
        let spots = self.handle_spots(cm, port);
        let hot = match grab {
            Some(g) => Some(g.handle),
            None => mouse.and_then(|m| spots.iter().filter(|s| s.at.distance(m) < 11.0).min_by(|a, b| a.at.distance(m).total_cmp(&b.at.distance(m))).map(|s| s.handle)),
        };
        // The turning ring.
        let ring = self.turn_ring(cm, port);
        if ring.len() > 2 {
            let on = hot == Some(Handle::Turn);
            let c = if on { Color32::from_rgb(255, 180, 60) } else { Handle::Turn.color().gamma_multiply(0.75) };
            painter.add(egui::Shape::line(ring.clone(), Stroke::new(if on { 3.0 } else { 1.8 }, c)));
        }
        for s in &spots {
            let on = hot == Some(s.handle);
            let c = if on { Color32::from_rgb(255, 180, 60) } else { s.handle.color() };
            let shade = Stroke::new(1.5, Color32::from_black_alpha(190));
            match s.handle {
                Handle::Size(..) => {
                    let r = Rect::from_center_size(s.at, Vec2::splat(if on { 12.0 } else { 9.0 }));
                    painter.rect_filled(r, 2.0, c);
                    painter.rect_stroke(r, 2.0, shade, egui::StrokeKind::Outside);
                }
                Handle::Turn => {
                    painter.line_segment([s.from, s.at], Stroke::new(1.0, c.gamma_multiply(0.5)));
                    painter.circle_filled(s.at, if on { 8.0 } else { 6.5 }, c);
                    painter.circle_stroke(s.at, if on { 8.0 } else { 6.5 }, shade);
                    painter.circle_filled(s.at, 2.5, Color32::from_black_alpha(190));
                }
                _ => {
                    painter.line_segment([s.from, s.at], Stroke::new(if on { 3.0 } else { 2.0 }, c));
                    let d = if s.dir.length() > 0.1 { s.dir.normalized() } else { Vec2::new(1.0, 0.0) };
                    let n = Vec2::new(-d.y, d.x);
                    let k = if on { 1.3 } else { 1.0 };
                    painter.add(egui::Shape::convex_polygon(vec![s.at + d * (9.0 * k), s.at + n * (6.0 * k) - d * 3.0, s.at - n * (6.0 * k) - d * 3.0], c, shade));
                }
            }
        }
        let (Some(h), Some(m)) = (hot, mouse) else { return };
        let mut tip = h.tip().to_string();
        if let Some(p) = grab.and_then(|g| self.state().pieces.get(g.idx)) {
            let f = |x: f32| fmt_len(x, self.feet);
            tip = match h {
                Handle::Size(0, _) => format!("{} wide", f(p.size[0])),
                Handle::Size(1, _) => format!("{} high", f(p.size[1])),
                Handle::Size(..) => format!("{} deep", f(p.size[2])),
                Handle::Turn => {
                    let by = deg_wrap(p.rot - grab.map(|g| g.start.rot).unwrap_or(p.rot));
                    format!("{:.0}°  ({:.0}° {})", p.rot, by.abs(), if by >= 0.0 { "left" } else { "right" })
                }
                Handle::MoveY => format!("{} off the floor", f(p.pos[1])),
                Handle::MoveX => format!("{} across", f(p.pos[0])),
                Handle::MoveZ => format!("{} upstage", f(-p.pos[2])),
            };
        }
        let g = painter.layout_no_wrap(tip, egui::FontId::proportional(13.0), Color32::WHITE);
        let r = Rect::from_min_size(m + Vec2::new(14.0, -26.0), g.size() + Vec2::new(12.0, 6.0));
        painter.rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(14, 16, 22, 230));
        painter.galley(r.min + Vec2::new(6.0, 3.0), g, Color32::WHITE);
    }
}
