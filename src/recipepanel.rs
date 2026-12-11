// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The recipe editor: every setting of a generated object. Used in the Text to Object window
//! and in the inspector for objects already on stage.

use crate::panels::*;
use egui::{Color32, RichText, Ui};
use stagecraft_objectgen::lexicon::{Cat, TERMS};
use stagecraft_objectgen::{Base, Face, Finish, FinishKind, Opening, OpeningKind, Place, Recipe, Roof, RoofKind, Style, Tag, Unit};

const GREY: Color32 = Color32::from_rgb(150, 150, 150);

fn finish_edit(ui: &mut Ui, salt: &str, label: &str, f: &mut Finish) -> bool {
    let mut c = false;
    ui.horizontal(|ui| {
        ui.label(label);
        egui::ComboBox::from_id_salt(salt).width(96.0).selected_text(f.kind.label()).show_ui(ui, |ui| {
            for k in FinishKind::ALL {
                if ui.selectable_label(f.kind == k, k.label()).clicked() {
                    *f = Finish::of(k);
                    c = true;
                }
            }
        });
        let mut col = Color32::from_rgb(f.color[0], f.color[1], f.color[2]);
        if ui.color_edit_button_srgba(&mut col).changed() {
            f.color = [col.r(), col.g(), col.b()];
            c = true;
        }
    });
    c
}

fn opening_edit(ui: &mut Ui, o: &mut Opening, wall: bool, feet: bool) -> (bool, bool) {
    let (mut c, mut remove) = (false, false);
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt("kind").width(120.0).selected_text(o.kind.label()).show_ui(ui, |ui| {
            for k in OpeningKind::ALL {
                c |= ui.selectable_value(&mut o.kind, k, k.label()).clicked();
            }
        });
        if !wall {
            ui.label("in the");
            egui::ComboBox::from_id_salt("face").width(64.0).selected_text(o.face.label()).show_ui(ui, |ui| {
                for f in Face::WALLS {
                    c |= ui.selectable_value(&mut o.face, f, f.label()).clicked();
                }
            });
        }
        remove = ui.small_button("🗑").on_hover_text("Fill it in").clicked();
    });
    c |= len_edit(ui, "   Width", &mut o.w, feet, 0.05, 20.0);
    c |= len_edit(ui, "   Height", &mut o.h, feet, 0.05, 20.0);
    c |= len_edit(ui, "   From the middle (+ = right)", &mut o.x, feet, -15.0, 15.0);
    c |= len_edit(ui, "   Off the floor", &mut o.sill, feet, 0.0, 15.0);
    ui.horizontal_wrapped(|ui| {
        c |= ui.checkbox(&mut o.arched, "rounded top").changed();
        c |= ui.checkbox(&mut o.frame, "frame").changed();
        if o.kind == OpeningKind::Door {
            c |= ui.checkbox(&mut o.double, "double").changed();
        }
        if o.kind == OpeningKind::Window {
            c |= ui.checkbox(&mut o.shutters, "shutters").changed();
        }
    });
    c |= len_edit(ui, "   Lining depth (reveal)", &mut o.reveal, feet, 0.0, 1.5);
    if o.kind == OpeningKind::Door {
        c |= ui.add(egui::Slider::new(&mut o.open_deg, 0.0..=110.0).suffix("°").text("standing open")).changed();
    }
    if matches!(o.kind, OpeningKind::Door | OpeningKind::Curtain) {
        let usual = if o.kind == OpeningKind::Door { Finish { kind: FinishKind::Timber, color: [120, 70, 40] } } else { Finish::of(FinishKind::Curtain) };
        let mut f = o.finish.unwrap_or(usual);
        if finish_edit(ui, "ofin", if o.kind == OpeningKind::Door { "   Door finish" } else { "   Curtain" }, &mut f) {
            o.finish = Some(f);
            c = true;
        }
    }
    (c, remove)
}

