// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Adding sound cues on the fly – while rehearsing or while the show runs. The "Add Sound
//! Cue" button, Ctrl+Shift+A, or dropping sound files on any Stagecraft window makes local
//! audio cues (no network, no other software) after the selected cue, or as cart pads, then
//! opens a quick window to set them up. Running cues are never disturbed. In Show Mode this
//! needs the "Live Add Sound" switch; nothing that already exists can be changed there.

use crate::app::*;
use crate::show::*;
use egui::{Color32, RichText};
use std::path::PathBuf;

const SOUND_EXT: [&str; 7] = ["wav", "mp3", "ogg", "flac", "aif", "aiff", "wave"];

pub fn is_sound(p: &std::path::Path) -> bool {
    p.extension().map(|e| SOUND_EXT.contains(&e.to_string_lossy().to_lowercase().as_str())).unwrap_or(false)
}

impl App {
    fn may_add_sound(&mut self, now: f64) -> bool {
        if self.show_rt.show_mode && !self.show_rt.live_add {
            self.notify("Show Mode: switch on Live Add Sound (sidebar) to add sound cues during the show", now);
            return false;
        }
        true
    }

    /// Choose sound files with the system's file picker and add them as cues.
    pub fn pick_and_add_sounds(&mut self, now: f64) {
        if !self.may_add_sound(now) {
            return;
        }
        if let Some(files) = rfd::FileDialog::new().add_filter("Sound", &SOUND_EXT).set_title("Add Sound Cue").pick_files() {
            self.add_sound_files(files, now);
        }
    }

    /// Make an audio cue for each file: in the cart showing, or after the selected cue (else
    /// after the standby cue, else at the end) of the active cue list.
    pub fn add_sound_files(&mut self, files: Vec<PathBuf>, now: f64) -> Vec<CueId> {
        let files: Vec<PathBuf> = files.into_iter().filter(|p| is_sound(p)).collect();
        if files.is_empty() || !self.may_add_sound(now) {
            return Vec::new();
        }
        let cont = self.show_rt.container;
        let list = self.show_rt.active_list;
        let ws = &mut self.project.workspace;
        let mut after = self.show_rt.sel.filter(|s| ws.locate(*s).map(|l| l.container == cont).unwrap_or(false));
        if after.is_none() {
            if let Container::List(_) = cont {
                after = self.show_rt.engine.playhead(list).and_then(|p| ws.locate(p).map(|_| p));
            }
        }
        let mut made = Vec::new();
        for f in files {
            let id = ws.take_id();
            let number = match cont {
                Container::Cart(i) => format!("C{}", ws.carts.get(i).map(|c| c.cues.len()).unwrap_or(0) + 1),
                Container::List(_) => {
                    // Between the selected cue and the next: 3 → 3.1, 3.2 …
                    let base = after.and_then(|a| ws.find(a)).map(|c| c.cue_number.clone()).filter(|n| n.parse::<f32>().is_ok());
                    match base {
                        Some(b) => {
                            let mut k = 1;
                            while ws.find_number(&format!("{b}.{k}")).is_some() {
                                k += 1;
                            }
                            format!("{b}.{k}")
                        }
                        None => ws.next_number(),
                    }
                }
            };
            let name = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Sound".into());
            let c = Cue::new(id, &number, &name, CueAction::Audio(AudioParams { file: f.to_string_lossy().to_string(), ..Default::default() }));
            ws.insert_after(after, cont, c);
            after = Some(id);
            made.push(id);
        }
        self.show_rt.engine.sync(&self.project.workspace);
        self.preload_audio();
        if let Some(first) = made.first() {
            self.show_rt.sel = Some(*first);
            self.show_rt.quick_cue = Some(*first);
        }
        self.show_rt.last_check = -10.0;
        let n = made.len();
        self.show_rt.note(format!("Added {n} sound cue{}", if n == 1 { "" } else { "s" }));
        self.notify(format!("Added {n} sound cue{} – set it up in the window, or just press GO", if n == 1 { "" } else { "s" }), now);
        made
    }

    /// Sound files dropped on a window.
    pub fn handle_dropped_files(&mut self, ctx: &egui::Context, now: f64) {
        let files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        let sounds: Vec<PathBuf> = files.into_iter().filter(|p| is_sound(p)).collect();
        if !sounds.is_empty() {
            if !self.show_rt.operator && !self.show_rt.player_detached {
                self.show_rt.operator = true;
            }
            self.add_sound_files(sounds, now);
        }
    }

