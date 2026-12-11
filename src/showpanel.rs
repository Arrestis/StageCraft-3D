// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Show & Cue Control workspace: a four-zone operator screen.
//!
//! 1. **Masthead** (top): GO, the standby cue and its notes, search, load-to-time, the
//!    Live Stage window and settings.
//! 2. **Cue list / cart** (middle): the cue list table with status and continue
//!    indicators, or the cue cart grid; the stage preview underneath.
//! 3. **Cue inspector** (right): Basics, Triggers and the cue type's own tab
//!    (in `showinspector.rs`).
//! 4. **Sidebar and active cues** (left and bottom right): Reset, Pause All, Resume All,
//!    Panic, the masters, Edit / Show Mode, Override Controls, warnings, and the Active Cues
//!    progress list.

use crate::app::*;
use crate::panels::{heading, ACCENT};
use crate::show::*;
use egui::{Color32, RichText, Sense, Ui};
use stagecraft_showcontrol::model::Target;

pub const GO_GREEN: Color32 = Color32::from_rgb(52, 168, 72);
const PANIC_RED: Color32 = Color32::from_rgb(190, 50, 50);

pub fn mmss(s: f64) -> String {
    let s = s.max(0.0);
    format!("{}:{:04.1}", (s / 60.0) as u32, s % 60.0)
}

/// Link / keep-playing badges after a cue's name in the list.
fn badges(ui: &mut Ui, c: &Cue, ws: &Workspace) {
    let small = |t: &str, col: Color32| RichText::new(t).size(10.5).strong().color(col);
    if c.action.is_linked() {
        ui.label(small("LINKED", Color32::from_rgb(70, 140, 220))).on_hover_text("One GO fires this cue's sound and lights together (Separate splits them)");
    } else if let Some(p) = c.linked_cue_id.and_then(|p| ws.find(p)) {
        ui.label(small("SEPARATE", Color32::from_gray(150))).on_hover_text(format!("Separated from {} – Link joins them again", p.label()));
    }
    if c.action.audio().is_some() {
        if c.keep_audio_playing {
            ui.label(small("KEEP PLAYING", Color32::from_rgb(90, 170, 90))).on_hover_text("The sound carries on when later cues fire, until a Stop / Fade cue, Panic or Hard Stop");
        } else {
            ui.label(small("STOP ON GO", Color32::from_rgb(220, 140, 50))).on_hover_text(format!("The next GO (Space) fades this sound out over {:.1} s", c.stop_fade_duration));
        }
    }
}

/// A coloured status disc with a symbol (like the reference operator screen).
fn status_disc(ui: &mut Ui, fill: Color32, glyph: &str, hover: &str) {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
    if fill != Color32::TRANSPARENT {
        ui.painter().circle_filled(r.center(), 10.0, fill);
        ui.painter().circle_stroke(r.center(), 10.0, egui::Stroke::new(1.0, Color32::from_black_alpha(90)));
    }
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, glyph, egui::FontId::proportional(12.0), Color32::WHITE);
    if !hover.is_empty() {
        resp.on_hover_text(hover);
    }
}

impl App {
    /// Set / Rig / Show workspace buttons and the light / dark switch.
    pub fn workspace_bar(&mut self, ui: &mut Ui) {
        let now = ui.input(|i| i.time);
        let show = self.show_rt.operator;
        let rigging = !show && matches!(self.tab, LeftTab::Lighting | LeftTab::Patch);
        if ui.selectable_label(!show && !rigging, "🛠 Set").on_hover_text("Set Design workspace: venue, pieces and scenes").clicked() {
            self.show_rt.operator = false;
            if matches!(self.tab, LeftTab::Lighting | LeftTab::Patch) {
                self.tab = LeftTab::Library;
            }
            self.work_mode = true;
        }
        if ui.selectable_label(rigging, "🔦 Rig").on_hover_text("Lighting & Rigging workspace: fixtures, rigging and DMX patch").clicked() {
            self.show_rt.operator = false;
            self.tab = LeftTab::Lighting;
            self.show_beams = true;
        }
        if ui.selectable_label(show, "🎬 Show").on_hover_text("Show & Cue Control workspace (Space = GO, P = pause, Esc = panic)").clicked() {
            self.show_rt.operator = true;
            self.work_mode = false;
            self.preload_audio();
        }
        let light = self.prefs.light_mode;
        if ui.button(if light { "🌙" } else { "☀" }).on_hover_text(if light { "Dark theme" } else { "Light theme" }).clicked() {
            self.prefs.light_mode = !light;
            crate::style::apply(ui.ctx(), light);
            if !self.test_mode {
                self.save_prefs(now);
            }
        }
    }

    // ------------------------------------------------------------------ layout