fn roof_edit(ui: &mut Ui, u: &mut Unit, feet: bool) -> bool {
    let mut c = false;
    ui.horizontal(|ui| {
        ui.label("Roof");
        let cur = u.roof.as_ref().map(|r| r.kind.label()).unwrap_or("none");
        egui::ComboBox::from_id_salt("roof").width(170.0).selected_text(cur).show_ui(ui, |ui| {
            if ui.selectable_label(u.roof.is_none(), "none").clicked() {
                u.roof = None;
                c = true;
            }
            for k in RoofKind::ALL {
                if (u.base.is_round() || u.base == Base::CurvedWall) != (k == RoofKind::Cone) && k != RoofKind::Flat {
                    continue;
                }
                if ui.selectable_label(u.roof.as_ref().map(|r| r.kind == k).unwrap_or(false), k.label()).clicked() {
                    // Keep its colour when the shape changes.
                    let mut r = Roof::new(k);
                    if let Some(old) = &u.roof {
                        r.finish = old.finish;
                        r.overhang = old.overhang;
                    }
                    u.roof = Some(r);
                    c = true;
                }
            }
        });
    });
    if let Some(r) = u.roof.as_mut() {
        if r.kind != RoofKind::Flat {
            c |= ui.add(egui::Slider::new(&mut r.pitch, 5.0..=70.0).suffix("°").text("steepness")).changed();
        }
        c |= len_edit(ui, "   Overhang", &mut r.overhang, feet, 0.0, 2.0);
        c |= len_edit(ui, "   Roof thickness", &mut r.thick, feet, 0.01, 0.5);
        if r.kind == RoofKind::Gable {
            let mut side = r.ridge_across;
            ui.horizontal(|ui| {
                ui.label("   Triangle faces");
                c |= ui.selectable_value(&mut side, false, "the front").clicked();
                c |= ui.selectable_value(&mut side, true, "the sides").clicked();
            });
            r.ridge_across = side;
        }
        c |= finish_edit(ui, "rfin", "   Roof finish", &mut r.finish);
    }
    c
}

/// Settings only some things have: variety, curve, leaves, folds, see-through-ness, height…
fn scenic_edit(ui: &mut Ui, u: &mut Unit, feet: bool) -> bool {
    let mut c = false;
    let styles = Style::of(u.base);
    if styles.len() > 1 {
        ui.horizontal(|ui| {
            ui.label("Kind");
            egui::ComboBox::from_id_salt("style").width(150.0).selected_text(u.style.label()).show_ui(ui, |ui| {
                for s in styles {
                    if ui.selectable_label(u.style == *s, s.label()).clicked() {
                        u.restyle(*s);
                        c = true;
                    }
                }
            });
        });
    }
    if u.base.bends() {
        let spiral = u.base == Base::SpiralStairs;
        let always = matches!(u.base, Base::CurvedWall | Base::SCurve | Base::CurvedPlatform | Base::CurvedStairs);
        let range = if spiral { 90.0..=1080.0 } else if always { 10.0..=360.0 } else { 0.0..=360.0 };
        c |= ui.add(egui::Slider::new(&mut u.arc, range).suffix("°").fixed_decimals(0).text("how far round")).on_hover_text("90° is a quarter circle, 180° half, 360° all the way round").changed();
        if u.arc > 0.5 && !spiral && u.base != Base::SCurve {
            let mut r = u.bend_radius();
            if len_edit(ui, "Radius", &mut r, feet, 0.2, 60.0) {
                u.set_bend_radius(r);
                c = true;
            }
            if u.base != Base::CurvedStairs {
                c |= ui.checkbox(&mut u.convex, "bulges towards the audience").changed();
            }
        }
    }
    let leafy = u.base.tag() == Tag::Nature && !matches!(u.base, Base::Rock | Base::Cliff | Base::Stump | Base::Log);
    if leafy {
        c |= ui.add(egui::Slider::new(&mut u.density, 0.2..=2.5).fixed_decimals(1).text("how leafy")).changed();
    }
    if u.base.tag() == Tag::Nature && ui.button("🎲 Another one").on_hover_text("Grow it a little differently").clicked() {
        u.seed = u.seed.wrapping_add(7919);
        c = true;
    }
    if u.style == Style::Stars {
        c |= ui.add(egui::Slider::new(&mut u.density, 0.2..=3.0).fixed_decimals(1).text("how many stars")).changed();
    }
    if matches!(u.base, Base::Curtain | Base::Border) {
        c |= ui.add(egui::Slider::new(&mut u.pleats, 0.0..=2.5).fixed_decimals(1).text("how full the folds are")).changed();
    }
    if u.base.tag() == Tag::SoftGoods && u.base != Base::Batten {
        let mut see = (1.0 - u.opacity) * 100.0;
        if ui.add(egui::Slider::new(&mut see, 0.0..=90.0).suffix("%").fixed_decimals(0).text("see-through")).changed() {
            u.opacity = 1.0 - see / 100.0;
            c = true;
        }
    }
    if u.base.tag() == Tag::SoftGoods || u.hang > 0.0 || matches!(u.base, Base::Truss | Base::Beam | Base::HangingFoliage) {
        c |= len_edit(ui, "Height off the stage", &mut u.hang, feet, 0.0, 20.0);
    }
    if matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs) {
        c |= ui.checkbox(&mut u.rail, "handrails").changed();
    }
    if u.base.has_walls() {
        ui.horizontal(|ui| {
            c |= ui.checkbox(&mut u.dado, "wainscoting").changed();
            c |= ui.checkbox(&mut u.cornice, "cornice").changed();
        });
    }
    c
}