    /// Show keys that work in any Stagecraft window: Space GO, P pause / resume, Esc panic,
    /// Ctrl+Shift+A add sound cue, F1 manual.
    pub fn player_keys(&mut self, ctx: &egui::Context, now: f64) {
        self.global_keys(ctx, now);
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (space, p, esc) = ctx.input(|i| (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::P) && !i.modifiers.command, i.key_pressed(egui::Key::Escape)));
        if space {
            self.go();
        }
        if p {
            let active = self.show_rt.engine.active();
            let paused = !active.is_empty() && active.iter().all(|i| i.state == CueState::Paused);
            self.cmd(if paused { Command::Resume(None) } else { Command::Pause(None) });
        }
        if esc && self.show_rt.is_running() {
            self.panic(now);
        }
        if self.back_key_pressed(ctx, true) {
            self.lighting_back(now);
        }
    }

    /// The Lighting Back key (Backspace and / or Shift+Left, as set in Show settings).
    /// `shift_left` = whether Shift+Left may count here (not where it nudges set pieces).
    pub fn back_key_pressed(&self, ctx: &egui::Context, shift_left: bool) -> bool {
        use stagecraft_showcontrol::model::BackKey;
        let k = self.project.workspace.settings.light_back_key;
        ctx.input(|i| {
            let bs = i.key_pressed(egui::Key::Backspace) && !i.modifiers.command && !i.modifiers.alt;
            let sl = shift_left && i.modifiers.shift && !i.modifiers.command && i.key_pressed(egui::Key::ArrowLeft);
            match k {
                BackKey::Both => bs || sl,
                BackKey::Backspace => bs,
                BackKey::ShiftLeft => sl,
            }
        })
    }

    /// Keys and drops for every window: dropped sound files, Ctrl+Shift+A, F1.
    pub fn global_keys(&mut self, ctx: &egui::Context, now: f64) {
        self.handle_dropped_files(ctx, now);
        let add = ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::A));
        let help = ctx.input(|i| i.key_pressed(egui::Key::F1));
        if add {
            self.pick_and_add_sounds(now);
        }
        if help {
            self.show_rt.help_open = true;
        }
    }

    /// The quick set-up window for a just-added sound cue.
    pub fn quick_cue_window(&mut self, ctx: &egui::Context) {
        let Some(id) = self.show_rt.quick_cue else { return };
        if self.project.workspace.find(id).is_none() {
            self.show_rt.quick_cue = None;
            return;
        }
        let len = match self.project.workspace.find(id).and_then(|c| c.action.audio().cloned()) {
            Some(a) => self.audio_len(id, &a),
            None => None,
        };
        let look_now = self.record_look();
        let mut open = true;
        let mut done = false;
        let mut preview = false;
        egui::Window::new("🔊 New sound cue").open(&mut open).collapsible(false).resizable(false).default_width(380.0).pivot(egui::Align2::RIGHT_TOP).default_pos(ctx.content_rect().right_top() + egui::vec2(-20.0, 120.0)).show(ctx, |ui| {
            let Some(c) = self.project.workspace.find_mut(id) else { return };
            ui.label(RichText::new(match len {
                Some(l) => format!("Plays for {}", crate::showpanel::mmss(l as f64)),
                None => "Loading the sound…".into(),
            }).color(Color32::from_gray(150)));
            egui::Grid::new("quick").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
                ui.label("Cue number");
                ui.add(egui::TextEdit::singleline(&mut c.cue_number).desired_width(80.0));
                ui.end_row();
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(220.0));
                ui.end_row();
                ui.label("Pre-wait / post-wait");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut c.pre_wait).speed(0.05).range(0.0..=3600.0).suffix(" s"));
                    ui.add(egui::DragValue::new(&mut c.post_wait).speed(0.05).range(0.0..=3600.0).suffix(" s"));
                });
                ui.end_row();
                ui.label("Duration if it can't play");
                ui.add(egui::DragValue::new(&mut c.duration).speed(0.05).range(0.0..=3600.0).suffix(" s"));
                ui.end_row();
                ui.label("Continue");
                egui::ComboBox::from_id_salt("q_cmode").selected_text(c.continue_mode.label()).show_ui(ui, |ui| {
                    for m in ContinueMode::ALL {
                        ui.selectable_value(&mut c.continue_mode, m, m.label());
                    }
                });
                ui.end_row();
                ui.label("Second trigger");
                egui::ComboBox::from_id_salt("q_second").selected_text(c.second_trigger.label()).show_ui(ui, |ui| {
                    for m in SecondTrigger::ALL {
                        ui.selectable_value(&mut c.second_trigger, m, m.label());
                    }
                });
                ui.end_row();
                ui.label("Armed");
                ui.checkbox(&mut c.armed, "");
                ui.end_row();
                ui.label("On the next GO");
                ui.vertical(|ui| {
                    ui.radio_value(&mut c.keep_audio_playing, true, "Keep audio playing");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut c.keep_audio_playing, false, "Stop (fade out)");
                        if !c.keep_audio_playing {
                            ui.add(egui::DragValue::new(&mut c.stop_fade_duration).speed(0.05).range(0.0..=60.0).suffix(" s"));
                        }
                    });
                });
                ui.end_row();
                ui.label("Lights too");
                let mut linked = c.action.is_linked();
                if ui.checkbox(&mut linked, "Link: fade to the look showing now").on_hover_text("One GO plays this sound and fades the lights (a linked sound + lighting cue)").changed() {
                    let audio = c.action.audio().cloned().unwrap_or_default();
                    if linked {
                        c.action = CueAction::LinkedAudioLighting { audio, look: look_now.clone(), sound_offset: 0.0, light_offset: 0.0, light_fade: 3.0 };
                        c.link_mode = stagecraft_showcontrol::model::LinkMode::Linked;
                    } else {
                        c.action = CueAction::Audio(audio);
                        c.link_mode = stagecraft_showcontrol::model::LinkMode::Separate;
                    }
                }
                ui.end_row();
                if let Some(a) = c.action.audio_mut() {
                    ui.label("Volume");
                    ui.add(egui::Slider::new(&mut a.volume_db, -60.0..=12.0).suffix(" dB"));
                    ui.end_row();
                    ui.label("Fade in / out");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut a.fade_in).speed(0.05).range(0.0..=120.0).suffix(" s"));
                        ui.add(egui::DragValue::new(&mut a.fade_out).speed(0.05).range(0.0..=120.0).suffix(" s"));
                    });
                    ui.end_row();
                    ui.label("Output");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut a.route, Route::Foh, Route::Foh.label());
                        ui.selectable_value(&mut a.route, Route::Monitor, Route::Monitor.label());
                    });
                    ui.end_row();
                    ui.label("Loop");
                    ui.checkbox(&mut a.looped, "");
                    ui.end_row();
                }
                ui.label("Notes");
                ui.add(egui::TextEdit::singleline(&mut c.notes).desired_width(220.0));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                if ui.button("🎧 Audition").on_hover_text("Hear it on the monitor output").clicked() {
                    preview = true;
                }
                if ui.button(RichText::new("✔ Done").strong()).clicked() {
                    done = true;
                }
            });
        });
        if preview {
            self.cmd(Command::Audition(id));
        }
        if done || !open {
            self.show_rt.quick_cue = None;
        }
    }
}

