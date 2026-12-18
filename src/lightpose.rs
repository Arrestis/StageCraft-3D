// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Moving lights on cues: a lighting cue remembers where each mover and follow spot points,
//! and its beam, edge, gobo, iris and effect, and glides there with the fade. The saved scene
//! never changes.

use crate::app::App;
use crate::model::*;
use stagecraft_showcontrol::model::{Curve, LightLevel, LightPose};

/// Lights that can move by themselves (or with an operator).
pub fn moves(k: LightKind) -> bool {
    matches!(k, LightKind::MovingSpot | LightKind::MovingBeam | LightKind::FollowSpot)
}

/// Lights whose cue remembers more than a level: movers and follow spots, and anything with
/// barn doors on (the doors' turn and trim go in the cue).
pub fn posed(l: &Light) -> bool {
    moves(l.kind) || l.barn_on().is_some()
}

pub fn of(l: &Light) -> LightPose {
    LightPose {
        target: l.target,
        beam: l.beam_deg,
        edge: l.edge_now(),
        gobo: l.gobo,
        iris: Iris::ALL.iter().position(|x| x.0 == l.iris).unwrap_or(0) as u8,
        track: l.track,
        fx: LightFx::ALL.iter().position(|x| *x == l.fx).unwrap_or(0) as u8,
        prism: l.prism,
        barn: l.barn_on().map(|b| [b.rot, b.doors[0], b.doors[1], b.doors[2], b.doors[3]]),
    }
}
pub fn set(l: &mut Light, p: &LightPose) {
    (l.target, l.beam_deg, l.edge, l.gobo, l.track, l.prism) = (p.target, p.beam, p.edge, p.gobo, p.track, p.prism);
    l.iris = Iris::ALL.get(p.iris as usize).map(|x| x.0).unwrap_or(Iris::Open);
    l.fx = LightFx::ALL.get(p.fx as usize).copied().unwrap_or(LightFx::None);
    if let (Some(b), Some(n)) = (l.barn.as_mut(), p.barn) {
        b.rot = n[0];
        b.doors = [n[1], n[2], n[3], n[4]];
    }
}
fn mix(a: &LightPose, b: &LightPose, x: f32) -> LightPose {
    let m = |p: f32, q: f32| p + (q - p) * x;
    // Gobos, irises and effects change at the start; everything else glides.
    // Barn doors glide too.
    let barn = match (a.barn, b.barn) {
        (Some(p), Some(q)) => Some([0, 1, 2, 3, 4].map(|i| m(p[i], q[i]))),
        (_, q) => q,
    };
    LightPose { target: [0, 1, 2].map(|i| m(a.target[i], b.target[i])), beam: m(a.beam, b.beam), edge: m(a.edge, b.edge), barn, ..b.clone() }
}

/// Where the show has the movers.
#[derive(Clone, Debug, Default)]
pub struct PoseRun {
    /// Each light held somewhere by a cue.
    pub held: Vec<Option<LightPose>>,
    /// The scene's own, when the show took hold.
    saved: Vec<LightPose>,
    fade: Option<PoseFade>,
}

#[derive(Clone, Debug)]
struct PoseFade {
    from: Vec<LightPose>,
    to: Vec<Option<LightPose>>,
    t: f32,
    dur: f32,
    inst: u64,
    paused: bool,
}

