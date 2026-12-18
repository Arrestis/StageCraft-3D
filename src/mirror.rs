// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Mirroring any piece (left to right, front to back, upside down) and turning it left or right
//! by a step, from the Inspector, the quick buttons in the 3D view and the keyboard.

use crate::app::App;
use crate::model::Piece;
use egui::{Color32, RichText, Ui};
use stagecraft_objectgen as gen;

/// Which way round a mirror goes.
pub const AXES: [(&str, &str, &str); 3] = [
    ("⇋ Mirror left / right", "Mirror X: swaps its left and right. Stairs turn the other way, hinges change sides.", "x"),
    ("⇅ Flip upside down", "Mirror Y: turns it upside down, still standing on the floor.", "y"),
    ("⇵ Mirror front / back", "Mirror Z: swaps its front and back.", "z"),
];

/// Is this piece mirrored on this axis (0 = x, 1 = y, 2 = z), as the person sees it?
pub fn is_mirrored(p: &Piece, axis: usize) -> bool {
    match (&p.recipe, axis) {
        (Some(r), 0 | 2) => r.mirror[axis] ^ p.mirror[axis],
        _ => p.mirror[axis],
    }
}

/// Stairs made from words that turn: mirroring them left to right turns them the other way.
fn turning_stairs(r: &gen::Recipe) -> bool {
    r.units.len() == 1 && r.units[0].has_turn()
}

/// Mirror a piece. Pieces made from words are rebuilt mirrored (so stairs turn the other way and
/// doors swing from the other side); anything else is drawn mirrored.
pub fn mirror(p: &mut Piece, axis: usize) {
    match p.recipe.clone() {
        Some(mut r) if axis != 1 => {
            if axis == 0 && turning_stairs(&r) {
                let u = &mut r.units[0];
                u.turn_left = !u.turn_left;
                u.rail_side = match u.rail_side {
                    gen::RailSide::Left => gen::RailSide::Right,
                    gen::RailSide::Right => gen::RailSide::Left,
                    s => s,
                };
            } else {
                r.mirror[axis] = !r.mirror[axis];
            }
            r.fit();
            let keep = p.mirror;
            crate::textobj::apply_recipe(p, r);
            p.mirror = [keep[0], p.mirror[1], keep[2]];
        }
        _ => {
            p.mirror[axis] = !p.mirror[axis];
            if let (Some(r), 1) = (p.recipe.as_mut(), axis) {
                r.mirror[1] = p.mirror[1];
            }
        }
    }
}

/// Wrap an angle into -180..180.
fn wrap(a: f32) -> f32 {
    let mut a = a % 360.0;
    if a > 180.0 {
        a -= 360.0;
    } else if a < -180.0 {
        a += 360.0;
    }
    a
}

/// Turn a piece: + = left (anticlockwise seen from above), - = right (clockwise).
pub fn turn(p: &mut Piece, by: f32) {
    p.rot = wrap(p.rot + by);
}

/// The right-click menu of a set piece: mirror it, turn it, open or close it.
pub fn piece_menu(ui: &mut Ui, p: &mut Piece, step: f32) {
    ui.label(RichText::new(&p.name).strong());
    if p.locked {
        ui.label(RichText::new("🔒 Locked: unlock it in the Inspector to change it").size(11.0).color(Color32::from_gray(160)));
        return;
    }
    ui.separator();
    for (k, (label, tip, _)) in AXES.iter().enumerate() {
        let on = is_mirrored(p, k);
        let text = if on { format!("{label}  ✔") } else { label.to_string() };
        if ui.button(text).on_hover_text(*tip).clicked() {
            mirror(p, k);
            ui.close();
        }
    }
    if p.mirror.iter().any(|m| *m) || p.recipe.as_ref().map(|r| r.mirror.iter().any(|m| *m)).unwrap_or(false) {
        if ui.button("↺ Not mirrored").on_hover_text("Undo every mirror on this piece").clicked() {
            for k in 0..3 {
                if is_mirrored(p, k) && !(k == 0 && p.recipe.as_ref().map(turning_stairs).unwrap_or(false)) {
                    mirror(p, k);
                }
            }
            ui.close();
        }
    }
    ui.separator();
    if ui.button(format!("⟲ Rotate left {step:.0}°")).clicked() {
        turn(p, step);
        ui.close();
    }
    if ui.button(format!("⟳ Rotate right {step:.0}°")).clicked() {
        turn(p, -step);
        ui.close();
    }
    if crate::library::has_moving_parts(p) {
        ui.separator();
        let txt = if crate::library::is_open(p) { "🚪 Close doors / flats" } else { "🚪 Open doors / flats" };
        if ui.button(txt).clicked() {
            crate::library::toggle_open(p);
            ui.close();
        }
    }
}

