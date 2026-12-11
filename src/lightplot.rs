// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Lighting plot conventions: bars numbered from the proscenium outwards (FOH1 towards the
//! back of the house, LX1 towards the back of the stage), lanterns numbered from the furthest
//! FOH on prompt side; follow spots, iris sizes, tracking and moving effects.

use crate::app::App;
use crate::math::*;
use crate::model::*;
use crate::panels::heading;
use crate::scene::{light_pos, piece_world, Display, OBJ_LIGHT, OBJ_PIECE};
use egui::{Color32, RichText, Ui};

/// Seconds since the app started, for moving effects.
pub fn clock() -> f32 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f32()
}

fn shown(st: &StageState) -> Display {
    Display { batten_h: st.battens.iter().map(|b| b.height).collect(), batten_open: st.battens.iter().map(|b| b.open).collect(), revolve: st.revolve_angle, pit: st.pit_lift, lift: st.stage_lift }
}

// ------------------------------------------------------------------ numbering

/// A fixed position that is one of the bars, bridges or galleries over the audience.
fn foh_bar(l: &Light) -> Option<f32> {
    match &l.mount {
        LightMount::Fixed { pos, position_name } if l.kind.is_lantern() && l.kind != LightKind::FollowSpot && pos[2] > 0.0 && position_name.contains("FOH") => Some(pos[2]),
        _ => None,
    }
}

/// Name the bars: LX1 nearest the proscenium going upstage, FOH1 nearest it going back over
/// the audience.
pub fn name_bars(st: &mut StageState, rig: &mut [RigItem]) {
    // (how far from the arch, batten or rig number)
    let mut lx: Vec<(f32, Result<usize, usize>)> = st.battens.iter().enumerate().filter(|(_, b)| b.kind == BattenKind::Lighting).map(|(i, b)| (b.dist, Ok(i))).collect();
    let mut foh: Vec<(f32, Option<usize>)> = st.lights.iter().filter_map(foh_bar).map(|z| (z, None)).collect();
    for (i, r) in rig.iter().enumerate().filter(|(_, r)| r.kind.is_bar()) {
        if r.pos[2] > 0.0 {
            foh.push((r.pos[2], Some(i)));
        } else {
            lx.push((-r.pos[2], Err(i)));
        }
    }
    lx.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (n, (_, k)) in lx.into_iter().enumerate() {
        match k {
            Ok(i) => {
                let b = &mut st.battens[i];
                let cyc = b.name.to_lowercase().contains("cyc");
                b.name = format!("LX{}{}", n + 1, if cyc { " cyc" } else { "" });
            }
            Err(i) => rig[i].name = format!("LX{}", n + 1),
        }
    }
    foh.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Lanterns on the same bar share its number.
    let mut bars: Vec<f32> = Vec::new();
    for (z, r) in foh {
        if bars.last().map(|b| z - b > 0.6).unwrap_or(true) {
            bars.push(z);
        }
        if let Some(i) = r {
            rig[i].name = format!("FOH{}", bars.len());
        }
    }
    for l in st.lights.iter_mut() {
        let Some(z) = foh_bar(l) else { continue };
        let n = bars.iter().rposition(|b| z >= b - 1e-3).unwrap_or(0) + 1;
        if let LightMount::Fixed { position_name, .. } = &mut l.mount {
            let what = ["gallery bars", "bridge"].into_iter().find(|w| position_name.contains(w)).unwrap_or("bar");
            *position_name = format!("FOH{n} {what}");
        }
    }
}

/// How high up a lantern's position is: bars and bridges, then booms and ladders, then the
/// floor, then follow spots.
fn tier(l: &Light, rig: &[RigItem]) -> u8 {
    if l.kind == LightKind::FollowSpot {
        return 3;
    }
    match &l.mount {
        LightMount::Batten { .. } => 0,
        LightMount::Rig { id, .. } => match rig.iter().find(|r| r.id == *id).map(|r| r.kind) {
            Some(RigKind::FloorStand | RigKind::SpeakerStand) => 2,
            Some(k) if k.is_upright() => 1,
            _ => 0,
        },
        LightMount::Fixed { position_name, .. } => {
            let n = position_name.to_lowercase();
            if n.contains("floor") || n.contains("on the set") {
                2
            } else if ["boom", "ladder", "perch", "side", "wall"].iter().any(|w| n.contains(w)) {
                1
            } else {
                0
            }
        }
    }
}

