// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! What has been understood so far while a description is read: parts, doors and roofs, and
//! the describing words that belong to each.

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
        let keeps_kind = matches!(usual.kind, FinishKind::Timber | FinishKind::Wood | FinishKind::Curtain);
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
    pub look: Look,
}

impl DOpen {
    pub fn new(kind: OpeningKind) -> DOpen {
        DOpen { kind, count: 1, sizes: Sizes::default(), faces: Vec::new(), x: None, double: false, arched: false, frame: None, ajar: false, look: Look::default() }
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
    /// "open front and back": later bare sides are left out too.
    opening_sides: bool,
}

impl DUnit {
    pub fn new(base: Base, label: &str) -> DUnit {
        DUnit {
            base,
            label: label.into(),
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
            opening_sides: false,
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
    /// What describing words belong to now.
    pub cur: Target,
    /// Describing words waiting for their noun.
    pub pend: Vec<Mod>,
}

impl Draft {
    pub fn new() -> Draft {
        Draft { units: Vec::new(), cur: Target::None, pend: Vec::new() }
    }
    pub fn start(&mut self, base: Base, label: &str) {
        self.units.push(DUnit::new(base, label));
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
        if self.units.is_empty() {
            self.units.push(DUnit::new(Base::Wall, "Flat"));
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
                    Mod::Flag(Flag::Arched) => o.arched = true,
                    Mod::Flag(Flag::Frame) => o.frame = Some(true),
                    Mod::Flag(Flag::NoFrame) => o.frame = Some(false),
                    Mod::Flag(Flag::Ajar) => o.ajar = true,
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
                    Mod::Faces(_) | Mod::Place(_) | Mod::X(_) | Mod::Count(_) => {}
                    other => self.apply_unit(other, i),
                }
            }
        }
    }
    fn apply_unit(&mut self, m: Mod, i: usize) {
        let u = &mut self.units[i];
        match m {
            Mod::Count(n) => u.count = n,
            Mod::Sizes(s) => u.sizes.plain.extend(s),
            Mod::Dim(Dim::Overhang, x) => u.roof.get_or_insert_with(Default::default).sizes.labelled.push((Dim::Overhang, x)),
            Mod::Dim(d, x) => u.sizes.labelled.push((d, x)),
            Mod::Deg(x) => {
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
            Mod::Faces(_) | Mod::Place(_) | Mod::X(_) | Mod::Flag(_) => {}
        }
    }
}