pub fn unit_edit(ui: &mut Ui, u: &mut Unit, first: bool, feet: bool) -> (bool, bool) {
    let (mut c, mut remove) = (false, false);
    if !first {
        ui.horizontal(|ui| {
            ui.label("Goes");
            egui::ComboBox::from_id_salt("place").width(110.0).selected_text(u.place.label()).show_ui(ui, |ui| {
                for p in Place::ALL {
                    c |= ui.selectable_value(&mut u.place, p, p.label()).clicked();
                }
            });
            remove = ui.small_button("🗑 Remove this part").clicked();
        });
    }
    if u.base.is_round() {
        if len_edit(ui, "Across", &mut u.w, feet, 0.05, 30.0) {
            u.d = u.w;
            c = true;
        }
    } else {
        c |= len_edit(ui, "Width", &mut u.w, feet, 0.05, 30.0);
        c |= len_edit(ui, if u.base == Base::CurvedStairs { "Outside radius" } else if u.base.is_thin() { "Thickness" } else { "Depth" }, &mut u.d, feet, 0.01, 30.0);
    }
    c |= len_edit(ui, "Height", &mut u.h, feet, 0.05, 30.0);
    if u.has_treads() {
        c |= ui.add(egui::Slider::new(&mut u.treads, 1..=40).text("treads")).changed();
    }
    c |= scenic_edit(ui, u, feet);
    c |= ui.add(egui::Slider::new(&mut u.count, 1..=12).text("how many")).changed();
    if u.base == Base::Box {
        ui.horizontal_wrapped(|ui| {
            c |= ui.checkbox(&mut u.hollow, "hollow").changed();
            for f in [Face::Front, Face::Back, Face::Left, Face::Right, Face::Top] {
                let mut on = u.open.contains(&f);
                if ui.checkbox(&mut on, format!("open {}", f.label())).changed() {
                    u.open.retain(|x| *x != f);
                    if on {
                        u.open.push(f);
                    }
                    c = true;
                }
            }
        });
        if u.is_shell() {
            c |= len_edit(ui, "Wall thickness", &mut u.wall_t, feet, 0.01, 1.0);
        }
    }
    if matches!(u.base, Base::Box | Base::Platform) && u.roof.is_none() {
        c |= len_edit(ui, "Bevelled top edge", &mut u.bevel, feet, 0.0, 2.0);
    }
    c |= finish_edit(ui, "fin", "Finish", &mut u.finish);
    if u.base.has_walls() {
        ui.add_space(3.0);
        let wall = u.base.is_wall();
        let mut gone = None;
        for (i, o) in u.openings.iter_mut().enumerate() {
            ui.push_id(("open", i), |ui| {
                let (a, b) = opening_edit(ui, o, wall, feet);
                c |= a;
                if b {
                    gone = Some(i);
                }
            });
        }
        if let Some(i) = gone {
            u.openings.remove(i);
            c = true;
        }
        ui.horizontal_wrapped(|ui| {
            for (k, t) in [(OpeningKind::Door, "+ Door"), (OpeningKind::Window, "+ Window"), (OpeningKind::Doorway, "+ Doorway"), (OpeningKind::Cutout, "+ Opening")] {
                if ui.small_button(t).clicked() {
                    u.openings.push(Opening::new(k, Face::Front));
                    u.spread_openings(Face::Front);
                    c = true;
                }
            }
        });
    }
    if u.base.takes_roof() && (u.base != Base::CurvedWall || u.arc >= 300.0) {
        c |= roof_edit(ui, u, feet);
    }
    (c, remove)
}

