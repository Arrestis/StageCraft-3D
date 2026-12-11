// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Cloths tab (curtains, stage cloths, gauzes and masking) and the Audio & FX tab (hazers,
//! foggers, speakers and microphones).

use crate::app::*;
use crate::model::*;
use crate::panels::{color_edit, heading};
use crate::rigpanel::Hang;
use crate::scene::*;
use egui::{Color32, RichText, Ui};
use stagecraft_showcontrol::model::{Cue, CueAction, MoveTarget, StageMove};

const GREY: Color32 = Color32::from_rgb(150, 150, 150);

/// What can be hung from the Cloths tab, and a word about it.
const CLOTHS: [(BattenKind, &str); 12] = [
    (BattenKind::HouseCurtain, "The main curtain between the stage and the audience"),
    (BattenKind::Drop, "A painted cloth across the stage"),
    (BattenKind::Scrim, "Sharkstooth: solid lit from the front, see-through lit from behind"),
    (BattenKind::Gauze, "A fine see-through cloth"),
    (BattenKind::Cyclorama, "The pale cloth at the back, for colour"),
    (BattenKind::Tabs, "Curtains that draw across the stage"),
    (BattenKind::Legs, "Tall narrow curtains at the sides"),
    (BattenKind::Border, "A short curtain that hides the lights"),
    (BattenKind::LegsAndBorder, "A matching set"),
    (BattenKind::Portal, "A solid frame round the stage picture"),
    (BattenKind::Tormentors, "Hard masking just behind the arch"),
    (BattenKind::Scenery, "An empty bar to hang pieces from"),
];

impl App {
    /// Hang a cloth in every scene, so cues can always find it.
    pub fn add_cloth(&mut self, kind: BattenKind) -> usize {
        let v = &self.project.venue;
        let (max, d) = (v.max_trim(), v.stage_depth);
        let at = match kind {
            BattenKind::HouseCurtain => 0.25,
            BattenKind::Tormentors => 0.5,
            BattenKind::Portal => 0.8,
            BattenKind::Scrim | BattenKind::Gauze => d * 0.5,
            BattenKind::Drop => d * 0.85,
            BattenKind::Cyclorama => d - 0.3,
            _ => d * 0.35,
        };
        let goods = match kind {
            BattenKind::Scenery => 0.0,
            BattenKind::Border => (v.pros_height * 0.3).clamp(0.6, 2.0),
            _ => (v.pros_height + 0.6).min(max - 0.1).max(0.5),
        };
        let color = match kind {
            BattenKind::HouseCurtain => [124, 26, 36],
            BattenKind::Drop => [150, 168, 186],
            BattenKind::Scrim | BattenKind::Gauze => [206, 208, 212],
            BattenKind::Cyclorama => [226, 230, 234],
            BattenKind::Portal => [96, 84, 70],
            BattenKind::Scenery => [80, 80, 80],
            _ => [26, 26, 30],
        };
        let n = self.state().battens.iter().filter(|b| b.kind == kind).count() + 1;
        let word = kind.label().split(" (").next().unwrap_or("Cloth").to_string();
        let mut b = Batten { name: if n > 1 { format!("{word} {n}") } else { word }, kind, dist: at.clamp(0.1, d - 0.1), height: max, goods_h: goods, color, open: if kind == BattenKind::Tabs { 0.6 } else { 1.0 }, visible: true, opening: 0.0, border_h: 0.0, cloth: Cloth::Usual };
        b.height = if kind == BattenKind::Border { (v.pros_height + goods * 0.7).min(max) } else { b.in_trim().min(max) };
        for sc in self.project.scenes.iter_mut() {
            sc.state.battens.push(b.clone());
        }
        let i = self.state().battens.len() - 1;
        self.sel = OBJ_BATTEN + i as u32;
        self.show_rigging = true;
        i
    }

    /// A movement cue that takes one thing to a value.
    fn quick_cue(&mut self, name: String, what: MoveTarget, value: f32, secs: f32, now: f64) {
        let ws = &mut self.project.workspace;
        let id = ws.take_id();
        let number = ws.next_number();
        let mut c = Cue::new(id, &number, &name, CueAction::Stage { scene: None, moves: vec![StageMove { what, value }] });
        c.duration = secs;
        let list = self.show_rt.active_list.min(ws.lists.len().saturating_sub(1));
        ws.insert_after(None, stagecraft_showcontrol::model::Container::List(list), c);
        self.notify(format!("Cue {number} added: {name}"), now);
    }

