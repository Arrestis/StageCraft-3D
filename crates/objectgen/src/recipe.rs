// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The recipe: what to build, in settings a person can read and change. All lengths are metres.

use serde::{Deserialize, Serialize};

/// Smallest and largest size of anything generated (metres).
pub const MIN_SIZE: f32 = 0.05;
pub const MAX_SIZE: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    Box,
    Wall,
    Platform,
    Stairs,
    Ramp,
    Cylinder,
    Cone,
    Sphere,
    Column,
    Arch,
    Table,
    Crate,
    Frame,
}

impl Base {
    pub const ALL: [Base; 13] = [Base::Box, Base::Wall, Base::Platform, Base::Stairs, Base::Ramp, Base::Cylinder, Base::Cone, Base::Sphere, Base::Column, Base::Arch, Base::Table, Base::Crate, Base::Frame];
    pub fn label(self) -> &'static str {
        match self {
            Base::Box => "Box",
            Base::Wall => "Wall",
            Base::Platform => "Platform",
            Base::Stairs => "Stairs",
            Base::Ramp => "Ramp",
            Base::Cylinder => "Cylinder",
            Base::Cone => "Cone",
            Base::Sphere => "Ball",
            Base::Column => "Column",
            Base::Arch => "Arch",
            Base::Table => "Table",
            Base::Crate => "Crate",
            Base::Frame => "Frame",
        }
    }
    /// Has walls that doors and windows can be cut into.
    pub fn has_walls(self) -> bool {
        matches!(self, Base::Box | Base::Wall)
    }
    pub fn is_round(self) -> bool {
        matches!(self, Base::Cylinder | Base::Cone | Base::Sphere | Base::Column)
    }
    /// Can carry a roof.
    pub fn takes_roof(self) -> bool {
        matches!(self, Base::Box | Base::Wall | Base::Cylinder | Base::Column | Base::Arch | Base::Frame | Base::Crate)
    }
}

/// A side of an object, as seen from the front (the audience's side).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Face {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
}

