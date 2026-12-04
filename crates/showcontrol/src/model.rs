// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The saved show: a workspace of cue lists and cue carts, their cues, group cues, patches
//! and settings. Field names follow the spec (`cueNumber`, `preWait`, `continueMode`…).

use serde::{Deserialize, Serialize};

pub use crate::connections::ConnectionProfile;

pub type CueId = u32;

/// What happens after a cue in a cue list starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ContinueMode {
    /// Wait for the next GO.
    #[default]
    DoNotContinue,
    /// Start the next cue when this cue's post-wait ends (counted from its action start).
    AutoContinue,
    /// Start the next cue when this cue's action completes.
    AutoFollow,
}

impl ContinueMode {
    pub const ALL: [ContinueMode; 3] = [ContinueMode::DoNotContinue, ContinueMode::AutoContinue, ContinueMode::AutoFollow];
    pub fn label(self) -> &'static str {
        match self {
            ContinueMode::DoNotContinue => "Do not continue",
            ContinueMode::AutoContinue => "Auto-continue",
            ContinueMode::AutoFollow => "Auto-follow",
        }
    }
    pub fn code(self) -> i32 {
        self as i32
    }
    pub fn from_code(c: i32) -> Self {
        match c {
            1 => ContinueMode::AutoContinue,
            2 => ContinueMode::AutoFollow,
            _ => ContinueMode::DoNotContinue,
        }
    }
}

/// What triggering a cue that is already running does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SecondTrigger {
    /// Ignore the second trigger.
    #[default]
    DoNothing,
    /// Fade the running cue out over the panic time.
    Panic,
    /// Stop it (short fade).
    Stop,
    /// Stop it at once.
    HardStop,
    /// Stop it at once and start it again from the top.
    HardStopAndRestart,
    /// Let a looping sound play out to its end.
    Devamp,
}

impl SecondTrigger {
    pub const ALL: [SecondTrigger; 6] = [SecondTrigger::DoNothing, SecondTrigger::Panic, SecondTrigger::Stop, SecondTrigger::HardStop, SecondTrigger::HardStopAndRestart, SecondTrigger::Devamp];
    pub fn label(self) -> &'static str {
        match self {
            SecondTrigger::DoNothing => "Do nothing",
            SecondTrigger::Panic => "Panic (fade out)",
            SecondTrigger::Stop => "Stop",
            SecondTrigger::HardStop => "Hard stop",
            SecondTrigger::HardStopAndRestart => "Hard stop and restart",
            SecondTrigger::Devamp => "Devamp (end the loop)",
        }
    }
}

/// How a group cue plays its children.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum GroupMode {
    /// Start every child together; each child's pre-wait is its offset on the timeline.
    Timeline,
    /// Play the children one after another.
    Playlist {
        /// Start the next child this many seconds before the current one ends, fading it out.
        #[serde(default)]
        crossfade: f32,
        #[serde(default, rename = "loop")]
        looped: bool,
        #[serde(default)]
        shuffle: bool,
    },
    /// Start the first child and move the playhead into the group.
    StartFirstAndEnter,
    /// Start the first child (the children then follow their own continue modes).
    StartFirst,
    /// Start one child at random (each child once before any repeats, per session).
    StartRandom,
}

impl Default for GroupMode {
    fn default() -> Self {
        GroupMode::Timeline
    }
}

impl GroupMode {
    pub fn label(&self) -> &'static str {
        match self {
            GroupMode::Timeline => "Timeline – start all together",
            GroupMode::Playlist { .. } => "Playlist – one after another",
            GroupMode::StartFirstAndEnter => "Start first child and enter group",
            GroupMode::StartFirst => "Start first child",
            GroupMode::StartRandom => "Start a random child",
        }
    }
    pub fn all() -> [GroupMode; 5] {
        [GroupMode::Timeline, GroupMode::Playlist { crossfade: 0.0, looped: false, shuffle: false }, GroupMode::StartFirstAndEnter, GroupMode::StartFirst, GroupMode::StartRandom]
    }
    pub fn same_kind(&self, o: &GroupMode) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(o)
    }
}

