// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Add New Theatre: a four-step wizard. Start from a preset or a blank stage, type the
//! measurements in (or paste a tech spec and let the app read the numbers out), then save
//! the theatre to My venues on this computer.

use crate::app::*;
use crate::model::*;
use crate::panels::{deg_edit, len_edit, ACCENT};
use crate::venue_lib::{self, Found, VenueFile};
use egui::{Color32, RichText, Ui};

pub struct Wizard {
    pub step: usize,
    pub draft: Venue,
    /// Key of the preset it started from.
    pub start_from: String,
    pub spec_text: String,
    pub found: Vec<Found>,
    pub note: String,
}

const STEPS: [&str; 4] = ["Name & starting point", "Stage", "Flying & machinery", "Auditorium & save"];

impl Wizard {
    pub fn new(current: &Venue, step: usize) -> Self {
        let mut draft = crate::venues::presets().into_iter().find(|v| v.key == "custom").unwrap_or_else(|| current.clone());
        draft.name = String::new();
        draft.location = String::new();
        draft.notes = String::new();
        Wizard { step: step.clamp(1, 4), draft, start_from: "custom".into(), spec_text: String::new(), found: Vec::new(), note: String::new() }
    }
}

impl App {
    pub fn wizard_window(&mut self, ctx: &egui::Context, now: f64) {
        let Some(mut wz) = self.wizard.take() else { return };
        let feet = self.feet;
        let presets = self.venues.clone();
        let mine: Vec<Venue> = self.my_venues.iter().map(|v| v.venue.clone()).collect();
        let (mut open, mut finish, mut lookup) = (true, false, false);
        egui::Window::new("➕ Add new theatre")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(480.0)
            .default_height(560.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .show(ctx, |ui| {
                // Step strip.
                ui.horizontal(|ui| {
                    for (i, s) in STEPS.iter().enumerate() {
                        let n = i + 1;
                        let t = RichText::new(format!("{n} {s}")).size(12.0);
                        let t = if n == wz.step { t.strong().color(ACCENT) } else { t.color(Color32::from_gray(150)) };
                        if ui.selectable_label(n == wz.step, t).clicked() && !wz.draft.name.trim().is_empty() {
                            wz.step = n;
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().max_height(470.0).auto_shrink([false, true]).show(ui, |ui| match wz.step {
                    1 => step_name(ui, &mut wz, &presets, &mine, &mut lookup),
                    2 => step_stage(ui, &mut wz.draft, feet),
                    3 => step_flying(ui, &mut wz.draft, feet),
                    _ => step_house(ui, &mut wz.draft, feet),
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if wz.step > 1 && ui.button("◀ Back").clicked() {
                        wz.step -= 1;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let named = !wz.draft.name.trim().is_empty();
                        if wz.step < 4 {
                            if ui.add_enabled(named, egui::Button::new(RichText::new("Next ▶").strong())).clicked() {
                                wz.step += 1;
                            }
                        } else if ui.add_enabled(named, egui::Button::new(RichText::new("✔ Create & save to My venues").strong())).clicked() {
                            finish = true;
                        }
                        if !named {
                            ui.label(RichText::new("Give the theatre a name first").color(Color32::from_gray(150)));
                        }
                    });
                });
            });
        if lookup {
            let r = venue_lib::open_web_search(&wz.draft.name, &wz.draft.location);
            wz.note = match r {
                Ok(_) => "Opened a web search in your browser. Copy the venue's technical specifications and paste them below.".into(),
                Err(e) => format!("Couldn't open the browser ({e}). Search for the venue's tech specs and paste them below."),
            };
        }
        if finish {
            let mut v = wz.draft.clone();
            let taken: Vec<String> = self.venues.iter().map(|v| v.key.clone()).chain(self.my_venues.iter().map(|v| v.venue.key.clone())).collect();
            v.key = venue_lib::unique_key(&v.name, &taken);
            v.name = v.name.trim().to_string();
            if v.confidence.is_empty() || !v.confidence.starts_with("Entered") {
                v.confidence = if wz.found.is_empty() {
                    "Entered by you in Add new theatre".into()
                } else {
                    format!("Entered by you; {} measurements read from pasted specifications", wz.found.len())
                };
            }
            v.revolve_diameter = v.revolve_diameter.min(v.stage_width()).min(v.stage_depth);
            v.revolve_z = v.revolve_z.clamp(-v.stage_depth + v.revolve_diameter * 0.5, -v.revolve_diameter * 0.5);
            v.lift_z = v.lift_z.clamp(-v.stage_depth + v.lift_depth * 0.5, -v.lift_depth * 0.5);
            let vf = VenueFile::new(v);
            self.keep_venue(vf.clone(), now);
            self.set_venue_file(&vf, now);
            self.tab = LeftTab::Venue;
            return;
        }
        if open {
            self.wizard = Some(wz);
        }
    }
}

fn step_name(ui: &mut Ui, wz: &mut Wizard, presets: &[Venue], mine: &[Venue], lookup: &mut bool) {
    ui.label(RichText::new("Theatre name").strong());
    ui.add(egui::TextEdit::singleline(&mut wz.draft.name).hint_text("e.g. Town Hall Theatre").desired_width(f32::INFINITY));
    ui.label(RichText::new("Town / address").strong());
    ui.add(egui::TextEdit::singleline(&mut wz.draft.location).hint_text("e.g. Main Street, Uralla NSW").desired_width(f32::INFINITY));
    ui.label(RichText::new("Notes").strong());
    ui.add(egui::TextEdit::multiline(&mut wz.draft.notes).hint_text("Access, power, contacts, quirks of the space…").desired_rows(2).desired_width(f32::INFINITY));
    ui.add_space(6.0);
    ui.label(RichText::new("Start from").strong());
    ui.label(RichText::new("Pick the venue most like it; you change the numbers on the next pages.").size(11.5).color(Color32::from_gray(150)));
    let cur_name = presets.iter().chain(mine.iter()).find(|v| v.key == wz.start_from).map(|v| v.name.clone()).unwrap_or("Custom Stage".into());
    egui::ComboBox::from_id_salt("wz_start").width(300.0).selected_text(cur_name).show_ui(ui, |ui| {
        for v in presets.iter().chain(mine.iter()) {
            if ui.selectable_label(wz.start_from == v.key, &v.name).clicked() {
                let (name, loc, notes) = (wz.draft.name.clone(), wz.draft.location.clone(), wz.draft.notes.clone());
                wz.draft = v.clone();
                wz.draft.name = name;
                wz.draft.location = loc;
                wz.draft.notes = notes;
                wz.draft.confidence = String::new();
                wz.draft.tech_notes = String::new();
                wz.start_from = v.key.clone();
                venue_lib::apply_found(&mut wz.draft, &wz.found);
            }
        }
    });
    ui.add_space(8.0);
    ui.label(RichText::new("Have its tech specs?").strong());
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(!wz.draft.name.trim().is_empty(), egui::Button::new("🌐 Look up online…")).on_hover_text("Opens a web search for this venue's technical specifications in your browser").clicked() {
            *lookup = true;
        }
        ui.label(RichText::new("(needs internet – everything else works offline)").size(11.0).color(Color32::from_gray(140)));
    });
    if !wz.note.is_empty() {
        ui.label(RichText::new(&wz.note).size(11.5).color(Color32::from_rgb(150, 190, 230)));
    }
    ui.label(RichText::new("Paste a technical specification, email or web page text here and the app reads the stage measurements out of it:").size(11.5).color(Color32::from_gray(170)));
    ui.add(egui::TextEdit::multiline(&mut wz.spec_text).hint_text("Proscenium width 10.5 m\nProscenium height 6400 mm\nStage depth 9.2 m\nGrid height 15.2 m\nSeating capacity 402 …").desired_rows(5).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace));
    ui.horizontal(|ui| {
        if ui.add_enabled(!wz.spec_text.trim().is_empty(), egui::Button::new("🔎 Read measurements")).clicked() {
            wz.found = venue_lib::parse_spec_text(&wz.spec_text);
            venue_lib::apply_found(&mut wz.draft, &wz.found);
            if wz.found.is_empty() {
                wz.note = "No measurements recognised – type them in on the next pages.".into();
            } else {
                wz.note.clear();
            }
        }
        if !wz.found.is_empty() {
            ui.label(RichText::new(format!("✔ {} found and filled in", wz.found.len())).color(Color32::from_rgb(120, 200, 120)));
        }
    });
    for f in &wz.found {
        let val = match f.field {
            "capacity" | "fly_lines" => format!("{:.0}", f.value),
            "rake_deg" => format!("{:.1}°", f.value),
            _ => format!("{:.2} m", f.value),
        };
        ui.label(RichText::new(format!("• {}: {val}   ← \"{}\"", f.label, f.source)).size(11.5));
    }
}

fn step_stage(ui: &mut Ui, v: &mut Venue, feet: bool) {
    ui.label(RichText::new("The stage and its opening").strong());
    ui.horizontal(|ui| {
        ui.label("Type");
        ui.selectable_value(&mut v.kind, VenueKind::Proscenium, "Proscenium arch");
        ui.selectable_value(&mut v.kind, VenueKind::BlackBox, "Black box / flexible");
    });
    ui.checkbox(&mut v.open_end_stage, "Open end stage (no arch – a low ceiling over the stage)");
    len_edit(ui, "Opening width", &mut v.pros_width, feet, 2.0, 30.0);
    len_edit(ui, if v.open_end_stage { "Ceiling height over the stage" } else { "Opening height" }, &mut v.pros_height, feet, 2.0, 15.0);
    len_edit(ui, "Stage depth (setting line to back wall)", &mut v.stage_depth, feet, 2.0, 30.0);
    len_edit(ui, "Wing width (each side)", &mut v.wing_width, feet, 0.0, 15.0);
    len_edit(ui, "Apron / forestage", &mut v.apron_depth, feet, 0.0, 6.0);
    deg_edit(ui, "Stage rake", &mut v.rake_deg, 0.0, 6.0);
    len_edit(ui, "Stage height above the front row floor", &mut v.stage_height, feet, 0.0, 2.0);
    ui.horizontal(|ui| {
        ui.label("House curtain");
        ui.selectable_value(&mut v.curtain_style, CurtainStyle::Traveller, "Draws apart");
        ui.selectable_value(&mut v.curtain_style, CurtainStyle::Guillotine, "Flies out");
    });
    ui.checkbox(&mut v.has_crossover, "Backstage crossover");
    ui.checkbox(&mut v.has_house_steps, "Steps from the stage to the house");
    ui.add_space(4.0);
    ui.label(RichText::new(format!("Total stage width wall to wall: {}", crate::scene::fmt_len(v.stage_width(), feet))).color(Color32::from_gray(160)));
}

fn step_flying(ui: &mut Ui, v: &mut Venue, feet: bool) {
    ui.label(RichText::new("Flying").strong());
    let mut fly = v.has_fly_tower();
    if ui.checkbox(&mut fly, "Fly tower (scenery flies out of sight)").changed() {
        v.grid_height = if fly { (v.pros_height * 2.2).max(8.0) } else { 0.0 };
    }
    if v.has_fly_tower() {
        len_edit(ui, "Grid height", &mut v.grid_height, feet, 4.0, 40.0);
        len_edit(ui, "Fly gallery height", &mut v.fly_gallery_height, feet, 0.0, 30.0);
    } else {
        len_edit(ui, "Highest pipe (dead-hung)", &mut v.pipe_height, feet, 2.0, 12.0);
    }
    ui.horizontal(|ui| {
        ui.label("Fly lines");
        ui.add(egui::DragValue::new(&mut v.fly_lines).range(0..=120));
    });
    ui.horizontal(|ui| {
        ui.label("Fly system");
        ui.add(egui::TextEdit::singleline(&mut v.fly_system).hint_text("Counterweight, hemp, winches…").desired_width(f32::INFINITY));
    });
    ui.add_space(6.0);
    ui.label(RichText::new("Machinery").strong());
    ui.checkbox(&mut v.has_pit, "Orchestra pit");
    if v.has_pit {
        ui.checkbox(&mut v.pit_is_lift, "The pit is a lift");
        len_edit(ui, "Pit width", &mut v.pit_width, feet, 2.0, 25.0);
        len_edit(ui, "Pit depth (front to back)", &mut v.pit_depth, feet, 1.0, 8.0);
    }
    ui.checkbox(&mut v.has_revolve, "Revolve");
    if v.has_revolve {
        len_edit(ui, "Revolve diameter", &mut v.revolve_diameter, feet, 2.0, 20.0);
        let mut up = -v.revolve_z;
        if len_edit(ui, "Revolve centre upstage", &mut up, feet, 0.0, 30.0) {
            v.revolve_z = -up;
        }
    }
    ui.checkbox(&mut v.has_stage_lift, "Stage lift / trap");
    if v.has_stage_lift {
        len_edit(ui, "Lift width", &mut v.lift_width, feet, 0.5, 12.0);
        len_edit(ui, "Lift depth", &mut v.lift_depth, feet, 0.5, 8.0);
    }
}

fn step_house(ui: &mut Ui, v: &mut Venue, feet: bool) {
    ui.label(RichText::new("Auditorium").strong());
    ui.horizontal(|ui| {
        ui.label("Seats");
        ui.add(egui::DragValue::new(&mut v.capacity).range(20..=3000));
    });
    len_edit(ui, "House width", &mut v.house_width, feet, 5.0, 50.0);
    len_edit(ui, "Rise per row (0 = flat floor)", &mut v.house_rise_per_row, feet, 0.0, 0.5);
    ui.horizontal(|ui| {
        ui.label("Room look");
        egui::ComboBox::from_id_salt("wz_look").selected_text(v.look.label()).show_ui(ui, |ui| {
            for l in RoomLook::ALL {
                if ui.selectable_label(v.look == l, l.label()).clicked() {
                    v.look = l;
                    v.dark_room = l == RoomLook::Studio;
                }
            }
        });
    });
    ui.checkbox(&mut v.side_galleries, "Side galleries");
    ui.checkbox(&mut v.rear_gallery, "Rear gallery / balcony");
    ui.checkbox(&mut v.control_box, "Control box at the back");
    ui.add_space(6.0);
    ui.label(RichText::new("Lighting, sound & comms (optional)").strong());
    ui.add(egui::TextEdit::multiline(&mut v.tech_notes).hint_text("Desk, dimmers, house rig, sound system…").desired_rows(2).desired_width(f32::INFINITY));
    ui.add_space(8.0);
    ui.separator();
    ui.label(RichText::new("Summary").strong().color(ACCENT));
    ui.label(format!(
        "{} – {} opening {} × {}, {} deep, {}, {} seats.",
        v.name.trim(),
        if v.kind == VenueKind::BlackBox { "black box" } else if v.open_end_stage { "open end stage" } else { "proscenium" },
        crate::scene::fmt_len(v.pros_width, feet),
        crate::scene::fmt_len(v.pros_height, feet),
        crate::scene::fmt_len(v.stage_depth, feet),
        if v.has_fly_tower() { format!("grid {}", crate::scene::fmt_len(v.grid_height, feet)) } else { "no fly tower".into() },
        v.capacity
    ));
    ui.label(RichText::new("It is saved on this computer in My venues, and you can export it as a .venue.json file to share. Add your own bars, booms and fixtures afterwards in the 💡 Lights tab, then use Save this venue › with its rig.").size(11.5).color(Color32::from_gray(160)));
}
