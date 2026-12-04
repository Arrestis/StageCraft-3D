// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Venue tab's "Show Control & Connections" section: the venue's connection mode
//! (Local, External / Network, DMX, Custom), OSC, DMX in / out, MIDI / MSC and custom
//! endpoints, live status lights and Test Connection. Saved with the project's workspace.

use crate::app::*;
use crate::panels::ACCENT;
use egui::{Color32, RichText, Ui};
use stagecraft_showcontrol::connections::{ConnectionMode, CustomEndpoint, DmxProtocol, EndpointKind};

const OK: Color32 = Color32::from_rgb(80, 190, 90);
const BAD: Color32 = Color32::from_rgb(220, 80, 70);
const OFF: Color32 = Color32::from_rgb(120, 120, 125);
const WAIT: Color32 = Color32::from_rgb(220, 180, 60);

fn dot(ui: &mut Ui, c: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
        ui.painter().circle_filled(r.center(), 5.0, c);
        ui.label(RichText::new(text).size(12.0));
    });
}

impl App {
    /// One line per connection: (colour, text).
    pub fn connection_status(&self) -> Vec<(Color32, String)> {
        let eff = self.connections_live();
        let mut v = Vec::new();
        v.push((OK, "Built-in sound, 3D stage and lighting".to_string()));
        if eff.osc {
            if !self.show_rt.bridge.errors.is_empty() {
                v.push((BAD, format!("OSC: {}", self.show_rt.bridge.errors[0])));
            } else if self.show_rt.bridge.running() {
                v.push((OK, format!("OSC listening on {} (replies {}) · {} listening client(s)", self.project.workspace.settings.osc.port, self.project.workspace.settings.osc.reply_port, self.show_rt.bridge.listeners())));
            } else {
                v.push((WAIT, "OSC starting…".into()));
            }
        }
        if eff.dmx_in {
            let ib = self.show_rt.net.inbox.lock().unwrap();
            let fresh = ib.universes.values().filter(|u| u.last.elapsed().as_secs_f32() < 3.0).count();
            if self.show_rt.net.errors.iter().any(|e| e.contains("Art-Net") || e.contains("sACN")) {
                v.push((BAD, self.show_rt.net.errors.iter().find(|e| e.contains("Art-Net") || e.contains("sACN")).cloned().unwrap_or_default()));
            } else if fresh > 0 {
                v.push((OK, format!("DMX in: {fresh} universe(s) receiving")));
            } else {
                v.push((WAIT, "DMX in: listening, nothing received yet".into()));
            }
        }
        if eff.dmx_out {
            let d = &self.show_rt.dmx_out;
            if d.frames == 0 && d.status.is_empty() {
                v.push((WAIT, "DMX out: starting…".into()));
            } else {
                v.push((if d.ok { OK } else { BAD }, format!("DMX out: {}", d.status)));
            }
        }
        if eff.midi {
            match &self.show_rt.net.midi {
                Some(m) => v.push((OK, format!("MIDI in: {}", m.name))),
                None => v.push((if self.project.show.settings.midi_device.is_empty() { WAIT } else { BAD }, if self.project.show.settings.midi_device.is_empty() { "MIDI: choose a port".into() } else { self.show_rt.net.errors.iter().find(|e| e.starts_with("MIDI")).cloned().unwrap_or("MIDI: not open".into()) })),
            }
        }
        if eff.custom {
            for e in self.project.workspace.connections.custom.iter().filter(|e| e.enabled) {
                match self.show_rt.custom_status.get(&e.name) {
                    Some((ok, m)) => v.push((if *ok { OK } else { BAD }, format!("{}: {m}", e.name))),
                    None => v.push((OFF, format!("{}: not used yet", e.name))),
                }
            }
        }
        v
    }