/// Output route for sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Route {
    /// Stereo front-of-house.
    #[default]
    Foh,
    /// Stage monitor (foldback).
    Monitor,
}

impl Route {
    pub fn label(self) -> &'static str {
        match self {
            Route::Foh => "Stereo FOH",
            Route::Monitor => "Stage monitor",
        }
    }
}

/// Fade shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Curve {
    Linear,
    #[default]
    SCurve,
    Exponential,
}

impl Curve {
    pub const ALL: [Curve; 3] = [Curve::Linear, Curve::SCurve, Curve::Exponential];
    pub fn shape(self, x: f32) -> f32 {
        match self {
            Curve::Linear => x,
            Curve::SCurve => x * x * (3.0 - 2.0 * x),
            Curve::Exponential => x * x,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Curve::Linear => "Linear",
            Curve::SCurve => "S-curve",
            Curve::Exponential => "Exponential",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioParams {
    /// Sound file (absolute, or next to the project file).
    pub file: String,
    /// The sound kept inside the project (base64).
    #[serde(default)]
    pub embedded: Option<String>,
    #[serde(default)]
    pub volume_db: f32,
    #[serde(default)]
    pub pan: f32,
    #[serde(default)]
    pub route: Route,
    /// Start / end trim in seconds (end 0 = end of the file).
    #[serde(default)]
    pub start: f32,
    #[serde(default)]
    pub end: f32,
    #[serde(default, rename = "loop")]
    pub looped: bool,
    #[serde(default)]
    pub fade_in: f32,
    #[serde(default)]
    pub fade_out: f32,
    #[serde(default)]
    pub curve: Curve,
}

impl Default for AudioParams {
    fn default() -> Self {
        AudioParams { file: String::new(), embedded: None, volume_db: 0.0, pan: 0.0, route: Route::Foh, start: 0.0, end: 0.0, looped: false, fade_in: 0.0, fade_out: 0.0, curve: Curve::SCurve }
    }
}

/// Something on stage a stage cue moves (addressed by index / id in the host's stage).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum MoveTarget {
    BattenHeight(usize),
    BattenOpen(usize),
    Revolve,
    PitLift,
    StageLift,
    Winch(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageMove {
    pub what: MoveTarget,
    pub value: f32,
}

/// One fixture's level and colour in a lighting look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LightLevel {
    pub name: String,
    pub intensity: f32,
    pub color: [f32; 3],
}

/// What a cue does. Serialised with a `type` tag next to the cue's own fields.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CueAction {
    /// Play a sound file.
    Audio(AudioParams),
    /// Ramp the volume (and optionally speed / pitch) of a cue's sound, or of all sound (target 0).
    Fade {
        target: CueId,
        #[serde(rename = "volumeDb")]
        volume_db: f32,
        #[serde(default)]
        rate: Option<f32>,
        #[serde(default, rename = "stopWhenDone")]
        stop: bool,
    },
    /// Change to a saved scene layout and / or glide stage machinery.
    Stage {
        #[serde(default)]
        scene: Option<usize>,
        #[serde(default)]
        moves: Vec<StageMove>,
    },
    /// Crossfade the lighting to a recorded look.
    Lighting { look: Vec<LightLevel> },
    /// Send an OSC message to a network patch or address.
    Network {
        /// Name of a network patch in the workspace (empty = use host / port below).
        #[serde(default)]
        patch: String,
        #[serde(default)]
        host: String,
        #[serde(default)]
        port: u16,
        address: String,
        #[serde(default)]
        args: String,
    },
    /// A group of cues played by `mode`.
    Group {
        #[serde(default)]
        mode: GroupMode,
        #[serde(default)]
        children: Vec<Cue>,
    },
    /// Stop a cue (0 = everything); fades over the cue's duration unless hard.
    Stop {
        target: CueId,
        #[serde(default)]
        hard: bool,
    },
    /// Start another cue.
    Start { target: CueId },
    /// Move the playhead to a cue.
    Goto { target: CueId },
    /// Arm or disarm a cue.
    Arm {
        target: CueId,
        #[serde(default = "yes")]
        arm: bool,
    },
    /// Does nothing (a note in the list).
    Memo,
    /// Waits for its duration (useful in chains).
    Wait,
    /// Send a raw message to a custom connection endpoint (UDP, TCP or serial / relay bridge).
    Custom {
        endpoint: String,
        #[serde(default)]
        message: String,
    },
}

fn yes() -> bool {
    true
}

/// What a cue acts on.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    None,
    File(String),
    Cue(CueId),
    Patch(String),
}

impl CueAction {
    pub fn type_name(&self) -> &'static str {
        match self {
            CueAction::Audio(_) => "Audio",
            CueAction::Fade { .. } => "Fade",
            CueAction::Stage { .. } => "Stage",
            CueAction::Lighting { .. } => "Lighting",
            CueAction::Network { .. } => "Network",
            CueAction::Group { .. } => "Group",
            CueAction::Stop { .. } => "Stop",
            CueAction::Start { .. } => "Start",
            CueAction::Goto { .. } => "Goto",
            CueAction::Arm { .. } => "Arm",
            CueAction::Memo => "Memo",
            CueAction::Custom { .. } => "Custom",
            CueAction::Wait => "Wait",
        }
    }
    pub fn icon(&self) -> &'static str {
        match self {
            CueAction::Audio(_) => "🔊",
            CueAction::Fade { .. } => "📉",
            CueAction::Stage { .. } => "🎭",
            CueAction::Lighting { .. } => "💡",
            CueAction::Network { .. } => "📡",
            CueAction::Group { .. } => "🗂",
            CueAction::Stop { .. } => "⏹",
            CueAction::Start { .. } => "▶",
            CueAction::Goto { .. } => "➡",
            CueAction::Arm { .. } => "🔒",
            CueAction::Memo => "📝",
            CueAction::Custom { .. } => "🔌",
            CueAction::Wait => "⏱",
        }
    }
    /// Whether the cue's `duration` sets how long its action takes.
    pub fn is_timed(&self) -> bool {
        matches!(self, CueAction::Fade { .. } | CueAction::Stage { .. } | CueAction::Lighting { .. } | CueAction::Wait | CueAction::Stop { .. })
    }
    pub fn target(&self) -> Target {
        match self {
            CueAction::Audio(a) => Target::File(a.file.clone()),
            CueAction::Fade { target, .. } | CueAction::Stop { target, .. } | CueAction::Start { target } | CueAction::Goto { target } | CueAction::Arm { target, .. } => Target::Cue(*target),
            CueAction::Network { patch, host, port, .. } => Target::Patch(if patch.is_empty() { format!("{host}:{port}") } else { patch.clone() }),
            CueAction::Custom { endpoint, .. } => Target::Patch(endpoint.clone()),
            CueAction::Stage { scene: Some(s), .. } => Target::Patch(format!("scene {}", s + 1)),
            _ => Target::None,
        }
    }
}