impl App {
    /// Show protection: closing the main window while cues run, or while the Show Player is
    /// popped out, asks first – and can hide the editor so the Show Player carries on.
    pub fn close_protection(&mut self, ctx: &egui::Context) {
        if self.test_mode {
            return;
        }
        let req = ctx.input(|i| i.viewport().close_requested());
        let running = self.show_rt.is_running();
        if req && !self.show_rt.quit_ok && (running || self.show_rt.player_detached) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.show_rt.close_prompt = true;
        }
        if !self.show_rt.close_prompt {
            return;
        }
        let detached = self.show_rt.player_detached;
        egui::Window::new("⚠ The show is still on").collapsible(false).resizable(false).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.content_rect().center()).show(ctx, |ui| {
            ui.label(RichText::new(if running { "Cues are running. Closing this window would stop them." } else { "The Show Player is open in its own window." }).size(15.0));
            ui.add_space(6.0);
            if detached {
                if ui.button("🗕 Hide this window – keep the Show Player running").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    self.show_rt.close_prompt = false;
                }
            } else if ui.button("▶ Keep the show running").clicked() {
                self.show_rt.close_prompt = false;
            }
            if ui.button(RichText::new("⏹ Stop everything and quit").color(Color32::from_rgb(220, 90, 80))).clicked() {
                self.cmd(Command::HardStop(None));
                self.show_rt.quit_ok = true;
                self.show_rt.close_prompt = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if ui.button("Cancel").clicked() {
                self.show_rt.close_prompt = false;
            }
        });
    }
}
