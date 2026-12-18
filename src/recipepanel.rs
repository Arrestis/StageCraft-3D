// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The recipe editor: every setting of a generated object. Used in the Text to Object window
//! and in the inspector for objects already on stage.

use crate::panels::*;
use egui::{Color32, RichText, Ui};
use stagecraft_objectgen::lexicon::{Cat, TERMS};
use stagecraft_objectgen::{Base, Face, Finish, FinishKind, HingeEdge, Opening, OpeningKind, Paper, PaperSide, Place, RailSide, RailStyle, Recipe, Roof, RoofKind, Style, Tag, Unit};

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
    if o.kind == OpeningKind::FlatDoors {
        ui.label(RichText::new("   Two flats hinged on the jambs, meeting in the middle. They fill the whole side.").size(11.0).color(GREY));
        c |= leaves_edit(ui, o, 180.0);
        let mut f = o.finish.unwrap_or(Finish { kind: FinishKind::Painted, color: [198, 188, 164] });
        if finish_edit(ui, "ofin", "   Flat finish", &mut f) {
            o.finish = Some(f);
            c = true;
        }
        return (c, remove);
    }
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
        if o.double {
            c |= leaves_edit(ui, o, 110.0);
        } else {
            c |= ui.add(egui::Slider::new(&mut o.open_deg, 0.0..=110.0).suffix("°").text("standing open")).changed();
            c |= swing_way(ui, &mut o.inward);
        }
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

/// Which way doors and flats swing.
fn swing_way(ui: &mut Ui, inward: &mut bool) -> bool {
    let mut c = false;
    ui.horizontal(|ui| {
        ui.label("   Swings");
        c |= ui.selectable_value(inward, false, "outward").clicked();
        c |= ui.selectable_value(inward, true, "inward").clicked();
    });
    c
}

/// Two leaves: how the width is shared, how far each stands open, which way they swing.
fn leaves_edit(ui: &mut Ui, o: &mut Opening, max: f32) -> bool {
    let mut c = false;
    let mut share = o.split * 100.0;
    if ui.add(egui::Slider::new(&mut share, 10.0..=90.0).suffix("%").fixed_decimals(0).text("left leaf's share of the width")).on_hover_text("50% = two equal leaves").changed() {
        o.split = share / 100.0;
        c = true;
    }
    ui.horizontal(|ui| {
        let open = o.open_deg > 0.5 || o.open_right.unwrap_or(0.0) > 0.5;
        if ui.button(if open { "🚪 Close both" } else { "🚪 Open both" }).clicked() {
            let a = if open { 0.0 } else { 90.0 };
            o.open_deg = a;
            o.open_right = None;
            c = true;
        }
    });
    let linked = o.open_right.is_none();
    c |= ui.add(egui::Slider::new(&mut o.open_deg, 0.0..=max).suffix("°").fixed_decimals(0).text(if linked { "both leaves open" } else { "left leaf open" })).changed();
    let mut apart = !linked;
    if ui.checkbox(&mut apart, "open each leaf on its own").changed() {
        o.open_right = if apart { Some(o.open_deg) } else { None };
        c = true;
    }
    if let Some(r) = o.open_right.as_mut() {
        c |= ui.add(egui::Slider::new(r, 0.0..=max).suffix("°").fixed_decimals(0).text("right leaf open")).changed();
    }
    c |= swing_way(ui, &mut o.inward);
    c
}

/// Which way stairs curve as you climb them.
fn turn_edit(ui: &mut Ui, u: &mut Unit) -> bool {
    let mut c = false;
    ui.horizontal(|ui| {
        ui.label("Curve direction");
        c |= ui.selectable_value(&mut u.turn_left, true, "⟲ Left").on_hover_text("Curve Left: climbing from the bottom step, the stairs bend to your left (anticlockwise seen from above). The inside of the curve is on your left.").clicked();
        c |= ui.selectable_value(&mut u.turn_left, false, "⟳ Right").on_hover_text("Curve Right: climbing from the bottom step, the stairs bend to your right (clockwise seen from above). The inside of the curve is on your right.").clicked();
    });
    ui.label(RichText::new(if u.turn_left { "   Climbing, it bends to the left: anticlockwise from above." } else { "   Climbing, it bends to the right: clockwise from above." }).size(11.0).color(GREY));
    c
}

