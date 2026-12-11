// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Timeline: lights, sound, cloths and set pieces as bars along a clock, played together
//! by one GO. Each timeline is an ordinary Group cue whose children start together, so it also
//! runs from the cue list.

use crate::app::App;
use crate::compound::StructureCueState;
use crate::model::*;
use crate::panels::len_edit;
use crate::scene::{OBJ_BATTEN, OBJ_PIECE};
use crate::structcue;
use egui::{Color32, Pos2, Rect, RichText, Sense, Ui, Vec2};
use stagecraft_showcontrol::engine::{Command, CueState};
use stagecraft_showcontrol::model::{AudioParams, Container, Cue, CueAction, CueId, GroupMode, MoveTarget, StageMove};

#[derive(Default)]
pub struct Timeline {
    pub open: bool,
    /// The group cue being edited.
    pub group: Option<CueId>,
    /// Pixels per second (0 = fit).
    pub zoom: f32,
    pub pick: Option<CueId>,
}

const LANES: [(&str, Color32); 4] = [("💡 Lights", Color32::from_rgb(214, 160, 60)), ("🔊 Sound", Color32::from_rgb(84, 150, 200)), ("🎭 Cloths & effects", Color32::from_rgb(170, 84, 110)), ("🛋 Set pieces", Color32::from_rgb(96, 150, 96))];
const GREY: Color32 = Color32::from_rgb(150, 150, 150);

fn lane(c: &Cue, moves: &[StructureCueState]) -> usize {
    match c.action {
        CueAction::Lighting { .. } | CueAction::LinkedAudioLighting { .. } => 0,
        CueAction::Audio(_) | CueAction::Fade { .. } => 1,
        _ if moves.iter().any(|m| m.cue_id == c.id.to_string()) => 3,
        _ => 2,
    }
}

impl App {
    /// How long one bar of the timeline is.
    fn bar_len(&self, c: &Cue) -> f32 {
        match &c.action {
            CueAction::Audio(a) => self.audio_len(c.id, a).unwrap_or(c.duration.max(2.0)),
            CueAction::LinkedAudioLighting { light_offset, light_fade, .. } => light_offset + light_fade,
            _ => c.duration,
        }
        .max(0.1)
    }

    /// A new, empty timeline at the end of the cue list.
    pub fn new_timeline(&mut self) -> CueId {
        let ws = &mut self.project.workspace;
        let id = ws.take_id();
        let n = ws.all_cues().iter().filter(|c| c.name.starts_with("Timeline ")).count() + 1;
        let number = ws.next_number();
        let c = Cue::new(id, &number, &format!("Timeline {n}"), CueAction::Group { mode: GroupMode::Timeline, children: Vec::new() });
        let list = self.show_rt.active_list.min(ws.lists.len().saturating_sub(1));
        ws.insert_after(None, Container::List(list), c);
        self.show_rt.engine.sync(&self.project.workspace);
        (self.show_rt.timeline.group, self.show_rt.timeline.pick) = (Some(id), None);
        id
    }

    /// Add a bar to a timeline.
    pub fn add_bar(&mut self, group: CueId, action: CueAction, name: &str, start: f32, secs: f32) -> Option<CueId> {
        let ws = &mut self.project.workspace;
        let number = ws.sub_number(&ws.find(group)?.cue_number.clone(), false);
        let id = ws.take_id();
        let mut c = Cue::new(id, &number, name, action);
        (c.pre_wait, c.duration) = (start.max(0.0), secs);
        ws.find_mut(group)?.children_mut()?.push(c);
        self.show_rt.timeline.pick = Some(id);
        Some(id)
    }

    /// A bar that takes a set piece to a place (and what's open on it).
    pub fn add_piece_bar(&mut self, group: CueId, mut p: Piece, by: [f32; 2], turn: f32, start: f32, secs: f32) -> Option<CueId> {
        let name = format!("{} moves", p.name);
        let id = self.add_bar(group, CueAction::Wait, &name, start, secs)?;
        p.pos[0] += by[0];
        p.pos[2] += by[1];
        p.rot += turn;
        let mut t = structcue::record(&p, &id.to_string());
        t.transition_sec = secs;
        self.project.structure_cues.push(t);
        Some(id)
    }

    pub fn timeline_window(&mut self, ctx: &egui::Context, now: f64) {
        if !self.show_rt.timeline.open {
            return;
        }
        let mut open = true;
        egui::Window::new("🎞 Timeline").open(&mut open).default_width(900.0).default_height(360.0).default_pos(egui::pos2(300.0, 480.0)).resizable(true).show(ctx, |ui| self.timeline_body(ui, now));
        self.show_rt.timeline.open = open;
    }

