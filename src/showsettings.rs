// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Show settings window: workspace timing, the OSC bridge (ports, TCP, plain text,
//! passcodes and permission scopes), network and audio patches, MIDI, DMX in, this
//! computer's addresses and the message monitor.

use crate::app::*;
use crate::panels::{heading, ACCENT};
use crate::show::*;
use egui::{Color32, RichText};
use stagecraft_showcontrol::model::{NetworkPatch, Passcode};
use std::sync::Arc;

impl App {
    pub fn show_settings_window(&mut self, ctx: &egui::Context, now: f64) {
        if !self.show_rt.settings_open {
            return;
        }
        if self.show_rt.net.ips.is_empty() {
            self.show_rt.net.refresh_ips();
            self.show_rt.out_devices = crate::audio::output_devices();
            self.show_rt.midi_devices = crate::midi::devices();
        }
        let mut open = true;
        let mut tone = None;
        let mut ping = false;
        let mut test_cue = false;
        let locked = self.show_rt.show_mode;
        egui::Window::new("⚙ Show settings").open(&mut open).default_width(900.0).default_height(560.0).resizable(true).show(ctx, |ui| {
            if locked {
                ui.label(RichText::new("🔒 Show Mode – settings are locked.").color(Color32::from_rgb(200, 90, 80)));
            }
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.add_enabled_ui(!locked, |ui| {
                    ui.columns(3, |cols| {
                        // ---- workspace + OSC bridge
                        let ui = &mut cols[0];
                        heading(ui, "Workspace");
                        let ws = &mut self.project.workspace;
                        ui.horizontal(|ui| {
                            ui.label("Name");
                            ui.text_edit_singleline(&mut ws.name);
                        });
                        let st = &mut ws.settings;
                        ui.add(egui::Slider::new(&mut st.double_go_protection, 0.0..=2.0).suffix(" s").text("Double-GO protection"));
                        ui.add(egui::Slider::new(&mut st.panic_duration, 0.0..=10.0).suffix(" s").text("Panic fade"));
                        ui.add(egui::Slider::new(&mut st.stop_fade, 0.0..=5.0).suffix(" s").text("Stop fade"));
                        heading(ui, "Spacebar (GO) and sound");
                        ui.label(RichText::new("When a sound set to Stop on next GO is playing:").size(12.0));
                        for m in [stagecraft_showcontrol::model::SpacebarMode::StopAndGo, stagecraft_showcontrol::model::SpacebarMode::StopThenGo] {
                            ui.radio_value(&mut st.spacebar, m, m.label());
                        }
                        ui.label(RichText::new("Sounds set to Keep audio playing carry on until a Stop / Fade cue, Panic or Hard Stop.").size(11.0).color(Color32::from_gray(140)));
                        heading(ui, "Lighting Back");
                        ui.horizontal(|ui| {
                            ui.label("Key");
                            for k in [stagecraft_showcontrol::model::BackKey::Both, stagecraft_showcontrol::model::BackKey::Backspace, stagecraft_showcontrol::model::BackKey::ShiftLeft] {
                                ui.radio_value(&mut st.light_back_key, k, k.label());
                            }
                        });
                        ui.add(egui::Slider::new(&mut st.light_back_fade, 0.0..=10.0).suffix(" s").text("Crossfade (0 = snap)"));
                        ui.label(RichText::new("Steps the lights back to the previous state. Sound is never stopped by it.").size(11.0).color(Color32::from_gray(140)));
                        heading(ui, "OSC bridge (QLab-style)");
                        let o = &mut st.osc;
                        ui.checkbox(&mut o.enabled, "Listen for OSC");
                        egui::Grid::new("oscg").num_columns(2).show(ui, |ui| {
                            ui.label("UDP / TCP port");
                            ui.add(egui::DragValue::new(&mut o.port).range(1024..=65535));
                            ui.end_row();
                            ui.label("Reply port");
                            ui.add(egui::DragValue::new(&mut o.reply_port).range(1024..=65535));
                            ui.end_row();
                            ui.label("TCP (SLIP)");
                            ui.checkbox(&mut o.tcp, "");
                            ui.end_row();
                            ui.label("Plain-text port");
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut o.text_enabled, "");
                                ui.add(egui::DragValue::new(&mut o.text_port).range(1024..=65535));
                            });
                            ui.end_row();
                            ui.label("Listen on");
                            ui.text_edit_singleline(&mut o.bind);
                            ui.end_row();
                        });
                        ui.label(RichText::new("Passcodes (none = everyone may view, edit and control)").strong());
                        let mut rm = None;
                        for (k, p) in o.passcodes.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut p.code).desired_width(60.0));
                                ui.checkbox(&mut p.view, "View");
                                ui.checkbox(&mut p.edit, "Edit");
                                ui.checkbox(&mut p.control, "Control");
                                if ui.small_button("✖").clicked() {
                                    rm = Some(k);
                                }
                            });
                        }
                        if let Some(k) = rm {
                            o.passcodes.remove(k);
                        }
                        if ui.small_button("➕ Passcode").clicked() {
                            o.passcodes.push(Passcode { code: "1234".into(), view: true, edit: false, control: true });
                        }
                        for l in &self.show_rt.bridge.listening {
                            ui.label(RichText::new(format!("✔ {l}")).size(11.5).color(Color32::from_rgb(90, 170, 90)));
                        }
                        for e in &self.show_rt.bridge.errors {
                            ui.label(RichText::new(format!("⚠ {e}")).size(11.5).color(Color32::from_rgb(220, 90, 70)));
                        }
                        if self.show_rt.bridge.running() {
                            ui.label(RichText::new(format!("{} client(s) asked for /listen updates", self.show_rt.bridge.listeners())).size(11.5));
                        }
                        ui.horizontal(|ui| {
                            ping = ui.button("📡 Test ping").on_hover_text("Sends /stagecraft/ping to the test address").clicked();
                            test_cue = ui.add_enabled(self.show_rt.bridge.running(), egui::Button::new("▶ Test cue")).on_hover_text("Sends /go to this app's own OSC port").clicked();
                        });
                        ui.horizontal(|ui| {
                            ui.label("Test address");
                            ui.add(egui::TextEdit::singleline(&mut self.project.show.settings.osc_out_host).desired_width(100.0));
                            ui.add(egui::DragValue::new(&mut self.project.show.settings.osc_out_port).range(1..=65535));
                        });

                        // ---- patches and MIDI
                        let ui = &mut cols[1];
                        heading(ui, "Network patches");
                        let ws = &mut self.project.workspace;
                        let mut rm = None;
                        for (k, p) in ws.network_patches.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(110.0));
                                ui.add(egui::TextEdit::singleline(&mut p.host).desired_width(90.0));
                                ui.add(egui::DragValue::new(&mut p.port).range(1..=65535));
                                if ui.small_button("✖").clicked() {
                                    rm = Some(k);
                                }
                            });
                        }
                        if let Some(k) = rm {
                            ws.network_patches.remove(k);
                        }
                        if ui.small_button("➕ Patch").clicked() {
                            ws.network_patches.push(NetworkPatch { name: "Eos console".into(), host: "192.168.1.10".into(), port: 8000 });
                        }
                        heading(ui, "Audio patch");
                        let devs = self.show_rt.out_devices.clone();
                        let ap = &mut self.project.workspace.audio_patch;
                        for (label, val, route) in [("Stereo FOH", &mut ap.foh, Route::Foh), ("Monitor / audition", &mut ap.monitor, Route::Monitor)] {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                let shown = if val.is_empty() {
                                    if route == Route::Foh {
                                        "system default".to_string()
                                    } else {
                                        "same as FOH".to_string()
                                    }
                                } else {
                                    val.clone()
                                };
                                if devs.is_empty() {
                                    ui.add(egui::TextEdit::singleline(val).hint_text(shown).desired_width(140.0));
                                } else {
                                    egui::ComboBox::from_id_salt(label).width(170.0).selected_text(shown).show_ui(ui, |ui| {
                                        ui.selectable_value(val, String::new(), if route == Route::Foh { "system default" } else { "same as FOH" });
                                        for d in &devs {
                                            ui.selectable_value(val, d.clone(), d);
                                        }
                                    });
                                }
                                if ui.small_button("🔊").on_hover_text("Test tone").clicked() {
                                    tone = Some(route);
                                }
                            });
                        }
                        if let Some(e) = self.show_rt.audio.as_ref().and_then(|a| a.error.clone()) {
                            ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(220, 90, 70)));
                        }
                        heading(ui, "MIDI in");
                        let s = &mut self.project.show.settings;
                        ui.checkbox(&mut s.midi_enabled, "Listen to MIDI");
                        egui::ComboBox::from_id_salt("midi_dev").width(200.0).selected_text(if s.midi_device.is_empty() { "choose a port…".to_string() } else { s.midi_device.clone() }).show_ui(ui, |ui| {
                            if self.show_rt.midi_devices.is_empty() {
                                ui.label("No MIDI inputs found");
                            }
                            for d in &self.show_rt.midi_devices {
                                ui.selectable_value(&mut s.midi_device, d.clone(), d);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("MSC device ID");
                            ui.add(egui::DragValue::new(&mut s.msc_device).range(0..=126));
                        });

                        // ---- this computer, DMX, monitor
                        let ui = &mut cols[2];
                        heading(ui, "This computer");
                        ui.label(RichText::new(self.show_rt.net.ips.join("  ")).monospace().color(ACCENT));
                        if ui.small_button("🔄 Look again").clicked() {
                            self.show_rt.net.refresh_ips();
                            self.show_rt.out_devices = crate::audio::output_devices();
                            self.show_rt.midi_devices = crate::midi::devices();
                        }
                        heading(ui, "DMX in");
                        let s = &mut self.project.show.settings;
                        ui.checkbox(&mut s.artnet_enabled, "Art-Net (UDP 6454)");
                        ui.checkbox(&mut s.sacn_enabled, "sACN / E1.31 (UDP 5568)");
                        ui.checkbox(&mut s.dmx_live, "Incoming DMX drives the 3D fixtures");
                        {
                            let ib = self.show_rt.net.inbox.lock().unwrap();
                            for (u, x) in ib.universes.iter() {
                                ui.label(RichText::new(format!("Universe {u} · {} · {} · {:.0}/s", x.source, x.from, x.rate)).size(11.5));
                            }
                        }
                        heading(ui, "Message monitor");
                        egui::ScrollArea::vertical().id_salt("mon").max_height(220.0).show(ui, |ui| {
                            if self.show_rt.bridge.log.is_empty() && self.show_rt.net.log.is_empty() {
                                ui.label(RichText::new("Nothing sent or received yet.").color(Color32::from_gray(140)));
                            }
                            for l in self.show_rt.bridge.log.iter().take(80) {
                                ui.label(RichText::new(l).monospace().size(10.5));
                            }
                            for (t, d, l) in self.show_rt.net.log.iter().take(80) {
                                ui.label(RichText::new(format!("{t:>7.1} {d:<4} {l}")).monospace().size(10.5));
                            }
                        });
                    });
                });
            });
        });
        if !open {
            self.show_rt.settings_open = false;
        }
        if ping {
            let (h, p) = (self.project.show.settings.osc_out_host.clone(), self.project.show.settings.osc_out_port);
            self.send_test(&h, p, "/stagecraft/ping", now);
        }
        if test_cue {
            let p = self.project.workspace.settings.osc.port;
            self.send_test("127.0.0.1", p, "/go", now);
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
            let ap = self.project.workspace.audio_patch.clone();
            let au = self.show_rt.audio.get_or_insert_with(Default::default);
            au.start(&ap.foh, &ap.monitor);
            let o = crate::audio::PlayOpts { gain: 1.0, pan: 0.0, route, start: 0.0, end: 0.0, looped: false, fade_in: 0.0, fade_out: 0.0, curve: Curve::Linear };
            au.mixer.lock().unwrap().play(0, clip, &o);
        }
    }
}