/// The order lanterns are numbered in: furthest FOH first, prompt side to opposite prompt,
/// then upstage; overhead first, then booms and ladders, then the floor.
pub fn order(st: &StageState, rig: &[RigItem]) -> Vec<usize> {
    let d = shown(st);
    let mut v: Vec<(u8, i32, f32, f32, usize)> = st
        .lights
        .iter()
        .enumerate()
        .filter(|(_, l)| l.kind.is_lantern())
        .map(|(i, l)| {
            let p = light_pos(l, &st.battens, rig, &d);
            // Within half a metre is the same bar. Prompt side is stage left, which is +x.
            (tier(l, rig), -(p.z * 2.0).round() as i32, -p.x, -p.y, i)
        })
        .collect();
    v.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)).then(a.3.total_cmp(&b.3)));
    v.into_iter().map(|x| x.4).collect()
}

/// Number the bars and the lanterns.
pub fn number(st: &mut StageState, rig: &mut [RigItem]) {
    name_bars(st, rig);
    let order = order(st, rig);
    let n = order.len() as u32;
    for (k, i) in order.into_iter().enumerate() {
        st.lights[i].dmx.channel = k as u32 + 1;
    }
    // Hazers and the like come after the lanterns.
    let rest = st.lights.iter_mut().filter(|l| !l.kind.is_lantern() && l.kind.footprint() > 0);
    for (k, l) in rest.enumerate() {
        l.dmx.channel = n + k as u32 + 1;
    }
}

/// Name the usual lanterns by their bar and place along it from PS: "FOH1-2", "LX3-1". Only
/// for a new rig: recorded cues find lanterns by name.
pub fn name_lanterns(st: &mut StageState) {
    let mut count: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for i in order(st, &[]) {
        let l = &st.lights[i];
        let usual = ["FOH ", "Stage LX", "LX"].iter().any(|p| l.name.starts_with(p));
        let place = crate::patch::position_name(l, &st.battens, &[]);
        let bar: String = place.split_whitespace().next().unwrap_or("").to_string();
        if !usual || !(bar.starts_with("FOH") || bar.starts_with("LX")) {
            continue;
        }
        let n = count.entry(bar.clone()).or_default();
        *n += 1;
        st.lights[i].name = format!("{bar}-{n}");
    }
}

// ------------------------------------------------------------------ follow spots

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpotPlace {
    BioBox,
    SpotBox,
    FohBridge,
    InsideProscenium,
    UpstageBridge,
}

impl SpotPlace {
    pub const ALL: [(SpotPlace, &'static str); 5] = [
        (SpotPlace::BioBox, "Bio Box"),
        (SpotPlace::SpotBox, "Spot Box"),
        (SpotPlace::FohBridge, "FOH Bridge"),
        (SpotPlace::InsideProscenium, "Inside Proscenium"),
        (SpotPlace::UpstageBridge, "Upstage Bridge"),
    ];
    pub fn label(self) -> &'static str {
        SpotPlace::ALL.iter().find(|x| x.0 == self).map(|x| x.1).unwrap_or("")
    }
    /// Where it is in a venue.
    pub fn at(self, v: &Venue) -> [f32; 3] {
        let back = v.house_start_z() + v.row_offset(v.rows().saturating_sub(1)) + 1.6;
        let up = |z: f32, h: f32| (crate::venues::house_floor_at(v, z) + h).max(v.pros_height * 0.8);
        match self {
            SpotPlace::BioBox => [0.0, up(back, 3.0), back],
            SpotPlace::SpotBox => [v.house_width * 0.28, up(back, 3.6), back],
            SpotPlace::FohBridge => {
                let z = if v.foh_dist > 0.0 { v.foh_dist } else { v.house_start_z() + 3.5 };
                [1.2, (v.pros_height + 1.2).max(up(z, 4.0)), z]
            }
            SpotPlace::InsideProscenium => [v.pros_width * 0.5 + 0.5, v.pros_height * 0.8, -0.5],
            SpotPlace::UpstageBridge => [0.0, v.pros_height + 0.6, -(v.stage_depth - 0.8)],
        }
    }
}

