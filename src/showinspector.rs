// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Zone 3 of the operator screen: the Cue Inspector with its Basics, Triggers and
//! cue-type tabs. Everything here is locked in Show Mode.

use crate::app::*;
use crate::model::*;
use crate::panels::heading;
use crate::scene::fmt_len;
use crate::show::*;
use crate::showpanel::mmss;
use egui::{Color32, RichText, Ui};
use stagecraft_showcontrol::model::NetworkPatch;

/// Things the inspector asks for that need the whole app.
#[derive(Default)]
struct Actions {
    learn: bool,
    choose_file: bool,
    embed: Option<bool>,
    send_now: bool,
    show_look: Option<Vec<LightLevel>>,
}

impl App {
    pub fn cue_inspector(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "Cue Inspector");
        let Some(id) = self.show_rt.sel.filter(|id| self.project.workspace.find(*id).is_some()) else {
            ui.label(RichText::new("Select a cue to see and change it. Every cue has a pre-wait (a delay before it acts), a duration (how long its fade or move takes), a post-wait, and a continue mode that can start the next cue by itself.").color(Color32::from_gray(150)));
            return;
        };
        let c0 = self.project.workspace.find(id).cloned().unwrap();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Cue {}", if c0.cue_number.is_empty() { "–" } else { &c0.cue_number })).size(18.0).strong());
            ui.label(RichText::new(format!("{} {}", c0.action.icon(), c0.action.type_name())).color(Color32::from_gray(150)));
        });
        if !self.show_rt.show_mode {
            ui.horizontal(|ui| self.link_button(ui, now));
        }
        let action_tab = c0.action.type_name();
        ui.horizontal(|ui| {
            for (t, l) in [(InspectorTab::Basics, "Basics"), (InspectorTab::Triggers, "Triggers"), (InspectorTab::Action, action_tab)] {
                if ui.selectable_label(self.show_rt.tab == t, RichText::new(l).size(14.0)).clicked() {
                    self.show_rt.tab = t;
                }
            }
        });
        ui.separator();
        if self.show_rt.show_mode {
            ui.label(RichText::new("🔒 Show Mode – switch to Edit Mode to change cues.").color(Color32::from_rgb(200, 90, 80)));
        }
        let edit = !self.show_rt.show_mode;
        let mut out = Actions::default();
        ui.add_enabled_ui(edit, |ui| match self.show_rt.tab {
            InspectorTab::Basics => self.basics_tab(ui, id),
            InspectorTab::Triggers => self.triggers_tab(ui, id, &mut out),
            InspectorTab::Action => self.action_tab(ui, id, &mut out),
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("👁 Preview").clicked() {
                self.cmd(Command::Preview(id));
            }
            if ui.button("🎧 Audition").clicked() {
                self.cmd(Command::Audition(id));
            }
            if ui.button("▶ Start").on_hover_text("Fire it now (its chain follows; the playhead stays)").clicked() {
                self.cmd(Command::Trigger(id));
            }
        });
        self.inspector_actions(id, out, now);
    }

    fn basics_tab(&mut self, ui: &mut Ui, id: CueId) {
        let Some(c) = self.project.workspace.find_mut(id) else { return };
        let timed = c.action.is_timed() || matches!(c.action, CueAction::Audio(_));
        let has_sound = c.action.audio().is_some();
        let (mut sub, mut sort, mut by_scene) = (None, false, false);
        egui::Grid::new("basics").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Cue number");
            ui.horizontal(|ui| {
                ui.label(c.prefix());
                ui.add(egui::TextEdit::singleline(&mut c.cue_number).desired_width(70.0));
                if ui.small_button("+ .1").on_hover_text("Add a sub-cue numbered like 27.1").clicked() {
                    sub = Some(false);
                }
                if ui.small_button("+ a").on_hover_text("Add a sub-cue lettered like 27a").clicked() {
                    sub = Some(true);
                }
            });
            ui.end_row();
            ui.label("The whole list");
            ui.horizontal(|ui| {
                sort = ui.small_button("Put in number order").clicked();
                by_scene = ui.small_button("Number by scene").on_hover_text("101, 102… in scene 1, 201… from the cue that goes to scene 2").clicked();
            });
            ui.end_row();
            ui.label("Cue name");
            ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(f32::INFINITY));
            ui.end_row();
            ui.label("Pre-wait");
            ui.add(egui::DragValue::new(&mut c.pre_wait).speed(0.05).range(0.0..=3600.0).suffix(" s"));
            ui.end_row();
            if timed {
                ui.label("Duration");
                ui.add(egui::DragValue::new(&mut c.duration).speed(0.05).range(0.0..=3600.0).suffix(" s")).on_hover_text("Fade / move time. Sound cues use it only when they can't play, so a chain keeps its timing");
                ui.end_row();
            }
            ui.label("Post-wait");
            ui.add(egui::DragValue::new(&mut c.post_wait).speed(0.05).range(0.0..=3600.0).suffix(" s")).on_hover_text("With auto-continue, the next cue starts this long after this cue's action starts");
            ui.end_row();
            ui.label("Continue mode");
            egui::ComboBox::from_id_salt("cmode").selected_text(c.continue_mode.label()).show_ui(ui, |ui| {
                for m in ContinueMode::ALL {
                    ui.selectable_value(&mut c.continue_mode, m, m.label());
                }
            });
            ui.end_row();
            if has_sound {
                ui.label("On the next GO");
                ui.vertical(|ui| {
                    ui.radio_value(&mut c.keep_audio_playing, true, "Keep audio playing across next cues").on_hover_text("For underscore and ambient beds: later GOs leave the sound alone until a Stop / Fade cue, Panic or Hard Stop");
                    ui.radio_value(&mut c.keep_audio_playing, false, "Stop audio on Space / next cue").on_hover_text("The next GO fades this sound out (Show settings › Spacebar decides whether that same GO also fires the next cue)");
                    if !c.keep_audio_playing {
                        ui.add(egui::DragValue::new(&mut c.stop_fade_duration).speed(0.05).range(0.0..=60.0).prefix("fade out ").suffix(" s")).on_hover_text("0 = stop at once");
                    }
                });
                ui.end_row();
            }
            ui.label("Armed");
            ui.horizontal(|ui| {
                ui.checkbox(&mut c.armed, "");
                ui.add_enabled(!c.armed, egui::Checkbox::new(&mut c.skip_if_disarmed, "skip when disarmed"));
            });
            ui.end_row();
            ui.label("Second trigger");
            egui::ComboBox::from_id_salt("second").selected_text(c.second_trigger.label()).show_ui(ui, |ui| {
                for m in SecondTrigger::ALL {
                    ui.selectable_value(&mut c.second_trigger, m, m.label());
                }
            });
            ui.end_row();
            ui.label("Colour");
            ui.horizontal(|ui| {
                let mut on = c.color.is_some();
                if ui.checkbox(&mut on, "").changed() {
                    c.color = if on { Some([70, 110, 170]) } else { None };
                }
                if let Some(col) = c.color.as_mut() {
                    crate::panels::color_edit(ui, "", col);
                }
            });
            ui.end_row();
        });
        ui.label("Notes (shown in the masthead when it's on standby)");
        ui.add(egui::TextEdit::multiline(&mut c.notes).desired_rows(3).desired_width(f32::INFINITY));
        let look = self.record_look();
        let ws = &mut self.project.workspace;
        let cont = ws.locate(id).map(|l| l.container);
        if let (Some(letters), Some(cont), Some(mut k)) = (sub, cont, ws.find(id).cloned()) {
            k.cue_number = ws.sub_number(&k.cue_number, letters);
            k.id = ws.take_id();
            // A lighting sub-cue records the look showing now.
            if let CueAction::Lighting { look: l } = &mut k.action {
                *l = look;
            }
            if let CueAction::Group { children, .. } = &mut k.action {
                children.clear();
            }
            // After the sub-cues already there.
            let after = ws.rows(cont).iter().filter(|(_, c)| stagecraft_showcontrol::model::number_cmp(&c.cue_number, &k.cue_number).is_lt() && !c.cue_number.is_empty()).map(|x| x.1.id).last().filter(|_| ws.locate(id).map(|l| l.parent.is_none()).unwrap_or(false));
            let new = k.id;
            ws.insert_after(Some(after.unwrap_or(id)), cont, k);
            self.show_rt.sel = Some(new);
        } else if let Some(cont) = cont {
            if sort {
                ws.sort_numbers(cont);
            }
            if by_scene {
                ws.number_by_scene(cont);
            }
        }
    }

    fn triggers_tab(&mut self, ui: &mut Ui, id: CueId, out: &mut Actions) {
        let learning = self.show_rt.midi_learn == Some(id);
        let Some(c) = self.project.workspace.find_mut(id) else { return };
        ui.label(RichText::new("Ways to fire this cue besides GO").strong());
        ui.horizontal(|ui| {
            ui.label("Hotkey");
            ui.add(egui::TextEdit::singleline(&mut c.triggers.hotkey).desired_width(40.0).char_limit(1)).on_hover_text("One key, e.g. 1 or T (not Space, P or Esc)");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("MIDI");
            let txt = match c.triggers.midi {
                None => "none".to_string(),
                Some(m) => format!("{} {} ch {}", if m.kind == MidiKind::Note { "note" } else { "CC" }, m.number, if m.channel == 0 { "any".into() } else { m.channel.to_string() }),
            };
            egui::ComboBox::from_id_salt("midi_trig").selected_text(txt).show_ui(ui, |ui| {
                if ui.selectable_label(c.triggers.midi.is_none(), "none").clicked() {
                    c.triggers.midi = None;
                }
                if ui.selectable_label(matches!(c.triggers.midi, Some(m) if m.kind == MidiKind::Note), "note").clicked() {
                    c.triggers.midi = Some(MidiTrigger { kind: MidiKind::Note, channel: 0, number: 60 });
                }
                if ui.selectable_label(matches!(c.triggers.midi, Some(m) if m.kind == MidiKind::Cc), "controller (CC)").clicked() {
                    c.triggers.midi = Some(MidiTrigger { kind: MidiKind::Cc, channel: 0, number: 20 });
                }
            });
            if let Some(m) = c.triggers.midi.as_mut() {
                ui.add(egui::DragValue::new(&mut m.number).range(0..=127).prefix("#"));
                ui.add(egui::DragValue::new(&mut m.channel).range(0..=16).custom_formatter(|v, _| if v < 0.5 { "any ch".into() } else { format!("ch {v:.0}") }));
            }
            if ui.selectable_label(learning, "🎹 Learn").on_hover_text("Play the note or move the control on your MIDI device").clicked() {
                out.learn = true;
            }
        });
        ui.checkbox(&mut c.triggers.osc, "OSC may start it");
        let n = if c.cue_number.is_empty() { format!("cue_id/{}", c.id) } else { format!("cue/{}", c.cue_number) };
        ui.label(RichText::new(format!("/{n}/start   /{n}/stop   /{n}/preview   /{n}/load 12.5")).monospace().size(11.5).color(Color32::from_gray(150)));
        ui.label(RichText::new("MIDI Show Control GO with this cue number fires it too.").size(11.5).color(Color32::from_gray(150)));
    }

    fn action_tab(&mut self, ui: &mut Ui, id: CueId, out: &mut Actions) {
        let feet = self.feet;
        let ws = &self.project.workspace;
        let others: Vec<(CueId, String, bool)> = ws.all_cues().iter().filter(|c| c.id != id).map(|c| (c.id, c.label(), matches!(c.action, CueAction::Audio(_)))).collect();
        let patches: Vec<NetworkPatch> = ws.network_patches.clone();
        let endpoints: Vec<String> = ws.connections.custom.iter().map(|e| e.name.clone()).collect();
        let scenes: Vec<String> = self.project.scenes.iter().map(|s| s.name.clone()).collect();
        let battens: Vec<(String, BattenKind)> = self.state().battens.iter().map(|b| (b.name.clone(), b.kind)).collect();
        let winches: Vec<(u32, String)> = self.project.rig.iter().filter(|r| r.kind == RigKind::Winch).map(|r| (r.id, r.name.clone())).collect();
        let max_trim = self.project.venue.max_trim();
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
        for (wid, _) in &winches {
            cur_values.push((MoveTarget::Winch(*wid), self.stage_value(MoveTarget::Winch(*wid))));
        }
        let mut props: Vec<(u32, String)> = Vec::new();
        for p in self.project.scenes.iter().flat_map(|s| &s.state.pieces) {
            if p.practical.is_some() && !props.iter().any(|x| x.0 == p.id) {
                props.push((p.id, p.name.clone()));
            }
        }
        for (pid, _) in &props {
            cur_values.push((MoveTarget::Prop(*pid), self.stage_value(MoveTarget::Prop(*pid))));
        }
        let gear: Vec<(usize, String)> = self.state().lights.iter().enumerate().filter(|(_, l)| l.kind.makes_fog()).map(|(i, l)| (i, l.name.clone())).collect();
        for (i, _) in &gear {
            cur_values.push((MoveTarget::Equipment(*i), self.stage_value(MoveTarget::Equipment(*i))));
        }
        let look_now = self.record_look();
        let quick_looks: Vec<(String, Vec<LightLevel>)> = ["Warm interior", "Bright day", "Sunset", "Moonlight", "Dramatic side", "Blackout"]
            .iter()
            .map(|n| {
                let mut st = self.state().clone();
                crate::sample::apply_look(&mut st, n);
                (n.to_string(), st.lights.iter().map(|l| LightLevel { name: l.name.clone(), intensity: l.intensity, color: l.color, pose: None }).collect())
            })
            .collect();
        let audio_info = match self.project.workspace.find(id).and_then(|c| c.action.audio().cloned()) {
            Some(a) => Some((self.audio_len(id, &a), self.show_rt.engine.flags.get(&id).and_then(|f| f.broken.clone()))),
            None => None,
        };
        let Some(c) = self.project.workspace.find_mut(id) else { return };
        let target_combo = |ui: &mut Ui, salt: &str, t: &mut CueId, zero: &str, only_audio: bool| {
            let cur = others.iter().find(|o| o.0 == *t).map(|o| o.1.clone()).unwrap_or_else(|| zero.to_string());
            egui::ComboBox::from_id_salt(salt).width(240.0).selected_text(cur).show_ui(ui, |ui| {
                ui.selectable_value(t, 0, zero);
                for (oid, n, a) in &others {
                    if !only_audio || *a {
                        ui.selectable_value(t, *oid, n);
                    }
                }
            });
        };
        match &mut c.action {
            CueAction::Audio(a) => audio_editor(ui, a, &audio_info, out),
            CueAction::LinkedAudioLighting { audio, look, sound_offset, light_offset, light_fade } => {
                ui.label(RichText::new("🔗 One GO plays the sound and fades the lights. Each can wait its own time after the cue starts.").strong());
                egui::Grid::new("linked").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
                    ui.label("Sound starts after");
                    ui.add(egui::DragValue::new(sound_offset).speed(0.05).range(0.0..=600.0).suffix(" s"));
                    ui.end_row();
                    ui.label("Lights start after");
                    ui.add(egui::DragValue::new(light_offset).speed(0.05).range(0.0..=600.0).suffix(" s"));
                    ui.end_row();
                    ui.label("Lights fade time");
                    ui.add(egui::DragValue::new(light_fade).speed(0.05).range(0.0..=600.0).suffix(" s")).on_hover_text("0 = snap");
                    ui.end_row();
                });
                egui::CollapsingHeader::new(RichText::new("🔊 Sound").strong()).default_open(true).show(ui, |ui| audio_editor(ui, audio, &audio_info, out));
                egui::CollapsingHeader::new(RichText::new("💡 Lights").strong()).default_open(true).show(ui, |ui| look_editor(ui, look, &look_now, &quick_looks, out));
                ui.label(RichText::new("Separate (Basics tab or masthead) splits it into a sound cue and a lighting cue with their own GO.").size(11.5).color(Color32::from_gray(150)));
            }
            CueAction::Fade { target, volume_db, rate, stop } => {
                ui.horizontal(|ui| {
                    ui.label("Fade");
                    target_combo(ui, "fade_t", target, "every playing sound", true);
                });
                ui.add(egui::Slider::new(volume_db, -60.0..=12.0).suffix(" dB").text("to volume"));
                let mut ch = rate.is_some();
                if ui.checkbox(&mut ch, "Change speed / pitch too").changed() {
                    *rate = if ch { Some(1.0) } else { None };
                }
                if let Some(r) = rate.as_mut() {
                    ui.add(egui::Slider::new(r, 0.25..=2.0).text("to speed").custom_formatter(|v, _| format!("×{v:.2}")));
                }
                ui.checkbox(stop, "Stop the sound when the fade ends");
                ui.label(RichText::new("The fade takes the cue's Duration (Basics tab).").size(11.5).color(Color32::from_gray(150)));
            }
            CueAction::Stage { scene, moves } => {
                ui.horizontal(|ui| {
                    ui.label("Scene layout");
                    let cur = scene.and_then(|s| scenes.get(s).cloned()).unwrap_or("keep the current scene".into());
                    egui::ComboBox::from_id_salt("stage_scene").width(220.0).selected_text(cur).show_ui(ui, |ui| {
                        ui.selectable_value(scene, None, "keep the current scene");
                        for (k, n) in scenes.iter().enumerate() {
                            ui.selectable_value(scene, Some(k), n);
                        }
                    });
                });
                let label_of = |w: MoveTarget| -> String {
                    match w {
                        MoveTarget::BattenHeight(b) => format!("⬍ {} height", battens.get(b).map(|x| x.0.as_str()).unwrap_or("?")),
                        MoveTarget::BattenOpen(b) => format!("↔ {} open", battens.get(b).map(|x| x.0.as_str()).unwrap_or("?")),
                        MoveTarget::Revolve => "⟳ Revolve angle".into(),
                        MoveTarget::PitLift => "🎻 Pit lift".into(),
                        MoveTarget::StageLift => "⬍ Stage lift".into(),
                        MoveTarget::Prop(pid) => format!("🔔 {}", props.iter().find(|w| w.0 == pid).map(|w| w.1.as_str()).unwrap_or("a prop")),
                        MoveTarget::Equipment(i) => format!("💨 {}", gear.iter().find(|w| w.0 == i).map(|w| w.1.as_str()).unwrap_or("equipment")),
                        MoveTarget::Winch(wid) => format!("⚙ {} cable", winches.iter().find(|w| w.0 == wid).map(|w| w.1.as_str()).unwrap_or("winch")),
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
                            MoveTarget::Prop(_) | MoveTarget::Equipment(_) => {
                                ui.add(egui::Slider::new(&mut m.value, 0.0..=1.0).custom_formatter(|v, _| if v < 0.01 { "off".into() } else if v > 0.99 { "on".into() } else { format!("{:.0}%", v * 100.0) }));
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
                                MoveTarget::BattenHeight(_) => {
                                    if *val > max_trim * 0.6 {
                                        1.0f32.max(*val - 4.0)
                                    } else {
                                        max_trim
                                    }
                                }
                                MoveTarget::BattenOpen(_) => {
                                    if *val > 0.5 {
                                        0.0
                                    } else {
                                        1.0
                                    }
                                }
                                MoveTarget::Prop(_) | MoveTarget::Equipment(_) => if *val > 0.5 { 0.0 } else { 1.0 },
                                MoveTarget::Revolve => *val + 90.0,
                                _ => *val,
                            };
                            moves.push(StageMove { what: *w, value: to });
                            ui.close();
                        }
                    }
                });
                ui.label(RichText::new("Moves glide over the cue's Duration.").size(11.5).color(Color32::from_gray(150)));
            }
            CueAction::Lighting { look } => look_editor(ui, look, &look_now, &quick_looks, out),
            CueAction::Network { patch, host, port, address, args } => {
                ui.horizontal(|ui| {
                    ui.label("Send to");
                    egui::ComboBox::from_id_salt("patch").selected_text(if patch.is_empty() { "an address…".to_string() } else { patch.clone() }).show_ui(ui, |ui| {
                        ui.selectable_value(patch, String::new(), "an address (below)");
                        for p in &patches {
                            ui.selectable_value(patch, p.name.clone(), format!("{} ({}:{})", p.name, p.host, p.port));
                        }
                    });
                });
                if patch.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(host).desired_width(130.0).hint_text("192.168.1.20"));
                        ui.label(":");
                        ui.add(egui::DragValue::new(port).range(1..=65535));
                    });
                }
                ui.menu_button("Ready-made messages ▸", |ui| {
                    for (n, a) in [("QLab – GO", "/go"), ("QLab – start cue 1", "/cue/1/start"), ("QLab – panic", "/panic"), ("ETC Eos – fire cue 1/1", "/eos/cue/1/1/fire"), ("ETC Eos – GO", "/eos/key/go_0"), ("Companion – press 1/1", "/press/bank/1/1")] {
                        if ui.button(n).clicked() {
                            *address = a.into();
                            args.clear();
                            ui.close();
                        }
                    }
                });
                ui.add(egui::TextEdit::singleline(address).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace));
                ui.add(egui::TextEdit::singleline(args).desired_width(f32::INFINITY).hint_text("arguments, e.g. 1 0.5 \"text\"").font(egui::TextStyle::Monospace));
                if ui.button("📤 Send it now").clicked() {
                    out.send_now = true;
                }
            }
            CueAction::Group { mode, children } => {
                egui::ComboBox::from_id_salt("gmode").width(260.0).selected_text(mode.label()).show_ui(ui, |ui| {
                    for m in GroupMode::all() {
                        if ui.selectable_label(mode.same_kind(&m), m.label()).clicked() && !mode.same_kind(&m) {
                            *mode = m;
                        }
                    }
                });
                if let GroupMode::Playlist { crossfade, looped, shuffle } = mode {
                    ui.add(egui::Slider::new(crossfade, 0.0..=20.0).suffix(" s").text("crossfade"));
                    ui.checkbox(looped, "Loop the playlist");
                    ui.checkbox(shuffle, "Shuffle (new order each pass)");
                }
                let help = match mode {
                    GroupMode::Timeline => "All children start together; each child's pre-wait is its place on the timeline. The group ends when they all have.",
                    GroupMode::Playlist { .. } => "Children play one after another, optionally crossfading, looping or shuffled.",
                    GroupMode::StartFirstAndEnter => "GO starts the first child and the playhead moves into the group, so the next GO takes the next child.",
                    GroupMode::StartFirst => "Starts the first child; the children then follow their own continue modes.",
                    GroupMode::StartRandom => "Starts one child at random – each once before any repeats.",
                };
                ui.label(RichText::new(help).size(11.5).color(Color32::from_gray(150)));
                ui.label(format!("{} cues inside (select the group and use ➕ Add inside group).", children.len()));
            }
            CueAction::Stop { target, hard } => {
                ui.horizontal(|ui| {
                    ui.label("Stop");
                    target_combo(ui, "stop_t", target, "everything", false);
                });
                ui.checkbox(hard, "Hard stop (no fade)");
            }
            CueAction::Start { target } | CueAction::Goto { target } => {
                ui.horizontal(|ui| {
                    ui.label("Cue");
                    target_combo(ui, "start_t", target, "(choose a cue)", false);
                });
            }
            CueAction::Arm { target, arm } => {
                ui.horizontal(|ui| {
                    ui.selectable_value(arm, true, "Arm");
                    ui.selectable_value(arm, false, "Disarm");
                    target_combo(ui, "arm_t", target, "(choose a cue)", false);
                });
            }
            CueAction::Wait => {
                ui.label("Waits for its Duration – useful to space out a chain.");
            }
            CueAction::Custom { endpoint, message } => {
                ui.horizontal(|ui| {
                    ui.label("Endpoint");
                    egui::ComboBox::from_id_salt("cust_ep").width(200.0).selected_text(if endpoint.is_empty() { "(choose)".to_string() } else { endpoint.clone() }).show_ui(ui, |ui| {
                        for e in &endpoints {
                            ui.selectable_value(endpoint, e.clone(), e);
                        }
                    });
                });
                ui.add(egui::TextEdit::singleline(message).desired_width(f32::INFINITY).hint_text("message, e.g. RELAY 1 ON\\r\\n").font(egui::TextStyle::Monospace));
                ui.label(RichText::new("Endpoints are set up in the Venue tab › Show Control & Connections. Escapes: \\r \\n \\t \\xNN.").size(11.5).color(Color32::from_gray(150)));
            }
            CueAction::Memo => {
                ui.label("A note in the cue list. It does nothing when it fires.");
            }
        }
    }

    fn inspector_actions(&mut self, id: CueId, out: Actions, now: f64) {
        if out.learn {
            self.show_rt.midi_learn = if self.show_rt.midi_learn == Some(id) { None } else { Some(id) };
            if self.show_rt.midi_learn.is_some() && self.show_rt.net.midi.is_none() {
                self.notify("Choose and switch on a MIDI input in ⚙ Show settings first", now);
            }
        }
        if let Some(look) = out.show_look {
            let lights = self.state().lights.clone();
            let cur = current_levels(&lights, &self.show_rt.lights);
            self.show_rt.lights = Some(look_for_rig(&look, &lights, &cur));
            self.work_mode = false;
        }
        if out.send_now {
            if let Some(CueAction::Network { patch, host, port, address, .. }) = self.project.workspace.find(id).map(|c| c.action.clone()) {
                let (h, p) = match self.project.workspace.network_patches.iter().find(|x| x.name == patch) {
                    Some(x) if !patch.is_empty() => (x.host.clone(), x.port),
                    _ => (host, port),
                };
                self.send_test(&h, p, &address, now);
            }
        }
        let mut reload = false;
        if out.choose_file {
            if let Some(p) = rfd::FileDialog::new().add_filter("Sound", &["wav", "mp3", "ogg", "flac", "aif", "aiff"]).pick_file() {
                if let Some(a) = self.project.workspace.find_mut(id).and_then(|c| c.action.audio_mut()) {
                    a.file = p.to_string_lossy().to_string();
                    a.embedded = None;
                }
                reload = true;
            }
        }
        if let Some(e) = out.embed {
            let mut msg = None;
            if let Some(a) = self.project.workspace.find_mut(id).and_then(|c| c.action.audio_mut()) {
                if e {
                    match std::fs::read(&a.file) {
                        Ok(b) if b.len() <= 60 * 1024 * 1024 => a.embedded = Some(crate::audio::b64_encode(&b)),
                        Ok(_) => msg = Some("That file is over 60 MB – keep it next to the project instead"),
                        Err(_) => msg = Some("Can't read the sound file"),
                    }
                } else {
                    a.embedded = None;
                }
            }
            if let Some(m) = msg {
                self.notify(m, now);
            }
            reload = true;
        }
        if reload {
            if let Some(a) = self.project.workspace.find(id).and_then(|c| c.action.audio().cloned()) {
                if let Some((k, s)) = self.audio_source(id, &a) {
                    let au = self.show_rt.audio.get_or_insert_with(Default::default);
                    au.forget(&k);
                    au.load(&k, s);
                }
            }
            self.show_rt.last_check = -10.0;
        }
    }
}