/// Mirror the whole object.
fn mirror_edit(ui: &mut Ui, r: &mut Recipe) -> bool {
    let mut c = false;
    egui::CollapsingHeader::new("⇋ Mirror").id_salt("mirror").default_open(r.mirror.iter().any(|x| *x)).show(ui, |ui| {
        let stairs = r.units.len() == 1 && r.units[0].has_turn();
        ui.horizontal_wrapped(|ui| {
            if stairs {
                // Stairs on their own just turn the other way.
                if ui.button("⇋ Mirror left / right").on_hover_text("Turns the stairs the other way, keeping their steps and railings").clicked() {
                    let u = &mut r.units[0];
                    u.turn_left = !u.turn_left;
                    u.rail_side = match u.rail_side {
                        RailSide::Left => RailSide::Right,
                        RailSide::Right => RailSide::Left,
                        s => s,
                    };
                    c = true;
                }
            } else {
                c |= ui.checkbox(&mut r.mirror[0], "mirror left / right").on_hover_text("Doors and hinges change sides").changed();
            }
            c |= ui.checkbox(&mut r.mirror[2], "mirror front / back").changed();
            c |= ui.checkbox(&mut r.mirror[1], "upside down").on_hover_text("Stays standing on the floor").changed();
        });
    });
    c
}

/// Stairs: which way they turn, step sizes and railings.
fn stairs_edit(ui: &mut Ui, u: &mut Unit, feet: bool) -> bool {
    let mut c = false;
    if u.has_turn() {
        c |= turn_edit(ui, u);
    }
    if u.base == Base::CurvedStairs {
        let mut inner = u.inner_radius();
        if len_edit(ui, "Inner radius", &mut inner, feet, 0.0, 30.0) {
            u.d = inner + u.w;
            u.tread = 0.0;
            c = true;
        }
    }
    let mut riser = u.riser_now();
    if len_edit(ui, "Step height (riser)", &mut riser, feet, 0.05, 0.4) {
        u.riser = riser;
        c = true;
    }
    if u.base != Base::SpiralStairs {
        let mut tread = u.tread_now();
        if len_edit(ui, "Step length (tread depth)", &mut tread, feet, 0.1, 1.0) {
            u.tread = tread;
            c = true;
        }
    }
    let mut fixed = u.riser > 0.0;
    if ui.checkbox(&mut fixed, "keep the step height: the number of steps follows the height").changed() {
        u.riser = if fixed { u.riser_now() } else { 0.0 };
        c = true;
    }
    let was = u.treads;
    if ui.add(egui::Slider::new(&mut u.treads, 1..=60).text("steps")).changed() {
        if u.riser > 0.0 {
            // Same steps, more of them: the stairs grow taller.
            u.h = u.treads as f32 * u.riser;
        } else if u.tread > 0.0 && u.base == Base::Stairs {
            u.d = u.d / was.max(1) as f32 * u.treads as f32;
        }
        c = true;
    }
    c |= ui.checkbox(&mut u.rail, "railings / banisters").changed();
    if u.rail {
        ui.horizontal(|ui| {
            ui.label("   On");
            egui::ComboBox::from_id_salt("railside").width(100.0).selected_text(u.rail_side.label()).show_ui(ui, |ui| {
                for s in RailSide::ALL {
                    c |= ui.selectable_value(&mut u.rail_side, s, s.label()).clicked();
                }
            });
            ui.label(RichText::new("as you climb").size(11.0).color(GREY));
        });
        ui.horizontal(|ui| {
            ui.label("   Style");
            egui::ComboBox::from_id_salt("railstyle").width(140.0).selected_text(u.rail_style.label()).show_ui(ui, |ui| {
                for s in RailStyle::ALL {
                    c |= ui.selectable_value(&mut u.rail_style, s, s.label()).clicked();
                }
            });
        });
        c |= len_edit(ui, "   Railing height", &mut u.rail_h, feet, 0.5, 1.5);
        c |= len_edit(ui, "   Baluster spacing", &mut u.baluster_gap, feet, 0.08, 2.0);
        c |= ui.checkbox(&mut u.newels, "newel posts at the bottom and top").changed();
    }
    c
}

/// Flats that swing: where they hinge, how far open, which way.
fn hinge_edit(ui: &mut Ui, u: &mut Unit) -> bool {
    let mut c = false;
    let now = u.hinged();
    ui.horizontal(|ui| {
        ui.label("Hinged");
        egui::ComboBox::from_id_salt("hinge").width(190.0).selected_text(now.label()).show_ui(ui, |ui| {
            for h in HingeEdge::ALL {
                if ui.selectable_label(now == h, h.label()).clicked() {
                    u.hinge = h;
                    if h == HingeEdge::None && u.style == Style::BookFlat {
                        u.style = Style::Plain;
                    }
                    c = true;
                }
            }
        });
    });
    if now != HingeEdge::None {
        let mut a = u.swing();
        let max = 180.0;
        ui.horizontal(|ui| {
            if ui.button(if a > 0.5 { "🚪 Close" } else { "🚪 Open" }).clicked() {
                u.swing_deg = if a > 0.5 { 0.0 } else { 90.0 };
                c = true;
            }
            if ui.add(egui::Slider::new(&mut a, 0.0..=max).suffix("°").fixed_decimals(0).text("open")).changed() {
                u.swing_deg = a;
                c = true;
            }
        });
        if now == HingeEdge::Centre {
            ui.label(RichText::new("   0° = flat in a line; the leaves fold half each.").size(11.0).color(GREY));
        }
        let mut inward = u.swing_in;
        if swing_way(ui, &mut inward) {
            u.swing_in = inward;
            c = true;
        }
    }
    c
}