    pub fn cloths_tab(&mut self, ui: &mut Ui, now: f64) {
        let feet = self.feet;
        heading(ui, "Hang a cloth or masking");
        ui.horizontal_wrapped(|ui| {
            for (k, why) in CLOTHS {
                let n = k.label().split(" (").next().unwrap_or("").to_string();
                if ui.button(format!("+ {n}")).on_hover_text(why).clicked() {
                    self.history.commit(&self.project, "the last change");
                    self.add_cloth(k);
                    self.notify(format!("{n} hung"), now);
                }
            }
        });
        heading(ui, "What's hanging");
        let max = self.project.venue.max_trim();
        let sel = self.sel;
        let (mut pick, mut cue) = (None, None);
        let mut order: Vec<usize> = (0..self.state().battens.len()).filter(|i| self.state().battens[*i].kind != BattenKind::Lighting).collect();
        order.sort_by(|a, b| self.state().battens[*a].dist.total_cmp(&self.state().battens[*b].dist));
        for i in order {
            let b = &mut self.state_mut().battens[i];
            ui.push_id(("cloth", i), |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut b.visible, "").on_hover_text("Hung in this scene");
                    if ui.selectable_label(sel == OBJ_BATTEN + i as u32, RichText::new(&b.name).strong()).clicked() {
                        pick = Some(i);
                    }
                    ui.label(RichText::new(format!("{} upstage", fmt_len(b.dist, feet))).size(11.0).color(GREY));
                });
                ui.horizontal_wrapped(|ui| {
                    let low = b.in_trim().min(max);
                    let up = b.height > (low + max) * 0.5 && max - low > 0.3;
                    if ui.small_button(if up { "⬇ Fly in" } else { "⬆ Fly out" }).clicked() {
                        b.height = if up { low } else { max };
                    }
                    if matches!(b.kind, BattenKind::HouseCurtain | BattenKind::Tabs) && ui.small_button(if b.open > 0.5 { "Close" } else { "Open" }).clicked() {
                        b.open = if b.open > 0.5 { 0.0 } else { 1.0 };
                    }
                    if ui.small_button("🎬 Make a cue").on_hover_text("A movement cue that flies it the other way; drag it next to a sound cue to run them together").clicked() {
                        cue = Some((i, up, low));
                    }
                });
                if sel == OBJ_BATTEN + i as u32 && b.kind != BattenKind::Scenery {
                    egui::ComboBox::from_label("Made of").selected_text(b.cloth.label()).show_ui(ui, |ui| {
                        for k in Cloth::ALL {
                            ui.selectable_value(&mut b.cloth, k, k.label());
                        }
                    });
                    color_edit(ui, "Colour", &mut b.color);
                    ui.add(egui::Slider::new(&mut b.height, 0.3..=max.max(0.4)).show_value(false).text("height"));
                }
            });
            ui.add_space(3.0);
        }
        if let Some(i) = pick {
            self.sel = OBJ_BATTEN + i as u32;
        }
        if let Some((i, up, low)) = cue {
            let name = format!("{} flies {}", self.state().battens[i].name, if up { "in" } else { "out" });
            self.quick_cue(name, MoveTarget::BattenHeight(i), if up { low } else { max }, 4.0, now);
        }
        if !self.project.venue.has_fly_tower() {
            ui.label(RichText::new(format!("There's no fly tower here, so things only go up to {}.", fmt_len(max, feet))).size(11.5).color(Color32::from_rgb(255, 190, 110)));
        }
    }

    pub fn gear_tab(&mut self, ui: &mut Ui, now: f64) {
        let (mut add, mut pick, mut burst, mut cue) = (None, None, None, None);
        for (title, kinds) in [
            ("Haze & fog", &[LightKind::Hazer, LightKind::Fogger][..]),
            ("Speakers", &[LightKind::SpeakerSmall, LightKind::Speaker, LightKind::SpeakerLarge, LightKind::Subwoofer, LightKind::LineArray, LightKind::Monitor][..]),
            ("Microphones", &[LightKind::Microphone, LightKind::MicBoom][..]),
        ] {
            heading(ui, title);
            ui.horizontal_wrapped(|ui| {
                for k in kinds {
                    if ui.button(format!("+ {}", k.short())).on_hover_text(k.label()).clicked() {
                        add = Some(*k);
                    }
                }
                if title == "Speakers" && ui.button("+ Speaker stand").clicked() {
                    self.add_rig(RigKind::SpeakerStand);
                    self.notify("Speaker stand added. Put a speaker on it from the panel on the right.", now);
                }
            });
            let sel = self.sel;
            let live: Option<Vec<f32>> = self.show_rt.lights.as_ref().map(|v| v.iter().map(|x| x.0).collect());
            for (i, l) in self.state_mut().lights.iter_mut().enumerate().filter(|(_, l)| kinds.contains(&l.kind)) {
                ui.horizontal(|ui| {
                    if ui.selectable_label(sel == OBJ_LIGHT + i as u32, &l.name).clicked() {
                        pick = Some(i);
                    }
                    if l.kind.makes_fog() {
                        let on = live.as_ref().and_then(|v| v.get(i)).copied().unwrap_or(l.intensity);
                        if on > 0.05 {
                            ui.label("💨");
                        }
                        ui.add(egui::Slider::new(&mut l.intensity, 0.0..=1.0).show_value(false));
                        if ui.small_button("💨 Burst").on_hover_text("A few seconds of it, now").clicked() {
                            burst = Some(i);
                        }
                        if ui.small_button("🎬").on_hover_text("Make a cue that turns it on").clicked() {
                            cue = Some((i, l.name.clone()));
                        }
                    } else if l.stack > 1 {
                        ui.label(RichText::new(format!("× {}", l.stack)).color(GREY));
                    }
                });
            }
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Sounds themselves are cues: add them on the Show screen.").size(11.5).color(GREY));
        if let Some(k) = add {
            self.history.commit(&self.project, "the last change");
            self.add_fixture(k, Hang::Floor);
            self.notify(format!("{} added – drag its aim, or move it on the right", k.short()), now);
        }
        if let Some(i) = pick {
            self.sel = OBJ_LIGHT + i as u32;
        }
        if let Some(i) = burst {
            self.move_stage(MoveTarget::Equipment(i), 1.0, 0.0, 0, 0.0);
            self.move_stage(MoveTarget::Equipment(i), 0.0, 6.0, 0, 0.0);
            self.work_mode = false;
        }
        if let Some((i, n)) = cue {
            self.quick_cue(format!("{n} on"), MoveTarget::Equipment(i), 1.0, 1.0, now);
        }
    }
}