// ------------------------------------------------------------------ live

fn hue(h: f32) -> [f32; 3] {
    let f = |o: f32| ((h + o).rem_euclid(1.0) * 6.0 - 3.0).abs().sub_one().clamp(0.0, 1.0);
    [f(0.0), f(2.0 / 3.0), f(1.0 / 3.0)]
}
trait SubOne {
    fn sub_one(self) -> f32;
}
impl SubOne for f32 {
    fn sub_one(self) -> f32 {
        self - 1.0
    }
}

/// The lights as they are this moment: following what they track, irised, and moving.
pub fn live(pr: &Project, st: &StageState, d: &Display, t: f32) -> Vec<Light> {
    let mut v = st.lights.clone();
    for (i, l) in v.iter_mut().enumerate() {
        if let Some(p) = l.piece.and_then(|id| st.pieces.iter().find(|p| p.id == id)) {
            let (b, _) = piece_world(p, &pr.venue, d, &st.battens);
            l.mount = LightMount::Fixed { pos: [b.x, b.y + p.size[1] * 0.5, b.z], position_name: "On the set".into() };
        }
        if l.track.is_none() && l.iris == Iris::Open && l.fx == LightFx::None {
            continue;
        }
        let (size, mid) = l.iris.size().unwrap_or((0.0, 1.0));
        if let Some(p) = l.track.and_then(|id| st.pieces.iter().find(|p| p.id == id)) {
            let (b, _) = piece_world(p, &pr.venue, d, &st.battens);
            l.target = [b.x, b.y + if size > 0.0 { mid } else { p.size[1] * 0.6 }, b.z];
        } else if size > 0.0 {
            l.target[1] = pr.venue.deck_y(l.target[2]) + mid;
        }
        if size > 0.0 {
            let far = (V3::from_arr(l.target) - light_pos(l, &st.battens, &pr.rig, d)).len().max(1.0);
            l.beam_deg = (2.0 * (size * 0.5 / far).atan().to_degrees()).clamp(0.5, 60.0);
        }
        let k = t + i as f32 * 0.37;
        match l.fx {
            LightFx::None => {}
            LightFx::Pulse => l.intensity *= 0.55 + 0.45 * (k * 2.6).sin(),
            LightFx::Strobe => l.intensity *= if (t * 8.0).rem_euclid(1.0) < 0.4 { 1.0 } else { 0.0 },
            LightFx::ColourWheel => l.color = hue(k * 0.15),
            LightFx::Sweep => {
                l.target[0] += 1.8 * (k * 0.9).sin();
                l.target[2] += 0.9 * (k * 0.9).cos();
            }
        }
    }
    v
}

/// Is anything moving by itself (so the picture has to keep being drawn)?
pub fn moving(lights: &[Light]) -> bool {
    lights.iter().any(|l| l.intensity > 0.01 && (l.fx != LightFx::None || l.kind.makes_fog()))
}

// ------------------------------------------------------------------ screen

impl App {
    /// Number the plot in every scene.
    pub fn number_plot(&mut self, now: f64) {
        self.history.commit(&self.project, "the last change");
        for sc in self.project.scenes.iter_mut() {
            number(&mut sc.state, &mut self.project.rig);
        }
        let n = self.state().lights.iter().filter(|l| l.kind.is_lantern()).count();
        self.notify(format!("{n} lanterns numbered from the furthest FOH on PS, across to OP, then upstage"), now);
    }

