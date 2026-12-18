// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The extra windows, all fed by the one show engine in this process:
//! - **Live Stage**: the stage as the show has it right now (live lighting, stage moves and
//!   scene changes from cues), with its own camera, for a second screen or projector.
//!   F11 or F = fullscreen, B = borderless, I = cue info, Space = GO, Esc = leave fullscreen.
//! - **Show Player**: the four-zone operator screen popped out into its own window, so the
//!   show can run on its own monitor beside (or without) the 3D set editor. Closing it docks
//!   it back into the main window; the engine never stops while it moves.

use crate::app::*;
use crate::raster::{self, Frame};
use crate::scene::{self, BuildOpts};
use egui::{Color32, Pos2, Rect, RichText, Vec2};

/// A stage view with its own camera and picture.
pub struct LiveStage {
    pub open: bool,
    pub fullscreen: bool,
    pub borderless: bool,
    pub preset: CamPreset,
    pub show_info: bool,
    pub beams: bool,
    pub fb: Frame,
    pub tex: Option<egui::TextureHandle>,
}

impl Default for LiveStage {
    fn default() -> Self {
        LiveStage { open: false, fullscreen: false, borderless: false, preset: CamPreset::Director, show_info: false, beams: true, fb: Frame::new(), tex: None }
    }
}

/// What a window shows about the running show (the masthead, Live Stage info and the Show
/// Player all read it from the same engine).
pub struct ShowSnapshot {
    pub standby: Option<String>,
    pub running: Vec<(String, f32)>,
}

pub fn snapshot(ws: &stagecraft_showcontrol::Workspace, e: &stagecraft_showcontrol::Engine, list: usize) -> ShowSnapshot {
    ShowSnapshot {
        standby: e.playhead(list).and_then(|id| ws.find(id)).map(|c| c.label()),
        running: e.active().iter().filter_map(|i| ws.find(i.cue).map(|c| (c.label(), i.progress()))).collect(),
    }
}

impl App {
    /// The camera a preset gives for this aspect ratio (without moving the main view).
    fn orbit_for(&mut self, p: CamPreset, aspect: f32) -> Orbit {
        let (o, cp, goal) = (self.orbit, self.cam_preset, self.orbit_goal);
        self.apply_cam_preset(p, false, aspect);
        let r = self.orbit;
        self.orbit = o;
        self.cam_preset = cp;
        self.orbit_goal = goal;
        r
    }

