// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Cue Stack / Show Control drawer: transport (GO, pause, panic), the cue list and its
//! inspector, the cue cart, and the Network I/O diagnostics; plus the workspace switch.

use crate::app::*;
use crate::model::*;
use crate::osc::OscMsg;
use crate::panels::{heading, ACCENT};
use crate::scene::fmt_len;
use crate::show::*;
use egui::{Color32, RichText, Ui};
use std::sync::Arc;

const GO_GREEN: Color32 = Color32::from_rgb(40, 150, 70);
const PANIC_RED: Color32 = Color32::from_rgb(170, 45, 45);

/// Ready-made OSC messages for network cues: (menu label, port, address, args).
const OSC_PRESETS: [(&str, u16, &str, &str); 8] = [
    ("QLab – GO", 53000, "/go", ""),
    ("QLab – start cue 1", 53000, "/cue/1/start", ""),
    ("QLab – panic", 53000, "/panic", ""),
    ("QLab – stop all", 53000, "/stop", ""),
    ("ETC Eos – fire cue 1/1", 8000, "/eos/cue/1/1/fire", ""),
    ("ETC Eos – GO", 8000, "/eos/key/go_0", ""),
    ("Bitfocus Companion – press page 1 button 1", 12321, "/press/bank/1/1", ""),
    ("Another Stagecraft 3D – GO", 53100, "/stagecraft/go", ""),
];

impl App {
    /// Set Design / Lighting & Rigging / Show Control: each opens the panels it needs.
    pub fn workspace_bar(&mut self, ui: &mut Ui) {
        let show = self.show_rt.drawer;
        let set = !show && !matches!(self.tab, LeftTab::Lighting | LeftTab::Patch);
        let rig = !show && matches!(self.tab, LeftTab::Lighting | LeftTab::Patch);
        if ui.selectable_label(set, "🛠 Set").on_hover_text("Set Design workspace: venue, pieces and scenes").clicked() {
            self.show_rt.drawer = false;
            if matches!(self.tab, LeftTab::Lighting | LeftTab::Patch) {
                self.tab = LeftTab::Library;
            }
            self.work_mode = true;
        }
        if ui.selectable_label(rig, "🔦 Rig").on_hover_text("Lighting & Rigging workspace: fixtures, rigging and DMX patch").clicked() {
            self.show_rt.drawer = false;
            self.tab = LeftTab::Lighting;
            self.show_beams = true;
        }
        if ui.selectable_label(show, "🎬 Show").on_hover_text("Show & Cue Control workspace: cue list, cart and network (Space = GO, Esc = panic)").clicked() {
            self.show_rt.drawer = !show;
            if !show {
                self.work_mode = false;
                self.preload_audio();
            }
        }
    }

    // ------------------------------------------------------------------ drawer