    fn timeline_body(&mut self, ui: &mut Ui, now: f64) {
        let groups: Vec<(CueId, String)> = self.project.workspace.all_cues().iter().filter(|c| matches!(c.action, CueAction::Group { mode: GroupMode::Timeline, .. })).map(|c| (c.id, c.label())).collect();
        let cur = self.show_rt.timeline.group.filter(|g| groups.iter().any(|x| x.0 == *g)).or(groups.last().map(|g| g.0));
        self.show_rt.timeline.group = cur;
        let editing = !self.show_rt.show_mode;
        let state = cur.map(|g| self.show_rt.engine.status(g).0).unwrap_or(CueState::Idle);
        let running = matches!(state, CueState::Running | CueState::PreWait);
        ui.horizontal_wrapped(|ui| {
            let name = cur.and_then(|g| groups.iter().find(|x| x.0 == g)).map(|x| x.1.clone()).unwrap_or("none yet".into());
            egui::ComboBox::from_id_salt("tl_pick").selected_text(name).show_ui(ui, |ui| {
                for (id, n) in &groups {
                    ui.selectable_value(&mut self.show_rt.timeline.group, Some(*id), n);
                }
            });
            if editing && ui.button("+ New timeline").clicked() {
                self.new_timeline();
            }
            let Some(g) = cur else { return };
            ui.separator();
            if ui.button(RichText::new("▶ Play").strong()).clicked() {
                self.preload_audio();
                if state == CueState::Paused {
                    self.cmd(Command::Resume(Some(g)));
                } else {
                    self.reset_stage();
                    self.cmd(Command::HardStop(Some(g)));
                    self.cmd(Command::Trigger(g));
                }
                self.work_mode = false;
            }
            if ui.add_enabled(running, egui::Button::new("⏸ Pause")).clicked() {
                self.cmd(Command::Pause(Some(g)));
            }
            if ui.button("⏹ Stop and reset").on_hover_text("Everything goes back to the saved scene").clicked() {
                self.cmd(Command::HardStop(Some(g)));
                self.reset_stage();
            }
            if editing {
                ui.separator();
                self.timeline_add_menu(ui, g, now);
            }
            ui.separator();
            ui.label("Zoom");
            ui.add(egui::Slider::new(&mut self.show_rt.timeline.zoom, 0.0..=120.0).show_value(false)).on_hover_text("All the way left fits everything in");
        });
        let Some(g) = cur else {
            ui.label("A timeline plays lights, sound, cloths and set pieces together. Click + New timeline to start one.");
            return;
        };
        self.lanes(ui, g, editing);
        if editing {
            self.bar_editor(ui, g);
        }
    }