/// Sound file, level, pan, output, trims, fades and loop (audio cues and linked cues).
fn audio_editor(ui: &mut Ui, a: &mut AudioParams, audio_info: &Option<(Option<f32>, Option<String>)>, out: &mut Actions) {
    let fname = std::path::Path::new(&a.file).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or("(no file)".into());
    ui.horizontal(|ui| {
        ui.label("File:");
        ui.label(RichText::new(fname).strong());
        if ui.button("📂").on_hover_text("Choose a sound file").clicked() {
            out.choose_file = true;
        }
    });
    if let Some((len, broken)) = audio_info {
        if let Some(b) = broken {
            ui.label(RichText::new(format!("✖ {b}")).color(Color32::from_rgb(220, 80, 70)));
        } else if let Some(l) = len {
            ui.label(RichText::new(format!("Plays for {}", mmss(*l as f64))).color(Color32::from_gray(150)));
        }
    }
    let mut emb = a.embedded.is_some();
    if ui.checkbox(&mut emb, "Keep the sound inside the project file").changed() {
        out.embed = Some(emb);
    }
    egui::Grid::new("audio").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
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
        ui.label("Start / end");
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut a.start).speed(0.05).range(0.0..=36000.0).suffix(" s"));
            ui.add(egui::DragValue::new(&mut a.end).speed(0.05).range(0.0..=36000.0).custom_formatter(|v, _| if v <= 0.0 { "end".into() } else { format!("{v:.2} s") }));
        });
        ui.end_row();
        ui.label("Fade in / out");
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut a.fade_in).speed(0.05).range(0.0..=120.0).suffix(" s"));
            ui.add(egui::DragValue::new(&mut a.fade_out).speed(0.05).range(0.0..=120.0).suffix(" s"));
        });
        ui.end_row();
        ui.label("Curve");
        egui::ComboBox::from_id_salt("curve").selected_text(a.curve.label()).show_ui(ui, |ui| {
            for k in Curve::ALL {
                ui.selectable_value(&mut a.curve, k, k.label());
            }
        });
        ui.end_row();
    });
    ui.checkbox(&mut a.looped, "Loop (until stopped, faded or devamped)");
}

/// A lighting look: record, quick looks, show now and levels (lighting cues and linked cues).
fn look_editor(ui: &mut Ui, look: &mut Vec<LightLevel>, look_now: &[LightLevel], quick_looks: &[(String, Vec<LightLevel>)], out: &mut Actions) {
    ui.label(format!("Look: {} fixtures, {} lit", look.len(), look.iter().filter(|l| l.intensity > 0.01).count()));
    ui.horizontal_wrapped(|ui| {
        if ui.button("📸 Record the current look").clicked() {
            *look = look_now.to_vec();
        }
        ui.menu_button("From a quick look ▸", |ui| {
            for (n, l) in quick_looks {
                if ui.button(n).clicked() {
                    *look = l.clone();
                    ui.close();
                }
            }
        });
        if ui.button("👁 Show it now").clicked() {
            out.show_look = Some(look.clone());
        }
    });
    egui::CollapsingHeader::new("Levels").default_open(false).show(ui, |ui| {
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