/// A MIDI note or controller that fires a cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidiKind {
    Note,
    Cc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiTrigger {
    pub kind: MidiKind,
    /// 0 = any channel, else 1-16.
    pub channel: u8,
    pub number: u8,
}

/// Ways a cue can be fired apart from GO.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Triggers {
    #[serde(default)]
    pub midi: Option<MidiTrigger>,
    /// A key on the keyboard (a single character, e.g. "1").
    #[serde(default)]
    pub hotkey: String,
    /// Whether OSC `/cue/{number}/start` may fire it.
    #[serde(default = "yes")]
    pub osc: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub id: CueId,
    /// Unique within the workspace (may be empty).
    pub cue_number: String,
    pub name: String,
    #[serde(flatten)]
    pub action: CueAction,
    #[serde(default)]
    pub pre_wait: f32,
    #[serde(default)]
    pub duration: f32,
    #[serde(default)]
    pub post_wait: f32,
    #[serde(default)]
    pub continue_mode: ContinueMode,
    #[serde(default = "yes")]
    pub armed: bool,
    #[serde(default)]
    pub skip_if_disarmed: bool,
    #[serde(default)]
    pub second_trigger: SecondTrigger,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub triggers: Triggers,
}

impl Cue {
    pub fn new(id: CueId, number: &str, name: &str, action: CueAction) -> Self {
        let duration = if action.is_timed() { 3.0 } else { 0.0 };
        Cue {
            id,
            cue_number: number.into(),
            name: name.into(),
            action,
            pre_wait: 0.0,
            duration,
            post_wait: 0.0,
            continue_mode: ContinueMode::DoNotContinue,
            armed: true,
            skip_if_disarmed: false,
            second_trigger: SecondTrigger::DoNothing,
            notes: String::new(),
            color: None,
            triggers: Triggers { osc: true, ..Default::default() },
        }
    }
    pub fn children(&self) -> &[Cue] {
        match &self.action {
            CueAction::Group { children, .. } => children,
            _ => &[],
        }
    }
    pub fn children_mut(&mut self) -> Option<&mut Vec<Cue>> {
        match &mut self.action {
            CueAction::Group { children, .. } => Some(children),
            _ => None,
        }
    }
    pub fn is_group(&self) -> bool {
        matches!(self.action, CueAction::Group { .. })
    }
    pub fn label(&self) -> String {
        if self.cue_number.is_empty() {
            self.name.clone()
        } else {
            format!("{} · {}", self.cue_number, self.name)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CueList {
    pub id: u32,
    pub name: String,
    pub cues: Vec<Cue>,
}

/// A grid of cues without a playhead or continue chains.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CueCart {
    pub id: u32,
    pub name: String,
    #[serde(default = "four")]
    pub columns: u8,
    pub cues: Vec<Cue>,
}

fn four() -> u8 {
    4
}

/// A named network destination for network cues.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NetworkPatch {
    pub name: String,
    pub host: String,
    pub port: u16,
}

/// Where sounds go.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioPatch {
    /// Device for Stereo FOH ("" = system default).
    #[serde(default)]
    pub foh: String,
    /// Device for the stage monitor ("" = mixed into FOH).
    #[serde(default)]
    pub monitor: String,
    /// Device for Audition (preview listening; "" = the stage monitor route).
    #[serde(default)]
    pub audition: String,
}