    /// What can be added.
    fn timeline_add_menu(&mut self, ui: &mut Ui, g: CueId, now: f64) {
        let start = self.timeline_clock(g).unwrap_or(0.0);
        let sel = self.sel;
        let piece = self.state().pieces.get((sel.wrapping_sub(OBJ_PIECE)) as usize).filter(|_| sel & 0xFF00_0000 == OBJ_PIECE).cloned();
        let (pw, sw, depth) = (self.project.venue.pros_width, self.project.venue.stage_width() * 0.5, self.project.venue.stage_depth);
        let max = self.project.venue.max_trim();
        ui.menu_button("+ Add ▸", |ui| {
            if ui.button("💡 Lights as they are now").on_hover_text("Records every level, colour and where the movers and follow spots point").clicked() {
                let look = self.record_look();
                self.add_bar(g, CueAction::Lighting { look }, "Lights", start, 3.0);
                ui.close();
            }
            if ui.button("🔊 A sound…").clicked() {
                ui.close();
                if let Some(p) = rfd::FileDialog::new().add_filter("Sound", &["wav", "mp3", "ogg", "flac", "aif", "aiff"]).pick_file() {
                    let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    self.add_bar(g, CueAction::Audio(AudioParams { file: p.to_string_lossy().to_string(), ..Default::default() }), &name, start, 0.0);
                    self.preload_audio();
                }
            }
            ui.menu_button("🎭 A cloth or bar", |ui| {
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    let list: Vec<(usize, Batten)> = self.state().battens.iter().cloned().enumerate().filter(|(_, b)| b.visible).collect();
                    for (i, b) in list {
                        ui.horizontal(|ui| {
                            let low = b.in_trim().min(max);
                            for (label, value) in [("in", low), ("out", max)] {
                                if ui.small_button(format!("flies {label}")).clicked() {
                                    let m = StageMove { what: MoveTarget::BattenHeight(i), value };
                                    self.add_bar(g, CueAction::Stage { scene: None, moves: vec![m] }, &format!("{} flies {label}", b.name), start, 4.0);
                                    self.sel = OBJ_BATTEN + i as u32;
                                    ui.close();
                                }
                            }
                            if matches!(b.kind, BattenKind::HouseCurtain | BattenKind::Tabs) && ui.small_button(if b.open > 0.5 { "closes" } else { "opens" }).clicked() {
                                let m = StageMove { what: MoveTarget::BattenOpen(i), value: if b.open > 0.5 { 0.0 } else { 1.0 } };
                                self.add_bar(g, CueAction::Stage { scene: None, moves: vec![m] }, &format!("{} {}", b.name, if b.open > 0.5 { "closes" } else { "opens" }), start, 4.0);
                                ui.close();
                            }
                            ui.label(&b.name);
                        });
                    }
                });
            });
            match &piece {
                Some(p) => {
                    ui.menu_button(format!("🛋 {} goes…", p.name), |ui| {
                        let off = sw + p.size[0];
                        for (n, by, turn) in [
                            ("2 m stage left", [2.0, 0.0], 0.0),
                            ("2 m stage right", [-2.0, 0.0], 0.0),
                            ("2 m upstage", [0.0, -2.0], 0.0),
                            ("2 m downstage", [0.0, 2.0], 0.0),
                            ("off into the stage left wing", [(pw * 0.5 + 1.5).min(off) - p.pos[0], 0.0], 0.0),
                            ("off into the stage right wing", [-(pw * 0.5 + 1.5).min(off) - p.pos[0], 0.0], 0.0),
                            ("a quarter turn", [0.0, 0.0], 90.0),
                            ("half round", [0.0, 0.0], 179.0),
                        ] {
                            if ui.button(n).clicked() {
                                let z = (p.pos[2] + by[1]).clamp(-depth, 1.0) - p.pos[2];
                                self.add_piece_bar(g, p.clone(), [by[0], z], turn, start, 4.0);
                                ui.close();
                            }
                        }
                        if crate::library::has_moving_parts(p) && ui.button(if crate::library::is_open(p) { "shut" } else { "open" }).clicked() {
                            let mut q = p.clone();
                            crate::library::toggle_open(&mut q);
                            // Where its body is doesn't change when a drawer comes out.
                            self.add_piece_bar(g, q, [0.0; 2], 0.0, start, 2.0);
                            ui.close();
                        }
                    });
                }
                None => {
                    ui.add_enabled(false, egui::Button::new("🛋 A set piece (click one on the stage first)"));
                }
            }
            let gear: Vec<(MoveTarget, String, f32)> = self
                .state()
                .lights
                .iter()
                .enumerate()
                .filter(|(_, l)| l.kind.makes_fog())
                .flat_map(|(i, l)| [(MoveTarget::Equipment(i), format!("{} on", l.name), 1.0), (MoveTarget::Equipment(i), format!("{} off", l.name), 0.0)])
                .chain(self.state().pieces.iter().filter(|p| p.practical.is_some()).flat_map(|p| [(MoveTarget::Prop(p.id), format!("{} on", p.name), 1.0), (MoveTarget::Prop(p.id), format!("{} off", p.name), 0.0)]))
                .collect();
            ui.menu_button("💨 Haze, fog, lamps & bells", |ui| {
                if gear.is_empty() {
                    ui.label("None on the stage yet.");
                }
                for (what, name, value) in &gear {
                    if ui.button(name).clicked() {
                        self.add_bar(g, CueAction::Stage { scene: None, moves: vec![StageMove { what: *what, value: *value }] }, name, start, 1.0);
                        ui.close();
                    }
                }
            });
        });
        let _ = now;
    }

    /// Seconds into a timeline that's playing.
    fn timeline_clock(&self, g: CueId) -> Option<f32> {
        self.show_rt.engine.active().iter().find(|i| i.cue == g).map(|i| i.run_t as f32)
    }

    fn lanes(&mut self, ui: &mut Ui, g: CueId, editing: bool) {
        let Some(kids) = self.project.workspace.find(g).map(|c| c.children().to_vec()) else { return };
        let bars: Vec<(CueId, usize, f32, f32, String)> = kids.iter().map(|c| (c.id, lane(c, &self.project.structure_cues), c.pre_wait, self.bar_len(c), c.name.clone())).collect();
        let end = bars.iter().map(|b| b.2 + b.3).fold(8.0f32, f32::max) + 1.0;
        let left = 130.0;
        let room = (ui.available_width() - left - 8.0).max(100.0);
        let z = self.show_rt.timeline.zoom;
        let px = if z < 2.0 { room / end } else { z.max(room / end) };
        // Bars that overlap in a lane go on rows of their own.
        let mut rows: Vec<Vec<f32>> = vec![Vec::new(); LANES.len()];
        let mut placed = Vec::new();
        let mut order: Vec<usize> = (0..bars.len()).collect();
        order.sort_by(|a, b| bars[*a].2.total_cmp(&bars[*b].2));
        for i in order {
            let b = &bars[i];
            let wide = b.3.max(70.0 / px);
            let r = rows[b.1].iter().position(|e| *e <= b.2 + 1e-3).unwrap_or(rows[b.1].len());
            if r == rows[b.1].len() {
                rows[b.1].push(0.0);
            }
            rows[b.1][r] = b.2 + wide;
            placed.push((i, r));
        }
        let rh = 24.0;
        let tall = 20.0 + rows.iter().map(|r| r.len().max(1) as f32 * rh + 4.0).sum::<f32>();
        egui::ScrollArea::both().id_salt("tl_lanes").max_height((ui.available_height() - 70.0).max(150.0)).auto_shrink([false, true]).show(ui, |ui| {
            let (area, bg) = ui.allocate_exact_size(Vec2::new(left + px * end, tall), Sense::click());
            if bg.clicked() {
                self.show_rt.timeline.pick = None;
            }
            let p = ui.painter().clone();
            let dark = ui.visuals().dark_mode;
            let text = ui.visuals().text_color();
            let x0 = area.min.x + left;
            // The clock.
            let step = [0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0].into_iter().find(|s| s * px > 48.0).unwrap_or(120.0);
            let mut t = 0.0;
            while t < end {
                let x = x0 + t * px;
                p.line_segment([Pos2::new(x, area.min.y + 14.0), Pos2::new(x, area.max.y)], egui::Stroke::new(1.0, GREY.gamma_multiply(0.25)));
                p.text(Pos2::new(x + 2.0, area.min.y), egui::Align2::LEFT_TOP, format!("{t} s"), egui::FontId::proportional(10.5), GREY);
                t += step;
            }
            let mut y = area.min.y + 20.0;
            let mut tops = Vec::new();
            for (k, (name, _)) in LANES.iter().enumerate() {
                let h = rows[k].len().max(1) as f32 * rh + 4.0;
                if k % 2 == 0 {
                    p.rect_filled(Rect::from_min_size(Pos2::new(area.min.x, y), Vec2::new(area.width(), h)), 0.0, if dark { Color32::from_white_alpha(6) } else { Color32::from_black_alpha(8) });
                }
                p.text(Pos2::new(area.min.x + 4.0, y + 6.0), egui::Align2::LEFT_TOP, *name, egui::FontId::proportional(13.0), text);
                tops.push(y);
                y += h;
            }
            for (i, r) in placed {
                let (id, k, start, secs, name) = &bars[i];
                let rect = Rect::from_min_size(Pos2::new(x0 + start * px, tops[*k] + 2.0 + r as f32 * rh), Vec2::new((secs * px).max(8.0), rh - 4.0));
                let body = ui.interact(rect, ui.scope_id().with(("bar", id)), Sense::click_and_drag());
                let edge = Rect::from_min_max(Pos2::new(rect.max.x - 6.0, rect.min.y), rect.max);
                let fixed = matches!(kids[i].action, CueAction::Audio(_));
                let grip = (!fixed && editing).then(|| ui.interact(edge, ui.scope_id().with(("edge", id)), Sense::drag()));
                let chosen = self.show_rt.timeline.pick == Some(*id);
                let col = LANES[*k].1;
                p.rect(rect, 4.0, if chosen || body.hovered() { col } else { col.gamma_multiply(0.75) }, egui::Stroke::new(if chosen { 2.0 } else { 0.0 }, Color32::WHITE), egui::StrokeKind::Inside);
                let clip = Rect::from_min_size(rect.min, Vec2::new(rect.width().max(66.0), rect.height()));
                p.with_clip_rect(clip.intersect(ui.clip_rect())).text(rect.left_center() + Vec2::new(5.0, 0.0), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(12.0), Color32::WHITE);
                if body.clicked() || body.drag_started() {
                    self.show_rt.timeline.pick = Some(*id);
                    self.show_rt.sel = Some(*id);
                }
                if let Some(c) = self.project.workspace.find_mut(*id).filter(|_| editing) {
                    if body.dragged() {
                        c.pre_wait = (c.pre_wait + body.drag_delta().x / px).max(0.0);
                    }
                    if body.drag_stopped() {
                        c.pre_wait = (c.pre_wait * 10.0).round() / 10.0;
                    }
                    if let Some(e) = grip {
                        if e.hovered() || e.dragged() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                        }
                        if e.dragged() {
                            let d = (e.drag_delta().x / px, 0.1);
                            match &mut c.action {
                                CueAction::LinkedAudioLighting { light_fade, .. } => *light_fade = (*light_fade + d.0).max(d.1),
                                _ => c.duration = (c.duration + d.0).max(d.1),
                            }
                        }
                    }
                }
                body.on_hover_text(format!("{name}\nstarts at {start:.1} s, takes {secs:.1} s"));
            }
            if let Some(t) = self.timeline_clock(g) {
                let x = x0 + t * px;
                p.line_segment([Pos2::new(x, area.min.y), Pos2::new(x, area.max.y)], egui::Stroke::new(2.0, Color32::from_rgb(230, 70, 60)));
            }
            if bars.is_empty() {
                p.text(Pos2::new(x0 + 20.0, area.center().y), egui::Align2::LEFT_CENTER, "Click + Add to put something here", egui::FontId::proportional(14.0), GREY);
            }
        });
        // Set pieces take as long as their bars.
        for m in &mut self.project.structure_cues {
            if let Some(k) = kids.iter().find(|k| k.id.to_string() == m.cue_id) {
                let secs = self.project.workspace.find(k.id).map(|c| c.duration).unwrap_or(m.transition_sec);
                if (m.transition_sec - secs).abs() > 1e-3 {
                    m.transition_sec = secs;
                }
            }
        }
    }

    /// The bar that's chosen.
    fn bar_editor(&mut self, ui: &mut Ui, g: CueId) {
        let Some(id) = self.show_rt.timeline.pick.filter(|id| self.project.workspace.find(g).map(|c| c.children().iter().any(|k| k.id == *id)).unwrap_or(false)) else {
            ui.label(RichText::new("Drag a bar to change when it starts, or its right end to change how long it takes. Click one for more.").size(11.5).color(GREY));
            return;
        };
        let look = self.record_look();
        let feet = self.feet;
        let (mut gone, mut again) = (false, false);
        ui.horizontal_wrapped(|ui| {
            let Some(c) = self.project.workspace.find_mut(id) else { return };
            ui.label(RichText::new(format!("{} {}", c.prefix(), c.cue_number)).strong());
            ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(180.0));
            ui.label("starts at");
            ui.add(egui::DragValue::new(&mut c.pre_wait).speed(0.05).range(0.0..=3600.0).suffix(" s").fixed_decimals(1));
            if !matches!(c.action, CueAction::Audio(_) | CueAction::LinkedAudioLighting { .. }) {
                ui.label("takes");
                ui.add(egui::DragValue::new(&mut c.duration).speed(0.05).range(0.0..=600.0).suffix(" s").fixed_decimals(1));
            }
            if let CueAction::Lighting { look: l } = &mut c.action {
                if ui.button("📸 Record the lights again").clicked() {
                    *l = look;
                }
            }
            again = ui.button("⧉ Copy").clicked();
            gone = ui.button("🗑 Remove").clicked();
        });
        if let Some(m) = self.project.structure_cues.iter_mut().find(|m| m.cue_id == id.to_string()) {
            ui.horizontal(|ui| {
                if let Some(p) = &mut m.position_m {
                    len_edit(ui, "Goes to: across", &mut p.x, feet, -30.0, 30.0);
                    let mut up = -p.z;
                    if len_edit(ui, "upstage", &mut up, feet, -20.0, 40.0) {
                        p.z = -up;
                    }
                }
                if let Some(r) = &mut m.rotation_y_deg {
                    ui.label("facing");
                    ui.add(egui::DragValue::new(r).suffix("°").fixed_decimals(0));
                }
            });
        }
        if gone {
            self.project.workspace.remove(id);
            self.project.structure_cues.retain(|m| m.cue_id != id.to_string());
            self.show_rt.timeline.pick = None;
        }
        if again {
            if let Some(c) = self.project.workspace.find(id).cloned() {
                let end = c.pre_wait + self.bar_len(&c);
                let m = self.project.structure_cues.iter().find(|m| m.cue_id == id.to_string()).cloned();
                if let Some(new) = self.add_bar(g, c.action.clone(), &c.name, end, c.duration) {
                    if let Some(m) = m {
                        self.project.structure_cues.push(StructureCueState { cue_id: new.to_string(), ..m });
                    }
                }
            }
        }
    }
}