impl PoseRun {
    pub fn new(lights: &[Light]) -> PoseRun {
        PoseRun { held: vec![None; lights.len()], saved: lights.iter().map(of).collect(), fade: None }
    }
    pub fn now(&self, i: usize) -> Option<LightPose> {
        self.held.get(i).cloned().flatten()
    }
    /// Head for a look. `t` = seconds into it.
    pub fn go(&mut self, lights: &[Light], look: &[LightLevel], t: f32, dur: f32, inst: u64) {
        let to: Vec<Option<LightPose>> = lights.iter().map(|l| look.iter().find(|x| x.name == l.name).and_then(|x| x.pose.clone())).collect();
        if to.iter().all(|p| p.is_none()) {
            return;
        }
        // Movers this look doesn't mention carry on to where they were going.
        if let Some(f) = self.fade.take() {
            for (i, p) in f.to.into_iter().enumerate() {
                if to.get(i).map(|x| x.is_none()).unwrap_or(false) && p.is_some() {
                    self.held[i] = p;
                }
            }
        }
        let from = (0..lights.len()).map(|i| self.now(i).unwrap_or_else(|| of(&lights[i]))).collect();
        self.fade = Some(PoseFade { from, to, t, dur, inst, paused: false });
        self.tick(0.0);
    }
    pub fn tick(&mut self, dt: f32) {
        let Some(f) = self.fade.as_mut().filter(|f| !f.paused) else { return };
        f.t += dt;
        if f.t < 0.0 {
            return;
        }
        let x = if f.dur <= 1e-3 { 1.0 } else { Curve::SCurve.shape((f.t / f.dur).min(1.0)) };
        for (i, to) in f.to.iter().enumerate() {
            if let (Some(to), Some(h)) = (to, self.held.get_mut(i)) {
                *h = Some(mix(&f.from[i], to, x));
            }
        }
        if f.t >= f.dur {
            self.fade = None;
        }
    }
    pub fn pause(&mut self, inst: u64, p: bool) {
        if let Some(f) = self.fade.as_mut().filter(|f| f.inst == inst) {
            f.paused = p;
        }
    }
    /// Stop where it is.
    pub fn stop(&mut self, inst: Option<u64>) {
        if self.fade.as_ref().map(|f| inst.map(|i| i == f.inst).unwrap_or(true)).unwrap_or(false) {
            self.fade = None;
        }
    }
    pub fn moving(&self) -> bool {
        self.fade.is_some()
    }
    /// Let go of lights changed by hand. Returns false if the rig itself changed.
    pub fn check(&mut self, lights: &[Light]) -> bool {
        if lights.len() != self.saved.len() {
            return false;
        }
        for (i, l) in lights.iter().enumerate() {
            let p = of(l);
            if p != self.saved[i] {
                self.saved[i] = p;
                self.held[i] = None;
                if let Some(f) = &mut self.fade {
                    f.to[i] = None;
                }
            }
        }
        true
    }
}

impl App {
    pub fn poses_go(&mut self, look: &[LightLevel], t: f32, dur: f32, inst: u64) {
        let lights = &self.project.scenes[self.project.current.min(self.project.scenes.len() - 1)].state.lights;
        if !self.show_rt.poses.check(lights) {
            self.show_rt.poses = PoseRun::new(lights);
        }
        self.show_rt.poses.go(lights, look, t, dur, inst);
    }
    pub fn poses_frame(&mut self, ctx: &egui::Context, dt: f32) {
        if self.show_rt.poses.held.is_empty() {
            return;
        }
        let lights = &self.project.scenes[self.project.current.min(self.project.scenes.len() - 1)].state.lights;
        if !self.show_rt.poses.check(lights) {
            self.show_rt.poses = PoseRun::default();
        }
        self.show_rt.poses.tick(dt);
        if self.show_rt.poses.moving() {
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movers_glide_to_where_a_cue_points_them() {
        let l = Light { name: "Mover".into(), kind: LightKind::MovingSpot, target: [0.0, 0.0, -2.0], beam_deg: 20.0, ..Default::default() };
        let lights = vec![l.clone(), Light { name: "Wash".into(), ..Default::default() }];
        let mut to = of(&l);
        (to.target, to.beam, to.gobo) = ([4.0, 1.0, -6.0], 10.0, 8);
        let look = vec![LightLevel { name: "Mover".into(), intensity: 1.0, color: [1.0; 3], pose: Some(to.clone()) }];
        let mut r = PoseRun::new(&lights);
        r.go(&lights, &look, 0.0, 2.0, 5);
        r.tick(1.0);
        let h = r.now(0).unwrap();
        assert!((h.target[0] - 2.0).abs() < 0.01 && h.gobo == 8, "{h:?}");
        assert!(r.now(1).is_none());
        r.pause(5, true);
        r.tick(5.0);
        assert!((r.now(0).unwrap().target[0] - 2.0).abs() < 0.01, "paused");
        r.pause(5, false);
        r.tick(5.0);
        assert_eq!(r.now(0), Some(to));
        // Moved by hand: the show lets go.
        let mut l2 = lights.clone();
        l2[0].target[0] = 9.0;
        assert!(r.check(&l2) && r.now(0).is_none());
    }
}