/// An OSC passcode and what it allows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Passcode {
    pub code: String,
    pub view: bool,
    pub edit: bool,
    pub control: bool,
}

/// The OSC bridge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OscSettings {
    pub enabled: bool,
    /// OSC over UDP and TCP (SLIP) on this port.
    pub port: u16,
    pub tcp: bool,
    /// Replies and `/listen` updates go to this UDP port on the sender (unless `/udpReplyPort`).
    pub reply_port: u16,
    /// Plain-text commands over UDP ("/go", "/cue/5/start").
    pub text_enabled: bool,
    pub text_port: u16,
    /// Local address to listen on.
    pub bind: String,
    /// Empty = every client may view, edit and control.
    #[serde(default)]
    pub passcodes: Vec<Passcode>,
}

impl Default for OscSettings {
    fn default() -> Self {
        OscSettings { enabled: false, port: 53000, tcp: true, reply_port: 53001, text_enabled: true, text_port: 53535, bind: "0.0.0.0".into(), passcodes: Vec::new() }
    }
}

/// Global Override Controls: switch whole kinds of input and output off at once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overrides {
    pub osc_in: bool,
    pub osc_out: bool,
    pub midi_in: bool,
    pub msc_in: bool,
    pub dmx_in: bool,
    pub audio_out: bool,
}

