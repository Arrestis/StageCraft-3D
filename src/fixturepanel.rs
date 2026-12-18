// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The lighting library in the Lights tab (Follow Spots, Profiles, Spotlights, Floodlights,
//! Practicals and Effects, Theatrical Effects, Pyrotechnics), and the Inspector sections for a
//! library fixture: barn doors, cells, and an effect's device, colour and live preview.

use crate::app::App;
use crate::fixtures::{self, Barn, Device, FixCat, DOORS};
use crate::model::*;
use crate::panels::heading;
use crate::rigpanel::Hang;
use crate::scene::OBJ_LIGHT;
use egui::{Color32, RichText, Ui};

const GREY: Color32 = Color32::from_rgb(150, 150, 150);

impl App {
    /// The lighting library, by category.
    pub fn library_section(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "Lighting library");
        ui.label(RichText::new("Click a fixture, then where it goes. Effects and pyro can be fired by any lighting cue (or Preview in the Inspector).").size(11.0).color(GREY));
        ui.checkbox(&mut self.show_pyro_zones, "Show safety zones round pyrotechnics");
        let places = self.hang_places();
        let mut add: Option<(&'static fixtures::Model, Option<Hang>)> = None;
        for cat in FixCat::ALL {
            egui::CollapsingHeader::new(format!("{} {}", cat.icon(), cat.label())).id_salt(("libcat", cat.label())).show(ui, |ui| {
                for mdl in fixtures::MODELS.iter().filter(|m| m.cat == cat) {
                    let lamp = if mdl.lamp.is_empty() { String::new() } else { format!(" · {}", mdl.lamp) };
                    let tip = format!("{}{}{}{}", mdl.title(), lamp, if mdl.barn { " · takes barn doors" } else { "" }, if mdl.cells > 1 { format!(" · {} cells", mdl.cells) } else { String::new() });
                    if mdl.piece.is_some() {
                        // A practical: the lamp goes on the set and into the plot.
                        if ui.button(format!("+ {}", mdl.title())).on_hover_text("Puts the lamp on the set and patches it into the lighting plot").clicked() {
                            add = Some((mdl, None));
                        }
                        continue;
                    }
                    ui.menu_button(format!("+ {}", mdl.title()), |ui| {
                        ui.label(RichText::new(tip).strong());
                        if let Some(d) = mdl.device {
                            if !d.colours().is_empty() {
                                ui.label(RichText::new(format!("{}: {}", d.colour_word(), d.colours().join(", "))).size(11.0).color(GREY));
                            }
                        }
                        ui.separator();
                        if matches!(mdl.kind, LightKind::Pyro | LightKind::SilkFlames | LightKind::Laser | LightKind::Hazer | LightKind::Fogger) {
                            if ui.button("On the stage floor").clicked() {
                                add = Some((mdl, Some(Hang::Floor)));
                                ui.close();
                            }
                        }
                        for (n, h) in &places {
                            if ui.button(n).clicked() {
                                add = Some((mdl, Some(h.clone())));
                                ui.close();
                            }
                        }
                    });
                }
            });
        }
        if let Some((mdl, hang)) = add {
            match (mdl.piece, hang) {
                (Some(name), _) => self.add_practical(name, now),
                (None, Some(h)) => {
                    let n = self.state().lights.iter().filter(|l| l.model == mdl.key).count() + 1;
                    let l = fixtures::light(mdl, n);
                    self.hang_fixture(l, h);
                    self.notify(format!("Added {}", mdl.title()), now);
                }
                _ => {}
            }
        }
    }

    /// A practical from the library: its lamp on the set, patched into the lighting plot.
    fn add_practical(&mut self, name: &str, now: f64) {
        let Some(it) = crate::library::presets().into_iter().find(|x| x.name.starts_with(name)) else { return };
        self.place_item(&it, now);
        let idx = (self.sel & !crate::scene::OBJ_MASK) as usize;
        self.patch_lamp(idx, now);
    }