    /// Draw the live stage into `rect` with one of the extra views (Live Stage or Show Player).
    pub fn paint_view(&mut self, ui: &mut egui::Ui, rect: Rect, player: bool) {
        let mut view = std::mem::take(if player { &mut self.show_rt.player_view } else { &mut self.show_rt.live });
        let ppp = ui.ctx().pixels_per_point();
        let scale = ppp * self.render_scale.min(if player { 0.7 } else { 0.85 });
        let (w, h) = (((rect.width() * scale) as usize).max(16), ((rect.height() * scale) as usize).max(16));
        let orbit = self.orbit_for(view.preset, rect.width() / rect.height().max(1.0));
        let opts = BuildOpts { show_beams: view.beams, plan_view: orbit.ortho, work_mode: false, show_sightlines: false, show_labels: false, show_rigging: true, selected: 0, draft: None, feet: self.feet, show_pyro_zones: false };
        let shown = self.shown_project();
        let pr = shown.as_ref().unwrap_or(&self.project);
        let house = pr.scenes[pr.current.min(pr.scenes.len() - 1)].state.house_lights;
        let (geo, _) = scene::build(pr, &self.disp, &opts);
        let settings = raster::Settings { work_mode: false, grid: false, grid_step: 1.0, selected: 0, flagged: Vec::new(), house_lights: house, show_beams: view.beams, outlines: false, haze: self.haze_level(), plan: orbit.ortho };
        raster::render(&geo, &orbit.cam(), &settings, w, h, &mut view.fb);
        let img = egui::ColorImage { size: [view.fb.w, view.fb.h], source_size: Vec2::new(view.fb.w as f32, view.fb.h as f32), pixels: view.fb.color.clone() };
        match &mut view.tex {
            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
            None => view.tex = Some(ui.ctx().load_texture(if player { "player_stage" } else { "live_stage" }, img, egui::TextureOptions::LINEAR)),
        }
        let painter = ui.painter_at(rect);
        if let Some(t) = &view.tex {
            painter.image(t.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        if view.show_info {
            let s = snapshot(&self.project.workspace, &self.show_rt.engine, self.show_rt.active_list);
            let running: Vec<String> = s.running.iter().take(6).map(|(n, p)| format!("▶ {n}  {:.0}%", p * 100.0)).collect();
            let txt = format!("Standby: {}\n{}", s.standby.unwrap_or("—".into()), running.join("\n"));
            let g = painter.layout_no_wrap(txt, egui::FontId::proportional(16.0), Color32::WHITE);
            let r = Rect::from_min_size(rect.min + Vec2::new(16.0, 16.0), g.size() + Vec2::new(20.0, 14.0));
            painter.rect_filled(r, 8.0, Color32::from_rgba_unmultiplied(0, 0, 0, 170));
            painter.galley(r.min + Vec2::new(10.0, 7.0), g, Color32::WHITE);
        }
        if player {
            // Camera choice for the player's stage preview.
            let bar = Rect::from_min_size(rect.min + Vec2::new(6.0, 6.0), Vec2::new(rect.width() - 12.0, 26.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
            for p in [CamPreset::Director, CamPreset::Overview, CamPreset::TopDown] {
                if child.selectable_label(view.preset == p, RichText::new(p.label()).size(12.0).color(Color32::WHITE)).clicked() {
                    view.preset = p;
                }
            }
        }
        if player {
            self.show_rt.player_view = view;
        } else {
            self.show_rt.live = view;
        }
    }

    pub fn live_stage_window(&mut self, ctx: &egui::Context) {
        if !self.show_rt.live.open {
            return;
        }
        let id = egui::ViewportId::from_hash_of("stagecraft_live_stage");
        let builder = egui::ViewportBuilder::default().with_title("Stagecraft 3D – Live Stage").with_inner_size([1280.0, 720.0]).with_min_inner_size([320.0, 180.0]);
        let builder = if let Some(icon) = self.icon_data.clone() { builder.with_icon(icon) } else { builder };
        ctx.show_viewport_immediate(id, builder, |ui, _class| self.live_stage_ui(ui));
    }

    fn live_stage_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.show_rt.live.open = false;
        }
        let (fs, bl, info, go, esc) = ctx.input(|i| (i.key_pressed(egui::Key::F11) || i.key_pressed(egui::Key::F), i.key_pressed(egui::Key::B), i.key_pressed(egui::Key::I), i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::Escape)));
        if fs {
            self.set_live_fullscreen(&ctx, !self.show_rt.live.fullscreen);
        }
        if esc && self.show_rt.live.fullscreen {
            self.set_live_fullscreen(&ctx, false);
        }
        if bl {
            self.show_rt.live.borderless = !self.show_rt.live.borderless;
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.show_rt.live.borderless));
        }
        if info {
            self.show_rt.live.show_info = !self.show_rt.live.show_info;
        }
        if go {
            self.go();
        }
        if self.back_key_pressed(&ctx, true) {
            let now = ctx.input(|i| i.time);
            self.lighting_back(now);
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::BLACK)).show(ui, |ui| {
            let rect = ui.max_rect();
            self.paint_view(ui, rect, false);
            // Controls appear when the mouse is near the top edge.
            let hover_top = ui.input(|i| i.pointer.hover_pos()).map(|p| p.y < rect.min.y + 60.0 && rect.contains(p)).unwrap_or(false);
            if hover_top {
                let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 40.0));
                ui.painter().rect_filled(bar, 0.0, Color32::from_rgba_unmultiplied(10, 12, 18, 210));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink(6.0)).layout(egui::Layout::left_to_right(egui::Align::Center)));
                for p in [CamPreset::Director, CamPreset::Overview, CamPreset::TopDown, CamPreset::WingSL, CamPreset::WingSR] {
                    if child.selectable_label(self.show_rt.live.preset == p, RichText::new(p.label()).color(Color32::WHITE)).clicked() {
                        self.show_rt.live.preset = p;
                    }
                }
                child.separator();
                child.toggle_value(&mut self.show_rt.live.beams, "🔦 Beams");
                child.toggle_value(&mut self.show_rt.live.show_info, "ℹ Cue info (I)");
                let fs_now = self.show_rt.live.fullscreen;
                if child.button(if fs_now { "🗗 Window (Esc)" } else { "⛶ Fullscreen (F11)" }).clicked() {
                    self.set_live_fullscreen(&ctx, !fs_now);
                }
                let mut b = self.show_rt.live.borderless;
                if child.toggle_value(&mut b, "▭ Borderless (B)").changed() {
                    self.show_rt.live.borderless = b;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!b));
                }
                if child.button("✖ Close").clicked() {
                    self.show_rt.live.open = false;
                }
            }
        });
    }

    fn set_live_fullscreen(&mut self, ctx: &egui::Context, on: bool) {
        self.show_rt.live.fullscreen = on;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    /// The detached Show Player window.
    pub fn show_player_window(&mut self, ctx: &egui::Context, now: f64) {
        if !self.show_rt.player_detached {
            return;
        }
        let id = egui::ViewportId::from_hash_of("stagecraft_show_player");
        let builder = egui::ViewportBuilder::default().with_title("Stagecraft 3D – Show Player").with_inner_size([1400.0, 860.0]).with_min_inner_size([900.0, 560.0]);
        let builder = if let Some(icon) = self.icon_data.clone() { builder.with_icon(icon) } else { builder };
        ctx.show_viewport_immediate(id, builder, |ui, _class| {
            if ui.input(|i| i.viewport().close_requested()) {
                // Closing the player docks it back into the main window (the show carries on).
                self.dock_player();
            }
            // Space, P and Esc work in the player window too.
            self.player_keys(ui.ctx(), now);
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| self.operator_ui(ui, now, true));
        });
    }

    pub fn detach_player(&mut self) {
        self.show_rt.player_detached = true;
        self.show_rt.operator = false;
        self.work_mode = false;
    }

    pub fn dock_player(&mut self) {
        self.show_rt.player_detached = false;
        self.show_rt.operator = true;
    }
}

#[cfg(test)]
mod tests {
    use stagecraft_showcontrol::{model::*, Command, Engine};

    /// The Show Player window, the docked operator screen and the Live Stage window all read
    /// one engine: a GO in one shows up identically in the others.
    #[test]
    fn every_window_sees_the_same_show() {
        let mut ws = Workspace::default();
        let mut a = Cue::new(1, "1", "Thunder", CueAction::Wait);
        a.duration = 5.0;
        ws.lists[0].cues = vec![a, Cue::new(2, "2", "Rain", CueAction::Wait)];
        let mut e = Engine::default();
        e.sync(&ws);
        let before = super::snapshot(&ws, &e, 0);
        assert_eq!(before.standby.as_deref(), Some("1 · Thunder"));
        e.command(&ws, Command::Go { list: 0 });
        e.tick(&ws, 1.0);
        let player = super::snapshot(&ws, &e, 0);
        let live = super::snapshot(&ws, &e, 0);
        assert_eq!(player.standby, live.standby);
        assert_eq!(player.standby.as_deref(), Some("2 · Rain"));
        assert_eq!(player.running.len(), 1);
        assert!((player.running[0].1 - 0.2).abs() < 0.01);
    }
}