/// Every setting of a generated object. Returns true if anything changed (call `fit` after).
pub fn recipe_editor(ui: &mut Ui, r: &mut Recipe, feet: bool) -> bool {
    let mut c = false;
    let mut gone = None;
    let many = r.units.len() > 1;
    for (i, u) in r.units.iter_mut().enumerate() {
        ui.push_id(("unit", i), |ui| {
            let title = if i == 0 { u.label.clone() } else { format!("{} – {}", u.label, u.place.label()) };
            let mut one = |ui: &mut Ui| {
                let (a, b) = unit_edit(ui, u, i == 0, feet);
                c |= a;
                if b {
                    gone = Some(i);
                }
            };
            if many {
                egui::CollapsingHeader::new(RichText::new(title).strong()).id_salt("part").default_open(i == 0).show(ui, |ui| one(ui));
            } else {
                one(ui);
            }
        });
    }
    if let Some(i) = gone {
        r.units.remove(i);
        c = true;
    }
    ui.horizontal(|ui| {
        ui.menu_button("+ Add a part", |ui| {
            for tag in Tag::ALL {
                ui.menu_button(tag.label(), |ui| {
            for b in Base::ALL.into_iter().filter(|b| b.tag() == tag) {
                if ui.button(b.label()).clicked() {
                    let mut u = Unit::new(b);
                    u.place = u.usual_place(r.units[0].base);
                    if b.leads() {
                        if r.units[0].h <= 3.0 {
                            u.h = r.units[0].h;
                            u.treads = (u.h / 0.18).round().max(1.0) as u32;
                            u.d = if b == Base::Stairs { u.treads as f32 * 0.28 } else { u.h * 4.0 };
                        }
                    }
                    r.units.push(u);
                    c = true;
                    ui.close();
                }
            }
                });
            }
            ui.separator();
            for cat in Cat::ALL {
                let named: Vec<usize> = (0..TERMS.len()).filter(|i| TERMS[*i].cat == cat && TERMS[*i].base.is_named()).collect();
                if named.is_empty() {
                    continue;
                }
                ui.menu_button(format!("More {}", cat.label().to_lowercase()), |ui| {
                    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                        for i in named {
                            if ui.button(TERMS[i].label).on_hover_text(TERMS[i].what).clicked() {
                                let mut u = Unit::of_term(i);
                                u.place = u.usual_place(r.units[0].base);
                                r.units.push(u);
                                c = true;
                                ui.close();
                            }
                        }
                    });
                });
            }
        });
        ui.label(RichText::new("stairs, a column on top, another wall…").size(11.0).color(GREY));
    });
    c
}