impl App {
    /// Rotate Left / Right buttons with the step, and the three mirror buttons.
    pub fn turn_and_mirror_ui(&mut self, ui: &mut Ui, idx: usize) {
        let mut step = self.rot_step;
        let mut act: Option<(bool, f32)> = None;
        let mut mir: Option<usize> = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button("⟲ Rotate left (CCW)").on_hover_text("Turn it anticlockwise, seen from above").clicked() {
                act = Some((true, step));
            }
            if ui.button("⟳ Rotate right (CW)").on_hover_text("Turn it clockwise, seen from above").clicked() {
                act = Some((false, step));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Step").color(Color32::from_gray(170)));
            for v in [1.0f32, 5.0, 15.0, 45.0, 90.0] {
                if ui.selectable_label((step - v).abs() < 0.01, format!("{v:.0}°")).clicked() {
                    step = v;
                }
            }
            ui.add(egui::DragValue::new(&mut step).range(0.5..=180.0).speed(0.5).suffix("°").fixed_decimals(1)).on_hover_text("Any step you like");
        });
        ui.label(RichText::new("Or drag the yellow ring round its foot, or hold Alt and drag it left or right (Shift snaps).").size(11.0).color(Color32::from_gray(150)));
        ui.add_space(2.0);
        ui.label(RichText::new("Mirror").strong());
        ui.horizontal_wrapped(|ui| {
            for (k, (label, tip, _)) in AXES.iter().enumerate() {
                let on = self.state().pieces.get(idx).map(|p| is_mirrored(p, k)).unwrap_or(false);
                if ui.selectable_label(on, *label).on_hover_text(*tip).clicked() {
                    mir = Some(k);
                }
            }
        });
        self.rot_step = step;
        if let Some(p) = self.state_mut().pieces.get_mut(idx) {
            if let Some((left, by)) = act {
                turn(p, if left { by } else { -by });
            }
            if let Some(k) = mir {
                mirror(p, k);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(words: &str) -> Piece {
        let r = gen::parse(words, &gen::ParseOptions::default()).unwrap().recipe;
        crate::library::make_piece(&crate::textobj::item(&r), 1, [0.0; 3])
    }

    #[test]
    fn mirroring_curved_stairs_turns_them_the_other_way_and_keeps_their_steps() {
        let mut p = piece("curved stairs 2m tall step height 16cm curving right with banisters on the right");
        let before = p.recipe.clone().unwrap().units[0].clone();
        mirror(&mut p, 0);
        let u = &p.recipe.as_ref().unwrap().units[0];
        assert!(u.turn_left && u.rail_side == gen::RailSide::Left);
        assert_eq!((u.treads, u.riser, u.w, u.arc), (before.treads, before.riser, before.w, before.arc));
        assert!(!p.mirror[0], "rebuilt, not drawn mirrored");
        assert!(is_mirrored(&p, 0) == false);
        mirror(&mut p, 0);
        assert!(!p.recipe.as_ref().unwrap().units[0].turn_left);
    }

    #[test]
    fn anything_can_be_mirrored_and_it_is_saved() {
        let it = crate::library::presets().into_iter().find(|x| x.name.starts_with("Armchair")).unwrap();
        let mut p = crate::library::make_piece(&it, 1, [0.0; 3]);
        for k in 0..3 {
            mirror(&mut p, k);
            assert!(is_mirrored(&p, k));
        }
        let back: Piece = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.mirror, [true; 3]);
        // Drawn mirrored: an odd number of flips, faces wound the other way, nothing culled.
        let mut g = crate::raster::Geo::default();
        crate::scene::piece_geo(&mut g, &p, crate::math::V3::ZERO, 0.0, crate::scene::OBJ_PIECE, false);
        assert!(!g.tris.is_empty() && g.tris.iter().all(|t| !t.cull));
        let lo = g.tris.iter().flat_map(|t| t.p).map(|v| v.y).fold(f32::MAX, f32::min);
        assert!(lo.abs() < 0.02, "upside down, still on the floor: {lo}");
        // A door from words is rebuilt mirrored: its hinge changes side.
        let mut d = piece("a wall 3m x 2.4m with a door on the left");
        let side = |p: &Piece| p.parts.iter().find_map(|q| q.hinge.as_ref().map(|h| h.side)).unwrap();
        let s0 = side(&d);
        mirror(&mut d, 0);
        assert_eq!(side(&d), -s0);
        assert!(is_mirrored(&d, 0) && d.recipe.as_ref().unwrap().mirror[0]);
    }

    #[test]
    fn turning_left_and_right() {
        let mut p = piece("a box 1m x 1m x 1m");
        turn(&mut p, 15.0);
        assert_eq!(p.rot, 15.0);
        turn(&mut p, -45.0);
        assert_eq!(p.rot, -30.0);
        turn(&mut p, 200.0);
        assert_eq!(p.rot, 170.0);
    }
}