    /// The small connection badge for the operator screen.
    pub fn connection_badge(&mut self, ui: &mut Ui) {
        let mode = self.project.workspace.connections.mode;
        let st = self.connection_status();
        let worst = if st.iter().any(|s| s.0 == BAD) { BAD } else if st.iter().any(|s| s.0 == WAIT) { WAIT } else { OK };
        let txt = RichText::new(format!("{} {}", mode.icon(), mode.label())).strong().color(Color32::WHITE);
        let r = ui.add(egui::Button::new(txt).fill(match mode {
            ConnectionMode::Local => Color32::from_rgb(60, 110, 70),
            ConnectionMode::Network => Color32::from_rgb(50, 90, 150),
            ConnectionMode::Dmx => Color32::from_rgb(130, 90, 30),
            ConnectionMode::Custom => Color32::from_rgb(90, 70, 130),
        }));
        let hover: Vec<String> = st.iter().map(|s| format!("• {}", s.1)).collect();
        if r.on_hover_text(format!("Connections (Venue tab › Show Control & Connections):\n{}", hover.join("\n"))).clicked() {
            self.tab = LeftTab::Venue;
            self.show_rt.operator = self.show_rt.player_detached && self.show_rt.operator;
        }
        ui.horizontal(|ui| {
            let (rr, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            ui.painter().circle_filled(rr.center(), 5.0, worst);
            ui.label(RichText::new(if worst == OK { "connections OK" } else if worst == WAIT { "waiting" } else { "a connection has a problem" }).size(11.0));
        });
    }

    /// Venue tab › Show Control & Connections.
    pub fn connections_section(&mut self, ui: &mut Ui, now: f64) {
        egui::CollapsingHeader::new(RichText::new("🎛 Show Control & Connections").strong()).default_open(true).show(ui, |ui| {
            ui.label(RichText::new("How this venue's show connects. Saved with the project.").size(11.5).color(Color32::from_gray(150)));
            let locked = self.show_rt.show_mode;
            ui.add_enabled_ui(!locked, |ui| {
                let c = &mut self.project.workspace.connections;
                ui.horizontal_wrapped(|ui| {
                    for m in ConnectionMode::ALL {
                        if ui.selectable_label(c.mode == m, RichText::new(format!("{} {}", m.icon(), m.label())).size(13.5)).on_hover_text(m.help()).clicked() {
                            c.mode = m;
                        }
                    }
                });
                ui.label(RichText::new(c.mode.help()).size(11.5).italics());
                if c.mode == ConnectionMode::Custom {
                    ui.checkbox(&mut c.custom_osc, "OSC bridge");
                    ui.checkbox(&mut c.custom_dmx_in, "DMX in");
                    ui.checkbox(&mut c.dmx_out.enabled, "DMX out");
                }
                ui.checkbox(&mut c.midi, "MIDI / MSC in (a cable – works in every mode)");
            });
            if locked {
                ui.label(RichText::new("🔒 Show Mode – connections are locked.").size(11.5).color(BAD));
            }
            let eff = self.connections_live();
            ui.add_enabled_ui(!locked, |ui| {
                if eff.osc || self.project.workspace.connections.mode == ConnectionMode::Network {
                    egui::CollapsingHeader::new("📡 External / Network (OSC)").default_open(false).show(ui, |ui| {
                        let o = &mut self.project.workspace.settings.osc;
                        egui::Grid::new("v_osc").num_columns(2).show(ui, |ui| {
                            ui.label("UDP + TCP port");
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
                            ui.add(egui::TextEdit::singleline(&mut o.bind).desired_width(110.0));
                            ui.end_row();
                        });
                        ui.label(RichText::new(format!("{} passcode(s) · targets, passcodes and Override Controls: Show settings", o.passcodes.len())).size(11.0).color(Color32::from_gray(150)));
                        ui.label(RichText::new("Network cue destinations").strong());
                        for p in self.project.workspace.network_patches.iter_mut() {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(100.0));
                                ui.add(egui::TextEdit::singleline(&mut p.host).desired_width(90.0));
                                ui.add(egui::DragValue::new(&mut p.port).range(1..=65535));
                            });
                        }
                        if ui.small_button("➕ Destination").clicked() {
                            self.project.workspace.network_patches.push(stagecraft_showcontrol::model::NetworkPatch { name: "Eos console".into(), host: "192.168.1.10".into(), port: 8000 });
                        }
                    });
                }
                let dm = self.project.workspace.connections.mode;
                if matches!(dm, ConnectionMode::Dmx | ConnectionMode::Custom) {
                    egui::CollapsingHeader::new("💡 DMX (Art-Net · sACN · USB DMX)").default_open(false).show(ui, |ui| {
                        let s = &mut self.project.show.settings;
                        ui.label(RichText::new("In – a desk drives the 3D lights").strong());
                        ui.checkbox(&mut s.artnet_enabled, "Art-Net in (UDP 6454)");
                        ui.checkbox(&mut s.sacn_enabled, "sACN in (UDP 5568)");
                        ui.horizontal(|ui| {
                            ui.label("Interface");
                            egui::ComboBox::from_id_salt("v_bind").selected_text(s.bind_ip.clone()).show_ui(ui, |ui| {
                                ui.selectable_value(&mut s.bind_ip, "0.0.0.0".into(), "every network (0.0.0.0)");
                                ui.selectable_value(&mut s.bind_ip, "127.0.0.1".into(), "this computer (127.0.0.1)");
                                for ip in &self.show_rt.net.ips {
                                    if ip != "127.0.0.1" {
                                        ui.selectable_value(&mut s.bind_ip, ip.clone(), ip);
                                    }
                                }
                            });
                        });
                        ui.checkbox(&mut s.dmx_live, "Incoming DMX drives the 3D fixtures");
                        ui.separator();
                        ui.label(RichText::new("Out – lighting cues drive real lights").strong());
                        let d = &mut self.project.workspace.connections.dmx_out;
                        ui.checkbox(&mut d.enabled, "Send DMX");
                        egui::ComboBox::from_id_salt("v_proto").selected_text(d.protocol.label()).show_ui(ui, |ui| {
                            for p in DmxProtocol::ALL {
                                ui.selectable_value(&mut d.protocol, p, p.label());
                            }
                        });
                        if d.protocol == DmxProtocol::UsbDmx {
                            ui.horizontal(|ui| {
                                ui.label("Port");
                                ui.add(egui::TextEdit::singleline(&mut d.usb_port).hint_text(if cfg!(windows) { "COM3" } else { "/dev/ttyUSB0" }).desired_width(110.0));
                            });
                        } else {
                            ui.horizontal(|ui| {
                                ui.label("Send to");
                                ui.add(egui::TextEdit::singleline(&mut d.dest).hint_text(if d.protocol == DmxProtocol::Sacn { "multicast" } else { "broadcast" }).desired_width(120.0)).on_hover_text("Leave empty for broadcast (Art-Net) / multicast (sACN); 127.0.0.1 = software on this computer; or a node's IP");
                            });
                        }
                        ui.add(egui::Slider::new(&mut d.rate, 1..=44).text("frames / s"));
                        let mut us: Vec<u16> = self.state().lights.iter().filter(|l| l.kind.footprint() > 0 && l.dmx.address > 0).map(|l| l.dmx.universe).collect();
                        us.sort_unstable();
                        us.dedup();
                        ui.label(RichText::new(format!("Universes from the Patch tab: {}", if us.is_empty() { "none patched yet".into() } else { us.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(", ") })).size(11.0).color(Color32::from_gray(150)));
                    });
                }
                if self.project.workspace.connections.midi {
                    egui::CollapsingHeader::new("🎹 MIDI / MSC").default_open(false).show(ui, |ui| {
                        if self.show_rt.midi_devices.is_empty() {
                            self.show_rt.midi_devices = crate::midi::devices();
                        }
                        let s = &mut self.project.show.settings;
                        egui::ComboBox::from_id_salt("v_midi").width(200.0).selected_text(if s.midi_device.is_empty() { "choose a port…".to_string() } else { s.midi_device.clone() }).show_ui(ui, |ui| {
                            for d in &self.show_rt.midi_devices {
                                ui.selectable_value(&mut s.midi_device, d.clone(), d);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("MSC device ID");
                            ui.add(egui::DragValue::new(&mut s.msc_device).range(0..=126));
                            if ui.small_button("🔄").clicked() {
                                self.show_rt.midi_devices = crate::midi::devices();
                            }
                        });
                    });
                }
                if matches!(dm, ConnectionMode::Network | ConnectionMode::Custom) {
                    egui::CollapsingHeader::new("⚙ Custom endpoints (raw UDP / TCP / serial)").default_open(false).show(ui, |ui| {
                        ui.label(RichText::new("For relay boards, Arduino bridges, projectors or other show software. Custom cues send a message to one of these. Escapes: \\r \\n \\t \\xNN.").size(11.0).color(Color32::from_gray(150)));
                        let mut rm = None;
                        let mut test = None;
                        let status = self.show_rt.custom_status.clone();
                        for (k, e) in self.project.workspace.connections.custom.iter_mut().enumerate() {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut e.enabled, "");
                                    ui.add(egui::TextEdit::singleline(&mut e.name).desired_width(100.0));
                                    egui::ComboBox::from_id_salt(("ek", k)).width(80.0).selected_text(e.kind.label()).show_ui(ui, |ui| {
                                        for kk in EndpointKind::ALL {
                                            ui.selectable_value(&mut e.kind, kk, kk.label());
                                        }
                                    });
                                    if ui.small_button("✖").clicked() {
                                        rm = Some(k);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.add(egui::TextEdit::singleline(&mut e.address).hint_text(if e.kind == EndpointKind::Serial { "COM4" } else { "192.168.1.50" }).desired_width(110.0));
                                    if e.kind != EndpointKind::Serial {
                                        ui.add(egui::DragValue::new(&mut e.port).range(1..=65535));
                                    }
                                    ui.add(egui::TextEdit::singleline(&mut e.test_message).hint_text("test message").desired_width(90.0));
                                    if ui.small_button("Test").clicked() {
                                        test = Some(k);
                                    }
                                });
                                if let Some((ok, m)) = status.get(&e.name) {
                                    dot(ui, if *ok { OK } else { BAD }, m);
                                }
                            });
                        }
                        if let Some(k) = rm {
                            self.project.workspace.connections.custom.remove(k);
                        }
                        if ui.small_button("➕ Endpoint").clicked() {
                            let n = self.project.workspace.connections.custom.len() + 1;
                            self.project.workspace.connections.custom.push(CustomEndpoint { name: format!("Endpoint {n}"), kind: EndpointKind::Udp, address: "127.0.0.1".into(), port: 7000, enabled: true, test_message: "PING\\r\\n".into() });
                        }
                        if let Some(k) = test {
                            let e = self.project.workspace.connections.custom[k].clone();
                            let msg = if e.test_message.is_empty() { "PING\\r\\n".to_string() } else { e.test_message.clone() };
                            crate::custom::send(&e, &msg, &self.show_rt.custom_results);
                        }
                    });
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Status").strong());
            for (c, t) in self.connection_status() {
                dot(ui, c, &t);
            }
            if ui.button("🔍 Test Connection").on_hover_text("Checks every connection this mode uses and sends test messages").clicked() {
                self.test_connections(now);
            }
            for (name, ok, msg) in &self.show_rt.conn_test {
                dot(ui, if *ok { OK } else { BAD }, &format!("{name}: {msg}"));
            }
            ui.label(RichText::new(format!("Mode badge in the Show Player: {} {}", self.project.workspace.connections.mode.icon(), self.project.workspace.connections.mode.label())).size(11.0).color(ACCENT));
        });
    }

    /// Venue tab › Test Connection.
    pub fn test_connections(&mut self, now: f64) {
        let eff = self.connections_live();
        let mut out: Vec<(String, bool, String)> = Vec::new();
        out.push(("Local".into(), true, "built-in sound, stage and lighting are ready".into()));
        let ap = self.project.workspace.audio_patch.clone();
        let au = self.show_rt.audio.get_or_insert_with(Default::default);
        au.start(&ap.foh, &ap.monitor);
        match au.error.clone() {
            Some(e) => out.push(("Sound".into(), false, e)),
            None => out.push(("Sound".into(), true, "output open".into())),
        }
        if eff.osc {
            let o = self.project.workspace.settings.osc.clone();
            if let Some(e) = self.show_rt.bridge.errors.first() {
                out.push(("OSC".into(), false, e.clone()));
            } else {
                self.send_test("127.0.0.1", o.port, "/thump", now);
                out.push(("OSC".into(), self.show_rt.bridge.running(), if self.show_rt.bridge.running() { format!("listening on {} – sent /thump to itself", o.port) } else { "not listening yet".into() }));
            }
        }
        if eff.dmx_in {
            let n = self.show_rt.net.inbox.lock().unwrap().universes.len();
            out.push(("DMX in".into(), n > 0, if n > 0 { format!("{n} universe(s) seen") } else { "listening – nothing received yet (is the desk sending?)".into() }));
        }
        if eff.dmx_out {
            let u = self.dmx_universes();
            let cfg = self.project.workspace.connections.dmx_out.clone();
            let sent = self.show_rt.dmx_out.tick(&cfg, &u, now, true);
            out.push(("DMX out".into(), sent, self.show_rt.dmx_out.status.clone()));
        }
        if eff.midi {
            out.push(("MIDI".into(), self.show_rt.net.midi.is_some(), self.show_rt.net.midi.as_ref().map(|m| format!("{} open", m.name)).unwrap_or("not open – choose a port".into())));
        }
        if eff.custom {
            for e in self.project.workspace.connections.custom.clone().into_iter().filter(|e| e.enabled) {
                let msg = if e.test_message.is_empty() { "PING\\r\\n".to_string() } else { e.test_message.clone() };
                out.push((e.name.clone(), true, "sending test message…".into()));
                crate::custom::send(&e, &msg, &self.show_rt.custom_results);
            }
        }
        self.show_rt.conn_test = out;
        self.show_rt.net.refresh_ips();
    }
}