    pub fn follow_spot_section(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "Follow spots");
        ui.horizontal_wrapped(|ui| {
            for (k, n) in SpotPlace::ALL {
                if ui.button(format!("+ {n}")).clicked() {
                    self.add_follow_spot(k);
                    self.notify(format!("Follow spot added: {n}"), now);
                }
            }
        });
    }

    pub fn add_follow_spot(&mut self, at: SpotPlace) {
        let pos = at.at(&self.project.venue);
        let n = self.state().lights.iter().filter(|l| l.kind == LightKind::FollowSpot).count() + 1;
        let l = Light {
            name: format!("Follow spot {n}"),
            kind: LightKind::FollowSpot,
            mount: LightMount::Fixed { pos, position_name: at.label().into() },
            target: [0.0, 1.2, -self.project.venue.stage_depth * 0.35],
            beam_deg: LightKind::FollowSpot.default_beam(),
            intensity: 0.9,
            color: [1.0, 0.97, 0.92],
            iris: Iris::FullBody,
            edge: 1.0,
            ..Default::default()
        };
        for sc in self.project.scenes.iter_mut() {
            sc.state.lights.push(l.clone());
            crate::patch::auto_patch(&mut sc.state.lights);
        }
        self.sel = OBJ_LIGHT + (self.state().lights.len() - 1) as u32;
        self.show_beams = true;
        self.work_mode = false;
    }

    /// Patch a lamp on the set into the lighting plot: its own channel, level and gel.
    pub fn patch_lamp(&mut self, idx: usize, now: f64) {
        let Some(p) = self.state().pieces.get(idx).cloned() else { return };
        let on = p.practical.map(|k| k.on).unwrap_or(1.0);
        let l = Light { name: p.name.clone(), kind: LightKind::Practical, mount: LightMount::Fixed { pos: p.pos, position_name: "On the set".into() }, target: p.pos, intensity: on, color: [1.0, 0.77, 0.47], piece: Some(p.id), ..Default::default() };
        for sc in self.project.scenes.iter_mut() {
            sc.state.lights.push(l.clone());
            crate::patch::auto_patch(&mut sc.state.lights);
        }
        let ch = self.state().lights.last().map(|l| l.dmx.channel).unwrap_or(0);
        self.notify(format!("{} is channel {ch} in the lighting plot", p.name), now);
    }

    /// Chandeliers, sconces and lamps: hanging them up, and the lighting plot.
    pub fn fitting_section(&mut self, ui: &mut Ui, idx: usize, now: f64) {
        let Some(p) = self.state().pieces.get(idx).cloned() else { return };
        ui.horizontal_wrapped(|ui| {
            if ui.button("📌 Put on the nearest wall").clicked() && !self.hang_on_wall(idx) {
                self.notify("There's no wall or flat on the stage to put it on", now);
            }
            if ui.button("⬆ Hang it up high").clicked() {
                let h = self.lamp_height(&p);
                self.state_mut().pieces[idx].pos[1] = h;
            }
        });
        match self.state().lights.iter().position(|l| l.piece == Some(p.id)) {
            Some(i) => {
                let l = &mut self.state_mut().lights[i];
                ui.label(RichText::new(format!("In the lighting plot: channel {}", l.dmx.channel)).strong());
                ui.add(egui::Slider::new(&mut l.intensity, 0.0..=1.0).text("dimmer"));
                if ui.small_button("Gel, colour and patch…").clicked() {
                    self.sel = OBJ_LIGHT + i as u32;
                }
            }
            None => {
                if ui.button("💡 Patch into the lighting plot").on_hover_text("Gives it a channel, a dimmer and a gel, so lighting cues can work it").clicked() {
                    self.patch_lamp(idx, now);
                }
            }
        }
        ui.label(RichText::new("To fly it, choose a bar under Staging › Hang from.").size(11.0).color(Color32::from_gray(150)));
    }

    fn lamp_height(&self, p: &Piece) -> f32 {
        let v = &self.project.venue;
        (v.pros_height * 0.95 - p.size[1]).min(v.max_trim() - p.size[1]).max(1.2)
    }

    /// Stand a lamp against the front of the nearest wall. False if there isn't one.
    pub fn hang_on_wall(&mut self, idx: usize) -> bool {
        let st = self.state();
        let Some(me) = st.pieces.get(idx) else { return false };
        let at = V3::from_arr(me.pos);
        let mut best: Option<(f32, V3, f32)> = None;
        for (i, q) in st.pieces.iter().enumerate() {
            // Something flat and tall, or a house.
            let flat = q.size[1] > 1.5 && q.size[2] < 0.45 && q.size[0] > 0.6;
            if i == idx || !q.visible || !(flat || q.structure.is_some()) {
                continue;
            }
            let (b, r) = piece_world(q, &self.project.venue, &self.disp, &st.battens);
            let l = (at - b).rot_y(-r);
            let half = (q.size[0] * 0.5 - me.size[0] * 0.5).max(0.0);
            let x = l.x.clamp(-half, half);
            let spot = b + v3(x, 0.0, q.size[2] * 0.5 + me.size[2] * 0.5).rot_y(r);
            let far = (spot - at).len();
            if best.map(|k| far < k.0).unwrap_or(true) {
                best = Some((far, spot, r));
            }
        }
        let Some((_, p, r)) = best else { return false };
        let me = &mut self.state_mut().pieces[idx];
        (me.pos, me.rot) = ([p.x, 1.65, p.z], r);
        true
    }

    /// Where chandeliers and sconces go when they're first added.
    pub fn place_fitting(&mut self, idx: usize, now: f64) {
        let Some(p) = self.state().pieces.get(idx).cloned() else { return };
        if crate::library::pianos::is_chandelier(&p.name) {
            let h = self.lamp_height(&p);
            let q = &mut self.state_mut().pieces[idx];
            (q.pos[0], q.pos[1]) = (0.0, h);
        } else if crate::library::pianos::is_sconce(&p.name) {
            if !self.hang_on_wall(idx) {
                self.state_mut().pieces[idx].pos[1] = 1.65;
            }
        } else {
            return;
        }
        self.patch_lamp(idx, now);
    }

    /// Edge, iris, tracking, prism and effects of one light. Returns true if its rig changed.
    pub fn light_extras(&mut self, ui: &mut Ui, idx: usize) -> bool {
        let pieces: Vec<(u32, String)> = self.state().pieces.iter().map(|p| (p.id, p.name.clone())).collect();
        let d = self.disp.clone();
        let far = {
            let l = &self.state().lights[idx];
            let p = light_pos(l, &self.state().battens, &self.project.rig, &d);
            ((V3::from_arr(l.target) - p).len(), p.y - l.target[1])
        };
        let feet = self.feet;
        let l = &mut self.state_mut().lights[idx];
        if !l.kind.is_lantern() {
            if l.kind.stacks() {
                let mut n = l.stack.max(1);
                if ui.add(egui::Slider::new(&mut n, 1..=12).text("in the stack")).changed() {
                    l.stack = n;
                    return true;
                }
            }
            return false;
        }
        let mut changed = false;
        ui.separator();
        let mut edge = l.edge_now();
        if ui.add(egui::Slider::new(&mut edge, 0.0..=1.0).text("edge").custom_formatter(|v, _| if v < 0.2 { "soft".into() } else if v > 0.8 { "hard".into() } else { format!("{:.0}%", v * 100.0) })).changed() {
            l.edge = edge;
            changed = true;
        }
        if l.kind == LightKind::FollowSpot {
            ui.label(RichText::new(format!("{} from the stage, {} above", crate::scene::fmt_len(far.0, feet), crate::scene::fmt_len(far.1, feet))).size(11.5).color(Color32::from_gray(150)));
            ui.label("Iris");
            ui.horizontal_wrapped(|ui| {
                for (k, n) in Iris::ALL {
                    changed |= ui.selectable_value(&mut l.iris, k, n).clicked();
                }
            });
        }
        if matches!(l.kind, LightKind::FollowSpot | LightKind::MovingSpot | LightKind::MovingBeam) {
            let cur = l.track.and_then(|id| pieces.iter().find(|p| p.0 == id)).map(|p| p.1.clone()).unwrap_or("nothing".into());
            egui::ComboBox::from_label("Follows").selected_text(cur).show_ui(ui, |ui| {
                changed |= ui.selectable_value(&mut l.track, None, "nothing").clicked();
                for (id, n) in &pieces {
                    changed |= ui.selectable_value(&mut l.track, Some(*id), n).clicked();
                }
            });
        }
        if matches!(l.kind, LightKind::MovingSpot | LightKind::MovingBeam) {
            ui.horizontal(|ui| {
                ui.label("Colour wheel");
                for (n, c) in COLOUR_WHEEL {
                    let dot = RichText::new("●").size(18.0).color(Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8));
                    if ui.add(egui::Button::new(dot).frame(false)).on_hover_text(n).clicked() {
                        (l.color, l.gel) = (c, String::new());
                        changed = true;
                    }
                }
            });
        }
        if l.kind.mixes_colour() {
            egui::ComboBox::from_label("Effect").selected_text(l.fx.label()).show_ui(ui, |ui| {
                for k in LightFx::ALL {
                    changed |= ui.selectable_value(&mut l.fx, k, k.label()).clicked();
                }
            });
        }
        if l.kind == LightKind::MovingSpot {
            changed |= ui.checkbox(&mut l.prism, "Prism").changed();
        }
        changed
    }

    /// Lights that follow or move: keep the picture going.
    pub fn lights_frame(&mut self, ctx: &egui::Context) {
        let busy = match &self.show_rt.lights {
            Some(now) => self.state().lights.iter().zip(now).any(|(l, n)| n.0 > 0.01 && (l.fx != LightFx::None || l.kind.makes_fog())),
            None => moving(&self.state().lights),
        };
        if busy && !self.work_mode {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
        let _ = OBJ_PIECE;
    }
}