    /// Barn doors, cells and effects of a library fixture.
    pub fn fixture_extras(&mut self, ui: &mut Ui, idx: usize, now: f64) {
        let Some(l) = self.state().lights.get(idx) else { return };
        let mdl = fixtures::of(l);
        let takes = mdl.is_some() || matches!(l.kind, LightKind::Fresnel | LightKind::Pc) || l.effect.is_some() || l.cells.len() > 1;
        if !takes {
            return;
        }
        heading(ui, if l.effect.is_some() { "Effect" } else { "Fixture" });
        if let Some(m) = mdl {
            ui.label(RichText::new(format!("{} {} · {}{}", m.cat.icon(), m.cat.label(), m.title(), if m.lamp.is_empty() { String::new() } else { format!(" · {}", m.lamp) })).size(11.0).color(GREY));
        }
        let takes_barn = mdl.map(|m| m.barn).unwrap_or(false) || matches!(l.kind, LightKind::Fresnel | LightKind::Pc);
        let mut preview = None;
        {
            let l = &mut self.state_mut().lights[idx];
            if takes_barn {
                egui::CollapsingHeader::new("🚪 Barn doors").id_salt("barn").default_open(true).show(ui, |ui| barn_ui(ui, l));
            }
            if l.cells.len() > 1 {
                egui::CollapsingHeader::new(format!("▦ Cells ({})", l.cells.len())).id_salt("cells").default_open(true).show(ui, |ui| {
                    for (i, c) in l.cells.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("Cell {}", i + 1));
                            ui.add(egui::Slider::new(&mut c.level, 0.0..=1.0).show_value(false));
                            let mut k = Color32::from_rgb((c.color[0] * 255.0) as u8, (c.color[1] * 255.0) as u8, (c.color[2] * 255.0) as u8);
                            if ui.color_edit_button_srgba(&mut k).changed() {
                                c.color = [k.r() as f32 / 255.0, k.g() as f32 / 255.0, k.b() as f32 / 255.0];
                            }
                        });
                    }
                    ui.label(RichText::new("Each cell's level and colour, on top of the fixture's own.").size(11.0).color(GREY));
                });
            }
            if let Some(e) = l.effect.as_mut() {
                let d = e.device;
                let title = if d.is_pyro() { "🎆 Pyrotechnic" } else { "🌫 Effect" };
                egui::CollapsingHeader::new(format!("{title}: {}", d.label())).id_salt("effect").default_open(true).show(ui, |ui| {
                    if d == Device::Confetti {
                        ui.horizontal(|ui| {
                            ui.label("Material");
                            for (m, txt) in [(false, "Paper"), (true, "Metallic")] {
                                if ui.selectable_label(e.metallic == m, txt).clicked() && e.metallic != m {
                                    e.metallic = m;
                                    e.colour = e.choices().first().map(|s| s.to_string()).unwrap_or_default();
                                }
                            }
                        });
                    }
                    let choices = e.choices();
                    if !choices.is_empty() {
                        ui.label(d.colour_word());
                        ui.horizontal_wrapped(|ui| {
                            for c in choices {
                                let rgb = fixtures::rgb(c);
                                let txt = RichText::new(*c).color(if rgb.iter().sum::<f32>() < 0.4 { Color32::from_gray(200) } else { Color32::from_rgb((rgb[0] * 255.0) as u8, (rgb[1] * 255.0) as u8, (rgb[2] * 255.0) as u8) });
                                if ui.selectable_label(e.colour == *c, txt).clicked() {
                                    e.colour = c.to_string();
                                }
                            }
                        });
                    }
                    if d == Device::Squib {
                        ui.checkbox(&mut e.blood_pack, "Include blood pack");
                    }
                    if !matches!(d, Device::Laser | Device::Squib | Device::Microdet | Device::LineRocket) {
                        ui.add(egui::Slider::new(&mut e.height, 0.2..=20.0).suffix(" m").fixed_decimals(1).text(if d == Device::SilkFlames { "flame height" } else { "height" }));
                    }
                    if !matches!(d, Device::Laser | Device::SilkFlames) {
                        ui.add(egui::Slider::new(&mut e.duration, 0.1..=30.0).suffix(" s").fixed_decimals(1).text("duration"));
                    }
                    if d == Device::Laser {
                        l.color = fixtures::rgb(if e.colour == "RGB" { "White" } else { &e.colour });
                    }
                    if d.is_pyro() {
                        let (r, h) = d.clearance(e);
                        ui.label(RichText::new(format!("Keep clear: {r:.1} m round it, {h:.1} m high. Pyrotechnics need a licensed operator.")).size(11.0).color(Color32::from_rgb(255, 140, 110)));
                    }
                    ui.horizontal(|ui| {
                        if ui.button("▶ Preview").on_hover_text("Plays it on stage now (the saved level doesn't change)").clicked() {
                            preview = Some(e.duration.max(1.5) as f64 + 0.5);
                        }
                        ui.label(RichText::new("Fires whenever its level is up in a lighting cue or scene.").size(11.0).color(GREY));
                    });
                });
            }
        }
        if let Some(secs) = preview {
            self.fx_preview.retain(|(i, _)| *i != idx);
            self.fx_preview.push((idx, now + secs));
        }
        if self.state().lights.get(idx).map(|l| l.kind == LightKind::Pyro).unwrap_or(false) {
            ui.checkbox(&mut self.show_pyro_zones, "Show safety zones round pyrotechnics");
        }
        let _ = OBJ_LIGHT;
    }

    /// Effects that are playing (or being previewed) need the picture redrawn.
    pub fn fx_running(&mut self, now: f64) -> bool {
        self.fx_preview.retain(|(_, until)| *until > now);
        let s = self.state();
        !self.fx_preview.is_empty() || s.lights.iter().any(|l| l.intensity > 0.01 && (l.kind.is_effect() || matches!(l.kind, LightKind::Strobe | LightKind::MirrorBall | LightKind::Hazer | LightKind::Fogger)))
    }

    /// Previews play at full level.
    pub fn apply_fx_preview(&self, p: &mut Project) {
        let cur = p.current.min(p.scenes.len().saturating_sub(1));
        for (i, _) in &self.fx_preview {
            if let Some(l) = p.scenes[cur].state.lights.get_mut(*i) {
                l.intensity = 1.0;
            }
        }
    }
}