    pub fn operator_ui(&mut self, ui: &mut Ui, now: f64, detached: bool) {
        egui::Panel::top("show_view_bar").show(ui, |ui| self.view_bar(ui, now));
        if self.prefs.show_masthead {
            egui::Panel::top("masthead").show(ui, |ui| self.masthead(ui, now));
        }
        egui::Panel::left("show_side").resizable(true).default_size(230.0).min_size(200.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("side").auto_shrink([false, false]).show(ui, |ui| self.sidebar(ui, now));
        });
        if self.prefs.show_states {
            egui::Panel::left("show_states").resizable(true).default_size(270.0).min_size(220.0).show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("states").auto_shrink([false, false]).show(ui, |ui| self.show_states_panel(ui, now));
            });
        }
        egui::Panel::right("show_right").resizable(true).default_size(420.0).min_size(330.0).show(ui, |ui| {
            egui::Panel::bottom("active_cues").resizable(true).default_size(240.0).min_size(120.0).show(ui, |ui| self.active_cues(ui));
            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("insp").auto_shrink([false, false]).show(ui, |ui| self.cue_inspector(ui, now));
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            let h = ui.available_height() * 0.42;
            egui::Panel::bottom("stage_preview").resizable(true).default_size(h).min_size(120.0).frame(egui::Frame::NONE.fill(Color32::from_rgb(10, 11, 14))).show(ui, |ui| {
                if detached {
                    // The player window has its own stage view (the main window keeps the editor's).
                    let r = ui.max_rect();
                    self.paint_view(ui, r, true);
                } else {
                    self.viewport(ui, now);
                }
            });
            egui::CentralPanel::default().show(ui, |ui| self.cue_table(ui, now));
        });
    }

    // ------------------------------------------------------------------ view options

    /// The thin bar above the masthead: the View menu, and a compact GO when the masthead
    /// is hidden.
    fn view_bar(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal(|ui| {
            let mut changed = false;
            ui.menu_button(RichText::new("👁 View").strong(), |ui| {
                changed |= ui.checkbox(&mut self.prefs.show_masthead, "Time / Masthead").on_hover_text("The top bar: show clock, show timer, GO, Lighting Back, standby and countdowns").changed();
                changed |= ui.checkbox(&mut self.prefs.show_states, "Show States").on_hover_text("A panel with the lighting now, earlier lighting states (Lighting Back), the sounds playing and every running cue's state").changed();
            });
            if ui.selectable_label(self.prefs.show_masthead, "⏱ Time / Masthead").on_hover_text("Show or hide the masthead").clicked() {
                self.prefs.show_masthead = !self.prefs.show_masthead;
                changed = true;
            }
            if ui.selectable_label(self.prefs.show_states, "📊 Show States").on_hover_text("Show or hide the Show States panel").clicked() {
                self.prefs.show_states = !self.prefs.show_states;
                changed = true;
            }
            if ui.selectable_label(self.show_rt.timeline.open, "🎞 Timeline").on_hover_text("Lights, sound, cloths and set pieces along a clock").clicked() {
                self.show_rt.timeline.open = !self.show_rt.timeline.open;
            }
            if changed && !self.test_mode {
                self.save_prefs(now);
            }
            if !self.prefs.show_masthead {
                ui.separator();
                let list = self.show_rt.active_list.min(self.project.workspace.lists.len().saturating_sub(1));
                let standby = self.show_rt.engine.playhead(list).and_then(|id| self.project.workspace.find(id)).map(|c| c.label());
                if ui.add_enabled(standby.is_some(), egui::Button::new(RichText::new(" GO ").strong().color(Color32::BLACK)).fill(GO_GREEN)).on_hover_text("Space").clicked() {
                    self.go();
                }
                if ui.add_enabled(!self.show_rt.light_history.is_empty(), egui::Button::new("↶ Lighting Back")).on_hover_text(self.back_key_hint()).clicked() {
                    self.lighting_back(now);
                }
                ui.label(RichText::new(format!("Standby: {}", standby.unwrap_or_else(|| "end of list".into()))).strong());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.connection_badge_small(ui);
            });
        });
    }

    fn back_key_hint(&self) -> String {
        format!("Step the lighting back to the previous state ({}). Sound keeps playing.", self.project.workspace.settings.light_back_key.label())
    }

    /// The venue's connection mode as a small badge.
    fn connection_badge_small(&self, ui: &mut Ui) {
        use stagecraft_showcontrol::connections::ConnectionMode;
        let m = self.project.workspace.connections.mode;
        let (txt, col) = match m {
            ConnectionMode::Local => ("● Local", Color32::from_rgb(90, 170, 90)),
            ConnectionMode::Network => ("● Network", Color32::from_rgb(70, 140, 220)),
            ConnectionMode::Dmx => ("● DMX", Color32::from_rgb(200, 150, 40)),
            ConnectionMode::Custom => ("● Custom", Color32::from_rgb(170, 110, 200)),
        };
        ui.label(RichText::new(txt).strong().color(col)).on_hover_text("Connection mode (Venue tab › Show Control & Connections)");
    }

    // ------------------------------------------------------------------ show states

    fn show_states_panel(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "Show States");
        ui.label(RichText::new("Lighting now").strong());
        egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("💡 {}", self.show_rt.light_label)).size(14.0).strong().color(ACCENT));
            let lights = self.state().lights.clone();
            let cur = current_levels(&lights, &self.show_rt.lights);
            let lit = cur.iter().filter(|(i, _)| *i > 0.01).count();
            let fading = self.show_rt.light_fade.as_ref().map(|f| f.t < 0.0 || f.t < f.dur).unwrap_or(false);
            ui.label(RichText::new(format!("{lit} of {} fixtures lit{}", lights.len(), if fading { " · fading" } else { "" })).size(12.0));
            ui.horizontal_wrapped(|ui| {
                for ((i, c), _) in cur.iter().zip(lights.iter()).take(40) {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
                    let k = i.clamp(0.0, 1.0);
                    ui.painter().rect_filled(r, 2.0, Color32::from_rgb((c[0] * k * 255.0) as u8, (c[1] * k * 255.0) as u8, (c[2] * k * 255.0) as u8));
                }
            });
        });
        ui.horizontal(|ui| {
            let can = !self.show_rt.light_history.is_empty();
            if ui.add_enabled(can, egui::Button::new(RichText::new("↶ Lighting Back").strong())).on_hover_text(self.back_key_hint()).clicked() {
                self.lighting_back(now);
            }
            ui.label(RichText::new(format!("fade {:.1} s", self.project.workspace.settings.light_back_fade)).size(11.0).color(Color32::from_gray(140)));
        });
        ui.label(RichText::new("Earlier lighting states (newest first) – click one to go back to it").size(11.0).color(Color32::from_gray(140)));
        let entries: Vec<String> = self.show_rt.light_history.entries().iter().map(|e| e.label.clone()).collect();
        if entries.is_empty() {
            ui.label(RichText::new("None yet – lighting cues add to this list.").color(Color32::from_gray(140)));
        }
        let mut pick = None;
        for (i, l) in entries.iter().enumerate().rev().take(20) {
            if ui.button(format!("↶ {l}")).clicked() {
                pick = Some(i);
            }
        }
        if let Some(i) = pick {
            self.lighting_back_to(i, now);
        }
        ui.separator();
        ui.label(RichText::new("Sounds playing").strong());
        let ws = &self.project.workspace;
        let sounds: Vec<(String, bool, CueState, bool)> = self
            .show_rt
            .engine
            .active()
            .iter()
            .filter_map(|i| ws.find(i.cue).filter(|c| c.action.audio().is_some()).map(|c| (c.label(), c.keep_audio_playing, i.state, i.sound_stopped)))
            .collect();
        if sounds.is_empty() {
            ui.label(RichText::new("No sound playing.").color(Color32::from_gray(140)));
        }
        for (label, keep, st, stopped) in sounds {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("🔊 {label}"));
                if stopped || st == CueState::TailingOut {
                    ui.label(RichText::new("fading out").size(11.0).color(Color32::from_rgb(200, 80, 70)));
                } else if keep {
                    ui.label(RichText::new("KEEP PLAYING").size(11.0).strong().color(Color32::from_rgb(90, 170, 90)));
                } else {
                    ui.label(RichText::new("STOPS ON NEXT GO").size(11.0).strong().color(Color32::from_rgb(220, 140, 50)));
                }
            });
        }
        let will_stop = self.show_rt.engine.stop_on_go(&self.project.workspace).len();
        if will_stop > 0 {
            let m = self.project.workspace.settings.spacebar;
            ui.label(RichText::new(match m {
                SpacebarMode::StopAndGo => format!("Next GO fades out {will_stop} sound(s) and fires the standby cue."),
                SpacebarMode::StopThenGo => format!("Next GO only fades out {will_stop} sound(s); the GO after fires the standby cue."),
            }).size(11.0).color(Color32::from_rgb(220, 140, 50)));
        }
        ui.separator();
        ui.label(RichText::new("Stage").strong());
        let scene = self.project.scenes.get(self.project.current).map(|s| s.name.clone()).unwrap_or_default();
        ui.label(format!("🎭 {scene}"));
        let held = !self.show_rt.hold.props.is_empty() || !self.show_rt.structs.is_empty() || !self.show_rt.moves.is_empty() || self.show_rt.hold.revolve.is_some() || self.show_rt.hold.pit.is_some() || self.show_rt.hold.lift.is_some() || self.show_rt.hold.batten_h.iter().any(|h| h.is_some());
        if held {
            ui.label(RichText::new(if self.show_rt.moves.is_empty() { "Stage positions held by cues" } else { "Stage moving" }).size(11.0).color(Color32::from_gray(150)));
        }
        ui.separator();
        ui.label(RichText::new("Cue states").strong());
        let ws = &self.project.workspace;
        let rows: Vec<(String, &'static str)> = self.show_rt.engine.active().iter().filter_map(|i| ws.find(i.cue).map(|c| (c.label(), i.state.label()))).collect();
        if rows.is_empty() {
            ui.label(RichText::new("Nothing running.").color(Color32::from_gray(140)));
        }
        for (l, s) in rows {
            ui.label(format!("{s}: {l}"));
        }
        let flags: Vec<(String, String)> = ws
            .all_cues()
            .into_iter()
            .filter_map(|c| {
                let f = self.show_rt.engine.flags.get(&c.id)?;
                let what = if f.broken.is_some() { "broken" } else if f.disarmed { "disarmed" } else if f.overridden { "overridden" } else if f.warning.is_some() { "warning" } else { return None };
                Some((c.label(), what.to_string()))
            })
            .collect();
        for (l, w) in flags.iter().take(20) {
            ui.label(RichText::new(format!("{w}: {l}")).size(11.5).color(if w == "broken" { Color32::from_rgb(220, 80, 70) } else { Color32::from_gray(150) }));
        }
    }

    // ------------------------------------------------------------------ 1. masthead

    fn masthead(&mut self, ui: &mut Ui, now: f64) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let list = self.show_rt.active_list.min(self.project.workspace.lists.len().saturating_sub(1));
            let standby = self.show_rt.engine.playhead(list).and_then(|id| self.project.workspace.find(id)).cloned();
            let go = egui::Button::new(RichText::new("GO").size(40.0).strong().color(Color32::BLACK)).fill(GO_GREEN).min_size(egui::vec2(150.0, 86.0));
            let stops = self.show_rt.engine.stop_on_go(&self.project.workspace).len();
            let go_tip = if stops > 0 { format!("Fire the standby cue and move on (Space). {stops} sound(s) set to Stop on next GO will fade out.") } else { "Fire the standby cue and move on (Space)".into() };
            if ui.add_enabled(standby.is_some() || stops > 0, go).on_hover_text(go_tip).clicked() {
                self.go();
            }
            ui.vertical(|ui| {
                let back = egui::Button::new(RichText::new("↶ Lighting\nBack").size(14.0).strong()).min_size(egui::vec2(88.0, 52.0));
                if ui.add_enabled(!self.show_rt.light_history.is_empty(), back).on_hover_text(self.back_key_hint()).on_disabled_hover_text("No earlier lighting state yet").clicked() {
                    self.lighting_back(now);
                }
                ui.label(RichText::new(format!("{} step(s)", self.show_rt.light_history.len())).size(11.0).color(Color32::from_gray(140)));
            });
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.set_width(118.0);
                ui.label(RichText::new(crate::clock::local_time_text()).monospace().size(22.0).strong()).on_hover_text("Time of day");
                let show_t = self.show_rt.show_started.map(|t| now - t).unwrap_or(0.0);
                ui.label(RichText::new(format!("Show {}", crate::clock::hms(show_t))).monospace().size(13.0)).on_hover_text("Time since the first GO (Reset sets it back to 0)");
                let cur = self
                    .show_rt
                    .engine
                    .active()
                    .iter()
                    .filter(|i| !i.preview && i.state == CueState::Running && i.parent.is_none())
                    .filter_map(|i| i.length.map(|l| (i.cue, (l - i.run_t).max(0.0))))
                    .next_back();
                match cur.and_then(|(c, left)| self.project.workspace.find(c).map(|c| (c.cue_number.clone(), left))) {
                    Some((n, left)) => ui.label(RichText::new(format!("Q{n} −{}", mmss(left))).monospace().size(13.0).color(GO_GREEN)).on_hover_text("Time left on the running cue"),
                    None => ui.label(RichText::new("–").monospace().size(13.0).color(Color32::from_gray(140))),
                };
                ui.ctx().request_repaint_after_secs(0.5);
            });
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.set_width(300.0);
                egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                    ui.set_width(282.0);
                    match &standby {
                        Some(c) => {
                            ui.label(RichText::new(format!("Standby: Cue {}", if c.cue_number.is_empty() { "–" } else { &c.cue_number })).size(20.0).strong());
                            ui.label(RichText::new(format!("[{}: {}]", c.action.type_name(), c.name)).size(17.0));
                            if !c.notes.is_empty() {
                                ui.label(RichText::new(&c.notes).italics().color(ACCENT));
                            }
                        }
                        None => {
                            ui.label(RichText::new("Standby: end of list").size(20.0).strong());
                            ui.label(RichText::new("Click a cue to stand by on it").color(Color32::from_gray(140)));
                        }
                    }
                });
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("🔍");
                    ui.add(egui::TextEdit::singleline(&mut self.show_rt.search).hint_text("Search cues").desired_width(130.0));
                    if !self.show_rt.search.is_empty() && ui.small_button("✖").clicked() {
                        self.show_rt.search.clear();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Load to");
                    ui.add(egui::DragValue::new(&mut self.show_rt.load_time).speed(0.1).range(0.0..=36000.0).custom_formatter(|v, _| mmss(v)));
                    let target = self.show_rt.sel.or(standby.as_ref().map(|c| c.id));
                    if ui.add_enabled(target.is_some(), egui::Button::new("⤓ Load")).on_hover_text("Load the selected cue to this time: the next GO on it starts there").clicked() {
                        if let Some(t) = target {
                            let time = self.show_rt.load_time;
                            self.cmd(Command::LoadToTime { cue: t, time });
                            self.notify(format!("Loaded to {} – GO starts there", mmss(time as f64)), now);
                        }
                    }
                });
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let can_add = !self.show_rt.show_mode || self.show_rt.live_add;
                    let add = egui::Button::new(RichText::new("➕🔊 Add Sound Cue").size(14.0).strong()).fill(Color32::from_rgb(40, 110, 160));
                    if ui.add_enabled(can_add, add).on_hover_text("Choose sound files and add them as cues after the selected cue (Ctrl+Shift+A, or drop files on the window). Works while the show runs.").on_disabled_hover_text("Show Mode: switch on Live Add Sound in the sidebar to add sound cues during the show").clicked() {
                        self.pick_and_add_sounds(now);
                    }
                    if !self.show_rt.standalone {
                        let det = self.show_rt.player_detached;
                        if ui.add(egui::Button::new(RichText::new(if det { "⤓ Dock Show Player" } else { "⧉ Detach Show Player" }).size(14.0)).selected(det)).on_hover_text("Pop the Show Player out into its own window (for another monitor), or put it back. The show keeps running.").clicked() {
                            if det {
                                self.dock_player();
                            } else {
                                self.detach_player();
                            }
                        }
                    }
                    let live = self.show_rt.live.open;
                    if ui.add(egui::Button::new(RichText::new(if live { "📺 Close Live Stage" } else { "📺 Live Stage window" }).size(14.0)).selected(live)).on_hover_text("A second window showing the live stage – drag it to a projector or second screen").clicked() {
                        self.show_rt.live.open = !live;
                    }
                });
                ui.horizontal(|ui| {
                    self.mode_toggle(ui);
                    self.link_button(ui, now);
                    if ui.button(RichText::new("⚙ Show settings").size(14.0)).on_hover_text("OSC bridge, patches, DMX and MIDI").clicked() {
                        self.show_rt.settings_open = !self.show_rt.settings_open;
                    }
                    if ui.button(RichText::new("❓ Manual").size(14.0)).on_hover_text("User & Operator Manual (F1)").clicked() {
                        self.show_rt.help_open = true;
                    }
                });
            });
        });
        ui.add_space(4.0);
    }

    /// Link the selected sound cue with the lighting cue next to it, or separate a linked cue.
    pub fn link_button(&mut self, ui: &mut Ui, now: f64) {
        let sel = self.show_rt.sel.and_then(|id| self.project.workspace.find(id)).cloned();
        let edit = !self.show_rt.show_mode;
        let (txt, tip, can) = match &sel {
            Some(c) if c.action.is_linked() => ("✂ Separate", "Split this cue into a sound cue and a lighting cue with their own GO".to_string(), true),
            Some(c) if matches!(c.action, CueAction::Audio(_) | CueAction::Lighting { .. }) => {
                let p = self.project.workspace.link_partner(c.id).and_then(|p| self.project.workspace.find(p)).map(|p| p.label());
                match p {
                    Some(p) => ("🔗 Link", format!("Link with {p}: one GO fires the sound and the lights together"), true),
                    None => ("🔗 Link", "Put a lighting cue next to this sound cue (or a sound cue next to this lighting cue) to link them".to_string(), false),
                }
            }
            _ => ("🔗 Link", "Select a sound cue or a lighting cue (or a linked cue to separate it)".to_string(), false),
        };
        let r = ui.add_enabled(can && edit, egui::Button::new(RichText::new(txt).size(14.0))).on_hover_text(&tip);
        let r = if !edit { r.on_disabled_hover_text("Show Mode: switch to Edit Mode to link or separate cues") } else { r.on_disabled_hover_text(&tip) };
        if r.clicked() {
            if let Some(c) = sel {
                self.toggle_link(c.id, now);
            }
        }
    }

    pub fn toggle_link(&mut self, id: CueId, now: f64) {
        let linked = self.project.workspace.find(id).map(|c| c.action.is_linked()).unwrap_or(false);
        let r = if linked { self.project.workspace.separate(id).map(|(_, l)| format!("Separated: the lights are now cue {}", self.project.workspace.find(l).map(|c| c.label()).unwrap_or_default())) } else { self.project.workspace.link(id).map(|s| { self.show_rt.sel = Some(s); "Linked: one GO now fires the sound and the lights".to_string() }) };
        match r {
            Ok(m) => self.notify(m, now),
            Err(e) => self.notify(e, now),
        }
        self.show_rt.engine.sync(&self.project.workspace);
        self.show_rt.last_check = -10.0;
    }

    fn mode_toggle(&mut self, ui: &mut Ui) {
        let show = self.show_rt.show_mode;
        let (txt, fill) = if show { ("🔒 SHOW MODE", Color32::from_rgb(160, 40, 40)) } else { ("✏ EDIT MODE", Color32::from_rgb(60, 90, 150)) };
        if ui.add(egui::Button::new(RichText::new(txt).strong().color(Color32::WHITE)).fill(fill)).on_hover_text("Show Mode locks editing during the performance; GO, stop and panic still work, and so does outside control").clicked() {
            self.show_rt.show_mode = !show;
        }
    }

    // ------------------------------------------------------------------ 4. sidebar

    fn sidebar(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "Transport");
        let w = ui.available_width();
        let big = |t: &str| egui::Button::new(RichText::new(t).size(15.0)).min_size(egui::vec2(w, 30.0));
        if ui.add(big("⏮ Reset")).on_hover_text("Stop everything at once, playheads back to the top").clicked() {
            self.cmd(Command::Reset);
            self.reset_stage();
            self.show_rt.show_started = None;
        }
        if ui.add_enabled(!self.show_rt.light_history.is_empty(), big("↶ Lighting Back")).on_hover_text(self.back_key_hint()).clicked() {
            self.lighting_back(now);
        }
        if ui.add(big("⏸ Pause All")).on_hover_text("P").clicked() {
            self.cmd(Command::Pause(None));
        }
        if ui.add(big("▶ Resume All")).on_hover_text("P").clicked() {
            self.cmd(Command::Resume(None));
        }
        let panic = egui::Button::new(RichText::new("⏹ PANIC").size(17.0).strong().color(Color32::WHITE)).fill(PANIC_RED).min_size(egui::vec2(w, 38.0));
        if ui.add(panic).on_hover_text("Fade everything out over the panic time (Esc). Twice = stop now").clicked() {
            self.panic(now);
        }
        if ui.add(big("✋ Hard stop")).on_hover_text("Stop everything at once, keep the playhead").clicked() {
            self.cmd(Command::HardStop(None));
        }
        ui.horizontal(|ui| {
            let sel = self.show_rt.sel;
            if ui.add_enabled(sel.is_some(), egui::Button::new("👁 Preview")).on_hover_text("Run the selected cue on its own: no pre-wait, no chain, playhead stays").clicked() {
                self.cmd(Command::Preview(sel.unwrap()));
            }
            if ui.add_enabled(sel.is_some(), egui::Button::new("🎧 Audition")).on_hover_text("Hear the selected cue's sound on the monitor / audition output without touching the live stage").clicked() {
                self.cmd(Command::Audition(sel.unwrap()));
            }
        });
        ui.separator();
        heading(ui, "Masters");
        ui.horizontal(|ui| {
            for (label, v) in [("Sound", &mut self.show_rt.sound_master), ("Lighting\ngrand master", &mut self.show_rt.grand_master)] {
                ui.vertical(|ui| {
                    ui.set_width(95.0);
                    ui.label(RichText::new(label).size(12.0));
                    ui.add(egui::Slider::new(v, 0.0..=1.0).vertical().show_value(false));
                    ui.label(format!("{:.0}%", *v * 100.0));
                });
            }
        });
        ui.separator();
        heading(ui, "Mode");
        self.mode_toggle(ui);
        ui.checkbox(&mut self.show_rt.live_add, "Live Add Sound (rehearsal)").on_hover_text("Allows adding new sound cues in Show Mode. Nothing that exists can be changed or deleted.");
        ui.label(RichText::new(if self.show_rt.show_mode { "Editing is locked. GO, stop, panic and outside control still work." } else { "You can change cues. Switch to Show Mode for the performance." }).size(11.0).color(Color32::from_gray(140)));
        ui.separator();
        heading(ui, "Connection");
        self.connection_badge(ui);
        ui.separator();
        heading(ui, "Override Controls");
        let ov = &mut self.project.workspace.settings.overrides;
        ui.checkbox(&mut ov.osc_in, "OSC in");
        ui.checkbox(&mut ov.osc_out, "OSC out & network cues");
        ui.checkbox(&mut ov.midi_in, "MIDI in");
        ui.checkbox(&mut ov.msc_in, "MIDI Show Control in");
        ui.checkbox(&mut ov.dmx_in, "DMX in (Art-Net / sACN)");
        ui.checkbox(&mut ov.audio_out, "Sound out");
        ui.separator();
        heading(ui, &format!("Warnings ({})", self.show_rt.warnings.len()));
        if self.show_rt.warnings.is_empty() {
            ui.label(RichText::new("✔ Every cue can run").color(Color32::from_rgb(90, 170, 90)));
        }
        for w in self.show_rt.warnings.iter().take(30) {
            ui.label(RichText::new(w).size(11.5).color(if w.starts_with('✖') { Color32::from_rgb(220, 80, 70) } else { Color32::from_rgb(200, 150, 40) }));
        }
        if !self.show_rt.log.is_empty() {
            ui.separator();
            heading(ui, "Show log");
            for l in self.show_rt.log.iter().take(12) {
                ui.label(RichText::new(l).size(11.0).color(Color32::from_gray(140)));
            }
        }
    }

    // ------------------------------------------------------------------ 4. active cues

    fn active_cues(&mut self, ui: &mut Ui) {
        heading(ui, "Active Cues");
        let ws = &self.project.workspace;
        let rows: Vec<(CueId, String, bool, CueState, f32, f64, Option<f64>, bool)> = self
            .show_rt
            .engine
            .active()
            .iter()
            .filter_map(|i| {
                ws.find(i.cue).map(|c| {
                    let pre = i.state == CueState::PreWait;
                    (c.id, c.label(), c.action.audio().is_some(), i.state, i.progress(), if pre { i.elapsed } else { i.run_t }, if pre { Some(i.pre_wait) } else { i.length }, i.preview)
                })
            })
            .collect();
        if rows.is_empty() {
            ui.label(RichText::new("Nothing running.").color(Color32::from_gray(140)));
            return;
        }
        let mut act: Option<(CueId, u8)> = None;
        egui::ScrollArea::vertical().id_salt("active").auto_shrink([false, false]).show(ui, |ui| {
            for (cue, label, audio, state, p, t, len, preview) in rows {
                let time = match len {
                    Some(l) => format!("{} / {}   −{}", mmss(t), mmss(l), mmss((l - t).max(0.0))),
                    None => mmss(t),
                };
                egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let phase = match state {
                            CueState::PreWait => " (pre-wait)",
                            CueState::Paused => " (paused)",
                            CueState::TailingOut => " (fading out)",
                            CueState::Panicked => " (panic)",
                            _ => "",
                        };
                        ui.label(RichText::new(format!("{}Cue {label}{phase}", if preview { "👁 " } else { "" })).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✖").on_hover_text("Hard stop").clicked() {
                                act = Some((cue, 0));
                            }
                            if ui.small_button("⏹").on_hover_text("Stop (fade)").clicked() {
                                act = Some((cue, 1));
                            }
                            let paused = state == CueState::Paused;
                            if ui.small_button(if paused { "▶" } else { "⏸" }).clicked() {
                                act = Some((cue, if paused { 3 } else { 2 }));
                            }
                            if audio {
                                ui.label("🔊");
                            }
                        });
                    });
                    let color = match state {
                        CueState::PreWait => Color32::from_rgb(220, 180, 60),
                        CueState::TailingOut | CueState::Panicked => Color32::from_rgb(200, 80, 70),
                        CueState::Paused => Color32::from_rgb(220, 140, 50),
                        _ => GO_GREEN,
                    };
                    ui.add(egui::ProgressBar::new(p).fill(color).text(RichText::new(format!("{time}   ({:.0}%)", p * 100.0)).color(Color32::WHITE)).desired_height(16.0));
                });
            }
        });
        if let Some((cue, a)) = act {
            self.cmd(match a {
                0 => Command::HardStop(Some(cue)),
                1 => Command::Stop(Some(cue)),
                2 => Command::Pause(Some(cue)),
                _ => Command::Resume(Some(cue)),
            });
        }
    }

    // ------------------------------------------------------------------ 2. cue list / cart

    fn status_of(&self, c: &Cue) -> (Color32, &'static str, String) {
        let (st, p) = self.show_rt.engine.status(c.id);
        let f = self.show_rt.engine.flags.get(&c.id).cloned().unwrap_or_default();
        let pct = format!("{:.0}%", p * 100.0);
        match st {
            CueState::Running => (Color32::from_rgb(52, 168, 72), "▶", format!("running {pct}")),
            CueState::PreWait => (Color32::from_rgb(225, 185, 40), "⏳", format!("pre-wait {pct}")),
            CueState::Paused => (Color32::from_rgb(230, 140, 40), "⏸", "paused".into()),
            CueState::TailingOut => (Color32::from_rgb(140, 100, 190), "↘", "fading out".into()),
            CueState::Panicked => (Color32::from_rgb(200, 50, 50), "⏹", "panicked".into()),
            CueState::Loaded => (Color32::from_rgb(70, 130, 200), "⤓", "loaded to a time".into()),
            _ => {
                if let Some(b) = f.broken {
                    (Color32::from_rgb(200, 50, 50), "✖", format!("broken: {b}"))
                } else if f.disarmed {
                    (Color32::from_rgb(120, 120, 120), "○", "disarmed".into())
                } else if f.overridden {
                    (Color32::from_rgb(120, 120, 120), "⊘", "output switched off in Override Controls".into())
                } else if let Some(w) = f.warning {
                    (Color32::from_rgb(225, 185, 40), "⚠", w)
                } else if st == CueState::Completed {
                    (Color32::from_rgb(110, 110, 110), "✔", "completed".into())
                } else {
                    (Color32::TRANSPARENT, "", String::new())
                }
            }
        }
    }

    fn describe(&self, c: &Cue) -> String {
        let ws = &self.project.workspace;
        let name_of = |id: CueId| ws.find(id).map(|x| x.label()).unwrap_or_else(|| "?".into());
        match &c.action {
            CueAction::Audio(a) => std::path::Path::new(&a.file).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "(no file)".into()),
            CueAction::Fade { target, volume_db, .. } => format!("{} → {volume_db:.0} dB", if *target == 0 { "all sound".into() } else { name_of(*target) }),
            CueAction::Stage { scene, moves } => {
                let s = scene.and_then(|i| self.project.scenes.get(i)).map(|s| s.name.clone());
                match (s, moves.len()) {
                    (Some(s), 0) => s,
                    (Some(s), n) => format!("{s} + {n} move(s)"),
                    (None, n) => format!("{n} stage move(s)"),
                }
            }
            CueAction::Lighting { look } => format!("look: {} lit", look.iter().filter(|l| l.intensity > 0.01).count()),
            CueAction::LinkedAudioLighting { audio, look, light_fade, .. } => format!(
                "{} + look ({} lit, {:.1} s)",
                std::path::Path::new(&audio.file).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "(no sound)".into()),
                look.iter().filter(|l| l.intensity > 0.01).count(),
                light_fade
            ),
            CueAction::Network { .. } => match c.action.target() {
                Target::Patch(p) => format!("OSC → {p}"),
                _ => "OSC".into(),
            },
            CueAction::Group { mode, children } => format!("{} · {} cues", mode.label().split(" – ").next().unwrap_or(""), children.len()),
            CueAction::Stop { target, .. } => {
                if *target == 0 {
                    "everything".into()
                } else {
                    name_of(*target)
                }
            }
            CueAction::Start { target } | CueAction::Goto { target } => name_of(*target),
            CueAction::Arm { target, arm } => format!("{} {}", if *arm { "arm" } else { "disarm" }, name_of(*target)),
            CueAction::Custom { endpoint, message } => format!("{endpoint} ← {message}"),
            CueAction::Memo | CueAction::Wait => String::new(),
        }
    }

    fn cue_table(&mut self, ui: &mut Ui, now: f64) {
        let edit = !self.show_rt.show_mode;
        ui.horizontal_wrapped(|ui| {
            let ws = &self.project.workspace;
            let mut pick = None;
            for (i, l) in ws.lists.iter().enumerate() {
                if ui.selectable_label(self.show_rt.container == Container::List(i), RichText::new(format!("📋 {}", l.name)).size(14.0)).clicked() {
                    pick = Some(Container::List(i));
                }
            }
            for (i, l) in ws.carts.iter().enumerate() {
                if ui.selectable_label(self.show_rt.container == Container::Cart(i), RichText::new(format!("🎛 {}", l.name)).size(14.0)).clicked() {
                    pick = Some(Container::Cart(i));
                }
            }
            if let Some(c) = pick {
                self.show_rt.container = c;
                if let Container::List(i) = c {
                    self.show_rt.active_list = i;
                }
            }
            if edit {
                ui.menu_button("➕ List / cart", |ui| {
                    if ui.button("New cue list").clicked() {
                        let id = self.project.workspace.take_id();
                        let n = self.project.workspace.lists.len() + 1;
                        self.project.workspace.lists.push(CueList { id, name: format!("Cue List {n}"), cues: Vec::new() });
                        ui.close();
                    }
                    if ui.button("New cue cart").clicked() {
                        let id = self.project.workspace.take_id();
                        let n = self.project.workspace.carts.len() + 1;
                        self.project.workspace.carts.push(stagecraft_showcontrol::model::CueCart { id, name: format!("Cart {n}"), columns: 4, cues: Vec::new() });
                        ui.close();
                    }
                });
                match self.show_rt.container {
                    Container::List(i) => {
                        if let Some(l) = self.project.workspace.lists.get_mut(i) {
                            ui.add(egui::TextEdit::singleline(&mut l.name).desired_width(140.0));
                        }
                    }
                    Container::Cart(i) => {
                        if let Some(l) = self.project.workspace.carts.get_mut(i) {
                            ui.add(egui::TextEdit::singleline(&mut l.name).desired_width(120.0));
                            ui.add(egui::DragValue::new(&mut l.columns).range(1..=8).prefix("columns "));
                        }
                    }
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(edit, |ui| {
                ui.menu_button(RichText::new("➕ Add cue").strong(), |ui| self.add_menu(ui, false, now));
                let sel_group = self.show_rt.sel.and_then(|id| self.project.workspace.find(id)).map(|c| c.is_group()).unwrap_or(false);
                if sel_group {
                    ui.menu_button("➕ Add inside group", |ui| self.add_menu(ui, true, now));
                }
                let sel = self.show_rt.sel;
                if ui.add_enabled(sel.is_some(), egui::Button::new("🗂 Put in a group")).on_hover_text("Wrap the selected cue in a new group cue").clicked() {
                    self.wrap_in_group(sel.unwrap());
                }
                if ui.add_enabled(sel.is_some(), egui::Button::new("⧉")).on_hover_text("Duplicate").clicked() {
                    self.duplicate_cue(sel.unwrap());
                }
                if ui.add_enabled(sel.is_some(), egui::Button::new("⬆")).on_hover_text("Move up").clicked() {
                    self.project.workspace.shift(sel.unwrap(), -1);
                }
                if ui.add_enabled(sel.is_some(), egui::Button::new("⬇")).on_hover_text("Move down").clicked() {
                    self.project.workspace.shift(sel.unwrap(), 1);
                }
                if ui.add_enabled(sel.is_some(), egui::Button::new("🗑")).on_hover_text("Delete").clicked() {
                    self.project.workspace.remove(sel.unwrap());
                    self.show_rt.sel = None;
                    self.show_rt.engine.sync(&self.project.workspace);
                }
            });
            ui.label(RichText::new("Click: select & stand by · Space GO · P pause · Esc panic").size(11.0).color(Color32::from_gray(140)));
        });
        ui.separator();
        match self.show_rt.container {
            Container::Cart(i) => self.cart_grid(ui, i),
            Container::List(i) => self.list_table(ui, i),
        }
    }

    fn list_table(&mut self, ui: &mut Ui, list: usize) {
        let rows: Vec<(usize, Cue)> = self.project.workspace.rows(Container::List(list)).into_iter().map(|(d, c)| (d, c.clone())).collect();
        if rows.is_empty() {
            ui.add_space(10.0);
            ui.label(RichText::new("No cues yet. ➕ Add cue makes sound, lighting, stage, network, group and other cues.").color(Color32::from_gray(150)));
            return;
        }
        let q = self.show_rt.search.to_lowercase();
        let ph = self.show_rt.engine.playhead(list);
        let sel = self.show_rt.sel;
        let mut click = None;
        let mut toggle = None;
        let mut hide_below: Option<usize> = None;
        egui::ScrollArea::both().id_salt(("cue_table", list)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new(("cues", list)).num_columns(9).striped(true).spacing([10.0, 5.0]).min_row_height(24.0).show(ui, |ui| {
                for h in ["", "Status", "Number", "Name", "Description", "Pre-wait", "Duration", "Post-wait", "Continue Mode"] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for (depth, c) in &rows {
                    if let Some(d) = hide_below {
                        if *depth > d {
                            continue;
                        }
                        hide_below = None;
                    }
                    if self.show_rt.collapsed.contains(&c.id) {
                        hide_below = Some(*depth);
                    }
                    if !q.is_empty() && !(c.name.to_lowercase().contains(&q) || c.cue_number.to_lowercase().contains(&q) || c.notes.to_lowercase().contains(&q)) {
                        continue;
                    }
                    let is_ph = ph == Some(c.id);
                    ui.label(if is_ph { RichText::new("▶").strong().size(16.0).color(ACCENT) } else { RichText::new("") });
                    let (fill, glyph, hover) = self.status_of(c);
                    status_disc(ui, fill, glyph, &hover);
                    ui.label(RichText::new(format!("{} {}", c.prefix(), c.cue_number).trim()).strong());
                    ui.horizontal(|ui| {
                        ui.add_space(*depth as f32 * 18.0);
                        if c.is_group() {
                            let open = !self.show_rt.collapsed.contains(&c.id);
                            if ui.small_button(if open { "▾" } else { "▸" }).clicked() {
                                toggle = Some(c.id);
                            }
                        }
                        if let Some(col) = c.color {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(6.0, 18.0), Sense::hover());
                            ui.painter().rect_filled(r, 2.0, Color32::from_rgb(col[0], col[1], col[2]));
                        }
                        let mut t = RichText::new(format!("{} {}", c.action.icon(), c.name));
                        if is_ph {
                            t = t.strong().color(ACCENT);
                        }
                        if !c.armed {
                            t = t.strikethrough();
                        }
                        let r = ui.selectable_label(sel == Some(c.id), t);
                        if r.clicked() {
                            click = Some(c.id);
                        }
                        if !c.notes.is_empty() {
                            r.on_hover_text(&c.notes);
                        }
                        badges(ui, c, &self.project.workspace);
                    });
                    ui.label(self.describe(c));
                    let secs = |s: f32| if s > 0.0 { mmss(s as f64) } else { "–".into() };
                    ui.label(secs(c.pre_wait));
                    let live_t = self.show_rt.engine.active().iter().find(|i| i.cue == c.id && !i.preview && matches!(i.state, CueState::Running | CueState::Paused | CueState::TailingOut)).map(|i| (i.run_t, i.length));
                    let dur = if let Some((t, Some(l))) = live_t {
                        format!("{} / −{}", mmss(t), mmss((l - t).max(0.0)))
                    } else {
                        match &c.action {
                        CueAction::Audio(a) | CueAction::LinkedAudioLighting { audio: a, .. } => self.audio_len(c.id, a).map(|s| mmss(s as f64)).unwrap_or("…".into()),
                        a if a.is_timed() => secs(c.duration),
                        _ => "–".into(),
                    }
                    };
                    ui.label(dur);
                    ui.label(secs(c.post_wait));
                    ui.label(match c.continue_mode {
                        ContinueMode::DoNotContinue => RichText::new("Manual").color(Color32::from_gray(140)),
                        ContinueMode::AutoContinue => RichText::new("↓ Auto-continue").color(Color32::from_rgb(70, 140, 220)),
                        ContinueMode::AutoFollow => RichText::new("↓ Auto-follow").color(Color32::from_rgb(70, 140, 220)),
                    });
                    ui.end_row();
                }
            });
        });
        if let Some(id) = toggle {
            if let Some(k) = self.show_rt.collapsed.iter().position(|x| *x == id) {
                self.show_rt.collapsed.remove(k);
            } else {
                self.show_rt.collapsed.push(id);
            }
        }
        if let Some(id) = click {
            self.show_rt.sel = Some(id);
            self.cmd(Command::SetPlayhead { list, cue: Some(id) });
        }
    }

    pub fn audio_len(&self, id: CueId, a: &AudioParams) -> Option<f32> {
        let (k, _) = self.audio_source(id, a)?;
        let clip = self.show_rt.audio.as_ref()?.clip(&k)?.ok()?;
        Some(if a.end > a.start { a.end - a.start } else { clip.secs - a.start.min(clip.secs) })
    }

    fn cart_grid(&mut self, ui: &mut Ui, cart: usize) {
        let Some(c) = self.project.workspace.carts.get(cart).cloned() else { return };
        if c.cues.is_empty() {
            ui.label(RichText::new("The cart is a grid of pads for spot effects – doorbells, thunder, phone rings – fired whenever you like. Carts have no playhead and no chains. ➕ Add cue puts a pad here.").color(Color32::from_gray(150)));
            return;
        }
        let cols = c.columns.max(1) as usize;
        let w = ((ui.available_width() - 8.0 * cols as f32) / cols as f32).max(90.0);
        let sel = self.show_rt.sel;
        let mut fire = None;
        let mut pick = None;
        egui::ScrollArea::vertical().id_salt(("cart", cart)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new(("cartgrid", cart)).spacing([8.0, 8.0]).show(ui, |ui| {
                for (k, cue) in c.cues.iter().enumerate() {
                    let (st, p) = self.show_rt.engine.status(cue.id);
                    let base = cue.color.unwrap_or([52, 58, 72]);
                    let running = matches!(st, CueState::Running | CueState::PreWait | CueState::TailingOut);
                    let fill = if running { GO_GREEN } else { Color32::from_rgb(base[0], base[1], base[2]) };
                    let key = if cue.triggers.hotkey.is_empty() { String::new() } else { format!("  [{}]", cue.triggers.hotkey) };
                    let txt = RichText::new(format!("{}{key}\n{} {}{}", cue.cue_number, cue.action.icon(), cue.name, if running { format!("\n{:.0}%", p * 100.0) } else { String::new() })).size(15.0).color(Color32::WHITE);
                    let mut b = egui::Button::new(txt).fill(fill).min_size(egui::vec2(w, 84.0));
                    if sel == Some(cue.id) {
                        b = b.stroke(egui::Stroke::new(3.0, ACCENT));
                    }
                    let r = ui.add(b);
                    if r.clicked() {
                        fire = Some((cue.id, running));
                        pick = Some(cue.id);
                    }
                    if r.secondary_clicked() {
                        pick = Some(cue.id);
                    }
                    if (k + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
        });
        if let Some(id) = pick {
            self.show_rt.sel = Some(id);
        }
        if let Some((id, running)) = fire {
            self.cmd(if running { Command::Stop(Some(id)) } else { Command::Trigger(id) });
        }
    }

    // ------------------------------------------------------------------ editing

    fn add_menu(&mut self, ui: &mut Ui, inside: bool, now: f64) {
        if ui.button("🔊 Audio (sound file)…").clicked() {
            ui.close();
            if let Some(p) = rfd::FileDialog::new().add_filter("Sound", &["wav", "mp3", "ogg", "flac", "aif", "aiff"]).pick_file() {
                let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                self.insert_cue(CueAction::Audio(AudioParams { file: p.to_string_lossy().to_string(), ..Default::default() }), &name, inside);
                self.preload_audio();
            }
            return;
        }
        if ui.button("🔗 Sound + Lights (linked; records the current look)…").on_hover_text("One cue whose GO plays a sound and fades the lights to the look showing now").clicked() {
            ui.close();
            if let Some(p) = rfd::FileDialog::new().add_filter("Sound", &["wav", "mp3", "ogg", "flac", "aif", "aiff"]).pick_file() {
                let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let look = self.record_look();
                let audio = AudioParams { file: p.to_string_lossy().to_string(), ..Default::default() };
                self.insert_cue(CueAction::LinkedAudioLighting { audio, look, sound_offset: 0.0, light_offset: 0.0, light_fade: 3.0 }, &name, inside);
                if let Some(c) = self.show_rt.sel.and_then(|id| self.project.workspace.find_mut(id)) {
                    c.link_mode = stagecraft_showcontrol::model::LinkMode::Linked;
                }
                self.preload_audio();
            }
            return;
        }
        let patch = self.project.workspace.network_patches.first().map(|p| p.name.clone()).unwrap_or_default();
        let look = self.record_look();
        let mut make: Option<(CueAction, &str)> = None;
        for (label, action, name) in [
            ("📉 Fade (volume / pitch)", CueAction::Fade { target: 0, volume_db: -60.0, rate: None, stop: true }, "Fade out sound"),
            ("🎭 Stage (scene change, flying, revolve, lifts, lamps, bells, haze)", CueAction::Stage { scene: None, moves: Vec::new() }, "Stage change"),
            ("💡 Lighting (records the current look)", CueAction::Lighting { look }, "Lighting look"),
            ("📡 Network (OSC to QLab, Eos…)", CueAction::Network { patch, host: String::new(), port: 0, address: "/go".into(), args: String::new() }, "Network message"),
            ("🗂 Group", CueAction::Group { mode: GroupMode::Timeline, children: Vec::new() }, "Group"),
            ("⏹ Stop", CueAction::Stop { target: 0, hard: false }, "Stop everything"),
            ("▶ Start another cue", CueAction::Start { target: 0 }, "Start"),
            ("➡ Goto (move the playhead)", CueAction::Goto { target: 0 }, "Goto"),
            ("🔒 Arm / disarm a cue", CueAction::Arm { target: 0, arm: true }, "Arm"),
            ("⏱ Wait", CueAction::Wait, "Wait"),
            ("🔌 Custom (raw UDP / TCP / serial message)", CueAction::Custom { endpoint: self.project.workspace.connections.custom.first().map(|e| e.name.clone()).unwrap_or_default(), message: "GO\\r\\n".into() }, "Custom trigger"),
            ("📝 Memo", CueAction::Memo, "Memo"),
        ] {
            if ui.button(label).clicked() {
                make = Some((action, name));
                ui.close();
            }
        }
        if let Some((a, n)) = make {
            self.insert_cue(a, n, inside);
            self.notify("Cue added – set it up in the inspector", now);
        }
    }

    fn insert_cue(&mut self, action: CueAction, name: &str, inside: bool) {
        let cont = self.show_rt.container;
        let ws = &mut self.project.workspace;
        let id = ws.take_id();
        let number = match cont {
            Container::Cart(i) => format!("C{}", ws.carts.get(i).map(|c| c.cues.len()).unwrap_or(0) + 1),
            Container::List(_) => ws.next_number(),
        };
        let c = Cue::new(id, &number, name, action);
        let sel = self.show_rt.sel.filter(|s| ws.locate(*s).map(|l| l.container == cont).unwrap_or(false));
        if inside {
            if let Some(g) = sel.and_then(|s| ws.find_mut(s)).and_then(|g| g.children_mut()) {
                g.push(c);
                self.show_rt.sel = Some(id);
                return;
            }
        }
        ws.insert_after(sel, cont, c);
        self.show_rt.sel = Some(id);
        self.show_rt.engine.sync(&self.project.workspace);
    }

    fn wrap_in_group(&mut self, id: CueId) {
        let ws = &mut self.project.workspace;
        let Some(loc) = ws.locate(id) else { return };
        let gid = ws.take_id();
        let Some(c) = ws.remove(id) else { return };
        let g = Cue::new(gid, &format!("G{gid}"), &format!("Group: {}", c.name), CueAction::Group { mode: GroupMode::Timeline, children: vec![c] });
        let v = match loc.parent {
            Some(p) => ws.find_mut(p).and_then(|x| x.children_mut()),
            None => ws.container_mut(loc.container),
        };
        if let Some(v) = v {
            let at = loc.index.min(v.len());
            v.insert(at, g);
        }
        self.show_rt.sel = Some(gid);
        self.show_rt.engine.sync(&self.project.workspace);
    }

    fn duplicate_cue(&mut self, id: CueId) {
        fn renumber(c: &mut Cue, ws: &mut Workspace) {
            c.id = ws.take_id();
            if let Some(ch) = c.children_mut() {
                for k in ch.iter_mut() {
                    renumber(k, ws);
                }
            }
        }
        let ws = &mut self.project.workspace;
        let Some(mut c) = ws.find(id).cloned() else { return };
        renumber(&mut c, ws);
        if !c.cue_number.is_empty() {
            c.cue_number = ws.sub_number(&c.cue_number, false);
        }
        let cont = ws.locate(id).map(|l| l.container).unwrap_or(Container::List(0));
        let new = c.id;
        ws.insert_after(Some(id), cont, c);
        self.show_rt.sel = Some(new);
    }
}
