// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! What has been understood so far while a description is read: parts, doors and roofs, and
//! the describing words that belong to each.

use crate::kinds::{Base, Style};
use crate::lexicon::{Term, TERMS};
use crate::recipe::*;
use crate::vocab::{Dim, Flag};

/// A describing word.
#[derive(Clone, Debug, PartialEq)]
pub enum Mod {
    Count(u32),
    Sizes(Vec<f32>),
    Dim(Dim, f32),
    Deg(f32),
    Mat(FinishKind),
    Color([u8; 3]),
    Shade(i8),
    Faces(Vec<Face>),
    X(f32),
    Roof(RoofKind),
    Flag(Flag),
    Place(Place),
    /// Leave these sides out.
    OpenFaces(Vec<Face>),
    Style(Style),
}

#[derive(Clone, Default)]
pub struct Look {
    pub mat: Option<FinishKind>,
    pub color: Option<[u8; 3]>,
    pub shade: i8,
}

impl Look {
    pub fn set(&self) -> bool {
        self.mat.is_some() || self.color.is_some() || self.shade != 0
    }
    /// The finish asked for, starting from the usual one.
    pub fn finish(&self, usual: Finish) -> Finish {
        let keeps_kind = matches!(usual.kind, FinishKind::Timber | FinishKind::Wood | FinishKind::Curtain | FinishKind::Velour | FinishKind::Canvas | FinishKind::Fabric | FinishKind::Foliage | FinishKind::Bark);
        let kind = self.mat.unwrap_or(if self.color.is_some() && !keeps_kind { FinishKind::Painted } else { usual.kind });
        let mut c = self.color.unwrap_or(if self.mat.is_some() { kind.color() } else { usual.color });
        if self.shade < 0 {
            c = c.map(|x| (x as f32 * 0.62) as u8);
        } else if self.shade > 0 {
            c = c.map(|x| (x as f32 + (255.0 - x as f32) * 0.45) as u8);
        }
        Finish { kind, color: c }
    }
}

#[derive(Clone, Default)]
pub struct Sizes {
    /// Written with no label, in order.
    pub plain: Vec<f32>,
    pub labelled: Vec<(Dim, f32)>,
}

impl Sizes {
    pub fn get(&self, d: Dim) -> Option<f32> {
        self.labelled.iter().rev().find(|x| x.0 == d).map(|x| x.1)
    }
}

pub struct DOpen {
    pub kind: OpeningKind,
    pub count: u32,
    pub sizes: Sizes,
    pub faces: Vec<Face>,
    pub x: Option<f32>,
    pub double: bool,
    pub arched: bool,
    pub frame: Option<bool>,
    pub ajar: bool,
    pub shutters: bool,
    pub look: Look,
    /// Swings in (Some(true)) or out.
    pub inward: Option<bool>,
}

impl DOpen {
    pub fn new(kind: OpeningKind) -> DOpen {
        DOpen { kind, count: 1, sizes: Sizes::default(), faces: Vec::new(), x: None, double: false, arched: false, frame: None, ajar: false, shutters: false, look: Look::default(), inward: None }
    }
}

#[derive(Default)]
pub struct DRoof {
    pub kind: Option<RoofKind>,
    pub sizes: Sizes,
    pub pitch: Option<f32>,
    pub look: Look,
}

pub struct DUnit {
    pub term: &'static Term,
    pub base: Base,
    pub label: String,
    pub count: u32,
    pub sizes: Sizes,
    pub look: Look,
    pub hollow: Option<bool>,
    pub bevel: bool,
    pub open: Vec<Face>,
    pub openings: Vec<DOpen>,
    pub roof: Option<DRoof>,
    pub no_roof: bool,
    pub places: Vec<Place>,
    pub treads: Option<u32>,
    pub style: Option<Style>,
    pub curved: bool,
    pub convex: bool,
    pub round: bool,
    pub pleated: bool,
    pub sheer: bool,
    pub wide_top: bool,
    pub dado: bool,
    pub cornice: bool,
    pub rail: bool,
    pub density: f32,
    /// "big", "tall", "wide"…: how much to grow the usual width, depth and height.
    pub grow: [f32; 3],
    /// An angle that didn't say what it's for.
    pub deg: Option<f32>,
    /// "open front and back": later bare sides are left out too.
    opening_sides: bool,
    /// Curved stairs turning left (Some(true)) or right.
    pub turn_left: Option<bool>,
    pub rail_side: Option<RailSide>,
    pub rail_style: Option<RailStyle>,
    /// A railing was just asked for: "on the left" says which side it goes on.
    pub rail_just: bool,
    /// Flats: where they hinge, and which way they swing.
    pub hinge: Option<HingeEdge>,
    pub swing_in: Option<bool>,
    pub ajar: bool,
    /// Wallpaper (Some(None) = wallpaper of the usual kind) and which side it goes on.
    pub paper: Option<Paper>,
    pub paper_side: Option<PaperSide>,
    pub window_boxes: bool,
    pub dressed: bool,
    /// Mirrored left to right, upside down, front to back.
    pub mirror: [bool; 3],
    /// Grand piano lid angle, and no bench.
    pub lid: Option<f32>,
    pub no_bench: bool,
}

