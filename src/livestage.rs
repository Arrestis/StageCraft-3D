// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Live Stage window: a second native window (for a second screen or a projector)
//! showing the stage as the show has it right now – live lighting, stage moves and scene
//! changes from cues – with its own camera, drawn offline by the app's own renderer.
//! F11 or F = fullscreen, B = borderless, I = cue info, Space = GO, Esc = leave fullscreen.

use crate::app::*;
use crate::raster::{self, Frame};
use crate::scene::{self, BuildOpts};
use egui::{Color32, Pos2, Rect, RichText, Vec2};

pub struct LiveStage {
    pub open: bool,
    pub fullscreen: bool,
    pub borderless: bool,
    pub preset: CamPreset,
    pub show_info: bool,
    pub beams: bool,
    fb: Frame,
    tex: Option<egui::TextureHandle>,
}

impl Default for LiveStage {
    fn default() -> Self {
        LiveStage { open: false, fullscreen: false, borderless: false, preset: CamPreset::Director, show_info: false, beams: true, fb: Frame::new(), tex: None }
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

    pub fn live_stage_window(&mut self, ctx: &egui::Context) {
        if !self.show_rt.live.open {
            return;
        }
        let id = egui::ViewportId::from_hash_of("stagecraft_live_stage");
        let builder = egui::ViewportBuilder::default()
            .with_title("Stagecraft 3D – Live Stage")
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([320.0, 180.0]);
        let builder = if let Some(icon) = self.icon_data.clone() { builder.with_icon(icon) } else { builder };
        ctx.show_viewport_immediate(id, builder, |ui, _class| self.live_stage_ui(ui));
    }

    fn live_stage_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.show_rt.live.open = false;
        }
        let (fs, bl, info, go, esc) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::F11) || i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::B),
                i.key_pressed(egui::Key::I),
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::Escape),
            )
        });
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
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::BLACK)).show(ui, |ui| {
            let rect = ui.max_rect();
            let ppp = ui.ctx().pixels_per_point();
            let scale = ppp * self.render_scale.min(0.85);
            let (w, h) = (((rect.width() * scale) as usize).max(16), ((rect.height() * scale) as usize).max(16));
            let orbit = self.orbit_for(self.show_rt.live.preset, rect.width() / rect.height().max(1.0));
            let opts = BuildOpts {
                show_beams: self.show_rt.live.beams,
                plan_view: orbit.ortho,
                work_mode: false,
                show_sightlines: false,
                show_labels: false,
                show_rigging: true,
                selected: 0,
                draft: None,
                feet: self.feet,
            };
            let shown = self.shown_project();
            let pr = shown.as_ref().unwrap_or(&self.project);
            let house = pr.scenes[pr.current.min(pr.scenes.len() - 1)].state.house_lights;
            let (geo, _) = scene::build(pr, &self.disp, &opts);
            let settings = raster::Settings {
                work_mode: false,
                grid: false,
                grid_step: 1.0,
                selected: 0,
                flagged: Vec::new(),
                house_lights: house,
                show_beams: self.show_rt.live.beams,
                outlines: false,
                haze: self.haze_level(),
            };
            let live = &mut self.show_rt.live;
            raster::render(&geo, &orbit.cam(), &settings, w, h, &mut live.fb);
            let img = egui::ColorImage { size: [live.fb.w, live.fb.h], source_size: Vec2::new(live.fb.w as f32, live.fb.h as f32), pixels: live.fb.color.clone() };
            match &mut live.tex {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => live.tex = Some(ui.ctx().load_texture("live_stage", img, egui::TextureOptions::LINEAR)),
            }
            let painter = ui.painter_at(rect);
            if let Some(t) = &live.tex {
                painter.image(t.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            if self.show_rt.live.show_info {
                let ws = &self.project.workspace;
                let list = self.show_rt.active_list;
                let standby = self.show_rt.engine.playhead(list).and_then(|id| ws.find(id)).map(|c| c.label()).unwrap_or("—".into());
                let running: Vec<String> = self.show_rt.engine.active().iter().filter_map(|i| ws.find(i.cue).map(|c| format!("▶ {}  {:.0}%", c.label(), i.progress() * 100.0))).take(6).collect();
                let txt = format!("Standby: {standby}\n{}", running.join("\n"));
                let g = painter.layout_no_wrap(txt, egui::FontId::proportional(16.0), Color32::WHITE);
                let r = Rect::from_min_size(rect.min + Vec2::new(16.0, 16.0), g.size() + Vec2::new(20.0, 14.0));
                painter.rect_filled(r, 8.0, Color32::from_rgba_unmultiplied(0, 0, 0, 170));
                painter.galley(r.min + Vec2::new(10.0, 7.0), g, Color32::WHITE);
            }
            // Controls appear when the mouse is near the top edge.
            let hover_top = ui.input(|i| i.pointer.hover_pos()).map(|p| p.y < rect.min.y + 60.0 && rect.contains(p)).unwrap_or(false);
            if hover_top || !self.show_rt.live.fullscreen && ui.input(|i| i.pointer.hover_pos()).is_some() && hover_top {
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
}
