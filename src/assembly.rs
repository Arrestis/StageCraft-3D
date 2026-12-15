// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! What a custom piece is made of: simple blocks, plus ready-made parts ("spiral staircase",
//! "chimney") that keep their own settings, so a saved piece can be opened and changed again.

use crate::model::*;
use crate::textobj;
use serde::{Deserialize, Serialize};
use stagecraft_objectgen as gen;

/// A ready-made part, standing somewhere in a custom piece.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub unit: gen::Unit,
    /// Across, up and towards the audience, from the middle of the piece.
    pub at: [f32; 3],
    /// Turn, in degrees.
    pub rot: f32,
}

/// A side of everything else, to put a part against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Front,
    Back,
    Top,
    Middle,
}

impl Side {
    pub const ALL: [(Side, &'static str); 6] = [(Side::Left, "Left"), (Side::Right, "Right"), (Side::Front, "In front"), (Side::Back, "Behind"), (Side::Top, "On top"), (Side::Middle, "Middle")];
}

impl Element {
    pub fn new(unit: gen::Unit) -> Element {
        let mut e = Element { unit, at: [0.0; 3], rot: 0.0 };
        e.fit();
        e
    }
    fn recipe(&self) -> gen::Recipe {
        gen::Recipe { prompt: String::new(), name: String::new(), units: vec![self.unit.clone()], spot: None, mirror: [false; 3] }
    }
    /// Keep its sizes buildable.
    pub fn fit(&mut self) {
        let mut r = self.recipe();
        r.fit();
        self.unit = r.units.remove(0);
    }
    /// The building blocks it's made of, where it stands.
    pub fn parts(&self) -> Vec<Part> {
        let (s, c) = self.rot.to_radians().sin_cos();
        gen::build(&self.recipe())
            .into_iter()
            .map(|mut b| {
                b.finish = b.finish.or(Some(self.unit.finish));
                let [x, y, z] = b.at;
                b.at = [x * c + z * s + self.at[0], y + self.at[1] + self.unit.hang, -x * s + z * c + self.at[2]];
                b.rot += self.rot;
                textobj::part(&b)
            })
            .collect()
    }
    /// Put it against one side of `others` (or in the middle of them).
    pub fn put(&mut self, side: Side, others: ([f32; 3], [f32; 3])) {
        let (lo, hi) = others;
        self.at = [0.0; 3];
        let (a, b) = parts_bounds(&self.parts());
        let mid = |i: usize| (lo[i] + hi[i]) * 0.5 - (a[i] + b[i]) * 0.5;
        self.at = [mid(0), 0.0, mid(2)];
        match side {
            Side::Left => self.at[0] = lo[0] - b[0],
            Side::Right => self.at[0] = hi[0] - a[0],
            Side::Front => self.at[2] = hi[2] - a[2],
            Side::Back => self.at[2] = lo[2] - b[2],
            Side::Top => self.at[1] = hi[1],
            Side::Middle => {}
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Assembly {
    /// Simple blocks.
    pub loose: Vec<Part>,
    pub elements: Vec<Element>,
}

impl Assembly {
    /// What an object in the library is made of.
    pub fn of(it: &LibItem) -> Assembly {
        match &it.assembly {
            Some(a) => a.clone(),
            None => Assembly { loose: it.parts.clone(), elements: Vec::new() },
        }
    }
    pub fn is_empty(&self) -> bool {
        self.loose.is_empty() && self.elements.is_empty()
    }
    /// All of it as building blocks.
    pub fn parts(&self) -> Vec<Part> {
        self.loose.iter().cloned().chain(self.elements.iter().flat_map(|e| e.parts())).collect()
    }
    /// How far everything but one part reaches (None if there's nothing else).
    pub fn others(&self, but: Option<usize>) -> Option<([f32; 3], [f32; 3])> {
        let parts: Vec<Part> = self.loose.iter().cloned().chain(self.elements.iter().enumerate().filter(|(i, _)| Some(*i) != but).flat_map(|(_, e)| e.parts())).collect();
        (!parts.is_empty()).then(|| parts_bounds(&parts))
    }
    /// Add a part next to what's there: roofs and chimneys on top, anything else to the right.
    pub fn add(&mut self, unit: gen::Unit) {
        let mut e = Element::new(unit);
        if let Some(b) = self.others(None) {
            let top = e.unit.usual_place(gen::Base::Box) == gen::Place::OnTop;
            e.put(if top { Side::Top } else { Side::Right }, b);
        }
        self.elements.push(e);
    }
    /// Store it on an object, with the blocks it makes.
    pub fn store(&self, it: &mut LibItem) {
        it.parts = self.parts();
        it.assembly = (!self.elements.is_empty()).then(|| self.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stagecraft_objectgen::lexicon::find;

    fn unit(w: &str) -> gen::Unit {
        gen::Unit::of_term(find(w).unwrap_or_else(|| panic!("no {w}")))
    }

    #[test]
    fn parts_go_side_by_side_and_on_top() {
        let mut a = Assembly::default();
        a.add(unit("castle tower"));
        a.add(unit("spiral staircase"));
        let (t, s) = (parts_bounds(&a.elements[0].parts()), parts_bounds(&a.elements[1].parts()));
        assert!((s.0[0] - t.1[0]).abs() < 0.01, "the stairs touch the tower: {} and {}", s.0[0], t.1[0]);
        a.add(unit("spire"));
        let top = parts_bounds(&a.elements[2].parts());
        assert!((top.0[1] - t.1[1].max(s.1[1])).abs() < 0.01, "the spire is on top");
        a.elements[1].rot = 90.0;
        let o = a.others(Some(1)).unwrap();
        a.elements[1].put(Side::Left, o);
        assert!((parts_bounds(&a.elements[1].parts()).1[0] - o.0[0]).abs() < 0.01);
    }

    #[test]
    fn a_saved_piece_can_be_opened_and_changed() {
        let mut it = LibItem { name: "Keep".into(), category: "Custom".into(), material: Material::Stone, color: [1, 2, 3], parts: vec![], template: None, recipe: None, assembly: None, structure: None, roof: None, practical: None, mirror: [false; 3] };
        let mut a = Assembly::default();
        a.add(unit("castle tower"));
        a.store(&mut it);
        let back: LibItem = serde_json::from_str(&serde_json::to_string(&it).unwrap()).unwrap();
        assert_eq!(Assembly::of(&back), a);
        let mut b = Assembly::of(&back);
        b.elements[0].unit.h *= 2.0;
        let (h0, h1) = (parts_bounds(&it.parts).1[1], parts_bounds(&b.parts()).1[1]);
        assert!(h1 > h0 * 1.8, "{h0} then {h1}");
        // Pieces from before there were ready-made parts are all loose blocks.
        let mut v = serde_json::to_value(&it).unwrap();
        v.as_object_mut().unwrap().remove("assembly");
        let old: LibItem = serde_json::from_value(v).unwrap();
        assert!(Assembly::of(&old).elements.is_empty() && !Assembly::of(&old).loose.is_empty());
    }
}