impl Default for Overrides {
    fn default() -> Self {
        Overrides { osc_in: true, osc_out: true, midi_in: true, msc_in: true, dmx_in: true, audio_out: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSettings {
    /// Ignore a second GO within this many seconds (0 = off).
    pub double_go_protection: f32,
    /// How long Panic takes to fade everything out.
    pub panic_duration: f32,
    /// Fade time of a plain Stop.
    pub stop_fade: f32,
    #[serde(default)]
    pub osc: OscSettings,
    #[serde(default)]
    pub overrides: Overrides,
    /// Seed for shuffles and random groups (sessions are repeatable for testing).
    #[serde(default)]
    pub random_seed: u64,
}

impl Default for WorkspaceSettings {
    fn default() -> Self {
        WorkspaceSettings { double_go_protection: 0.3, panic_duration: 1.0, stop_fade: 0.2, osc: OscSettings::default(), overrides: Overrides::default(), random_seed: 0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub lists: Vec<CueList>,
    #[serde(default)]
    pub carts: Vec<CueCart>,
    #[serde(default)]
    pub settings: WorkspaceSettings,
    #[serde(default)]
    pub audio_patch: AudioPatch,
    #[serde(default)]
    pub network_patches: Vec<NetworkPatch>,
    /// How this venue connects: Local, Network, DMX or Custom, DMX output and custom endpoints.
    #[serde(default)]
    pub connections: ConnectionProfile,
    #[serde(default)]
    pub next_id: u32,
}

impl Default for Workspace {
    fn default() -> Self {
        Workspace {
            id: "workspace".into(),
            name: "Main workspace".into(),
            lists: vec![CueList { id: 1, name: "Main Cue List".into(), cues: Vec::new() }],
            carts: vec![CueCart { id: 2, name: "Cart".into(), columns: 4, cues: Vec::new() }],
            settings: WorkspaceSettings::default(),
            audio_patch: AudioPatch::default(),
            network_patches: vec![NetworkPatch { name: "QLab (this computer)".into(), host: "127.0.0.1".into(), port: 53000 }],
            connections: ConnectionProfile::default(),
            next_id: 2,
        }
    }
}

/// Which collection a cue lives in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Container {
    List(usize),
    Cart(usize),
}

/// Where a cue sits: its collection, the group it is inside (if any) and its index there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loc {
    pub container: Container,
    pub parent: Option<CueId>,
    pub index: usize,
}

fn find_in(cues: &[Cue], id: CueId) -> Option<&Cue> {
    for c in cues {
        if c.id == id {
            return Some(c);
        }
        if let Some(f) = find_in(c.children(), id) {
            return Some(f);
        }
    }
    None
}

fn find_in_mut(cues: &mut [Cue], id: CueId) -> Option<&mut Cue> {
    for c in cues.iter_mut() {
        if c.id == id {
            return Some(c);
        }
        if let CueAction::Group { children, .. } = &mut c.action {
            if let Some(f) = find_in_mut(children, id) {
                return Some(f);
            }
        }
    }
    None
}

fn locate_in(cues: &[Cue], id: CueId, container: Container, parent: Option<CueId>) -> Option<Loc> {
    for (i, c) in cues.iter().enumerate() {
        if c.id == id {
            return Some(Loc { container, parent, index: i });
        }
        if let Some(l) = locate_in(c.children(), id, container, Some(c.id)) {
            return Some(l);
        }
    }
    None
}

fn walk<'a>(cues: &'a [Cue], depth: usize, out: &mut Vec<(usize, &'a Cue)>) {
    for c in cues {
        out.push((depth, c));
        walk(c.children(), depth + 1, out);
    }
}

impl Workspace {
    pub fn all_cues(&self) -> Vec<&Cue> {
        let mut out = Vec::new();
        for l in &self.lists {
            walk(&l.cues, 0, &mut out);
        }
        for c in &self.carts {
            walk(&c.cues, 0, &mut out);
        }
        out.into_iter().map(|(_, c)| c).collect()
    }
    /// The rows of a cue list or cart, groups followed by their children (with depth).
    pub fn rows(&self, c: Container) -> Vec<(usize, &Cue)> {
        let mut out = Vec::new();
        if let Some(cues) = self.container(c) {
            walk(cues, 0, &mut out);
        }
        out
    }
    pub fn container(&self, c: Container) -> Option<&Vec<Cue>> {
        match c {
            Container::List(i) => self.lists.get(i).map(|l| &l.cues),
            Container::Cart(i) => self.carts.get(i).map(|l| &l.cues),
        }
    }
    pub fn container_mut(&mut self, c: Container) -> Option<&mut Vec<Cue>> {
        match c {
            Container::List(i) => self.lists.get_mut(i).map(|l| &mut l.cues),
            Container::Cart(i) => self.carts.get_mut(i).map(|l| &mut l.cues),
        }
    }
    pub fn find(&self, id: CueId) -> Option<&Cue> {
        self.lists.iter().find_map(|l| find_in(&l.cues, id)).or_else(|| self.carts.iter().find_map(|c| find_in(&c.cues, id)))
    }
    pub fn find_mut(&mut self, id: CueId) -> Option<&mut Cue> {
        for l in self.lists.iter_mut() {
            if let Some(c) = find_in_mut(&mut l.cues, id) {
                return Some(c);
            }
        }
        for l in self.carts.iter_mut() {
            if let Some(c) = find_in_mut(&mut l.cues, id) {
                return Some(c);
            }
        }
        None
    }
    pub fn find_number(&self, number: &str) -> Option<&Cue> {
        if number.is_empty() {
            return None;
        }
        self.all_cues().into_iter().find(|c| c.cue_number == number)
    }
    pub fn locate(&self, id: CueId) -> Option<Loc> {
        for (i, l) in self.lists.iter().enumerate() {
            if let Some(x) = locate_in(&l.cues, id, Container::List(i), None) {
                return Some(x);
            }
        }
        for (i, l) in self.carts.iter().enumerate() {
            if let Some(x) = locate_in(&l.cues, id, Container::Cart(i), None) {
                return Some(x);
            }
        }
        None
    }
    /// The cues next to this one (in its group, or at the top of its list / cart).
    pub fn siblings(&self, loc: &Loc) -> &[Cue] {
        match loc.parent {
            Some(p) => self.find(p).map(|c| c.children()).unwrap_or(&[]),
            None => self.container(loc.container).map(|v| v.as_slice()).unwrap_or(&[]),
        }
    }
    pub fn next_sibling(&self, id: CueId) -> Option<CueId> {
        let loc = self.locate(id)?;
        self.siblings(&loc).get(loc.index + 1).map(|c| c.id)
    }
    /// The next free id (unique across the whole workspace).
    pub fn take_id(&mut self) -> CueId {
        let max = self.all_cues().iter().map(|c| c.id).max().unwrap_or(0).max(self.lists.iter().map(|l| l.id).max().unwrap_or(0)).max(self.carts.iter().map(|l| l.id).max().unwrap_or(0));
        self.next_id = self.next_id.max(max) + 1;
        self.next_id
    }
    /// A cue number after the last whole number in the workspace.
    pub fn next_number(&self) -> String {
        let n = self.all_cues().iter().filter_map(|c| c.cue_number.parse::<f32>().ok()).fold(0.0f32, f32::max);
        format!("{}", n.floor() as i64 + 1)
    }
    /// Cue numbers used more than once.
    pub fn duplicate_numbers(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut dup = Vec::new();
        for c in self.all_cues() {
            if !c.cue_number.is_empty() && !seen.insert(c.cue_number.clone()) && !dup.contains(&c.cue_number) {
                dup.push(c.cue_number.clone());
            }
        }
        dup
    }
    /// Remove a cue (anywhere). Returns it.
    pub fn remove(&mut self, id: CueId) -> Option<Cue> {
        let loc = self.locate(id)?;
        let v = match loc.parent {
            Some(p) => self.find_mut(p)?.children_mut()?,
            None => self.container_mut(loc.container)?,
        };
        Some(v.remove(loc.index))
    }
    /// Insert a cue after `after` (in the same place), or at the end of `container`.
    pub fn insert_after(&mut self, after: Option<CueId>, container: Container, cue: Cue) {
        if let Some(loc) = after.and_then(|a| self.locate(a)) {
            let v = match loc.parent {
                Some(p) => self.find_mut(p).and_then(|c| c.children_mut()),
                None => self.container_mut(loc.container),
            };
            if let Some(v) = v {
                v.insert(loc.index + 1, cue);
                return;
            }
        }
        if let Some(v) = self.container_mut(container) {
            v.push(cue);
        }
    }
    /// Move a cue up (-1) or down (+1) among its siblings.
    pub fn shift(&mut self, id: CueId, by: i32) {
        let Some(loc) = self.locate(id) else { return };
        let v = match loc.parent {
            Some(p) => self.find_mut(p).and_then(|c| c.children_mut()),
            None => self.container_mut(loc.container),
        };
        if let Some(v) = v {
            let j = loc.index as i32 + by;
            if j >= 0 && (j as usize) < v.len() {
                v.swap(loc.index, j as usize);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_field_names_in_json() {
        let mut c = Cue::new(7, "32.5", "SFX Thunder", CueAction::Audio(AudioParams { file: "thunder.wav".into(), ..Default::default() }));
        c.continue_mode = ContinueMode::AutoFollow;
        c.second_trigger = SecondTrigger::HardStopAndRestart;
        let j = serde_json::to_value(&c).unwrap();
        assert_eq!(j["cueNumber"], "32.5");
        assert_eq!(j["type"], "audio");
        assert_eq!(j["file"], "thunder.wav");
        assert_eq!(j["continueMode"], "auto_follow");
        assert_eq!(j["secondTrigger"], "hard_stop_and_restart");
        assert_eq!(j["skipIfDisarmed"], false);
        let back: Cue = serde_json::from_value(j).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn groups_nest_and_can_be_found() {
        let mut ws = Workspace::default();
        let g = Cue::new(10, "5", "Storm", CueAction::Group { mode: GroupMode::Playlist { crossfade: 1.0, looped: true, shuffle: false }, children: vec![Cue::new(11, "5.1", "Rain", CueAction::Memo), Cue::new(12, "5.2", "Wind", CueAction::Memo)] });
        ws.lists[0].cues.push(g);
        ws.lists[0].cues.push(Cue::new(13, "6", "After", CueAction::Memo));
        assert_eq!(ws.find(12).unwrap().name, "Wind");
        assert_eq!(ws.locate(12).unwrap().parent, Some(10));
        assert_eq!(ws.next_sibling(11), Some(12));
        assert_eq!(ws.next_sibling(12), None);
        assert_eq!(ws.next_sibling(10), Some(13));
        assert_eq!(ws.rows(Container::List(0)).iter().map(|(d, c)| (*d, c.id)).collect::<Vec<_>>(), vec![(0, 10), (1, 11), (1, 12), (0, 13)]);
        assert!(ws.take_id() > 13);
        let j = serde_json::to_string(&ws).unwrap();
        assert!(j.contains("\"mode\":\"playlist\"") && j.contains("\"loop\":true"));
        assert_eq!(serde_json::from_str::<Workspace>(&j).unwrap(), ws);
        assert_eq!(ws.remove(11).unwrap().name, "Rain");
        assert_eq!(ws.find(10).unwrap().children().len(), 1);
    }
}