    pub fn cue_drawer(&mut self, ui: &mut Ui, now: f64) {
        self.transport(ui, now);
        ui.separator();
        let tab = self.show_rt.tab;
        if tab == DrawerTab::Network {
            egui::ScrollArea::vertical().id_salt("net_scroll").auto_shrink([false, false]).show(ui, |ui| self.network_tab(ui, now));
            return;
        }
        egui::Panel::right("cue_inspector").resizable(true).default_size(430.0).min_size(320.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("cue_insp").auto_shrink([false, false]).show(ui, |ui| self.cue_inspector(ui, now));
        });
        egui::CentralPanel::default().show(ui, |ui| {
            if tab == DrawerTab::Cart {
                self.cart_view(ui, now);
            } else {
                self.cue_list_view(ui, now);
            }
        });
    }

    fn transport(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal(|ui| {
            let next = self.project.show.cues.get(self.show_rt.playhead).map(|c| format!("{} · {}", c.number, c.name));
            let go = egui::Button::new(RichText::new("  GO  ").size(22.0).strong().color(Color32::WHITE)).fill(GO_GREEN).min_size(egui::vec2(110.0, 44.0));
            if ui.add_enabled(next.is_some(), go).on_hover_text("Fire the next cue (Space)").clicked() {
                self.go(now);
            }
            ui.vertical(|ui| {
                ui.label(RichText::new("Standing by").size(11.0).color(Color32::from_gray(150)));
                ui.label(RichText::new(next.unwrap_or("— end of list —".into())).size(15.0).strong().color(ACCENT));
            });
            ui.add_space(10.0);
            let p = self.show_rt.paused;
            if ui.button(if p { "▶ Resume" } else { "⏸ Pause" }).on_hover_text("Pause / resume everything (P)").clicked() {
                self.pause(!p);
            }
            let panic = egui::Button::new(RichText::new("⏹ Panic").strong().color(Color32::WHITE)).fill(PANIC_RED);
            if ui.add(panic).on_hover_text("Fade all sound out and stop every cue (Esc)").clicked() {
                self.panic(now);
            }
            if ui.button("↺ Reset stage").on_hover_text("Back to this scene's saved positions and lighting").clicked() {
                self.reset_stage();
            }
            ui.separator();
            let running = self.show_rt.active.len();
            let voices = self.show_rt.audio.as_ref().map(|a| a.mixer.lock().unwrap().voices.len()).unwrap_or(0);
            ui.label(RichText::new(format!("{running} running · {voices} sound{}", if voices == 1 { "" } else { "s" })).color(if running + voices > 0 { Color32::from_rgb(120, 210, 130) } else { Color32::from_gray(150) }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("✖").on_hover_text("Close the drawer").clicked() {
                    self.show_rt.drawer = false;
                }
                for (t, l) in [(DrawerTab::Network, "📡 Network I/O"), (DrawerTab::Cart, "🎛 Cue cart"), (DrawerTab::List, "📋 Cue list")] {
                    if ui.selectable_label(self.show_rt.tab == t, RichText::new(l).size(14.0)).clicked() {
                        self.show_rt.tab = t;
                        if t == DrawerTab::Network {
                            self.show_rt.net.refresh_ips();
                            self.show_rt.out_devices = crate::audio::output_devices();
                            self.show_rt.midi_devices = crate::midi::devices();
                        }
                    }
                }
            });
        });
    }

    /// Progress (0..1) of a running cue, and whether it's still in its pre-wait.
    fn progress(&self, id: u32) -> Option<(f32, bool)> {
        let a = self.show_rt.active.iter().find(|a| a.cue == id)?;
        let c = self.project.show.find(id)?;
        if !a.started {
            return Some(((a.t / c.pre_wait.max(1e-3)).min(1.0), true));
        }
        let t = a.t - c.pre_wait;
        let p = match (&c.kind, a.voice, &self.show_rt.audio) {
            (CueKind::Audio(_), Some(v), Some(au)) => {
                let m = au.mixer.lock().unwrap();
                m.voices.iter().find(|x| x.id == v).map(|x| x.position_secs() / x.length_secs().max(1e-3)).unwrap_or(1.0)
            }
            _ => match a.length {
                Some(l) if l > 0.0 => t / l,
                _ => 1.0,
            },
        };
        Some((p.clamp(0.0, 1.0), false))
    }

    fn add_menu(&mut self, ui: &mut Ui, cart: bool, now: f64) {
        let mut make: Option<CueKind> = None;
        let mut pick_audio = false;
        if ui.button("🔊 Audio (sound file)…").clicked() {
            pick_audio = true;
            ui.close();
        }
        if ui.button("📉 Fade (volume / pitch)").clicked() {
            make = Some(CueKind::Fade { target: 0, volume_db: -60.0, rate: None, stop: true });
            ui.close();
        }
        if ui.button("🎭 Stage (scene change, fly, revolve, lifts)").clicked() {
            make = Some(CueKind::Scenic { scene: None, moves: Vec::new() });
            ui.close();
        }
        if ui.button("💡 Lighting (record the current look)").clicked() {
            make = Some(CueKind::Lighting { look: self.record_look() });
            ui.close();
        }
        if ui.button("🗂 Group (fire several together)").clicked() {
            make = Some(CueKind::Group { children: Vec::new() });
            ui.close();
        }
        if ui.button("⏹ Stop").clicked() {
            make = Some(CueKind::Stop { target: 0 });
            ui.close();
        }
        if ui.button("📡 Network (OSC to QLab, Eos…)").clicked() {
            let s = &self.project.show.settings;
            make = Some(CueKind::Network { host: s.osc_out_host.clone(), port: s.osc_out_port, address: "/go".into(), args: String::new() });
            ui.close();
        }
        if pick_audio {
            if let Some(p) = rfd::FileDialog::new().add_filter("Sound", &["wav", "mp3", "ogg", "flac", "aif", "aiff"]).pick_file() {
                let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let kind = CueKind::Audio(AudioCue { file: p.to_string_lossy().to_string(), ..Default::default() });
                self.insert_cue(kind, &name, cart);
                self.preload_audio();
            }
        }
        if let Some(k) = make {
            let name = match &k {
                CueKind::Lighting { .. } => "Lighting look",
                CueKind::Fade { .. } => "Fade out sound",
                CueKind::Scenic { .. } => "Stage change",
                CueKind::Group { .. } => "Group",
                CueKind::Stop { .. } => "Stop everything",
                CueKind::Network { .. } => "Network message",
                CueKind::Audio(_) => "Sound",
            };
            self.insert_cue(k, name, cart);
            self.notify("Cue added – set it up on the right", now);
        }
    }

    fn insert_cue(&mut self, kind: CueKind, name: &str, cart: bool) {
        let show = &mut self.project.show;
        let id = show.take_id();
        let timed = matches!(kind, CueKind::Fade { .. } | CueKind::Scenic { .. } | CueKind::Lighting { .. });
        let number = if cart { format!("C{}", show.cart.len() + 1) } else { show.next_number() };
        let c = Cue { id, number, name: name.into(), kind, pre_wait: 0.0, duration: if timed { 3.0 } else { 0.0 }, post_wait: 0.0, follow: Follow::None, midi: None, notes: String::new(), color: None };
        let list = if cart { &mut show.cart } else { &mut show.cues };
        let at = match self.show_rt.sel {
            Some((c2, i)) if c2 == cart && i < list.len() => i + 1,
            _ => list.len(),
        };
        list.insert(at, c);
        self.show_rt.sel = Some((cart, at));
    }

    fn cue_list_view(&mut self, ui: &mut Ui, now: f64) {
        let mut act: Option<(&str, usize)> = None;
        ui.horizontal(|ui| {
            ui.menu_button(RichText::new("➕ Add cue").strong(), |ui| self.add_menu(ui, false, now));
            if let Some((false, i)) = self.show_rt.sel {
                if ui.button("⧉").on_hover_text("Duplicate").clicked() {
                    act = Some(("dup", i));
                }
                if ui.button("⬆").on_hover_text("Move up").clicked() {
                    act = Some(("up", i));
                }
                if ui.button("⬇").on_hover_text("Move down").clicked() {
                    act = Some(("down", i));
                }
                if ui.button("🗑").on_hover_text("Delete").clicked() {
                    act = Some(("del", i));
                }
            }
            ui.label(RichText::new("Click a cue to stand by on it · Space = GO · P = pause · Esc = panic").size(11.0).color(Color32::from_gray(140)));
        });
        if let Some((a, i)) = act {
            let cues = &mut self.project.show.cues;
            match a {
                "dup" if i < cues.len() => {
                    let mut c = cues[i].clone();
                    c.id = self.project.show.take_id();
                    c.number = format!("{}.5", c.number);
                    self.project.show.cues.insert(i + 1, c);
                    self.show_rt.sel = Some((false, i + 1));
                }
                "up" if i > 0 && i < cues.len() => {
                    cues.swap(i, i - 1);
                    self.show_rt.sel = Some((false, i - 1));
                }
                "down" if i + 1 < cues.len() => {
                    cues.swap(i, i + 1);
                    self.show_rt.sel = Some((false, i + 1));
                }
                "del" if i < cues.len() => {
                    cues.remove(i);
                    self.show_rt.sel = None;
                    self.show_rt.playhead = self.show_rt.playhead.min(self.project.show.cues.len());
                }
                _ => {}
            }
        }
        if self.project.show.cues.is_empty() {
            ui.add_space(10.0);
            ui.label(RichText::new("No cues yet. Add a sound, a lighting look, a scene change or a network message with ➕ Add cue.").color(Color32::from_gray(160)));
            return;
        }
        let progress: Vec<Option<(f32, bool)>> = self.project.show.cues.iter().map(|c| self.progress(c.id)).collect();
        let ph = self.show_rt.playhead;
        let sel = self.show_rt.sel;
        let mut click = None;
        egui::ScrollArea::vertical().id_salt("cue_list").auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("cues").num_columns(8).striped(true).spacing([10.0, 4.0]).min_col_width(18.0).show(ui, |ui| {
                for h in ["", "#", "Cue", "Type", "Pre", "Time", "Post", "Then"] {
                    ui.label(RichText::new(h).strong().color(Color32::from_gray(170)));
                }
                ui.end_row();
                for (i, c) in self.project.show.cues.iter().enumerate() {
                    let state = match progress[i] {
                        Some((p, true)) => RichText::new(format!("⏳{:.0}", p * 100.0)).color(Color32::from_rgb(230, 200, 90)),
                        Some((p, false)) => RichText::new(format!("▶{:.0}%", p * 100.0)).color(Color32::from_rgb(110, 220, 120)),
                        None if i == ph => RichText::new("➡").strong().color(ACCENT),
                        None => RichText::new(""),
                    };
                    ui.label(state);
                    ui.label(RichText::new(&c.number).strong());
                    let mut t = RichText::new(format!("{} {}", c.kind.icon(), c.name));
                    if i == ph {
                        t = t.color(ACCENT);
                    }
                    let r = ui.selectable_label(sel == Some((false, i)), t);
                    if r.clicked() {
                        click = Some(i);
                    }
                    if !c.notes.is_empty() {
                        r.on_hover_text(&c.notes);
                    }
                    ui.label(c.kind.label());
                    let secs = |s: f32| if s > 0.0 { format!("{s:.1}") } else { "–".into() };
                    ui.label(secs(c.pre_wait));
                    let dur = match &c.kind {
                        CueKind::Audio(a) => self.audio_len(c.id, a).map(|s| format!("{s:.1}")).unwrap_or("…".into()),
                        CueKind::Fade { .. } | CueKind::Scenic { .. } | CueKind::Lighting { .. } => secs(c.duration),
                        _ => "–".into(),
                    };
                    ui.label(dur);
                    ui.label(secs(c.post_wait));
                    let f = match c.follow {
                        Follow::None => RichText::new("—").color(Color32::from_gray(120)),
                        Follow::AutoContinue => RichText::new("↓ continue").color(Color32::from_rgb(150, 190, 240)),
                        Follow::AutoFollow => RichText::new("↓ follow").color(Color32::from_rgb(150, 190, 240)),
                    };
                    ui.label(f);
                    ui.end_row();
                }
            });
        });
        if let Some(i) = click {
            self.show_rt.sel = Some((false, i));
            self.show_rt.playhead = i;
        }
    }

    fn audio_len(&self, id: u32, a: &AudioCue) -> Option<f32> {
        let (k, _) = self.audio_source(id, a)?;
        let clip = self.show_rt.audio.as_ref()?.clip(&k)?.ok()?;
        Some(if a.end > a.start { a.end - a.start } else { clip.secs - a.start.min(clip.secs) })
    }

    fn cart_view(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal(|ui| {
            ui.menu_button(RichText::new("➕ Add pad").strong(), |ui| self.add_menu(ui, true, now));
            if let Some((true, i)) = self.show_rt.sel {
                if ui.button("🗑 Delete pad").clicked() && i < self.project.show.cart.len() {
                    self.project.show.cart.remove(i);
                    self.show_rt.sel = None;
                }
            }
            ui.label(RichText::new("Click a pad to fire it · right-click to edit it").size(11.0).color(Color32::from_gray(140)));
        });
        ui.add_space(4.0);
        let running: Vec<bool> = self.project.show.cart.iter().map(|c| self.progress(c.id).is_some() || self.voice_of(c.id)).collect();
        let sel = self.show_rt.sel;
        let mut fire = None;
        let mut edit = None;
        egui::ScrollArea::vertical().id_salt("cart").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, c) in self.project.show.cart.iter().enumerate() {
                    let base = c.color.unwrap_or([52, 58, 72]);
                    let mut fill = Color32::from_rgb(base[0], base[1], base[2]);
                    if running[i] {
                        fill = Color32::from_rgb(60, 160, 80);
                    }
                    let trig = c.midi.map(|m| format!("\n{} {}", if m.kind == MidiKind::Note { "note" } else { "CC" }, m.number)).unwrap_or_default();
                    let txt = RichText::new(format!("{}\n{} {}{trig}", c.number, c.kind.icon(), c.name)).size(14.0).color(Color32::WHITE);
                    let mut b = egui::Button::new(txt).fill(fill).min_size(egui::vec2(150.0, 78.0));
                    if sel == Some((true, i)) {
                        b = b.stroke(egui::Stroke::new(2.0, ACCENT));
                    }
                    let r = ui.add(b);
                    if r.clicked() {
                        fire = Some(c.id);
                        edit = Some(i);
                    }
                    if r.secondary_clicked() {
                        edit = Some(i);
                    }
                }
            });
            if self.project.show.cart.is_empty() {
                ui.label(RichText::new("The cart is a grid of pads for spot effects – doorbells, thunder, phone rings – fired whenever you like, outside the cue list.").color(Color32::from_gray(160)));
            }
        });
        if let Some(i) = edit {
            self.show_rt.sel = Some((true, i));
        }
        if let Some(id) = fire {
            // A running pad stops when clicked again.
            if self.progress(id).is_some() || self.voice_of(id) {
                if let Some(au) = &self.show_rt.audio {
                    au.mixer.lock().unwrap().fade(Some(id), 0.0, None, 0.3, Curve::Linear, true);
                }
                self.show_rt.active.retain(|a| a.cue != id);
            } else {
                self.fire(id, true, now);
            }
        }
    }

    fn voice_of(&self, id: u32) -> bool {
        self.show_rt.audio.as_ref().map(|a| a.mixer.lock().unwrap().voices.iter().any(|v| v.cue == id)).unwrap_or(false)
    }

    // ------------------------------------------------------------------ cue inspector

    fn cue_inspector(&mut self, ui: &mut Ui, now: f64) {
        let Some((cart, i)) = self.show_rt.sel else {
            heading(ui, "Cue");
            ui.label(RichText::new("Select a cue to set it up. Every cue has a pre-wait (delay before it acts), a time (how long its fade or move takes) and a post-wait; 'Then' chains the next cue automatically.").color(Color32::from_gray(160)));
            return;
        };
        let len = if cart { self.project.show.cart.len() } else { self.project.show.cues.len() };
        if i >= len {
            self.show_rt.sel = None;
            return;
        }
        // Facts the editor needs from elsewhere in the project.
        let feet = self.feet;
        let others: Vec<(u32, String, bool)> = self.project.show.cues.iter().chain(self.project.show.cart.iter()).map(|c| (c.id, format!("{} {}", c.number, c.name), matches!(c.kind, CueKind::Audio(_)))).collect();
        let scenes: Vec<String> = self.project.scenes.iter().map(|s| s.name.clone()).collect();
        let battens: Vec<(String, BattenKind)> = self.state().battens.iter().map(|b| (b.name.clone(), b.kind)).collect();
        let winches: Vec<(u32, String)> = self.project.rig.iter().filter(|r| r.kind == RigKind::Winch).map(|r| (r.id, r.name.clone())).collect();
        let v = self.project.venue.clone();
        let max_trim = v.max_trim();
        let mut cur_values: Vec<(MoveTarget, f32)> = Vec::new();
        for (bi, (_, k)) in battens.iter().enumerate() {
            cur_values.push((MoveTarget::BattenHeight(bi), self.stage_value(MoveTarget::BattenHeight(bi))));
            if matches!(k, BattenKind::HouseCurtain | BattenKind::Tabs) {
                cur_values.push((MoveTarget::BattenOpen(bi), self.stage_value(MoveTarget::BattenOpen(bi))));
            }
        }
        for w in [MoveTarget::Revolve, MoveTarget::PitLift, MoveTarget::StageLift] {
            cur_values.push((w, self.stage_value(w)));
        }
        for (id, _) in &winches {
            cur_values.push((MoveTarget::Winch(*id), self.stage_value(MoveTarget::Winch(*id))));
        }
        let audio_len = {
            let c = if cart { &self.project.show.cart[i] } else { &self.project.show.cues[i] };
            match &c.kind {
                CueKind::Audio(a) => {
                    let loading = self.audio_source(c.id, a).map(|(k, _)| self.show_rt.audio.as_ref().map(|au| au.is_loading(&k)).unwrap_or(false)).unwrap_or(false);
                    let err = self.audio_source(c.id, a).and_then(|(k, _)| self.show_rt.audio.as_ref().and_then(|au| au.clip(&k)).and_then(|r| r.err()));
                    Some((self.audio_len(c.id, a), loading, err))
                }
                _ => None,
            }
        };
        let learning = self.show_rt.midi_learn;
        let look_now = self.record_look();
        let quick_looks: Vec<(String, Vec<LightLevel>)> = ["Warm interior", "Bright day", "Sunset", "Moonlight", "Dramatic side", "Blackout"]
            .iter()
            .map(|n| {
                let mut st = self.state().clone();
                crate::sample::apply_look(&mut st, n);
                (n.to_string(), st.lights.iter().map(|l| LightLevel { name: l.name.clone(), intensity: l.intensity, color: l.color }).collect())
            })
            .collect();
        let (mut test, mut choose_file, mut embed, mut unembed, mut learn, mut send_now, mut show_look) = (false, false, false, false, false, false, None);
        let mut reload = false;
        {
            let c = if cart { &mut self.project.show.cart[i] } else { &mut self.project.show.cues[i] };
            let id = c.id;
            heading(ui, &format!("{} {} cue", c.kind.icon(), c.kind.label()));
            egui::Grid::new("cue_common").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Number");
                ui.add(egui::TextEdit::singleline(&mut c.number).desired_width(80.0));
                ui.end_row();
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(f32::INFINITY));
                ui.end_row();
                ui.label("Pre-wait");
                ui.add(egui::DragValue::new(&mut c.pre_wait).speed(0.05).range(0.0..=600.0).suffix(" s"));
                ui.end_row();
                if matches!(c.kind, CueKind::Fade { .. } | CueKind::Scenic { .. } | CueKind::Lighting { .. } | CueKind::Stop { .. }) {
                    ui.label(if matches!(c.kind, CueKind::Stop { .. }) { "Fade-out time" } else { "Fade / move time" });
                    ui.add(egui::DragValue::new(&mut c.duration).speed(0.05).range(0.0..=600.0).suffix(" s"));
                    ui.end_row();
                }
                if !cart {
                    ui.label("Post-wait");
                    ui.add(egui::DragValue::new(&mut c.post_wait).speed(0.05).range(0.0..=600.0).suffix(" s"));
                    ui.end_row();
                    ui.label("Then");
                    egui::ComboBox::from_id_salt("follow").selected_text(match c.follow {
                        Follow::None => "Wait for GO",
                        Follow::AutoContinue => "Auto-continue (after post-wait)",
                        Follow::AutoFollow => "Auto-follow (when it ends)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut c.follow, Follow::None, "Wait for GO");
                        ui.selectable_value(&mut c.follow, Follow::AutoContinue, "Auto-continue (after post-wait)");
                        ui.selectable_value(&mut c.follow, Follow::AutoFollow, "Auto-follow (when it ends)");
                    });
                    ui.end_row();
                }
            });
            ui.separator();
            match &mut c.kind {
                CueKind::Audio(a) => {
                    let fname = std::path::Path::new(&a.file).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or("(no file)".into());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("🎵 {fname}")).strong());
                        if ui.button("Choose…").clicked() {
                            choose_file = true;
                        }
                    });
                    match &audio_len {
                        Some((Some(l), _, _)) => {
                            ui.label(RichText::new(format!("Plays for {l:.1} s{}", if a.looped { ", looping" } else { "" })).color(Color32::from_gray(160)));
                        }
                        Some((None, true, _)) => {
                            ui.label("Loading…");
                        }
                        Some((None, _, Some(e))) => {
                            ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 130, 110)));
                        }
                        _ => {}
                    }
                    let mut emb = a.embedded.is_some();
                    if ui.checkbox(&mut emb, "Keep the sound inside the project file").on_hover_text("The project then works on any computer without the original file (makes the project file bigger)").changed() {
                        if emb {
                            embed = true;
                        } else {
                            unembed = true;
                        }
                    }
                    egui::Grid::new("audio_grid").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                        ui.label("Volume");
                        ui.add(egui::Slider::new(&mut a.volume_db, -60.0..=12.0).suffix(" dB"));
                        ui.end_row();
                        ui.label("Pan");
                        ui.add(egui::Slider::new(&mut a.pan, -1.0..=1.0).custom_formatter(|v, _| if v.abs() < 0.01 { "Centre".into() } else if v < 0.0 { format!("L {:.0}", -v * 100.0) } else { format!("R {:.0}", v * 100.0) }));
                        ui.end_row();
                        ui.label("Output");
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut a.route, Route::Foh, Route::Foh.label());
                            ui.selectable_value(&mut a.route, Route::Monitor, Route::Monitor.label());
                        });
                        ui.end_row();
                        ui.label("Start at");
                        ui.add(egui::DragValue::new(&mut a.start).speed(0.05).range(0.0..=36000.0).suffix(" s"));
                        ui.end_row();
                        ui.label("End at");
                        ui.add(egui::DragValue::new(&mut a.end).speed(0.05).range(0.0..=36000.0).suffix(" s").custom_formatter(|v, _| if v <= 0.0 { "end of file".into() } else { format!("{v:.2} s") }));
                        ui.end_row();
                        ui.label("Fade in");
                        ui.add(egui::DragValue::new(&mut a.fade_in).speed(0.05).range(0.0..=120.0).suffix(" s"));
                        ui.end_row();
                        ui.label("Fade out");
                        ui.add(egui::DragValue::new(&mut a.fade_out).speed(0.05).range(0.0..=120.0).suffix(" s"));
                        ui.end_row();
                        ui.label("Fade curve");
                        egui::ComboBox::from_id_salt("curve").selected_text(a.curve.label()).show_ui(ui, |ui| {
                            for k in Curve::ALL {
                                ui.selectable_value(&mut a.curve, k, k.label());
                            }
                        });
                        ui.end_row();
                    });
                    ui.checkbox(&mut a.looped, "Loop until stopped (use a Fade or Stop cue to end it)");
                }
                CueKind::Fade { target, volume_db, rate, stop } => {
                    ui.horizontal(|ui| {
                        ui.label("Fade");
                        let cur = others.iter().find(|o| o.0 == *target).map(|o| o.1.clone()).unwrap_or("every playing sound".into());
                        egui::ComboBox::from_id_salt("fade_target").selected_text(cur).show_ui(ui, |ui| {
                            ui.selectable_value(target, 0, "every playing sound");
                            for (oid, n, is_audio) in &others {
                                if *is_audio {
                                    ui.selectable_value(target, *oid, n);
                                }
                            }
                        });
                    });
                    ui.add(egui::Slider::new(volume_db, -60.0..=12.0).suffix(" dB").text("to volume"));
                    let mut change = rate.is_some();
                    if ui.checkbox(&mut change, "Change playback speed / pitch too").changed() {
                        *rate = if change { Some(1.0) } else { None };
                    }
                    if let Some(r) = rate.as_mut() {
                        ui.add(egui::Slider::new(r, 0.25..=2.0).text("to speed").custom_formatter(|v, _| format!("×{v:.2}")));
                    }
                    ui.checkbox(stop, "Stop the sound when the fade ends");
                }
                CueKind::Scenic { scene, moves } => {
                    ui.horizontal(|ui| {
                        ui.label("Scene layout");
                        let cur = scene.and_then(|s| scenes.get(s).cloned()).unwrap_or("keep the current scene".into());
                        egui::ComboBox::from_id_salt("scenic_scene").width(220.0).selected_text(cur).show_ui(ui, |ui| {
                            ui.selectable_value(scene, None, "keep the current scene");
                            for (k, n) in scenes.iter().enumerate() {
                                ui.selectable_value(scene, Some(k), n);
                            }
                        });
                    });
                    ui.label(RichText::new("Changing scene moves the set, flies and lighting to that scene's saved layout.").size(11.0).color(Color32::from_gray(150)));
                    ui.add_space(4.0);
                    let label_of = |w: MoveTarget| -> String {
                        match w {
                            MoveTarget::BattenHeight(b) => format!("⬍ {} height", battens.get(b).map(|x| x.0.as_str()).unwrap_or("?")),
                            MoveTarget::BattenOpen(b) => format!("↔ {} open", battens.get(b).map(|x| x.0.as_str()).unwrap_or("?")),
                            MoveTarget::Revolve => "⟳ Revolve angle".into(),
                            MoveTarget::PitLift => "🎻 Pit lift".into(),
                            MoveTarget::StageLift => "⬍ Stage lift".into(),
                            MoveTarget::Winch(id) => format!("⚙ {} cable", winches.iter().find(|w| w.0 == id).map(|w| w.1.as_str()).unwrap_or("winch")),
                        }
                    };
                    let mut remove = None;
                    for (k, m) in moves.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(label_of(m.what));
                            match m.what {
                                MoveTarget::BattenOpen(_) => {
                                    ui.add(egui::Slider::new(&mut m.value, 0.0..=1.0).custom_formatter(|v, _| if v < 0.01 { "closed".into() } else if v > 0.99 { "open".into() } else { format!("{:.0}%", v * 100.0) }));
                                }
                                MoveTarget::Revolve => {
                                    ui.add(egui::DragValue::new(&mut m.value).speed(1.0).range(-3600.0..=3600.0).suffix("°"));
                                }
                                MoveTarget::BattenHeight(_) => {
                                    ui.add(egui::DragValue::new(&mut m.value).speed(0.05).range(0.3..=max_trim).custom_formatter(|v, _| fmt_len(v as f32, feet)));
                                }
                                _ => {
                                    ui.add(egui::DragValue::new(&mut m.value).speed(0.02).range(-6.0..=40.0).custom_formatter(|v, _| fmt_len(v as f32, feet)));
                                }
                            }
                            if ui.small_button("✖").clicked() {
                                remove = Some(k);
                            }
                        });
                    }
                    if let Some(k) = remove {
                        moves.remove(k);
                    }
                    ui.menu_button("➕ Move something", |ui| {
                        for (w, val) in &cur_values {
                            if ui.button(label_of(*w)).clicked() {
                                let to = match w {
                                    MoveTarget::BattenHeight(_) => if *val > max_trim * 0.6 { 1.0f32.max(*val - 4.0) } else { max_trim },
                                    MoveTarget::BattenOpen(_) => if *val > 0.5 { 0.0 } else { 1.0 },
                                    MoveTarget::Revolve => *val + 90.0,
                                    _ => *val,
                                };
                                moves.push(StageMove { what: *w, value: to });
                                ui.close();
                            }
                        }
                    });
                }
                CueKind::Lighting { look } => {
                    let lit = look.iter().filter(|l| l.intensity > 0.01).count();
                    ui.label(format!("Look: {} fixtures, {lit} lit", look.len()));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("📸 Record the current look").on_hover_text("Takes the levels and colours showing now").clicked() {
                            *look = look_now.clone();
                        }
                        ui.menu_button("From a quick look ▸", |ui| {
                            for (n, l) in &quick_looks {
                                if ui.button(n).clicked() {
                                    *look = l.clone();
                                    ui.close();
                                }
                            }
                        });
                        if ui.button("👁 Show it now").clicked() {
                            show_look = Some(look.clone());
                        }
                    });
                    egui::CollapsingHeader::new("Levels in this look").default_open(false).show(ui, |ui| {
                        for l in look.iter_mut() {
                            ui.horizontal(|ui| {
                                let col = Color32::from_rgb((l.color[0] * 255.0) as u8, (l.color[1] * 255.0) as u8, (l.color[2] * 255.0) as u8);
                                ui.label(RichText::new("●").color(col));
                                ui.add(egui::Slider::new(&mut l.intensity, 0.0..=1.0).show_value(false));
                                ui.label(format!("{:>3.0}% {}", l.intensity * 100.0, l.name));
                            });
                        }
                    });
                }
                CueKind::Group { children } => {
                    ui.label("Fires all of these together:");
                    for (oid, n, _) in &others {
                        if *oid == id {
                            continue;
                        }
                        let mut on = children.contains(oid);
                        if ui.checkbox(&mut on, n).changed() {
                            if on {
                                children.push(*oid);
                            } else {
                                children.retain(|x| x != oid);
                            }
                        }
                    }
                }
                CueKind::Stop { target } => {
                    ui.horizontal(|ui| {
                        ui.label("Stop");
                        let cur = others.iter().find(|o| o.0 == *target).map(|o| o.1.clone()).unwrap_or("everything".into());
                        egui::ComboBox::from_id_salt("stop_target").selected_text(cur).show_ui(ui, |ui| {
                            ui.selectable_value(target, 0, "everything");
                            for (oid, n, _) in &others {
                                if *oid != id {
                                    ui.selectable_value(target, *oid, n);
                                }
                            }
                        });
                    });
                }
                CueKind::Network { host, port, address, args } => {
                    ui.menu_button("Ready-made messages ▸", |ui| {
                        for (n, p, a, g) in OSC_PRESETS {
                            if ui.button(n).clicked() {
                                *port = p;
                                *address = a.into();
                                *args = g.into();
                                ui.close();
                            }
                        }
                    });
                    egui::Grid::new("net_cue").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                        ui.label("Send to");
                        ui.add(egui::TextEdit::singleline(host).desired_width(140.0).hint_text("192.168.1.20"));
                        ui.end_row();
                        ui.label("Port");
                        ui.add(egui::DragValue::new(port).range(1..=65535));
                        ui.end_row();
                        ui.label("OSC address");
                        ui.add(egui::TextEdit::singleline(address).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace));
                        ui.end_row();
                        ui.label("Arguments");
                        ui.add(egui::TextEdit::singleline(args).desired_width(f32::INFINITY).hint_text("e.g. 1 0.5 \"text\"").font(egui::TextStyle::Monospace));
                        ui.end_row();
                    });
                    if ui.button("📤 Send it now").clicked() {
                        send_now = true;
                    }
                    ui.label(RichText::new("QLab listens on port 53000; ETC Eos on its OSC UDP RX port (often 8000); MultiPlay and SCS on the port set in their OSC options.").size(11.0).color(Color32::from_gray(150)));
                }
            }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label("MIDI trigger");
                let txt = match c.midi {
                    None => "none".to_string(),
                    Some(m) => format!("{} {} ch {}", if m.kind == MidiKind::Note { "note" } else { "CC" }, m.number, if m.channel == 0 { "any".into() } else { m.channel.to_string() }),
                };
                egui::ComboBox::from_id_salt("midi_trig").selected_text(txt).show_ui(ui, |ui| {
                    if ui.selectable_label(c.midi.is_none(), "none").clicked() {
                        c.midi = None;
                    }
                    if ui.selectable_label(matches!(c.midi, Some(m) if m.kind == MidiKind::Note), "note").clicked() {
                        c.midi = Some(MidiTrigger { kind: MidiKind::Note, channel: 0, number: c.midi.map(|m| m.number).unwrap_or(60) });
                    }
                    if ui.selectable_label(matches!(c.midi, Some(m) if m.kind == MidiKind::Cc), "controller (CC)").clicked() {
                        c.midi = Some(MidiTrigger { kind: MidiKind::Cc, channel: 0, number: c.midi.map(|m| m.number).unwrap_or(20) });
                    }
                });
                if let Some(m) = c.midi.as_mut() {
                    ui.add(egui::DragValue::new(&mut m.number).range(0..=127).prefix("#"));
                    ui.add(egui::DragValue::new(&mut m.channel).range(0..=16).prefix("ch ").custom_formatter(|v, _| if v < 0.5 { "any ch".into() } else { format!("ch {v:.0}") }));
                }
                if ui.selectable_label(learning == Some(id), "🎹 Learn").on_hover_text("Play the note or move the control on your MIDI device").clicked() {
                    learn = true;
                }
            });
            if cart {
                ui.horizontal(|ui| {
                    ui.label("Pad colour");
                    let mut col = c.color.unwrap_or([52, 58, 72]);
                    if crate::panels::color_edit(ui, "", &mut col) {
                        c.color = Some(col);
                    }
                });
            }
            ui.label("Notes");
            ui.add(egui::TextEdit::multiline(&mut c.notes).desired_rows(2).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            if ui.button("▶ Test this cue").on_hover_text("Fire just this cue (the playhead stays put)").clicked() {
                test = true;
            }
        }
        let id = if cart { self.project.show.cart[i].id } else { self.project.show.cues[i].id };
        if test {
            self.fire(id, true, now);
        }
        if learn {
            self.show_rt.midi_learn = if learning == Some(id) { None } else { Some(id) };
            if self.show_rt.midi_learn.is_some() && self.show_rt.net.midi.is_none() {
                self.notify("Choose and switch on a MIDI input in 📡 Network I/O first", now);
            }
        }
        if let Some(look) = show_look {
            let lights = self.state().lights.clone();
            let cur = current_levels(&lights, &self.show_rt.lights);
            self.show_rt.lights = Some(look_for_rig(&look, &lights, &cur));
            self.work_mode = false;
        }
        if send_now {
            if let Some(CueKind::Network { host, port, address, args }) = self.project.show.find(id).map(|c| c.kind.clone()) {
                let m = OscMsg::new(&address, crate::osc::parse_args(&args));
                let r = self.show_rt.net.send_osc(&host, port, &m);
                let line = format!("→ {host}:{port} {}{}", m.text(), r.as_ref().err().map(|e| format!("  FAILED: {e}")).unwrap_or_default());
                self.show_rt.net.logline(now, "OUT", line);
                self.notify(if r.is_ok() { "Sent" } else { "Couldn't send – see Network I/O" }, now);
            }
        }
        fn cue_at(s: &mut App, cart: bool, i: usize) -> &mut Cue { if cart { &mut s.project.show.cart[i] } else { &mut s.project.show.cues[i] } }
        if choose_file {
            if let Some(p) = rfd::FileDialog::new().add_filter("Sound", &["wav", "mp3", "ogg", "flac", "aif", "aiff"]).pick_file() {
                if let CueKind::Audio(a) = &mut cue_at(self, cart, i).kind {
                    a.file = p.to_string_lossy().to_string();
                    a.embedded = None;
                }
                reload = true;
            }
        }
        if embed {
            let mut msg = None;
            if let CueKind::Audio(a) = &mut cue_at(self, cart, i).kind {
                match std::fs::read(&a.file) {
                    Ok(b) if b.len() <= 60 * 1024 * 1024 => a.embedded = Some(crate::audio::b64_encode(&b)),
                    Ok(_) => msg = Some("That file is over 60 MB – keep it as a separate file next to the project"),
                    Err(_) => msg = Some("Can't read the sound file to keep it in the project"),
                }
            }
            if let Some(m) = msg {
                self.notify(m, now);
            }
            reload = true;
        }
        if unembed {
            if let CueKind::Audio(a) = &mut cue_at(self, cart, i).kind {
                a.embedded = None;
            }
            reload = true;
        }
        if reload {
            if let Some(c) = self.project.show.find(id).cloned() {
                if let CueKind::Audio(a) = &c.kind {
                    if let Some((k, s)) = self.audio_source(id, a) {
                        let au = self.show_rt.audio.get_or_insert_with(Default::default);
                        au.forget(&k);
                        au.load(&k, s);
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ network tab

    fn network_tab(&mut self, ui: &mut Ui, now: f64) {
        if self.show_rt.net.ips.is_empty() {
            self.show_rt.net.refresh_ips();
            self.show_rt.out_devices = crate::audio::output_devices();
            self.show_rt.midi_devices = crate::midi::devices();
        }
        let mut s = self.project.show.settings.clone();
        let mut ping = false;
        let mut test_cue = false;
        let mut tone = None;
        ui.columns(3, |cols| {
            // ---------------- This computer, sound and MIDI
            let ui = &mut cols[0];
            heading(ui, "This computer");
            ui.horizontal_wrapped(|ui| {
                ui.label("Addresses:");
                for ip in &self.show_rt.net.ips {
                    ui.label(RichText::new(ip).monospace().color(ACCENT));
                }
            });
            ui.horizontal(|ui| {
                ui.label("Listen on");
                egui::ComboBox::from_id_salt("bind").selected_text(match s.bind_ip.as_str() {
                    "0.0.0.0" => "every network".to_string(),
                    "127.0.0.1" => "this computer only".to_string(),
                    x => x.to_string(),
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.bind_ip, "0.0.0.0".into(), "every network (0.0.0.0)");
                    ui.selectable_value(&mut s.bind_ip, "127.0.0.1".into(), "this computer only (127.0.0.1)");
                    for ip in &self.show_rt.net.ips {
                        if ip != "127.0.0.1" {
                            ui.selectable_value(&mut s.bind_ip, ip.clone(), ip);
                        }
                    }
                });
                if ui.small_button("🔄").on_hover_text("Look again for network addresses, sound and MIDI devices").clicked() {
                    self.show_rt.net.refresh_ips();
                    self.show_rt.out_devices = crate::audio::output_devices();
                    self.show_rt.midi_devices = crate::midi::devices();
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Sound outputs").strong());
            let devs = self.show_rt.out_devices.clone();
            for (label, val) in [("Stereo FOH", &mut s.foh_device), ("Stage monitor", &mut s.monitor_device)] {
                ui.horizontal(|ui| {
                    ui.label(label);
                    let shown = if val.is_empty() { if label == "Stereo FOH" { "system default".to_string() } else { "same as FOH".to_string() } } else { val.clone() };
                    if devs.is_empty() {
                        ui.add(egui::TextEdit::singleline(val).hint_text(shown).desired_width(170.0)).on_hover_text("Leave empty for the default; on Linux a PulseAudio / PipeWire sink name");
                    } else {
                        egui::ComboBox::from_id_salt(label).width(200.0).selected_text(shown).show_ui(ui, |ui| {
                            ui.selectable_value(val, String::new(), if label == "Stereo FOH" { "system default" } else { "same as FOH" });
                            for d in &devs {
                                ui.selectable_value(val, d.clone(), d);
                            }
                        });
                    }
                    if ui.small_button("🔊").on_hover_text("Play a one-second test tone here").clicked() {
                        tone = Some(if label == "Stereo FOH" { Route::Foh } else { Route::Monitor });
                    }
                });
            }
            if let Some(e) = self.show_rt.audio.as_ref().and_then(|a| a.error.clone()) {
                ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 130, 110)));
            }
            ui.add_space(4.0);
            ui.label(RichText::new("MIDI in (notes, CCs, MIDI Show Control)").strong());
            ui.checkbox(&mut s.midi_enabled, "Listen to MIDI");
            ui.horizontal(|ui| {
                ui.label("Port");
                egui::ComboBox::from_id_salt("midi_dev").width(200.0).selected_text(if s.midi_device.is_empty() { "choose…".to_string() } else { s.midi_device.clone() }).show_ui(ui, |ui| {
                    if self.show_rt.midi_devices.is_empty() {
                        ui.label("No MIDI inputs found – connect one and press 🔄");
                    }
                    for d in &self.show_rt.midi_devices {
                        ui.selectable_value(&mut s.midi_device, d.clone(), d);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label("MSC device ID");
                ui.add(egui::DragValue::new(&mut s.msc_device).range(0..=126));
                ui.label(RichText::new("(all-call 127 always works)").size(11.0).color(Color32::from_gray(150)));
            });
            if let Some(m) = &self.show_rt.net.midi {
                ui.label(RichText::new(format!("✔ Listening to {}", m.name)).color(Color32::from_rgb(120, 200, 120)));
            }

            // ---------------- DMX in
            let ui = &mut cols[1];
            heading(ui, "DMX in – Art-Net / sACN");
            ui.checkbox(&mut s.artnet_enabled, "Art-Net (UDP 6454)");
            ui.checkbox(&mut s.sacn_enabled, "sACN / E1.31 (UDP 5568, multicast)");
            ui.checkbox(&mut s.dmx_live, "Incoming DMX drives the fixtures in the 3D view");
            ui.label(RichText::new("Patch the desk to the same universe / address as the Patch tab. Works with ETC Eos / Nomad, ChamSys MagicQ, grandMA3 onPC, QLC+, Lightkey or Daslight on this computer (127.0.0.1) or the theatre network.").size(11.0).color(Color32::from_gray(150)));
            {
                let ib = self.show_rt.net.inbox.lock().unwrap();
                if ib.universes.is_empty() {
                    ui.label(RichText::new(if s.artnet_enabled || s.sacn_enabled { "Waiting for DMX…" } else { "Switch on Art-Net or sACN to receive DMX." }).color(Color32::from_gray(160)));
                } else {
                    egui::Grid::new("univ").striped(true).num_columns(5).show(ui, |ui| {
                        for h in ["Univ", "From", "Via", "Packets/s", "Ch 1-8"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (u, x) in ib.universes.iter() {
                            let fresh = x.last.elapsed().as_secs_f32() < 3.0;
                            ui.label(RichText::new(u.to_string()).color(if fresh { Color32::from_rgb(120, 210, 130) } else { Color32::from_gray(120) }));
                            ui.label(&x.from);
                            ui.label(x.source);
                            ui.label(format!("{:.0}", x.rate));
                            ui.label(RichText::new(x.data[..8].iter().map(|v| format!("{v:>3}")).collect::<Vec<_>>().join(" ")).monospace().size(11.0));
                            ui.end_row();
                        }
                    });
                }
            }
            egui::CollapsingHeader::new("Fixture channel layouts").default_open(false).show(ui, |ui| {
                for l in [
                    "Profile, Fresnel, PAR, cyc flood: 1 intensity",
                    "LED wash (8): intensity, red, green, blue, white, strobe, macro, spare",
                    "Mover spot (16): pan, pan fine, tilt, tilt fine, intensity, shutter, red, green, blue, gobo, gobo rot, zoom, focus, prism, speed, control",
                    "Mover beam (14): pan, pan fine, tilt, tilt fine, intensity, shutter, red, green, blue, gobo, prism, zoom, speed, control",
                    "Hazer (2): haze, fan",
                ] {
                    ui.label(RichText::new(l).size(11.5));
                }
            });

            // ---------------- OSC
            let ui = &mut cols[2];
            heading(ui, "OSC");
            ui.horizontal(|ui| {
                ui.checkbox(&mut s.osc_in_enabled, "Listen on UDP port");
                ui.add(egui::DragValue::new(&mut s.osc_in_port).range(1024..=65535));
            });
            ui.horizontal(|ui| {
                ui.label("Send tests to");
                ui.add(egui::TextEdit::singleline(&mut s.osc_out_host).desired_width(110.0));
                ui.label(":");
                ui.add(egui::DragValue::new(&mut s.osc_out_port).range(1..=65535));
            });
            ui.horizontal(|ui| {
                ping = ui.button("📡 Test ping").on_hover_text("Sends /stagecraft/ping; another Stagecraft 3D answers /stagecraft/pong").clicked();
                test_cue = ui.add_enabled(s.osc_in_enabled, egui::Button::new("▶ Test cue")).on_hover_text("Sends /stagecraft/go to this app's own OSC port: GO should fire").clicked();
            });
            for e in &self.show_rt.net.errors {
                ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 130, 110)));
            }
            let listening: Vec<String> = [&self.show_rt.net.osc_in, &self.show_rt.net.artnet, &self.show_rt.net.sacn].iter().filter_map(|l| l.as_ref().map(|l| l.label.clone())).collect();
            for l in listening {
                ui.label(RichText::new(format!("✔ {l}")).size(11.5).color(Color32::from_rgb(120, 200, 120)));
            }
            egui::CollapsingHeader::new("Commands Stagecraft 3D understands").default_open(false).show(ui, |ui| {
                for l in [
                    "/stagecraft/go · /pause · /resume · /panic",
                    "/stagecraft/cue/{number}/go",
                    "/stagecraft/playhead/{number}",
                    "/stagecraft/cart/{pad}/go",
                    "/stagecraft/scene/{number or name}",
                    "/stagecraft/fly/{bar number or name}/height  metres [seconds]",
                    "/stagecraft/revolve  degrees [seconds]",
                    "/stagecraft/light/{channel}/level  0-1 or 0-100",
                    "/stagecraft/ping  → replies /stagecraft/pong",
                ] {
                    ui.label(RichText::new(l).monospace().size(11.0));
                }
            });
            ui.label(RichText::new("Message monitor").strong());
            egui::ScrollArea::vertical().id_salt("osc_log").max_height(150.0).auto_shrink([false, false]).show(ui, |ui| {
                if self.show_rt.net.log.is_empty() {
                    ui.label(RichText::new("Nothing sent or received yet.").color(Color32::from_gray(140)));
                }
                for (t, dir, txt) in self.show_rt.net.log.iter().take(150) {
                    let col = match *dir {
                        "IN" => Color32::from_rgb(140, 200, 255),
                        "OUT" => Color32::from_rgb(255, 200, 120),
                        _ => Color32::from_rgb(200, 160, 255),
                    };
                    ui.label(RichText::new(format!("{t:>8.2}  {dir:<4} {txt}")).monospace().size(11.0).color(col));
                }
            });
        });
        if s != self.project.show.settings {
            self.project.show.settings = s.clone();
        }
        if ping {
            let m = OscMsg::new("/stagecraft/ping", vec![]);
            let r = self.show_rt.net.send_osc(&s.osc_out_host, s.osc_out_port, &m);
            self.show_rt.net.logline(now, "OUT", format!("/stagecraft/ping → {}:{}{}", s.osc_out_host, s.osc_out_port, r.err().map(|e| format!("  FAILED: {e}")).unwrap_or_default()));
        }
        if test_cue {
            let m = OscMsg::new("/stagecraft/go", vec![]);
            let r = self.show_rt.net.send_osc("127.0.0.1", s.osc_in_port, &m);
            self.show_rt.net.logline(now, "OUT", format!("/stagecraft/go → 127.0.0.1:{}{}", s.osc_in_port, r.err().map(|e| format!("  FAILED: {e}")).unwrap_or_default()));
        }
        if let Some(route) = tone {
            let n = crate::audio::OUT_RATE as usize;
            let mut data = Vec::with_capacity(n * 2);
            for k in 0..n {
                let env = (k as f32 / 2400.0).min(1.0).min((n - k) as f32 / 2400.0);
                let v = (k as f32 * 440.0 * std::f32::consts::TAU / crate::audio::OUT_RATE as f32).sin() * 0.25 * env;
                data.push(v);
                data.push(v);
            }
            let clip = Arc::new(crate::audio::Clip { data, rate: crate::audio::OUT_RATE, secs: 1.0 });
            let au = self.show_rt.audio.get_or_insert_with(Default::default);
            au.start(&s.foh_device, &s.monitor_device);
            let o = crate::audio::PlayOpts { gain: 1.0, pan: 0.0, route, start: 0.0, end: 0.0, looped: false, fade_in: 0.0, fade_out: 0.0, curve: Curve::Linear };
            au.mixer.lock().unwrap().play(0, clip, &o);
        }
    }
}