/// Barn doors: on or off, the ring's turn, and each door.
pub fn barn_ui(ui: &mut Ui, l: &mut Light) {
    let mut on = l.barn_on().is_some();
    ui.horizontal(|ui| {
        if ui.checkbox(&mut on, "Barn doors attached").changed() {
            match l.barn.as_mut() {
                Some(b) => b.off = !on,
                None => l.barn = Some(Barn::default()),
            }
        }
    });
    let Some(b) = l.barn.as_mut().filter(|b| b.on()) else { return };
    ui.add(egui::Slider::new(&mut b.rot, 0.0..=360.0).suffix("°").fixed_decimals(0).text("turn all four")).on_hover_text("The doors turn together round the beam");
    for (i, n) in DOORS.iter().enumerate() {
        ui.add(egui::Slider::new(&mut b.doors[i], 0.0..=90.0).suffix("°").fixed_decimals(0).text(format!("{n} door in")));
    }
    ui.horizontal(|ui| {
        if ui.button("Open all").on_hover_text("Every door flat open: no trim").clicked() {
            b.doors = [0.0; 4];
        }
        if ui.button("Reset").on_hover_text("Open, and the ring straight").clicked() {
            b.doors = [0.0; 4];
            b.rot = 0.0;
        }
        if ui.button("Shutter to a slot").on_hover_text("Top and bottom in: a letterbox of light").clicked() {
            b.doors = [62.0, 62.0, 0.0, 0.0];
        }
    });
    ui.label(RichText::new("0° = open flat; 90° = straight across the beam. The beam and the light on stage are cut to the doors.").size(11.0).color(GREY));
}