/// The usual slots of a moving head's colour wheel.
const COLOUR_WHEEL: [(&str, [f32; 3]); 9] = [("Open white", [1.0, 1.0, 1.0]), ("Red", [1.0, 0.1, 0.1]), ("Orange", [1.0, 0.5, 0.1]), ("Yellow", [1.0, 0.92, 0.2]), ("Green", [0.15, 0.9, 0.25]), ("Cyan", [0.2, 0.9, 1.0]), ("Blue", [0.12, 0.2, 1.0]), ("Magenta", [1.0, 0.2, 0.8]), ("UV", [0.35, 0.1, 0.9])];

/// A gel by what someone typed: "L201", "lee 201", "201", "R80", "rosco 80" or a name. The
/// second is false if it isn't in the library, so the colour isn't known.
pub fn find_gel(typed: &str) -> Option<(String, Option<[f32; 3]>)> {
    let t = typed.trim().to_lowercase();
    if t.is_empty() {
        return None;
    }
    for (w, c) in crate::inspector::GELS {
        if w.to_lowercase() == t {
            return Some((w.to_string(), Some(c)));
        }
    }
    let short = t.replace("lee", "l").replace("rosco", "r").replace("supergel", "").replace([' ', '#', '-'], "").replace("rr", "r").replace("ll", "l");
    let brand = short.chars().next().filter(|c| matches!(c, 'l' | 'r'));
    let digits: String = short.trim_start_matches(['l', 'r']).chars().collect();
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        let n: u32 = digits.parse().ok()?;
        for b in brand.map(|b| vec![b]).unwrap_or(vec!['l', 'r']) {
            for (name, c) in GEL_LIBRARY {
                let code = name.split(' ').next().unwrap_or("").to_lowercase();
                if code.starts_with(b) && code[1..].parse() == Ok(n) {
                    return Some((name.to_string(), Some(c)));
                }
            }
        }
        // A real number, but not one whose colour is known here.
        return Some((format!("{}{n:03}", brand.unwrap_or('l').to_ascii_uppercase()), None));
    }
    GEL_LIBRARY.iter().find(|(n, _)| n.to_lowercase().contains(&t)).map(|(n, c)| (n.to_string(), Some(*c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn venue(key: &str) -> Venue {
        crate::venues::presets().into_iter().find(|v| v.key == key).unwrap()
    }

    #[test]
    fn bars_number_out_from_the_arch_and_lanterns_from_foh_ps() {
        let v = venue("capitol_tamworth");
        let mut st = crate::venues::fresh_state(&v);
        let mut rig = vec![crate::rig::new_item(RigKind::SideBoom, &v, 1, &[]), crate::rig::new_item(RigKind::FloorStand, &v, 2, &[])];
        for id in [1, 2] {
            st.lights.push(Light { name: format!("rig {id}"), mount: LightMount::Rig { id, along: 1.5 }, ..Default::default() });
        }
        number(&mut st, &mut rig);
        let mut bars: Vec<(f32, &str)> = st.battens.iter().filter(|b| b.kind == BattenKind::Lighting).map(|b| (b.dist, b.name.as_str())).collect();
        bars.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, b) in bars.iter().enumerate() {
            assert!(b.1.starts_with(&format!("LX{}", i + 1)), "{bars:?}");
        }
        // Every lantern has its own number, 1 to n.
        let mut ch: Vec<u32> = st.lights.iter().filter(|l| l.kind.is_lantern()).map(|l| l.dmx.channel).collect();
        ch.sort_unstable();
        assert_eq!(ch, (1..=ch.len() as u32).collect::<Vec<_>>());
        let d = shown(&st);
        let of = |n: u32| st.lights.iter().find(|l| l.kind.is_lantern() && l.dmx.channel == n).unwrap();
        let at = |n: u32| light_pos(of(n), &st.battens, &rig, &d);
        assert!(at(1).z > 0.0 && at(1).x > at(2).x, "lantern 1 is furthest FOH, on PS: {:?}", at(1));
        let n = ch.len() as u32;
        assert!(matches!(of(n).mount, LightMount::Rig { id: 2, .. }), "the floor stand comes last");
        assert!(st.lights.iter().any(|l| matches!(&l.mount, LightMount::Fixed { position_name, .. } if position_name.starts_with("FOH1"))));
    }

    #[test]
    fn gels_are_found_by_number_or_name() {
        for (t, want) in [("L201", "L201 Full CT Blue"), ("lee 201", "L201 Full CT Blue"), ("201", "L201 Full CT Blue"), ("R80", "R80 Primary Blue"), ("Rosco 80", "R80 Primary Blue"), ("congo", "L181 Congo Blue"), ("l026", "L026 Bright Red"), ("26", "L026 Bright Red"), ("amber", "Amber")] {
            let g = find_gel(t).unwrap();
            assert!(g.0 == want && g.1.is_some(), "{t}: {g:?}");
        }
        assert_eq!(find_gel("L777"), Some(("L777".into(), None)));
        assert_eq!(find_gel("zzz"), None);
    }

    #[test]
    fn follow_spots_iris_down_and_follow() {
        let v = venue("capitol_tamworth");
        let mut pr = crate::sample::sample_project(v.clone());
        let who = pr.scenes[0].state.pieces[0].id;
        for (k, n) in SpotPlace::ALL {
            let p = k.at(&v);
            assert!(p[1] > 1.0 && p.iter().all(|x| x.is_finite()), "{n}");
        }
        let mut last = 0.0;
        for (k, n) in Iris::ALL.into_iter().filter(|x| x.0 != Iris::Open) {
            let l = Light { kind: LightKind::FollowSpot, mount: LightMount::Fixed { pos: SpotPlace::BioBox.at(&v), position_name: "Bio Box".into() }, iris: k, track: Some(who), ..Default::default() };
            pr.scenes[0].state.lights = vec![l];
            let st = &pr.scenes[0].state;
            let b = live(&pr, st, &shown(st), 0.0);
            assert!(b[0].beam_deg > last, "{n}: {} then {}", last, b[0].beam_deg);
            last = b[0].beam_deg;
            assert!((b[0].target[0] - st.pieces[0].pos[0]).abs() < 0.01, "it follows");
        }
    }
}
