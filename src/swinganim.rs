// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Doors, hinged flats, lids and gates swing smoothly to where they are set (by Open / Close,
//! an angle slider, or a change of scene) instead of jumping there. The saved angle changes at
//! once; only the picture follows it round.

use crate::app::App;
use crate::model::Project;
use std::collections::HashMap;

/// Degrees a second.
const SPEED: f32 = 140.0;

/// The angle each hinged part is drawn at, by piece id and part number.
#[derive(Default)]
pub struct Swings {
    shown: HashMap<(u32, usize), f32>,
    moving: bool,
}

impl App {
    /// Move every drawn hinge a step towards its set angle. True while anything is moving.
    pub fn step_swings(&mut self, dt: f32) -> bool {
        let cur = self.project.current.min(self.project.scenes.len().saturating_sub(1));
        let Some(scene) = self.project.scenes.get(cur) else { return false };
        let mut seen: HashMap<(u32, usize), f32> = HashMap::new();
        let mut moving = false;
        let animate = self.animate;
        for p in &scene.state.pieces {
            for (i, q) in p.parts.iter().enumerate() {
                let Some(h) = &q.hinge else { continue };
                let key = (p.id, i);
                let goal = h.open_deg;
                // Something new (or just rebuilt) starts where it is.
                let mut a = self.swings.shown.get(&key).copied().unwrap_or(goal);
                let d = goal - a;
                if !animate || d.abs() < 0.05 {
                    a = goal;
                } else {
                    a += d.clamp(-SPEED * dt, SPEED * dt);
                    moving = true;
                }
                seen.insert(key, a);
            }
        }
        self.swings.shown = seen;
        self.swings.moving = moving;
        moving
    }

    /// Is anything drawn somewhere other than where it is set?
    pub fn swings_moving(&self) -> bool {
        self.swings.moving
    }

    /// Draw hinges at their in-between angles.
    pub fn apply_swings(&self, p: &mut Project) {
        let cur = p.current.min(p.scenes.len().saturating_sub(1));
        if let Some(scene) = p.scenes.get_mut(cur) {
            for piece in scene.state.pieces.iter_mut() {
                for (i, q) in piece.parts.iter_mut().enumerate() {
                    if let (Some(h), Some(a)) = (q.hinge.as_mut(), self.swings.shown.get(&(piece.id, i))) {
                        h.open_deg = *a;
                    }
                }
            }
        }
    }
}