impl DUnit {
    pub fn new(term: usize) -> DUnit {
        let term = &TERMS[term];
        DUnit {
            term,
            base: term.base,
            label: term.label.into(),
            count: 1,
            sizes: Sizes::default(),
            look: Look::default(),
            hollow: None,
            bevel: false,
            open: Vec::new(),
            openings: Vec::new(),
            roof: None,
            no_roof: false,
            places: Vec::new(),
            treads: None,
            style: None,
            curved: false,
            convex: term.style == Style::Bay,
            round: false,
            pleated: false,
            sheer: false,
            wide_top: false,
            dado: false,
            cornice: false,
            rail: false,
            density: 1.0,
            grow: [1.0; 3],
            deg: None,
            opening_sides: false,
            turn_left: None,
            rail_side: None,
            rail_style: None,
            rail_just: false,
            hinge: None,
            swing_in: None,
            ajar: false,
            paper: None,
            paper_side: None,
            window_boxes: false,
            dressed: false,
            mirror: [false; 3],
            lid: None,
            no_bench: false,
        }
    }
    /// Comes with a door and a roof unless told otherwise.
    pub fn is_building(&self) -> bool {
        matches!(self.label.as_str(), "House" | "Hut" | "Shed" | "Cottage" | "Booth")
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    None,
    Unit(usize),
    Open(usize, usize),
    Roof(usize),
}

pub struct Draft {
    pub units: Vec<DUnit>,
    /// Where on the stage it was asked for: left/right and down/upstage.
    pub spot: Option<(i8, i8)>,
    /// What describing words belong to now.
    pub cur: Target,
    /// Describing words waiting for their noun.
    pub pend: Vec<Mod>,
}

impl Draft {
    pub fn new() -> Draft {
        Draft { units: Vec::new(), spot: None, cur: Target::None, pend: Vec::new() }
    }
    pub fn start(&mut self, term: usize) {
        self.units.push(DUnit::new(term));
        self.cur = Target::Unit(self.units.len() - 1);
    }
    /// Cut a new opening into a part.
    pub fn cut(&mut self, unit: usize, o: DOpen) {
        self.units[unit].openings.push(o);
        self.cur = Target::Open(unit, self.units[unit].openings.len() - 1);
    }
    /// The part the current target belongs to.
    pub fn cur_unit(&self) -> Option<usize> {
        match self.cur {
            Target::Unit(u) | Target::Open(u, _) | Target::Roof(u) => Some(u),
            Target::None => None,
        }
    }
    /// The part doors and windows go in: the latest with walls.
    pub fn walled(&mut self) -> usize {
        if let Some(i) = self.units.iter().rposition(|u| u.base.has_walls()) {
            return i;
        }
        // A round tower can have a door cut in it too.
        if let Some(i) = self.units.iter().rposition(|u| u.base == Base::Cylinder) {
            return i;
        }
        if self.units.is_empty() {
            self.units.push(DUnit::new(crate::lexicon::find("flat").unwrap_or(0)));
        }
        self.units.len() - 1
    }
    /// Give the waiting describing words to the current noun.
    pub fn flush(&mut self) {
        if self.cur == Target::None {
            return;
        }
        let t = self.cur;
        for m in std::mem::take(&mut self.pend) {
            self.apply(m, t);
        }
    }
    pub fn apply(&mut self, m: Mod, t: Target) {
        match t {
            Target::None => self.pend.push(m),
            Target::Unit(i) => self.apply_unit(m, i),
            Target::Open(i, j) => {
                let o = &mut self.units[i].openings[j];
                match m {
                    Mod::Count(n) => o.count = n,
                    Mod::Sizes(s) => o.sizes.plain.extend(s),
                    Mod::Dim(d, x) => o.sizes.labelled.push((d, x)),
                    Mod::Mat(k) => o.look.mat = Some(k),
                    Mod::Color(c) => o.look.color = Some(c),
                    Mod::Shade(s) => o.look.shade = s,
                    Mod::Faces(f) => {
                        for f in f {
                            if !o.faces.contains(&f) {
                                o.faces.push(f);
                            }
                        }
                    }
                    Mod::X(x) => o.x = Some(x),
                    Mod::Flag(Flag::Double) => o.double = true,
                    Mod::Flag(Flag::Arched) | Mod::Style(Style::Gothic | Style::Ellipse | Style::Round) => o.arched = true,
                    Mod::Flag(Flag::Round) if matches!(o.kind, OpeningKind::Window | OpeningKind::Cutout) => o.kind = OpeningKind::Rose,
                    Mod::Flag(Flag::Round | Flag::Wide | Flag::Tall | Flag::Small | Flag::Large) => {}
                    Mod::Flag(Flag::Frame) => o.frame = Some(true),
                    Mod::Flag(Flag::NoFrame) => o.frame = Some(false),
                    Mod::Flag(Flag::Ajar) => o.ajar = true,
                    Mod::Flag(Flag::Outward) => o.inward = Some(false),
                    Mod::Flag(Flag::Inward) => o.inward = Some(true),
                    // Anything else describes the box the door is in.
                    other => self.apply_unit(other, i),
                }
            }
            Target::Roof(i) => {
                let r = self.units[i].roof.get_or_insert_with(Default::default);
                match m {
                    Mod::Sizes(s) => r.sizes.plain.extend(s),
                    Mod::Dim(d, x) => r.sizes.labelled.push((d, x)),
                    Mod::Deg(x) => r.pitch = Some(x),
                    Mod::Mat(k) => r.look.mat = Some(k),
                    Mod::Color(c) => r.look.color = Some(c),
                    Mod::Shade(s) => r.look.shade = s,
                    Mod::Roof(k) => r.kind = Some(k),
                    Mod::Flag(Flag::Steep) => r.pitch = Some(55.0),
                    Mod::Flag(Flag::Low) => r.pitch = Some(22.0),
                    Mod::Faces(_) | Mod::Place(_) | Mod::X(_) | Mod::Count(_) | Mod::Flag(Flag::Small | Flag::Large | Flag::Tall | Flag::Wide | Flag::Round | Flag::Arched) => {}
                    other => self.apply_unit(other, i),
                }
            }
        }
    }
    fn apply_unit(&mut self, m: Mod, i: usize) {
        let u = &mut self.units[i];
        let stairs = matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs);
        // "banisters on the left": which side the railing goes on.
        if let (Mod::Faces(f), true) = (&m, u.rail_just && stairs) {
            let (l, r) = (f.contains(&Face::Left), f.contains(&Face::Right));
            if l || r {
                u.rail_side = Some(if l && r { RailSide::Both } else if l { RailSide::Left } else { RailSide::Right });
                u.rail_just = false;
                return;
            }
        }
        // "a hinged flat hinged on the left".
        if let (Mod::Faces(f), Style::HingedFlat) = (&m, u.term.style) {
            if f.len() == 1 && matches!(f[0], Face::Left | Face::Right) {
                u.hinge = Some(if f[0] == Face::Left { HingeEdge::Left } else { HingeEdge::Right });
                return;
            }
        }
        match m {
            Mod::Count(n) => u.count = n,
            Mod::Sizes(s) => u.sizes.plain.extend(s),
            Mod::Dim(Dim::Overhang, x) => u.roof.get_or_insert_with(Default::default).sizes.labelled.push((Dim::Overhang, x)),
            Mod::Dim(d, x) => u.sizes.labelled.push((d, x)),
            Mod::Deg(x) => {
                u.deg = Some(x);
                if let Some(r) = u.roof.as_mut() {
                    r.pitch = Some(x);
                }
            }
            Mod::Mat(k) => u.look.mat = Some(k),
            Mod::Color(c) => u.look.color = Some(c),
            Mod::Shade(s) => u.look.shade = s,
            Mod::Roof(k) => u.roof.get_or_insert_with(Default::default).kind = Some(k),
            Mod::OpenFaces(f) => {
                u.open.extend(f);
                u.opening_sides = true;
            }
            Mod::Faces(f) if u.opening_sides => u.open.extend(f),
            Mod::Faces(f) if i > 0 => u.places.extend(f.into_iter().filter_map(|f| match f {
                Face::Front => Some(Place::Front),
                Face::Back => Some(Place::Back),
                Face::Left => Some(Place::Left),
                Face::Right => Some(Place::Right),
                Face::Top => Some(Place::OnTop),
                Face::Bottom => None,
            })),
            Mod::Place(p) if i > 0 => u.places.push(p),
            Mod::Flag(Flag::Hollow) => u.hollow = Some(true),
            Mod::Flag(Flag::Solid) => u.hollow = Some(false),
            Mod::Flag(Flag::Bevel) => u.bevel = true,
            Mod::Flag(Flag::NoRoof) => u.no_roof = true,
            Mod::Flag(Flag::Curved) => u.curved = true,
            Mod::Flag(Flag::Convex) => (u.curved, u.convex) = (true, true),
            Mod::Flag(Flag::Round) => u.round = true,
            Mod::Flag(Flag::Pleated) => u.pleated = true,
            Mod::Flag(Flag::Dense) => u.density = 1.6,
            Mod::Flag(Flag::Sparse) => u.density = 0.5,
            Mod::Flag(Flag::WideTop) => u.wide_top = true,
            Mod::Flag(Flag::Sheer) => u.sheer = true,
            Mod::Flag(Flag::Wainscot) => u.dado = true,
            Mod::Flag(Flag::TurnLeft) => (u.turn_left, u.curved) = (Some(true), true),
            Mod::Flag(Flag::TurnRight) => (u.turn_left, u.curved) = (Some(false), true),
            Mod::Flag(Flag::RailBoth) if stairs => (u.rail_side, u.rail) = (Some(RailSide::Both), true),
            Mod::Flag(Flag::TurnedRail) if stairs => (u.rail_style, u.rail) = (Some(RailStyle::Turned), true),
            Mod::Flag(Flag::ModernRail) if stairs => (u.rail_style, u.rail) = (Some(RailStyle::Modern), true),
            Mod::Flag(Flag::PipeRail) if stairs => (u.rail_style, u.rail) = (Some(RailStyle::Pipe), true),
            Mod::Flag(Flag::Outward) => u.swing_in = Some(false),
            Mod::Flag(Flag::Inward) => u.swing_in = Some(true),
            Mod::Flag(Flag::Ajar) => u.ajar = true,
            Mod::Flag(Flag::Inside) => u.paper_side = Some(PaperSide::Inside),
            Mod::Flag(Flag::Outside) => u.paper_side = Some(PaperSide::Outside),
            // A named paper wins over plain "wallpaper".
            Mod::Flag(Flag::Paper(p)) => {
                if p != Paper::None || u.paper.is_none() {
                    u.paper = Some(p);
                }
            }
            Mod::Flag(Flag::WindowBox) => u.window_boxes = true,
            Mod::Flag(Flag::Dressed) => u.dressed = true,
            Mod::Flag(Flag::MirrorX) => u.mirror[0] = true,
            Mod::Flag(Flag::MirrorY) => u.mirror[1] = true,
            Mod::Flag(Flag::MirrorZ) => u.mirror[2] = true,
            Mod::Flag(Flag::LidOpen) => u.lid = Some(38.0),
            Mod::Flag(Flag::LidHalf) => u.lid = Some(15.0),
            Mod::Flag(Flag::LidClosed) => u.lid = Some(0.0),
            Mod::Flag(Flag::NoBench) => u.no_bench = true,
            Mod::Flag(Flag::Cornice) => u.cornice = true,
            Mod::Flag(Flag::Small) => u.grow = u.grow.map(|x| x * 0.7),
            Mod::Flag(Flag::Large) => u.grow = u.grow.map(|x| x * 1.4),
            Mod::Flag(Flag::Tall) => u.grow[1] *= 1.3,
            Mod::Flag(Flag::Low) => u.grow[1] *= 0.7,
            Mod::Flag(Flag::Wide) => u.grow[0] *= 1.3,
            // "round arch" and "gothic arch" are said of the arch.
            Mod::Flag(Flag::Arched) if u.base == Base::Arch => u.style = Some(Style::Round),
            Mod::Style(s) => {
                if Style::of(u.base).contains(&s) {
                    u.style = Some(s);
                }
            }
            Mod::Faces(_) | Mod::Place(_) | Mod::X(_) | Mod::Flag(_) => {}
        }
    }
}
