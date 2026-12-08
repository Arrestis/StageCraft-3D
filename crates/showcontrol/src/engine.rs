// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The deterministic cue state machine.
//!
//! Every time a cue fires, the engine makes an [`Instance`] that moves through
//!
//! ```text
//!  idle ─load─▶ loaded ─GO─▶ pre_wait ─▶ running ─▶ completed
//!                  └──GO (no wait)──────▶   │  ▲
//!                                           ▼  │ resume
//!                     pause ◀───────────── paused
//!  running / pre_wait ─stop─▶ tailing_out ─▶ completed
//!  anything live ─panic─▶ panicked (fade over the panic time) ─▶ completed
//! ```
//!
//! Time only moves when the host calls [`Engine::tick`], so the same commands and ticks
//! always give the same result (that's what the tests rely on). The engine never plays
//! anything itself: it emits [`Effect`]s for the host (start a sound, glide the lights,
//! send OSC…) and [`Event`]s for the screen and `/listen` clients.
//!
//! ## Timing rules
//! - `preWait` runs first; then the action starts and `run_t` counts from 0.
//! - `auto_continue`: the next cue starts when `run_t` reaches `postWait` (post-wait starts
//!   together with the duration).
//! - `auto_follow`: the next cue starts when the action completes.
//! - A **broken** cue (flagged by the host: missing file, missing target…) or a **disarmed**
//!   cue does not act, but keeps its timing (its `duration`) so chains carry on. A disarmed
//!   cue with `skipIfDisarmed` is skipped outright: the chain / GO goes straight past it.
//! - GO with double-GO protection ignores a second GO within the protection time.
//! - Preview runs a cue on its own: no pre-wait, no chain, the playhead stays put.
//!   Audition is a preview whose sound goes to the audition output and whose other actions
//!   are only timed (the live stage is not touched).
//! - Panic fades everything over the panic time; a second Panic during that fade hard-stops.

use crate::model::*;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CueState {
    Idle,
    Loaded,
    PreWait,
    Running,
    Paused,
    TailingOut,
    Panicked,
    Completed,
}

impl CueState {
    pub fn label(self) -> &'static str {
        match self {
            CueState::Idle => "idle",
            CueState::Loaded => "loaded",
            CueState::PreWait => "pre-wait",
            CueState::Running => "running",
            CueState::Paused => "paused",
            CueState::TailingOut => "tailing out",
            CueState::Panicked => "panicked",
            CueState::Completed => "completed",
        }
    }
    fn live(self) -> bool {
        !matches!(self, CueState::Idle | CueState::Completed)
    }
}

/// Problems and switches the host reports for a cue (combined with the cue's own `armed`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Flags {
    /// Can't run: the reason (missing file, missing target…).
    pub broken: Option<String>,
    /// Will run, but something looks wrong.
    pub warning: Option<String>,
    pub disarmed: bool,
    /// Its kind of output is switched off in Override Controls.
    pub overridden: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// GO on a cue list: fire the cue at its playhead and move the playhead on.
    Go { list: usize },
    /// Put the playhead on a cue, then GO.
    GoFrom(CueId),
    /// Fire a cue (its own chain follows) without moving the playhead.
    Trigger(CueId),
    /// Run a cue on its own: no pre-wait, no chain, playhead stays.
    Preview(CueId),
    /// Preview with sound to the audition output and no effect on the live stage.
    Audition(CueId),
    /// Pause one cue, or everything.
    Pause(Option<CueId>),
    Resume(Option<CueId>),
    /// Stop with the workspace's stop fade.
    Stop(Option<CueId>),
    HardStop(Option<CueId>),
    Panic,
    /// Hard stop everything, playheads back to the top, statuses cleared.
    Reset,
    SetPlayhead { list: usize, cue: Option<CueId> },
    /// Load a cue to a time: the next GO on it starts there.
    LoadToTime { cue: CueId, time: f32 },
    /// Let a looping sound play out.
    Devamp(CueId),
}

/// What the host must do.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Start the action of a cue (sound, stage, lighting, network) `offset` seconds in.
    Start { inst: u64, cue: CueId, offset: f32, audition: bool },
    /// Fade a running action out over `fade` seconds and stop it.
    Stop { inst: u64, cue: CueId, fade: f32 },
    HardStop { inst: u64, cue: CueId },
    /// Fade out only the sound of a linked sound + lighting cue (its lighting carries on);
    /// the host reports `action_finished` when the sound has gone.
    StopSound { inst: u64, cue: CueId, fade: f32 },
    Pause { inst: u64, cue: CueId },
    Resume { inst: u64, cue: CueId },
    Devamp { inst: u64, cue: CueId },
    /// Ramp the sound of a cue (or all sound) to a level / speed.
    FadeAudio { target: Option<CueId>, volume_db: f32, rate: Option<f32>, secs: f32, curve: Curve },
    Arm { target: CueId, arm: bool },
}

/// What happened (for the screen and `/listen` clients).
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Started { cue: CueId },
    Completed { cue: CueId },
    Stopped { cue: CueId },
    Skipped { cue: CueId, reason: String },
    Playhead { list: usize, cue: Option<CueId> },
    DoubleGoBlocked,
    /// GO stopped sounds set to *Stop on next GO*; `fired` = the next cue fired too
    /// (false in the two-press Spacebar mode: the next GO fires it).
    SoundStoppedForGo { cues: Vec<CueId>, fired: bool },
    Panic,
    Reset,
    Warning(String),
}

#[derive(Clone, Debug)]
struct GroupRun {
    order: Vec<usize>,
    pos: usize,
    current: Option<u64>,
    spawned: bool,
    xfaded: bool,
    finished: bool,
}

/// One firing of a cue.
#[derive(Clone, Debug)]
pub struct Instance {
    pub id: u64,
    pub cue: CueId,
    pub state: CueState,
    prev: CueState,
    /// Seconds since it was triggered (including pre-wait), not counting pauses.
    pub elapsed: f64,
    /// Seconds since its action started.
    pub run_t: f64,
    pub pre_wait: f64,
    /// Action length (None = until the host says it finished, e.g. a sound or a loop).
    pub length: Option<f64>,
    pub preview: bool,
    pub audition: bool,
    /// Whether the action really runs (false when broken, disarmed, or not audible in audition).
    pub acting: bool,
    /// Whether the host carries out its action (sound, stage, lighting, network).
    pub host: bool,
    pub parent: Option<u64>,
    chain: bool,
    followed: bool,
    host_done: bool,
    tail: f64,
    tail_dur: f64,
    offset: f64,
    group: Option<GroupRun>,
    /// The action is not done before this many seconds (a linked cue's lighting fade).
    min_len: f64,
    /// A linked cue's sound was stopped by GO (its lighting carries on).
    pub sound_stopped: bool,
}

impl Instance {
    /// 0..1 through its current phase.
    pub fn progress(&self) -> f32 {
        match self.state {
            CueState::PreWait => (self.elapsed / self.pre_wait.max(1e-6)) as f32,
            CueState::TailingOut | CueState::Panicked => (self.tail / self.tail_dur.max(1e-6)) as f32,
            _ => match self.length {
                Some(l) if l > 0.0 => (self.run_t / l) as f32,
                Some(_) => 1.0,
                None => 0.0,
            },
        }
        .clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Default)]