/// Wallpaper and plants.
fn dressing_edit(ui: &mut Ui, u: &mut Unit) -> bool {
    let mut c = false;
    let walls = matches!(u.base, Base::Box | Base::Wall);
    egui::CollapsingHeader::new("🌿 Set dressing").id_salt("dress").default_open(!u.dressing.is_bare()).show(ui, |ui| {
        let d = &mut u.dressing;
        if walls {
            ui.horizontal(|ui| {
                ui.label("Wallpaper");
                egui::ComboBox::from_id_salt("paper").width(170.0).selected_text(d.paper.label()).show_ui(ui, |ui| {
                    for p in Paper::ALL {
                        if ui.selectable_label(d.paper == p, p.label()).clicked() {
                            d.set_paper(p);
                            c = true;
                        }
                    }
                });
            });
            if d.paper != Paper::None {
                ui.horizontal(|ui| {
                    ui.label("   Colours");
                    for col in [&mut d.color, &mut d.accent] {
                        let mut k = Color32::from_rgb(col[0], col[1], col[2]);
                        if ui.color_edit_button_srgba(&mut k).changed() {
                            *col = [k.r(), k.g(), k.b()];
                            c = true;
                        }
                    }
                    ui.label(RichText::new("main, accent").size(11.0).color(GREY));
                });
                c |= ui.add(egui::Slider::new(&mut d.scale, 0.25..=4.0).fixed_decimals(2).text("pattern size")).changed();
                ui.horizontal(|ui| {
                    ui.label("   On");
                    egui::ComboBox::from_id_salt("paperside").width(200.0).selected_text(d.side.label()).show_ui(ui, |ui| {
                        for s in PaperSide::ALL {
                            c |= ui.selectable_value(&mut d.side, s, s.label()).clicked();
                        }
                    });
                });
            }
        }
        ui.label("Plants");
        ui.horizontal_wrapped(|ui| {
            c |= ui.checkbox(&mut d.potted, "potted plants either side").changed();
            c |= ui.checkbox(&mut d.ferns, "ferns / shrubs").changed();
            if walls {
                c |= ui.checkbox(&mut d.ivy, "ivy & hanging vines").changed();
                c |= ui.checkbox(&mut d.window_boxes, "window boxes").on_hover_text("Under each window").changed();
            }
        });
    });
    c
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
        if u.arc > 0.5 && !spiral && !matches!(u.base, Base::SCurve | Base::CurvedStairs) {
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
        c |= stairs_edit(ui, u, feet);
    }
    if u.base == Base::Wall {
        c |= hinge_edit(ui, u);
    }
    if u.base == Base::Piano {
        let now = if u.swing_deg < 0.0 { 38.0 } else { u.swing_deg };
        ui.horizontal(|ui| {
            ui.label("Lid");
            for (txt, a) in [("Closed", 0.0f32), ("Half stick", 15.0), ("Full stick", 38.0)] {
                if ui.selectable_label((now - a).abs() < 0.5, txt).clicked() {
                    u.swing_deg = a;
                    c = true;
                }
            }
        });
        let mut a = now;
        if ui.add(egui::Slider::new(&mut a, 0.0..=45.0).suffix("°").fixed_decimals(0).text("lid open")).changed() {
            u.swing_deg = a;
            c = true;
        }
        c |= ui.checkbox(&mut u.bench, "bench at the keys").changed();
    }
    if matches!(u.base, Base::Box | Base::Wall | Base::Stairs | Base::CurvedStairs | Base::SpiralStairs) {
        c |= dressing_edit(ui, u);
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
        if len_edit(ui, if u.base == Base::CurvedStairs { "Outside radius" } else if u.base.is_thin() { "Thickness" } else { "Depth" }, &mut u.d, feet, 0.01, 30.0) {
            // A radius or depth typed in wins over a tread depth asked for earlier.
            if matches!(u.base, Base::Stairs | Base::CurvedStairs) {
                u.tread = 0.0;
            }
            c = true;
        }
    }
    c |= len_edit(ui, "Height", &mut u.h, feet, 0.05, 30.0);
    if u.has_treads() && !matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs) {
        c |= ui.add(egui::Slider::new(&mut u.treads, 1..=40).text("treads")).changed();
    }
    if u.has_turn() && !matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs) {
        c |= turn_edit(ui, u);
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
            for (k, t) in [(OpeningKind::Door, "+ Door"), (OpeningKind::FlatDoors, "+ Double flat doors"), (OpeningKind::Window, "+ Window"), (OpeningKind::Doorway, "+ Doorway"), (OpeningKind::Cutout, "+ Opening")] {
                if k == OpeningKind::FlatDoors && wall {
                    continue;
                }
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
    c |= mirror_edit(ui, r);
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