impl Face {
    pub const WALLS: [Face; 4] = [Face::Front, Face::Back, Face::Left, Face::Right];
    pub fn label(self) -> &'static str {
        match self {
            Face::Front => "front",
            Face::Back => "back",
            Face::Left => "left",
            Face::Right => "right",
            Face::Top => "top",
            Face::Bottom => "bottom",
        }
    }
    pub fn is_wall(self) -> bool {
        Face::WALLS.contains(&self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishKind {
    Wood,
    Timber,
    Brick,
    Stone,
    Plaster,
    Painted,
    Metal,
    Steel,
    Fabric,
    Curtain,
    Glass,
}

impl FinishKind {
    pub const ALL: [FinishKind; 11] = [
        FinishKind::Painted,
        FinishKind::Wood,
        FinishKind::Timber,
        FinishKind::Brick,
        FinishKind::Stone,
        FinishKind::Plaster,
        FinishKind::Metal,
        FinishKind::Steel,
        FinishKind::Fabric,
        FinishKind::Curtain,
        FinishKind::Glass,
    ];
    pub fn label(self) -> &'static str {
        match self {
            FinishKind::Wood => "Wood",
            FinishKind::Timber => "Timber",
            FinishKind::Brick => "Brick",
            FinishKind::Stone => "Stone",
            FinishKind::Plaster => "Plaster",
            FinishKind::Painted => "Painted",
            FinishKind::Metal => "Metal",
            FinishKind::Steel => "Steel",
            FinishKind::Fabric => "Fabric",
            FinishKind::Curtain => "Curtain",
            FinishKind::Glass => "Glass",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            FinishKind::Wood => [156, 112, 72],
            FinishKind::Timber => [140, 96, 60],
            FinishKind::Brick => [158, 80, 62],
            FinishKind::Stone => [160, 155, 145],
            FinishKind::Plaster => [224, 216, 200],
            FinishKind::Painted => [198, 188, 164],
            FinishKind::Metal => [150, 152, 160],
            FinishKind::Steel => [118, 124, 134],
            FinishKind::Fabric => [134, 84, 92],
            FinishKind::Curtain => [124, 26, 36],
            FinishKind::Glass => [170, 205, 225],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finish {
    pub kind: FinishKind,
    pub color: [u8; 3],
}

impl Finish {
    pub fn of(kind: FinishKind) -> Finish {
        Finish { kind, color: kind.color() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpeningKind {
    /// A doorway with a hinged door in it.
    Door,
    /// A doorway you can walk through (no door).
    Doorway,
    Window,
    /// A plain hole.
    Cutout,
    /// A doorway with a drape hung in it.
    Curtain,
}

impl OpeningKind {
    pub const ALL: [OpeningKind; 5] = [OpeningKind::Door, OpeningKind::Doorway, OpeningKind::Window, OpeningKind::Cutout, OpeningKind::Curtain];
    pub fn label(self) -> &'static str {
        match self {
            OpeningKind::Door => "Door",
            OpeningKind::Doorway => "Doorway",
            OpeningKind::Window => "Window",
            OpeningKind::Cutout => "Opening",
            OpeningKind::Curtain => "Curtained doorway",
        }
    }
    /// Usual width, height and height off the floor.
    pub fn default_size(self) -> (f32, f32, f32) {
        match self {
            OpeningKind::Door => (0.8, 2.0, 0.0),
            OpeningKind::Doorway | OpeningKind::Curtain => (0.9, 2.05, 0.0),
            OpeningKind::Window => (0.8, 0.9, 1.0),
            OpeningKind::Cutout => (0.8, 0.8, 0.9),
        }
    }
}

/// A door, window or hole cut into a wall.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub kind: OpeningKind,
    pub face: Face,
    pub w: f32,
    pub h: f32,
    /// Sideways from the middle of the wall (+ = right, looking at that wall from outside).
    pub x: f32,
    /// Height of its bottom edge off the floor.
    pub sill: f32,
    /// A rounded (arched) top.
    #[serde(default)]
    pub arched: bool,
    /// A frame (jambs and head) round it.
    #[serde(default)]
    pub frame: bool,
    /// Two door leaves instead of one.
    #[serde(default)]
    pub double: bool,
    /// How far the door stands open, in degrees.
    #[serde(default)]
    pub open_deg: f32,
    /// Finish of the door leaf or drape (None = the usual one).
    #[serde(default)]
    pub finish: Option<Finish>,
}

impl Opening {
    pub fn new(kind: OpeningKind, face: Face) -> Opening {
        let (w, h, sill) = kind.default_size();
        Opening { kind, face, w, h, x: 0.0, sill, arched: false, frame: matches!(kind, OpeningKind::Door | OpeningKind::Window), double: false, open_deg: 0.0, finish: None }
    }
    pub fn label(&self) -> String {
        if self.arched && self.kind == OpeningKind::Doorway {
            return "Archway".into();
        }
        let n = if self.kind == OpeningKind::Door && self.double { "Double doors" } else { self.kind.label() };
        if self.arched {
            format!("Arched {}", n.to_lowercase())
        } else {
            n.to_string()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoofKind {
    /// Triangular, house-style: two slopes meeting at a ridge.
    Gable,
    /// Four slopes.
    Hip,
    /// Four slopes meeting at a point.
    Pyramid,
    Flat,
    /// One slope, high at the back.
    Sloped,
    /// Round and pointed, for towers and columns.
    Cone,
}

impl RoofKind {
    pub const ALL: [RoofKind; 6] = [RoofKind::Gable, RoofKind::Hip, RoofKind::Pyramid, RoofKind::Flat, RoofKind::Sloped, RoofKind::Cone];
    pub fn label(self) -> &'static str {
        match self {
            RoofKind::Gable => "Triangular (gable) roof",
            RoofKind::Hip => "Hip roof",
            RoofKind::Pyramid => "Pyramid roof",
            RoofKind::Flat => "Flat roof",
            RoofKind::Sloped => "Sloped roof",
            RoofKind::Cone => "Cone roof",
        }
    }
    pub fn default_pitch(self) -> f32 {
        match self {
            RoofKind::Gable => 40.0,
            RoofKind::Hip => 35.0,
            RoofKind::Pyramid => 45.0,
            RoofKind::Flat => 0.0,
            RoofKind::Sloped => 12.0,
            RoofKind::Cone => 55.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roof {
    pub kind: RoofKind,
    /// Steepness in degrees.
    pub pitch: f32,
    /// How far it sticks out past the walls.
    pub overhang: f32,
    pub thick: f32,
    /// Gable roofs: the ridge runs left to right (the triangles face left and right) instead of
    /// front to back (a triangle faces the audience).
    #[serde(default)]
    pub ridge_across: bool,
    pub finish: Finish,
}

impl Roof {
    pub fn new(kind: RoofKind) -> Roof {
        Roof { kind, pitch: kind.default_pitch(), overhang: 0.1, thick: 0.05, ridge_across: false, finish: Finish { kind: FinishKind::Painted, color: [122, 62, 50] } }
    }
}

/// Where an extra part goes, next to the first part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// Beside everything so far.
    Beside,
    OnTop,
    Front,
    Back,
    Left,
    Right,
    Corners,
}

impl Place {
    pub const ALL: [Place; 7] = [Place::Beside, Place::OnTop, Place::Front, Place::Back, Place::Left, Place::Right, Place::Corners];
    pub fn label(self) -> &'static str {
        match self {
            Place::Beside => "beside it",
            Place::OnTop => "on top",
            Place::Front => "in front",
            Place::Back => "at the back",
            Place::Left => "on the left",
            Place::Right => "on the right",
            Place::Corners => "at the corners",
        }
    }
}

/// One part of an object: a box, a wall, a flight of stairs…
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub base: Base,
    /// What the person called it ("House", "Riser"…).
    pub label: String,
    /// Width (across), depth (front to back) and height, not counting a roof.
    pub w: f32,
    pub d: f32,
    pub h: f32,
    /// How many of it.
    pub count: u32,
    /// Walls with a space inside (boxes).
    #[serde(default)]
    pub hollow: bool,
    pub wall_t: f32,
    /// Sides left out altogether.
    #[serde(default)]
    pub open: Vec<Face>,
    #[serde(default)]
    pub openings: Vec<Opening>,
    #[serde(default)]
    pub roof: Option<Roof>,
    /// Size of a bevelled top edge (0 = square).
    #[serde(default)]
    pub bevel: f32,
    /// Stairs: number of treads.
    #[serde(default)]
    pub treads: u32,
    pub finish: Finish,
    pub place: Place,
}

impl Unit {
    pub fn new(base: Base) -> Unit {
        let (w, d, h) = default_size(base);
        Unit {
            base,
            label: base.label().to_string(),
            w,
            d,
            h,
            count: 1,
            hollow: false,
            wall_t: 0.05,
            open: Vec::new(),
            openings: Vec::new(),
            roof: None,
            bevel: 0.0,
            treads: if base == Base::Stairs { 4 } else { 0 },
            finish: default_finish(base),
            place: Place::Beside,
        }
    }
    /// Is it built as separate walls (hollow, cut into, or with a side left out)?
    pub fn is_shell(&self) -> bool {
        self.base == Base::Box && (self.hollow || !self.openings.is_empty() || !self.open.is_empty())
    }
    /// Length of the wall on a side.
    pub fn face_len(&self, f: Face) -> f32 {
        match f {
            Face::Left | Face::Right => self.d,
            _ => self.w,
        }
    }
    /// Put several doors and windows on one wall side by side, doors in the middle.
    pub fn spread_openings(&mut self, face: Face) {
        let len = self.face_len(face);
        let mut idx: Vec<usize> = (0..self.openings.len()).filter(|i| self.openings[*i].face == face).collect();
        if idx.len() < 2 {
            return;
        }
        // Doors first, so they end up in the middle; the rest go either side in turn.
        idx.sort_by_key(|i| if matches!(self.openings[*i].kind, OpeningKind::Door | OpeningKind::Doorway | OpeningKind::Curtain) { 0 } else { 1 });
        let mut row: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
        for (k, i) in idx.iter().enumerate() {
            if k % 2 == 1 {
                row.push_front(*i);
            } else {
                row.push_back(*i);
            }
        }
        let gap_min = 0.12;
        let total: f32 = row.iter().map(|i| self.openings[*i].w).sum();
        let room = len - gap_min * (row.len() + 1) as f32;
        let k = if total > room && room > 0.1 { room / total } else { 1.0 };
        let gap = ((len - total * k) / (row.len() + 1) as f32).max(0.02);
        let mut x = -len * 0.5 + gap;
        for i in row {
            let o = &mut self.openings[i];
            o.w *= k;
            o.x = x + o.w * 0.5;
            x += o.w + gap;
        }
    }
}

pub fn default_size(b: Base) -> (f32, f32, f32) {
    match b {
        Base::Box => (1.0, 1.0, 1.0),
        Base::Wall => (2.4, 0.1, 2.4),
        Base::Platform => (2.4, 1.2, 0.4),
        Base::Stairs => (1.0, 1.12, 0.72),
        Base::Ramp => (1.2, 2.4, 0.4),
        Base::Cylinder => (0.6, 0.6, 1.0),
        Base::Cone => (0.8, 0.8, 1.2),
        Base::Sphere => (0.6, 0.6, 0.6),
        Base::Column => (0.4, 0.4, 2.6),
        Base::Arch => (1.8, 0.3, 2.6),
        Base::Table => (1.4, 0.8, 0.75),
        Base::Crate => (0.6, 0.6, 0.6),
        Base::Frame => (1.2, 0.1, 2.2),
    }
}

pub fn default_finish(b: Base) -> Finish {
    match b {
        Base::Platform => Finish { kind: FinishKind::Painted, color: [84, 86, 92] },
        Base::Stairs | Base::Ramp | Base::Table | Base::Crate | Base::Frame => Finish::of(FinishKind::Wood),
        Base::Column | Base::Arch => Finish::of(FinishKind::Stone),
        _ => Finish::of(FinishKind::Painted),
    }
}

/// Everything needed to build one object again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    /// The words it was made from.
    pub prompt: String,
    pub name: String,
    pub units: Vec<Unit>,
}

/// One line of the tool-steps preview.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolStep {
    pub tool: &'static str,
    pub text: String,
}

impl Recipe {
    /// Keep everything buildable: sizes in range, doors and windows inside their walls.
    /// Returns what had to be changed, in plain words.
    pub fn fit(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        let ok = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.max(lo).min(hi.max(lo)) } else { lo };
        for u in self.units.iter_mut() {
            for (name, v) in [("wide", &mut u.w), ("deep", &mut u.d), ("high", &mut u.h)] {
                let lo = if name == "deep" { 0.01 } else { MIN_SIZE };
                let n = ok(*v, lo, MAX_SIZE);
                if (n - *v).abs() > 1e-4 || !v.is_finite() {
                    notes.push(format!("{} made {n:.2} m {name} (sizes go from {lo:.2} m to {MAX_SIZE:.0} m)", u.label));
                }
                *v = n;
            }
            u.count = u.count.clamp(1, 24);
            u.treads = if u.base == Base::Stairs { u.treads.clamp(1, 60) } else { 0 };
            u.wall_t = ok(u.wall_t, 0.01, u.w.min(u.d) * 0.3);
            u.bevel = ok(u.bevel, 0.0, u.w.min(u.d).min(u.h) * 0.45);
            let mut seen = Vec::new();
            u.open.retain(|f| {
                let new = !seen.contains(f);
                seen.push(*f);
                new
            });
            if u.roof.is_some() && !u.base.takes_roof() {
                notes.push(format!("A roof needs walls or a column under it, so it was left off the {}", u.label.to_lowercase()));
                u.roof = None;
            }
            if let Some(r) = u.roof.as_mut() {
                r.pitch = ok(r.pitch, 0.0, 75.0);
                r.overhang = ok(r.overhang, 0.0, 2.0);
                r.thick = ok(r.thick, 0.01, 0.5);
            }
            if !u.base.has_walls() && !u.openings.is_empty() {
                notes.push(format!("Doors and windows need a box or a wall, so they were left off the {}", u.label.to_lowercase()));
                u.openings.clear();
            }
            let (w, d, h, t) = (u.w, u.d, u.h, u.wall_t);
            let wall = u.base == Base::Wall;
            for o in u.openings.iter_mut() {
                if wall && o.face != Face::Front {
                    // A flat wall has one face to cut.
                    o.face = Face::Front;
                }
                let len = match o.face {
                    Face::Left | Face::Right => d,
                    _ => w,
                };
                let edge = if wall { 0.04 } else { t.max(0.04) }.min(len * 0.2);
                let max_w = len - 2.0 * edge;
                if o.w > max_w + 1e-3 {
                    notes.push(format!("{} made {max_w:.2} m wide to fit the wall", o.label()));
                }
                o.w = ok(o.w, 0.02, max_w);
                // Something has to be left over the top of it.
                let top = h - 0.04f32.min(h * 0.1);
                if o.h > top + 1e-3 {
                    notes.push(format!("{} made {top:.2} m high to fit the wall", o.label()));
                }
                o.h = ok(o.h, 0.02, top);
                o.sill = ok(o.sill, 0.0, top - o.h);
                let room = ((len - o.w) * 0.5 - edge).max(0.0);
                o.x = if o.x.is_finite() { o.x.clamp(-room, room) } else { 0.0 };
                o.open_deg = ok(o.open_deg, 0.0, 110.0);
            }
        }
        notes
    }

    /// The tool operations that build this object, in order and in plain words.
    /// `len` writes a length the way the person likes it (metres or feet).
    pub fn tool_steps(&self, len: &dyn Fn(f32) -> String) -> Vec<ToolStep> {
        let mut v: Vec<ToolStep> = Vec::new();
        let mut add = |tool: &'static str, text: String| v.push(ToolStep { tool, text });
        for (i, u) in self.units.iter().enumerate() {
            let times = if u.count > 1 { format!(" × {}", u.count) } else { String::new() };
            match u.base {
                Base::Stairs => add("Stairs", format!("{}{times}: {} wide, {} deep, {} high, {} treads", u.label, len(u.w), len(u.d), len(u.h), u.treads)),
                Base::Ramp => add("Ramp", format!("{}{times}: {} wide, {} long, rising {}", u.label, len(u.w), len(u.d), len(u.h))),
                b if b.is_round() => add("Cylinder", format!("{}{times}: {} across, {} high", u.label, len(u.w), len(u.h))),
                Base::Wall | Base::Arch | Base::Frame => add("Box", format!("{}{times}: {} wide, {} high, {} thick", u.label, len(u.w), len(u.h), len(u.d))),
                _ => {
                    add("Box", format!("{}{times}: draw a {} × {} outline on the floor", u.label, len(u.w), len(u.d)));
                    add("Push-pull", format!("pull it up to {}", len(u.h)));
                }
            }
            if u.is_shell() {
                add("Shell", format!("hollow it out with walls {} thick", len(u.wall_t)));
            }
            for f in &u.open {
                add("Cut", format!("leave the {} open", f.label()));
            }
            if u.base == Base::Arch {
                add("Cut", "cut the arch through it".into());
            }
            for o in &u.openings {
                let side = if o.x.abs() < 0.01 { " in the middle of".to_string() } else { format!(", {} {} of the middle of", len(o.x.abs()), if o.x > 0.0 { "right" } else { "left" }) };
                let sill = if o.sill > 0.01 { format!(", {} off the floor", len(o.sill)) } else { String::new() };
                add("Cut", format!("{}: cut {} × {}{side} the {}{sill}", o.label(), len(o.w), len(o.h), o.face.label()));
                let frame = if o.frame { ", with a frame" } else { "" };
                match o.kind {
                    OpeningKind::Door => add("Door", format!("hang {}{frame}", if o.double { "two doors on hinges" } else { "a door on hinges" })),
                    OpeningKind::Window => add("Window", format!("fit glass and glazing bars{frame}")),
                    OpeningKind::Curtain => add("Drape", "hang a curtain in it".into()),
                    _ if o.frame => add("Door", "put a frame round it".into()),
                    _ => {}
                }
            }
            if u.bevel > 0.0 {
                add("Bevel", format!("bevel the top edge by {}", len(u.bevel)));
            }
            if let Some(r) = &u.roof {
                let detail = match r.kind {
                    RoofKind::Flat => String::new(),
                    RoofKind::Gable => format!(", pitch {:.0}°, triangle facing the {}", r.pitch, if r.ridge_across { "sides" } else { "front" }),
                    _ => format!(", pitch {:.0}°", r.pitch),
                };
                add("Roof", format!("{}{detail}, overhanging {}", r.kind.label(), len(r.overhang)));
            }
            add("Paint", format!("{}: {}", u.label, u.finish.kind.label().to_lowercase()));
            if i > 0 {
                add("Move", format!("put the {} {}", u.label.to_lowercase(), u.place.label()));
            }
        }
        add("Snap", "stand it on the stage floor, front to the audience".into());
        v
    }

    /// A short name made from the parts ("House with door and gable roof").
    pub fn auto_name(&self) -> String {
        let Some(u) = self.units.first() else { return "Object".into() };
        let mut name = if u.count > 1 { format!("{} {}s", u.count, u.label.trim_end_matches('s')) } else { u.label.clone() };
        let mut bits: Vec<(String, usize)> = Vec::new();
        let mut note = |l: String, n: usize| match bits.iter_mut().find(|b| b.0 == l) {
            Some(b) => b.1 += n,
            None => bits.push((l, n)),
        };
        for o in &u.openings {
            note(o.label().to_lowercase(), 1);
        }
        if let Some(r) = &u.roof {
            note(if r.kind == RoofKind::Gable { "gable roof".into() } else { r.kind.label().to_lowercase() }, 1);
        }
        for x in self.units.iter().skip(1) {
            note(x.label.to_lowercase(), x.count.max(1) as usize);
        }
        let words: Vec<String> = bits.into_iter().take(3).map(|(l, n)| if n > 1 && !l.ends_with('s') { format!("{n} {l}s") } else { l }).collect();
        if let Some((last, rest)) = words.split_last() {
            name += " with ";
            name += &if rest.is_empty() { last.clone() } else { format!("{} and {last}", rest.join(", ")) };
        }
        name
    }
}