struct Opts {
    preview: bool,
    audition: bool,
    chain: bool,
    parent: Option<u64>,
}

pub struct Engine {
    pub instances: Vec<Instance>,
    /// One playhead per cue list (None = past the end).
    pub playheads: Vec<Option<CueId>>,
    pub completed: HashSet<CueId>,
    pub flags: HashMap<CueId, Flags>,
    pub clock: f64,
    next_inst: u64,
    last_go: Option<f64>,
    panic_until: Option<f64>,
    effects: Vec<Effect>,
    events: Vec<Event>,
    rng: u64,
    bags: HashMap<CueId, Vec<usize>>,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::with_seed(0)
    }
}

impl Engine {
    pub fn with_seed(seed: u64) -> Self {
        Engine {
            instances: Vec::new(),
            playheads: Vec::new(),
            completed: HashSet::new(),
            flags: HashMap::new(),
            clock: 0.0,
            next_inst: 0,
            last_go: None,
            panic_until: None,
            effects: Vec::new(),
            events: Vec::new(),
            rng: seed ^ 0x9E37_79B9_7F4A_7C15,
            bags: HashMap::new(),
        }
    }

    // ------------------------------------------------------------------ host interface

    pub fn drain_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }
    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    /// The sound for this instance is this long (seconds of action).
    pub fn set_length(&mut self, inst: u64, secs: f32) {
        if let Some(i) = self.idx(inst) {
            self.instances[i].length = Some(secs.max(0.0) as f64);
        }
    }
    /// The host's action for this instance has ended (sound played out).
    pub fn action_finished(&mut self, inst: u64) {
        if let Some(i) = self.idx(inst) {
            self.instances[i].host_done = true;
        }
    }
    pub fn set_flags(&mut self, cue: CueId, f: Flags) {
        if f == Flags::default() {
            self.flags.remove(&cue);
        } else {
            self.flags.insert(cue, f);
        }
    }
    pub fn is_running(&self) -> bool {
        self.instances.iter().any(|i| i.state.live() && i.state != CueState::Loaded)
    }
    pub fn instance(&self, inst: u64) -> Option<&Instance> {
        self.instances.iter().find(|i| i.id == inst)
    }
    /// What the cue list shows for a cue: its most important state and progress.
    pub fn status(&self, cue: CueId) -> (CueState, f32) {
        let rank = |s: CueState| match s {
            CueState::Running => 7,
            CueState::TailingOut => 6,
            CueState::Panicked => 5,
            CueState::PreWait => 4,
            CueState::Paused => 3,
            CueState::Loaded => 2,
            _ => 0,
        };
        if let Some(i) = self.instances.iter().filter(|i| i.cue == cue && i.state.live()).max_by_key(|i| rank(i.state)) {
            return (i.state, i.progress());
        }
        if self.completed.contains(&cue) {
            (CueState::Completed, 1.0)
        } else {
            (CueState::Idle, 0.0)
        }
    }
    /// Live instances (for the Active Cues list).
    pub fn active(&self) -> Vec<&Instance> {
        self.instances.iter().filter(|i| i.state.live() && i.state != CueState::Loaded).collect()
    }
    pub fn playhead(&self, list: usize) -> Option<CueId> {
        self.playheads.get(list).copied().flatten()
    }

    /// Give every cue list a playhead (first cue) and drop playheads on cues that are gone.
    pub fn sync(&mut self, ws: &Workspace) {
        let old = self.playheads.len();
        self.playheads.resize(ws.lists.len(), None);
        for (i, l) in ws.lists.iter().enumerate() {
            if i >= old {
                self.playheads[i] = l.cues.first().map(|c| c.id);
                continue;
            }
            let ok = self.playheads[i].map(|c| ws.find(c).is_some()).unwrap_or(false);
            if !ok && self.playheads[i].is_some() {
                self.playheads[i] = l.cues.first().map(|c| c.id);
            }
        }
    }
    /// Playheads to the top of every list (a new show).
    pub fn rewind(&mut self, ws: &Workspace) {
        self.playheads = ws.lists.iter().map(|l| l.cues.first().map(|c| c.id)).collect();
    }

    fn idx(&self, inst: u64) -> Option<usize> {
        self.instances.iter().position(|i| i.id == inst)
    }

    fn rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn shuffle(&mut self, v: &mut [usize]) {
        for i in (1..v.len()).rev() {
            let j = (self.rand() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }

    // ------------------------------------------------------------------ commands

    pub fn command(&mut self, ws: &Workspace, cmd: Command) {
        if self.playheads.len() != ws.lists.len() {
            self.sync(ws);
        }
        match cmd {
            Command::Go { list } => {
                if let (Some(t), p) = (self.last_go, ws.settings.double_go_protection) {
                    if p > 0.0 && self.clock - t < p as f64 {
                        self.events.push(Event::DoubleGoBlocked);
                        return;
                    }
                }
                self.last_go = Some(self.clock);
                if !self.stop_sounds_for_go(ws) {
                    return;
                }
                match self.playhead(list) {
                    Some(id) => self.go_cue(ws, id, list),
                    None => self.events.push(Event::Warning("End of the cue list".into())),
                }
            }
            Command::GoFrom(id) => {
                let list = match ws.locate(id).map(|l| l.container) {
                    Some(Container::List(i)) => i,
                    _ => {
                        self.trigger(ws, id, Opts { chain: true, ..Default::default() });
                        return;
                    }
                };
                self.last_go = Some(self.clock);
                if self.stop_sounds_for_go(ws) {
                    self.go_cue(ws, id, list);
                }
            }
            Command::Trigger(id) => {
                self.trigger(ws, id, Opts { chain: true, ..Default::default() });
            }
            Command::Preview(id) => {
                self.trigger(ws, id, Opts { preview: true, ..Default::default() });
            }
            Command::Audition(id) => {
                self.trigger(ws, id, Opts { preview: true, audition: true, ..Default::default() });
            }
            Command::Pause(c) => self.pause(c, true),
            Command::Resume(c) => self.pause(c, false),
            Command::Stop(c) => {
                let fade = ws.settings.stop_fade;
                for id in self.instance_ids(c) {
                    self.stop_inst(ws, id, fade, CueState::TailingOut);
                }
            }
            Command::HardStop(c) => {
                for id in self.instance_ids(c) {
                    self.stop_inst(ws, id, 0.0, CueState::TailingOut);
                }
            }
            Command::Panic => {
                if self.panic_until.map(|t| self.clock < t).unwrap_or(false) {
                    for id in self.instance_ids(None) {
                        self.stop_inst(ws, id, 0.0, CueState::Panicked);
                    }
                    self.panic_until = None;
                } else {
                    let d = ws.settings.panic_duration.max(0.0);
                    for id in self.instance_ids(None) {
                        self.stop_inst(ws, id, d, CueState::Panicked);
                    }
                    self.panic_until = Some(self.clock + d as f64);
                }
                self.events.push(Event::Panic);
                self.cleanup();
            }
            Command::Reset => {
                for id in self.instance_ids(None) {
                    self.stop_inst(ws, id, 0.0, CueState::TailingOut);
                }
                self.instances.clear();
                self.completed.clear();
                self.bags.clear();
                self.last_go = None;
                self.panic_until = None;
                self.rewind(ws);
                self.events.push(Event::Reset);
                for (i, p) in self.playheads.clone().into_iter().enumerate() {
                    self.events.push(Event::Playhead { list: i, cue: p });
                }
            }
            Command::SetPlayhead { list, cue } => {
                if list < self.playheads.len() {
                    self.playheads[list] = cue;
                    self.events.push(Event::Playhead { list, cue });
                }
            }
            Command::LoadToTime { cue, time } => {
                let ids: Vec<u64> = self.instances.iter().filter(|i| i.cue == cue).map(|i| i.id).collect();
                for id in ids {
                    self.stop_inst(ws, id, 0.0, CueState::TailingOut);
                }
                self.cleanup();
                let Some(c) = ws.find(cue) else { return };
                self.next_inst += 1;
                let id = self.next_inst;
                self.instances.push(Instance {
                    id,
                    cue,
                    state: CueState::Loaded,
                    prev: CueState::Loaded,
                    elapsed: 0.0,
                    run_t: 0.0,
                    pre_wait: c.pre_wait as f64,
                    length: None,
                    preview: false,
                    audition: false,
                    acting: false,
                    host: false,
                    parent: None,
                    chain: true,
                    followed: false,
                    host_done: false,
                    tail: 0.0,
                    tail_dur: 0.0,
                    offset: time.max(0.0) as f64,
                    group: None,
                    min_len: 0.0,
                    sound_stopped: false,
                });
                if let Some(Loc { container: Container::List(l), parent: None, .. }) = ws.locate(cue) {
                    self.playheads[l] = Some(cue);
                    self.events.push(Event::Playhead { list: l, cue: Some(cue) });
                }
            }
            Command::Devamp(c) => {
                for i in self.instances.iter().filter(|i| i.cue == c && i.host) {
                    self.effects.push(Effect::Devamp { inst: i.id, cue: c });
                }
            }
        }
    }

    /// Sounds playing now that GO will stop (cues set to *Stop on next GO*).
    pub fn stop_on_go(&self, ws: &Workspace) -> Vec<CueId> {
        let mut v: Vec<CueId> = self.go_stoppable(ws).into_iter().map(|(_, c)| c).collect();
        v.dedup();
        v
    }

    fn go_stoppable(&self, ws: &Workspace) -> Vec<(u64, CueId)> {
        self.instances
            .iter()
            .filter(|i| !i.preview && !i.sound_stopped && matches!(i.state, CueState::PreWait | CueState::Running | CueState::Paused))
            .filter(|i| ws.find(i.cue).map(|c| !c.keep_audio_playing && c.action.audio().is_some()).unwrap_or(false))
            .map(|i| (i.id, i.cue))
            .collect()
    }

    /// GO's sound policy: stop (fade out) sounds set to *Stop on next GO*. Returns whether
    /// GO should go on to fire the next cue (false in the two-press Spacebar mode when
    /// something was stopped).
    fn stop_sounds_for_go(&mut self, ws: &Workspace) -> bool {
        let hits = self.go_stoppable(ws);
        if hits.is_empty() {
            return true;
        }
        let mut cues = Vec::new();
        for (inst, cue) in hits {
            let Some(c) = ws.find(cue) else { continue };
            let fade = c.stop_fade_duration.max(0.0);
            let Some(i) = self.idx(inst) else { continue };
            let linked_running = c.action.is_linked() && self.instances[i].state != CueState::PreWait;
            if linked_running {
                // Only the sound goes; the lights finish their fade.
                self.instances[i].sound_stopped = true;
                if self.instances[i].host {
                    self.effects.push(Effect::StopSound { inst, cue, fade });
                } else {
                    self.instances[i].host_done = true;
                }
            } else {
                self.stop_inst(ws, inst, fade, CueState::TailingOut);
            }
            if !cues.contains(&cue) {
                cues.push(cue);
            }
        }
        let fire = ws.settings.spacebar == SpacebarMode::StopAndGo;
        self.events.push(Event::SoundStoppedForGo { cues, fired: fire });
        fire
    }

    fn instance_ids(&self, cue: Option<CueId>) -> Vec<u64> {
        self.instances.iter().filter(|i| i.state.live() && cue.map(|c| i.cue == c).unwrap_or(true)).map(|i| i.id).collect()
    }

    fn pause(&mut self, cue: Option<CueId>, on: bool) {
        let mut ids = self.instance_ids(cue);
        // Pausing a group pauses its children too.
        let mut k = 0;
        while k < ids.len() {
            let p = ids[k];
            for i in self.instances.iter().filter(|i| i.parent == Some(p)) {
                if !ids.contains(&i.id) {
                    ids.push(i.id);
                }
            }
            k += 1;
        }
        for id in ids {
            let Some(i) = self.idx(id) else { continue };
            let x = &mut self.instances[i];
            if on && x.state != CueState::Paused && x.state != CueState::Loaded {
                x.prev = x.state;
                x.state = CueState::Paused;
                if x.host && matches!(x.prev, CueState::Running | CueState::TailingOut | CueState::Panicked) {
                    self.effects.push(Effect::Pause { inst: id, cue: x.cue });
                }
            } else if !on && x.state == CueState::Paused {
                x.state = x.prev;
                if x.host && matches!(x.state, CueState::Running | CueState::TailingOut | CueState::Panicked) {
                    self.effects.push(Effect::Resume { inst: id, cue: x.cue });
                }
            }
        }
    }

    /// The cue the playhead should move to after GO on `id`: past every cue the chain fires.
    fn next_after_chain(&self, ws: &Workspace, id: CueId) -> Option<CueId> {
        let mut cur = id;
        loop {
            let c = ws.find(cur)?;
            match ws.next_sibling(cur) {
                Some(n) if c.continue_mode == ContinueMode::DoNotContinue => return Some(n),
                Some(n) => cur = n,
                None => {
                    // Off the end of an entered group: carry on after the group.
                    let parent = ws.locate(cur)?.parent?;
                    return ws.next_sibling(parent);
                }
            }
        }
    }

    fn go_cue(&mut self, ws: &Workspace, id: CueId, list: usize) {
        let Some(c) = ws.find(id) else { return };
        if !c.armed && c.skip_if_disarmed {
            self.events.push(Event::Skipped { cue: id, reason: "disarmed".into() });
            let n = self.next_after_chain(ws, id).or_else(|| ws.next_sibling(id));
            self.playheads[list] = n;
            self.events.push(Event::Playhead { list, cue: n });
            if let Some(n) = n {
                self.go_cue(ws, n, list);
            }
            return;
        }
        let next = match &c.action {
            CueAction::Group { mode: GroupMode::StartFirstAndEnter, children } if children.len() > 1 => Some(children[1].id),
            _ => self.next_after_chain(ws, id),
        };
        if list < self.playheads.len() {
            self.playheads[list] = next;
            self.events.push(Event::Playhead { list, cue: next });
        }
        self.trigger(ws, id, Opts { chain: true, ..Default::default() });
    }

    /// Fire a cue. Returns the new instance.
    fn trigger(&mut self, ws: &Workspace, id: CueId, o: Opts) -> Option<u64> {
        let c = ws.find(id)?.clone();
        if !c.armed && c.skip_if_disarmed && !o.preview {
            self.events.push(Event::Skipped { cue: id, reason: "disarmed".into() });
            if o.chain {
                if let Some(n) = self.chain_next(ws, id) {
                    return self.trigger(ws, n, o);
                }
            }
            return None;
        }
        // Second trigger while it runs.
        if !o.preview {
            let live: Vec<u64> = self.instances.iter().filter(|i| i.cue == id && !i.preview && matches!(i.state, CueState::PreWait | CueState::Running | CueState::Paused)).map(|i| i.id).collect();
            if !live.is_empty() {
                match c.second_trigger {
                    SecondTrigger::DoNothing => return None,
                    SecondTrigger::Panic => {
                        for l in live {
                            self.stop_inst(ws, l, ws.settings.panic_duration, CueState::Panicked);
                        }
                        return None;
                    }
                    SecondTrigger::Stop => {
                        for l in live {
                            self.stop_inst(ws, l, ws.settings.stop_fade, CueState::TailingOut);
                        }
                        return None;
                    }
                    SecondTrigger::HardStop => {
                        for l in live {
                            self.stop_inst(ws, l, 0.0, CueState::TailingOut);
                        }
                        return None;
                    }
                    SecondTrigger::HardStopAndRestart => {
                        for l in live {
                            self.stop_inst(ws, l, 0.0, CueState::TailingOut);
                        }
                        self.cleanup();
                    }
                    SecondTrigger::Devamp => {
                        for l in live {
                            self.effects.push(Effect::Devamp { inst: l, cue: id });
                        }
                        return None;
                    }
                }
            }
        }
        // A cue loaded to a time starts from there.
        if !o.preview {
            if let Some(i) = self.instances.iter().position(|i| i.cue == id && i.state == CueState::Loaded) {
                let inst = self.instances[i].id;
                self.instances[i].chain = o.chain;
                self.instances[i].parent = o.parent;
                self.events.push(Event::Started { cue: id });
                self.begin_action(ws, inst);
                return Some(inst);
            }
        }
        self.next_inst += 1;
        let inst = self.next_inst;
        let pre = if o.preview && o.parent.is_none() { 0.0 } else { c.pre_wait.max(0.0) as f64 };
        self.instances.push(Instance {
            id: inst,
            cue: id,
            state: CueState::PreWait,
            prev: CueState::PreWait,
            elapsed: 0.0,
            run_t: 0.0,
            pre_wait: pre,
            length: None,
            preview: o.preview,
            audition: o.audition,
            acting: false,
                    host: false,
            parent: o.parent,
            chain: o.chain && !o.preview,
            followed: false,
            host_done: false,
            tail: 0.0,
            tail_dur: 0.0,
            offset: 0.0,
            group: None,
            min_len: 0.0,
            sound_stopped: false,
        });
        self.events.push(Event::Started { cue: id });
        if pre <= 0.0 {
            self.begin_action(ws, inst);
        }
        Some(inst)
    }

    /// The cue a chain moves on to from `id` (none in carts, or off the end of a group).
    fn chain_next(&self, ws: &Workspace, id: CueId) -> Option<CueId> {
        let loc = ws.locate(id)?;
        if matches!(loc.container, Container::Cart(_)) && loc.parent.is_none() {
            return None;
        }
        ws.next_sibling(id)
    }

    fn begin_action(&mut self, ws: &Workspace, inst: u64) {
        let Some(i) = self.idx(inst) else { return };
        let Some(c) = ws.find(self.instances[i].cue).cloned() else {
            self.instances[i].state = CueState::Completed;
            return;
        };
        let f = self.flags.get(&c.id).cloned().unwrap_or_default();
        let audio = c.action.audio().is_some();
        let x = &mut self.instances[i];
        x.state = CueState::Running;
        x.run_t = x.offset;
        let broken = f.broken.is_some();
        let disarmed = !c.armed || f.disarmed;
        let hold_back = x.audition && !(audio || c.is_group());
        x.acting = !broken && !disarmed && !hold_back && !f.overridden;
        x.host = x.acting && matches!(c.action, CueAction::Audio(_) | CueAction::LinkedAudioLighting { .. } | CueAction::Stage { .. } | CueAction::Lighting { .. } | CueAction::Network { .. } | CueAction::Custom { .. });
        if let CueAction::LinkedAudioLighting { light_offset, light_fade, .. } = &c.action {
            // Done when the sound has ended and the lights have finished their fade
            // (an audition plays only the sound).
            x.min_len = if x.acting && !x.audition { (light_offset.max(0.0) + light_fade.max(0.0)) as f64 } else { 0.0 };
        }
        let dur = c.duration.max(0.0) as f64;
        x.length = if c.action.is_timed() {
            Some(dur)
        } else if c.is_group() && x.acting {
            None
        } else if audio && x.acting {
            None
        } else if audio || c.is_group() {
            // Not playing: keep the chain's timing with the cue's duration.
            Some(dur)
        } else {
            Some(0.0)
        };
        if broken || disarmed {
            let why = f.broken.clone().unwrap_or_else(|| "disarmed".into());
            self.events.push(Event::Skipped { cue: c.id, reason: why });
        }
        let (acting, offset, audition) = (x.acting, x.offset as f32, x.audition);
        if !acting {
            return;
        }
        match &c.action {
            CueAction::Audio(_) | CueAction::LinkedAudioLighting { .. } | CueAction::Stage { .. } | CueAction::Lighting { .. } | CueAction::Network { .. } | CueAction::Custom { .. } => {
                self.effects.push(Effect::Start { inst, cue: c.id, offset, audition });
            }
            CueAction::Fade { target, volume_db, rate, .. } => {
                self.effects.push(Effect::FadeAudio { target: (*target != 0).then_some(*target), volume_db: *volume_db, rate: *rate, secs: c.duration, curve: Curve::SCurve });
            }
            CueAction::Stop { target, hard } => {
                let fade = if *hard { 0.0 } else { c.duration };
                let mut keep = vec![inst];
                let mut p = self.instances[self.idx(inst).unwrap()].parent;
                while let Some(pp) = p {
                    keep.push(pp);
                    p = self.idx(pp).and_then(|k| self.instances[k].parent);
                }
                let ids: Vec<u64> = self.instances.iter().filter(|x| x.state.live() && !keep.contains(&x.id) && (*target == 0 || x.cue == *target)).map(|x| x.id).collect();
                for id in ids {
                    self.stop_inst(ws, id, fade, CueState::TailingOut);
                }
            }
            CueAction::Start { target } => {
                let t = *target;
                self.trigger(ws, t, Opts { chain: true, ..Default::default() });
            }
            CueAction::Goto { target } => {
                if let Some(Loc { container: Container::List(l), .. }) = ws.locate(*target) {
                    self.playheads[l] = Some(*target);
                    self.events.push(Event::Playhead { list: l, cue: Some(*target) });
                }
            }
            CueAction::Arm { target, arm } => self.effects.push(Effect::Arm { target: *target, arm: *arm }),
            CueAction::Group { mode, children } => self.start_group(ws, inst, mode, children),
            CueAction::Memo | CueAction::Wait => {}
        }
    }

    fn start_group(&mut self, ws: &Workspace, inst: u64, mode: &GroupMode, children: &[Cue]) {
        let n = children.len();
        let (audition, preview) = self.idx(inst).map(|i| (self.instances[i].audition, self.instances[i].preview)).unwrap_or((false, false));
        let mut run = GroupRun { order: (0..n).collect(), pos: 0, current: None, spawned: true, xfaded: false, finished: n == 0 };
        let child = |chain: bool| Opts { preview, audition, chain, parent: Some(inst) };
        match mode {
            GroupMode::Timeline => {
                for ch in children {
                    // Children keep their pre-waits (their place on the timeline), even in preview.
                    self.trigger(ws, ch.id, child(false));
                }
            }
            GroupMode::Playlist { shuffle, .. } => {
                if *shuffle {
                    let mut o = run.order.clone();
                    self.shuffle(&mut o);
                    run.order = o;
                }
                if n > 0 {
                    run.current = self.trigger(ws, children[run.order[0]].id, child(false));
                }
            }
            GroupMode::StartFirst | GroupMode::StartFirstAndEnter => {
                if let Some(f) = children.first() {
                    self.trigger(ws, f.id, child(true));
                }
            }
            GroupMode::StartRandom => {
                if n > 0 {
                    let gid = self.instances[self.idx(inst).unwrap()].cue;
                    let mut bag = self.bags.remove(&gid).unwrap_or_default();
                    bag.retain(|k| *k < n);
                    if bag.is_empty() {
                        bag = (0..n).collect();
                        self.shuffle(&mut bag);
                    }
                    let k = bag.pop().unwrap();
                    self.bags.insert(gid, bag);
                    self.trigger(ws, children[k].id, child(false));
                }
            }
        }
        if let Some(i) = self.idx(inst) {
            self.instances[i].group = Some(run);
        }
    }

    /// Stop an instance (and its children) with a fade; 0 = at once.
    fn stop_inst(&mut self, ws: &Workspace, inst: u64, fade: f32, kind: CueState) {
        let kids: Vec<u64> = self.instances.iter().filter(|i| i.parent == Some(inst) && i.state.live()).map(|i| i.id).collect();
        for k in kids {
            self.stop_inst(ws, k, fade, kind);
        }
        let Some(i) = self.idx(inst) else { return };
        let x = &mut self.instances[i];
        if !x.state.live() {
            return;
        }
        let was = if x.state == CueState::Paused { x.prev } else { x.state };
        if matches!(was, CueState::PreWait | CueState::Loaded) || !x.host || fade <= 0.0 {
            if x.host && !matches!(was, CueState::PreWait | CueState::Loaded) {
                self.effects.push(Effect::HardStop { inst, cue: x.cue });
            }
            x.state = CueState::Completed;
            self.events.push(Event::Stopped { cue: x.cue });
            return;
        }
        if x.state == CueState::Paused {
            self.effects.push(Effect::Resume { inst, cue: x.cue });
        }
        x.state = kind;
        x.tail = 0.0;
        x.tail_dur = fade as f64;
        self.effects.push(Effect::Stop { inst, cue: x.cue, fade });
    }

    fn finish(&mut self, ws: &Workspace, inst: u64, stopped: bool) {
        let Some(i) = self.idx(inst) else { return };
        let x = self.instances[i].clone();
        if x.acting {
            if let Some(CueAction::Fade { target, stop: true, .. }) = ws.find(x.cue).map(|c| c.action.clone()) {
                let ids: Vec<u64> = self.instances.iter().filter(|y| y.state.live() && y.id != inst && (target == 0 || y.cue == target) && y.acting).map(|y| y.id).collect();
                for id in ids {
                    self.stop_inst(ws, id, 0.0, CueState::TailingOut);
                }
            }
        }
        if stopped && x.host {
            self.effects.push(Effect::HardStop { inst, cue: x.cue });
        }
        if let Some(i) = self.idx(inst) {
            self.instances[i].state = CueState::Completed;
        }
        if !x.preview {
            self.completed.insert(x.cue);
        }
        self.events.push(if stopped { Event::Stopped { cue: x.cue } } else { Event::Completed { cue: x.cue } });
    }

    fn cleanup(&mut self) {
        self.instances.retain(|i| i.state.live());
    }

    // ------------------------------------------------------------------ time

    /// Move time on by `dt` seconds.
    pub fn tick(&mut self, ws: &Workspace, dt: f64) {
        self.clock += dt;
        if self.panic_until.map(|t| self.clock >= t).unwrap_or(false) {
            self.panic_until = None;
        }
        let ids: Vec<u64> = self.instances.iter().map(|i| i.id).collect();
        for id in ids {
            let Some(i) = self.idx(id) else { continue };
            match self.instances[i].state {
                CueState::PreWait => {
                    let x = &mut self.instances[i];
                    x.elapsed += dt;
                    if x.elapsed >= x.pre_wait {
                        let carry = x.elapsed - x.pre_wait;
                        self.begin_action(ws, id);
                        if let Some(i) = self.idx(id) {
                            if self.instances[i].state == CueState::Running {
                                self.instances[i].run_t += carry;
                            }
                        }
                    } else {
                        continue;
                    }
                }
                CueState::Running => {
                    let x = &mut self.instances[i];
                    x.elapsed += dt;
                    x.run_t += dt;
                }
                CueState::TailingOut | CueState::Panicked => {
                    let x = &mut self.instances[i];
                    x.tail += dt;
                    if x.tail >= x.tail_dur {
                        self.finish(ws, id, true);
                    }
                    continue;
                }
                _ => continue,
            }
            self.step_running(ws, id);
        }
        self.cleanup();
    }

    fn step_running(&mut self, ws: &Workspace, id: u64) {
        let Some(i) = self.idx(id) else { return };
        if self.instances[i].state != CueState::Running {
            return;
        }
        if self.instances[i].group.is_some() {
            self.step_group(ws, id);
        }
        let Some(i) = self.idx(id) else { return };
        let x = &self.instances[i];
        let group_done = x.group.as_ref().map(|g| g.finished).unwrap_or(false);
        let done = (x.host_done && x.run_t >= x.min_len - 1e-9) || group_done || x.length.map(|l| x.run_t >= l.max(x.min_len) - 1e-9).unwrap_or(false);
        let Some(c) = ws.find(x.cue) else { return };
        if !x.followed {
            let fire = match c.continue_mode {
                ContinueMode::DoNotContinue => None,
                ContinueMode::AutoContinue => Some(x.run_t >= c.post_wait as f64 - 1e-9),
                ContinueMode::AutoFollow => Some(done),
            };
            let (chain, parent) = (x.chain, x.parent);
            match fire {
                None => self.instances[i].followed = true,
                Some(true) => {
                    self.instances[i].followed = true;
                    if chain {
                        if let Some(n) = self.chain_next(ws, c.id) {
                            self.trigger(ws, n, Opts { chain: true, parent, ..Default::default() });
                        }
                    }
                }
                Some(false) => {}
            }
        }
        if done {
            self.finish(ws, id, false);
        }
    }

    fn step_group(&mut self, ws: &Workspace, id: u64) {
        let Some(i) = self.idx(id) else { return };
        let Some(g) = ws.find(self.instances[i].cue) else { return };
        let CueAction::Group { mode, children } = &g.action else { return };
        let alive = |s: &Engine, p: u64| s.instances.iter().any(|c| c.parent == Some(p) && c.state.live());
        let any_alive = alive(self, id);
        let mut run = self.instances[i].group.clone().unwrap();
        match mode {
            GroupMode::Playlist { crossfade, looped, shuffle } => {
                let cur = run.current.and_then(|c| self.idx(c)).map(|k| self.instances[k].clone());
                let cur_live = cur.as_ref().map(|c| c.state.live() && !matches!(c.state, CueState::TailingOut | CueState::Panicked)).unwrap_or(false);
                let near_end = cur.as_ref().map(|c| *crossfade > 0.0 && c.state == CueState::Running && c.length.map(|l| c.run_t >= l - *crossfade as f64).unwrap_or(false)).unwrap_or(false);
                let advance = !cur_live || (near_end && !run.xfaded);
                if advance && !run.finished {
                    if near_end && cur_live {
                        if let Some(c) = &cur {
                            self.stop_inst(ws, c.id, *crossfade, CueState::TailingOut);
                        }
                    }
                    run.pos += 1;
                    if run.pos >= children.len() {
                        if *looped && !children.is_empty() {
                            run.pos = 0;
                            if *shuffle {
                                let mut o = run.order.clone();
                                self.shuffle(&mut o);
                                run.order = o;
                            }
                        }
                    }
                    if run.pos < children.len() {
                        let (audition, preview) = (self.instances[self.idx(id).unwrap()].audition, self.instances[self.idx(id).unwrap()].preview);
                        run.current = self.trigger(ws, children[run.order[run.pos]].id, Opts { preview, audition, chain: false, parent: Some(id) });
                        run.xfaded = false;
                        if run.current.is_none() {
                            run.finished = true;
                        }
                    } else {
                        run.current = None;
                        run.finished = !alive(self, id);
                    }
                } else if run.current.is_none() && !any_alive {
                    run.finished = true;
                }
            }
            _ => {
                if run.spawned && !any_alive {
                    run.finished = true;
                }
            }
        }
        if let Some(i) = self.idx(id) {
            self.instances[i].group = Some(run);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(id: CueId, action: CueAction) -> Cue {
        Cue::new(id, &id.to_string(), &format!("Cue {id}"), action)
    }
    fn wait(id: CueId, d: f32) -> Cue {
        let mut c = cue(id, CueAction::Wait);
        c.duration = d;
        c
    }
    fn ws_with(cues: Vec<Cue>) -> Workspace {
        let mut ws = Workspace::default();
        ws.settings.double_go_protection = 0.0;
        ws.lists[0].cues = cues;
        ws
    }
    fn run(e: &mut Engine, ws: &Workspace, secs: f64) {
        let steps = (secs / 0.01).round() as usize;
        for _ in 0..steps {
            e.tick(ws, 0.01);
        }
    }
    fn started(ev: &[Event]) -> Vec<CueId> {
        ev.iter().filter_map(|e| if let Event::Started { cue } = e { Some(*cue) } else { None }).collect()
    }

    #[test]
    fn go_runs_pre_wait_then_action_and_advances_the_playhead() {
        let mut a = wait(1, 1.0);
        a.pre_wait = 0.5;
        let ws = ws_with(vec![a, wait(2, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(1).0, CueState::PreWait);
        assert_eq!(e.playhead(0), Some(2));
        run(&mut e, &ws, 0.6);
        assert_eq!(e.status(1).0, CueState::Running);
        run(&mut e, &ws, 1.0);
        assert_eq!(e.status(1).0, CueState::Completed);
        assert_eq!(e.status(2).0, CueState::Idle, "no continue: cue 2 waits for GO");
    }

    #[test]
    fn auto_continue_uses_post_wait_from_action_start_and_auto_follow_waits_for_the_end() {
        let mut a = wait(1, 4.0);
        a.continue_mode = ContinueMode::AutoContinue;
        a.post_wait = 1.0;
        let mut b = wait(2, 2.0);
        b.continue_mode = ContinueMode::AutoFollow;
        let ws = ws_with(vec![a, b, wait(3, 1.0), wait(4, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.playhead(0), Some(4), "the playhead skips the chained cues");
        run(&mut e, &ws, 0.95);
        assert_eq!(e.status(2).0, CueState::Idle);
        run(&mut e, &ws, 0.1);
        assert_eq!(e.status(2).0, CueState::Running, "post-wait of 1 s from action start");
        run(&mut e, &ws, 1.9);
        assert_eq!(e.status(3).0, CueState::Idle);
        run(&mut e, &ws, 0.2);
        assert_eq!(e.status(3).0, CueState::Running, "auto-follow after cue 2's 2 s");
        assert_eq!(e.status(1).0, CueState::Running, "cue 1 still has a second to go");
    }

    #[test]
    fn broken_and_disarmed_cues_keep_the_chain_timing_but_do_not_act() {
        let mut a = cue(1, CueAction::Audio(AudioParams { file: "missing.wav".into(), ..Default::default() }));
        a.duration = 2.0;
        a.continue_mode = ContinueMode::AutoFollow;
        let mut b = wait(2, 1.0);
        b.armed = false;
        b.continue_mode = ContinueMode::AutoFollow;
        let ws = ws_with(vec![a, b, cue(3, CueAction::Network { patch: String::new(), host: "127.0.0.1".into(), port: 9, address: "/x".into(), args: String::new() })]);
        let mut e = Engine::default();
        e.set_flags(1, Flags { broken: Some("file missing".into()), ..Default::default() });
        e.command(&ws, Command::Go { list: 0 });
        assert!(e.drain_effects().is_empty(), "broken audio does not start");
        run(&mut e, &ws, 2.05);
        assert_eq!(e.status(2).0, CueState::Running, "chain carried on after 2 s");
        run(&mut e, &ws, 1.0);
        let fx = e.drain_effects();
        assert_eq!(fx, vec![Effect::Start { inst: 3, cue: 3, offset: 0.0, audition: false }], "only the network cue acted");
    }

    #[test]
    fn skip_if_disarmed_goes_straight_past() {
        let mut b = wait(2, 5.0);
        b.armed = false;
        b.skip_if_disarmed = true;
        let ws = ws_with(vec![wait(1, 1.0), b, wait(3, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.playhead(0), Some(2));
        e.drain_events();
        e.command(&ws, Command::Go { list: 0 });
        let ev = e.drain_events();
        assert_eq!(started(&ev), vec![3]);
        assert!(ev.iter().any(|x| matches!(x, Event::Skipped { cue: 2, .. })));
        assert_eq!(e.playhead(0), None);
    }

    #[test]
    fn double_go_protection_and_preview_leave_the_playhead() {
        let mut ws = ws_with(vec![wait(1, 1.0), wait(2, 1.0), wait(3, 1.0)]);
        ws.settings.double_go_protection = 0.5;
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        e.command(&ws, Command::Go { list: 0 });
        assert!(e.drain_events().contains(&Event::DoubleGoBlocked));
        assert_eq!(e.playhead(0), Some(2));
        run(&mut e, &ws, 0.6);
        e.command(&ws, Command::Preview(3));
        assert_eq!(e.playhead(0), Some(2));
        assert!(e.active().iter().any(|i| i.cue == 3 && i.preview));
        run(&mut e, &ws, 1.1);
        assert_eq!(e.status(3).0, CueState::Idle, "previews don't mark cues completed");
    }

    #[test]
    fn pause_resume_panic_and_double_panic() {
        let mut ws = ws_with(vec![cue(1, CueAction::Audio(AudioParams::default())), wait(2, 10.0)]);
        ws.settings.panic_duration = 2.0;
        let mut e = Engine::default();
        e.command(&ws, Command::Trigger(1));
        e.command(&ws, Command::Trigger(2));
        e.drain_effects();
        e.command(&ws, Command::Pause(None));
        assert_eq!(e.status(2).0, CueState::Paused);
        assert_eq!(e.drain_effects(), vec![Effect::Pause { inst: 1, cue: 1 }]);
        run(&mut e, &ws, 5.0);
        e.command(&ws, Command::Resume(None));
        assert_eq!(e.status(2), (CueState::Running, 0.0));
        e.drain_effects();
        e.command(&ws, Command::Panic);
        assert_eq!(e.status(1).0, CueState::Panicked);
        assert_eq!(e.drain_effects(), vec![Effect::Stop { inst: 1, cue: 1, fade: 2.0 }]);
        e.command(&ws, Command::Panic);
        assert!(!e.is_running(), "a second panic during the fade stops at once");
        assert_eq!(e.drain_effects(), vec![Effect::HardStop { inst: 1, cue: 1 }]);
    }

    #[test]
    fn second_trigger_policies() {
        let mut a = wait(1, 10.0);
        a.second_trigger = SecondTrigger::HardStopAndRestart;
        let mut b = wait(2, 10.0);
        b.second_trigger = SecondTrigger::DoNothing;
        let ws = ws_with(vec![a, b]);
        let mut e = Engine::default();
        e.command(&ws, Command::Trigger(1));
        e.command(&ws, Command::Trigger(2));
        run(&mut e, &ws, 3.0);
        e.command(&ws, Command::Trigger(1));
        e.command(&ws, Command::Trigger(2));
        let i1: Vec<f64> = e.active().iter().filter(|i| i.cue == 1).map(|i| i.run_t).collect();
        let i2: Vec<f64> = e.active().iter().filter(|i| i.cue == 2).map(|i| i.run_t).collect();
        assert_eq!(i1, vec![0.0], "restarted");
        assert_eq!(i2.len(), 1);
        assert!(i2[0] > 2.9, "left alone");
    }

    #[test]
    fn timeline_group_waits_for_all_children() {
        let mut c2 = wait(12, 1.0);
        c2.pre_wait = 2.0;
        let g = Cue::new(10, "10", "Storm", CueAction::Group { mode: GroupMode::Timeline, children: vec![wait(11, 1.0), c2] });
        let mut g = g;
        g.continue_mode = ContinueMode::AutoFollow;
        let ws = ws_with(vec![g, wait(20, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(11).0, CueState::Running);
        assert_eq!(e.status(12).0, CueState::PreWait);
        run(&mut e, &ws, 2.9);
        assert_eq!(e.status(10).0, CueState::Running);
        run(&mut e, &ws, 0.2);
        assert_eq!(e.status(10).0, CueState::Completed);
        assert_eq!(e.status(20).0, CueState::Running, "auto-follow after the whole group");
    }

    #[test]
    fn playlist_crossfades_and_loops() {
        let g = Cue::new(10, "10", "Playlist", CueAction::Group { mode: GroupMode::Playlist { crossfade: 1.0, looped: true, shuffle: false }, children: vec![wait(11, 3.0), wait(12, 3.0)] });
        let ws = ws_with(vec![g]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        run(&mut e, &ws, 1.9);
        assert_eq!(e.status(12).0, CueState::Idle);
        run(&mut e, &ws, 0.2);
        assert_eq!(e.status(12).0, CueState::Running, "next song starts 1 s before the end");
        assert_ne!(e.status(11).0, CueState::Running, "the outgoing child is stopped (a wait has nothing to fade)");
        run(&mut e, &ws, 2.0);
        assert_eq!(e.status(11).0, CueState::Running, "looped back to the first");
        e.command(&ws, Command::Stop(Some(10)));
        run(&mut e, &ws, 0.5);
        assert!(!e.is_running());
    }

    #[test]
    fn start_first_and_enter_moves_the_playhead_into_the_group() {
        let mut c1 = wait(11, 1.0);
        c1.continue_mode = ContinueMode::DoNotContinue;
        let g = Cue::new(10, "10", "Scene", CueAction::Group { mode: GroupMode::StartFirstAndEnter, children: vec![c1, wait(12, 1.0)] });
        let ws = ws_with(vec![g, wait(20, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(11).0, CueState::Running);
        assert_eq!(e.playhead(0), Some(12));
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(12).0, CueState::Running);
        assert_eq!(e.playhead(0), Some(20), "out of the group afterwards");
    }

    #[test]
    fn start_random_plays_each_child_once_before_repeating() {
        let g = Cue::new(10, "10", "Random", CueAction::Group { mode: GroupMode::StartRandom, children: vec![wait(11, 0.1), wait(12, 0.1), wait(13, 0.1)] });
        let ws = ws_with(vec![g]);
        let mut e = Engine::with_seed(7);
        let mut seen = Vec::new();
        for _ in 0..3 {
            e.command(&ws, Command::Trigger(10));
            let s = started(&e.drain_events());
            seen.extend(s.into_iter().filter(|c| *c != 10));
            run(&mut e, &ws, 0.3);
        }
        seen.sort();
        assert_eq!(seen, vec![11, 12, 13]);
    }

    #[test]
    fn load_to_time_then_go_starts_part_way() {
        let ws = ws_with(vec![wait(1, 10.0), wait(2, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::LoadToTime { cue: 2, time: 0.0 });
        e.command(&ws, Command::LoadToTime { cue: 1, time: 6.0 });
        assert_eq!(e.status(1).0, CueState::Loaded);
        assert_eq!(e.playhead(0), Some(1));
        e.command(&ws, Command::Go { list: 0 });
        run(&mut e, &ws, 3.9);
        assert_eq!(e.status(1).0, CueState::Running);
        run(&mut e, &ws, 0.2);
        assert_eq!(e.status(1).0, CueState::Completed, "only 4 s were left");
    }

    #[test]
    fn audition_only_plays_sound() {
        let ws = ws_with(vec![cue(1, CueAction::Audio(AudioParams::default())), cue(2, CueAction::Lighting { look: vec![] })]);
        let mut e = Engine::default();
        e.command(&ws, Command::Audition(1));
        e.command(&ws, Command::Audition(2));
        assert_eq!(e.drain_effects(), vec![Effect::Start { inst: 1, cue: 1, offset: 0.0, audition: true }]);
    }

    fn sound(id: CueId, keep: bool) -> Cue {
        let mut c = cue(id, CueAction::Audio(AudioParams { file: format!("{id}.wav"), ..Default::default() }));
        c.keep_audio_playing = keep;
        c.stop_fade_duration = 1.5;
        c
    }

    #[test]
    fn space_stops_stop_on_next_sounds_and_fires_the_next_cue() {
        let ws = ws_with(vec![sound(1, true), sound(2, false), wait(3, 1.0), wait(4, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        e.command(&ws, Command::Go { list: 0 });
        e.drain_effects();
        e.drain_events();
        assert_eq!(e.stop_on_go(&ws), vec![2], "only the stop-on-next sound is listed");
        e.command(&ws, Command::Go { list: 0 });
        let fx = e.drain_effects();
        assert!(fx.contains(&Effect::Stop { inst: 2, cue: 2, fade: 1.5 }), "the stop-on-next sound fades over its own time: {fx:?}");
        assert!(!fx.iter().any(|f| matches!(f, Effect::Stop { cue: 1, .. })), "the keep-playing bed carries on");
        assert_eq!(e.status(3).0, CueState::Running, "one press: stop and GO");
        assert!(e.drain_events().contains(&Event::SoundStoppedForGo { cues: vec![2], fired: true }));
        run(&mut e, &ws, 1.6);
        assert_eq!(e.status(2).0, CueState::Completed);
        assert_eq!(e.status(1).0, CueState::Running, "until a Stop / Fade cue, Panic or Hard Stop");
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(1).0, CueState::Running);
    }

    #[test]
    fn two_press_mode_stops_first_and_fires_on_the_next_press() {
        let mut ws = ws_with(vec![sound(1, false), wait(2, 1.0)]);
        ws.settings.spacebar = SpacebarMode::StopThenGo;
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(2).0, CueState::Idle, "first press only stopped the sound");
        assert_eq!(e.playhead(0), Some(2), "the next cue stays on standby");
        assert!(e.drain_events().contains(&Event::SoundStoppedForGo { cues: vec![1], fired: false }));
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.status(2).0, CueState::Running, "second press fires it");
    }

    #[test]
    fn linked_cue_fires_sound_and_lights_together_and_space_only_stops_its_sound() {
        let mut l = cue(1, CueAction::LinkedAudioLighting { audio: AudioParams { file: "storm.wav".into(), ..Default::default() }, look: vec![], sound_offset: 0.0, light_offset: 0.5, light_fade: 2.0 });
        l.keep_audio_playing = false;
        l.stop_fade_duration = 0.0;
        let ws = ws_with(vec![l, wait(2, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        assert_eq!(e.drain_effects(), vec![Effect::Start { inst: 1, cue: 1, offset: 0.0, audition: false }], "one GO starts the linked pair");
        e.action_finished(1);
        run(&mut e, &ws, 1.0);
        assert_eq!(e.status(1).0, CueState::Running, "the sound ended but the lights are still fading");
        run(&mut e, &ws, 1.6);
        assert_eq!(e.status(1).0, CueState::Completed);

        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        e.drain_effects();
        e.command(&ws, Command::Go { list: 0 });
        let fx = e.drain_effects();
        assert!(fx.contains(&Effect::StopSound { inst: 1, cue: 1, fade: 0.0 }), "{fx:?}");
        assert!(!fx.iter().any(|f| matches!(f, Effect::Stop { cue: 1, .. } | Effect::HardStop { cue: 1, .. })), "the lights are left to finish");
        assert_eq!(e.status(2).0, CueState::Running);
        e.action_finished(1);
        run(&mut e, &ws, 2.6);
        assert_eq!(e.status(1).0, CueState::Completed);
    }

    #[test]
    fn same_inputs_same_results() {
        let make = || {
            let mut a = wait(1, 1.5);
            a.continue_mode = ContinueMode::AutoContinue;
            a.post_wait = 0.5;
            let g = Cue::new(5, "5", "G", CueAction::Group { mode: GroupMode::Playlist { crossfade: 0.2, looped: false, shuffle: true }, children: vec![wait(6, 0.4), wait(7, 0.4), wait(8, 0.4)] });
            ws_with(vec![a, g, wait(9, 0.3)])
        };
        let trace = || {
            let ws = make();
            let mut e = Engine::with_seed(42);
            let mut log = Vec::new();
            e.command(&ws, Command::Go { list: 0 });
            for k in 0..400 {
                e.tick(&ws, 0.01);
                if k == 150 {
                    e.command(&ws, Command::Go { list: 0 });
                }
                log.extend(e.drain_events().into_iter().map(|x| format!("{k}:{x:?}")));
            }
            log
        };
        assert_eq!(trace(), trace());
    }
    #[test]
    fn cues_added_while_the_show_runs_join_the_chain_without_disturbing_it() {
        let mut a = wait(1, 2.0);
        a.continue_mode = ContinueMode::AutoFollow;
        let mut ws = ws_with(vec![a, wait(3, 1.0)]);
        let mut e = Engine::default();
        e.command(&ws, Command::Go { list: 0 });
        run(&mut e, &ws, 1.0);
        // A sound cue is added live after cue 1, while cue 1 runs.
        ws.insert_after(Some(1), Container::List(0), Cue::new(2, "1.5", "New sound", CueAction::Audio(AudioParams { file: "door.wav".into(), ..Default::default() })));
        e.sync(&ws);
        assert_eq!(e.status(1).0, CueState::Running, "the running cue carries on");
        run(&mut e, &ws, 1.05);
        assert_eq!(e.status(2).0, CueState::Running, "auto-follow now reaches the new cue");
        assert_eq!(e.status(3).0, CueState::Idle);
        // Custom endpoint cues are carried out by the host.
        let c = Cue::new(9, "9", "Relay", CueAction::Custom { endpoint: "Relay board".into(), message: "ON\r".into() });
        ws.lists[0].cues.push(c);
        e.drain_effects();
        e.command(&ws, Command::Trigger(9));
        assert!(matches!(e.drain_effects()[..], [Effect::Start { cue: 9, .. }]));
    }
}
