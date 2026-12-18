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
    /// A practical prop on the stage (0 = off, 1 = on), by its piece id.
    Prop(u32),
    /// A hazer, fogger or other equipment (0..1), by its place in the rig.
    Equipment(usize),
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
    /// Movers and follow spots: where it points and how its beam is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pose: Option<LightPose>,
}

/// How a moving light or follow spot is set. `iris` and `fx` are the host's own numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LightPose {
    pub target: [f32; 3],
    pub beam: f32,
    pub edge: f32,
    #[serde(default)]
    pub gobo: u8,
    #[serde(default)]
    pub iris: u8,
    #[serde(default)]
    pub track: Option<u32>,
    #[serde(default)]
    pub fx: u8,
    #[serde(default)]
    pub prism: bool,
    /// Barn doors: the ring's turn and the four doors (top, bottom, left, right), degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barn: Option<[f32; 5]>,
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
    /// A sound and a lighting look fired together by one GO, each with its own offset.
    LinkedAudioLighting {
        audio: AudioParams,
        #[serde(default)]
        look: Vec<LightLevel>,
        /// Seconds after the action starts before the sound plays.
        #[serde(default, rename = "soundOffset")]
        sound_offset: f32,
        /// Seconds after the action starts before the lights begin to change.
        #[serde(default, rename = "lightOffset")]
        light_offset: f32,
        /// How long the lighting crossfade takes.
        #[serde(default = "three", rename = "lightFade")]
        light_fade: f32,
    },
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

fn three() -> f32 {
    3.0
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
            CueAction::LinkedAudioLighting { .. } => "Sound + Lights",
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
            CueAction::LinkedAudioLighting { .. } => "🔗",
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
    /// The sound this cue plays (audio cues and linked sound + lighting cues).
    pub fn audio(&self) -> Option<&AudioParams> {
        match self {
            CueAction::Audio(a) | CueAction::LinkedAudioLighting { audio: a, .. } => Some(a),
            _ => None,
        }
    }
    pub fn audio_mut(&mut self) -> Option<&mut AudioParams> {
        match self {
            CueAction::Audio(a) | CueAction::LinkedAudioLighting { audio: a, .. } => Some(a),
            _ => None,
        }
    }
    /// The lighting look this cue fades to (lighting cues and linked cues).
    pub fn look(&self) -> Option<&Vec<LightLevel>> {
        match self {
            CueAction::Lighting { look } | CueAction::LinkedAudioLighting { look, .. } => Some(look),
            _ => None,
        }
    }
    pub fn look_mut(&mut self) -> Option<&mut Vec<LightLevel>> {
        match self {
            CueAction::Lighting { look } | CueAction::LinkedAudioLighting { look, .. } => Some(look),
            _ => None,
        }
    }
    pub fn is_linked(&self) -> bool {
        matches!(self, CueAction::LinkedAudioLighting { .. })
    }
    pub fn target(&self) -> Target {
        match self {
            CueAction::Audio(a) | CueAction::LinkedAudioLighting { audio: a, .. } => Target::File(a.file.clone()),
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
    /// Sound from this cue keeps playing when later cues fire (false = it stops or fades
    /// out when Space fires the next cue).
    #[serde(default = "yes")]
    pub keep_audio_playing: bool,
    /// Fade-out time when the sound is stopped by the next GO (0 = stop at once).
    #[serde(default = "one")]
    pub stop_fade_duration: f32,
    /// Linked (sound and lighting fire together) or separate.
    #[serde(default)]
    pub link_mode: LinkMode,
    /// The partner cue it was linked with or separated from (to link them again).
    #[serde(default)]
    pub linked_cue_id: Option<CueId>,
}

fn one() -> f32 {
    1.0
}

/// Whether a cue's sound and lighting fire together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LinkMode {
    Linked,
    #[default]
    Separate,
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
            keep_audio_playing: true,
            stop_fade_duration: 1.0,
            link_mode: LinkMode::Separate,
            linked_cue_id: None,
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
    /// What kind of cue it is, as called on the book: Lx, Snd or Mov.
    pub fn prefix(&self) -> &'static str {
        match self.action {
            CueAction::Lighting { .. } => "Lx",
            CueAction::Audio(_) | CueAction::Fade { .. } => "Snd",
            CueAction::LinkedAudioLighting { .. } => "Lx+Snd",
            CueAction::Stage { .. } => "Mov",
            _ => "",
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
    /// What Space (GO) does when sound marked "stop on next" is playing.
    #[serde(default)]
    pub spacebar: SpacebarMode,
    /// Crossfade time of Lighting Back (0 = snap).
    #[serde(default = "half")]
    pub light_back_fade: f32,
    /// Which key steps the lighting back.
    #[serde(default)]
    pub light_back_key: BackKey,
}

fn half() -> f32 {
    0.5
}

/// Space (GO) and sound set to stop on the next cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SpacebarMode {
    /// One press: the sound fades out as the next cue fires.
    #[default]
    StopAndGo,
    /// Two presses: the first stops the sound (the next cue stays on standby), the second fires it.
    StopThenGo,
}

impl SpacebarMode {
    pub fn label(self) -> &'static str {
        match self {
            SpacebarMode::StopAndGo => "Stop sound and GO (one press)",
            SpacebarMode::StopThenGo => "Stop sound, then GO (two presses)",
        }
    }
}

/// The Lighting Back key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BackKey {
    #[default]
    Both,
    Backspace,
    ShiftLeft,
}

impl BackKey {
    pub fn label(self) -> &'static str {
        match self {
            BackKey::Both => "Backspace or Shift+Left",
            BackKey::Backspace => "Backspace",
            BackKey::ShiftLeft => "Shift+Left",
        }
    }
}

impl Default for WorkspaceSettings {
    fn default() -> Self {
        WorkspaceSettings { double_go_protection: 0.3, panic_duration: 1.0, stop_fade: 0.2, osc: OscSettings::default(), overrides: Overrides::default(), random_seed: 0, spacebar: SpacebarMode::StopAndGo, light_back_fade: 0.5, light_back_key: BackKey::Both }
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

/// A cue number without "Lx", "Cue", "Snd" and so on in front.
pub fn clean_number(n: &str) -> String {
    let t = n.trim().to_lowercase();
    let k = t.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    if matches!(t[..k].trim(), "" | "lx" | "lxq" | "q" | "cue" | "snd" | "sq" | "mov" | "lx cue" | "sound" | "c") { t[k..].replace(' ', "") } else { t }
}

/// Cue number order: 27, 27.1, 27.5, 27a, 27b, 28, 102b.
pub fn number_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    fn key(n: &str) -> (u64, String, u64) {
        let n = clean_number(n);
        let whole: String = n.chars().take_while(|c| c.is_ascii_digit()).collect();
        let rest = &n[whole.len()..];
        let dec: String = rest.strip_prefix('.').unwrap_or("").chars().take_while(|c| c.is_ascii_digit()).collect();
        let tail: String = rest.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit()).to_string();
        (whole.parse().unwrap_or(u64::MAX), tail, format!("{dec:0<6}").chars().take(6).collect::<String>().parse().unwrap_or(0))
    }
    key(a).cmp(&key(b))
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
        let want = clean_number(number);
        self.all_cues().into_iter().find(|c| c.cue_number == number).or_else(|| self.all_cues().into_iter().find(|c| !c.cue_number.is_empty() && clean_number(&c.cue_number) == want))
    }
    /// The next free sub-cue of a cue: 27 gives 27.1 (decimal) or 27a (letters).
    pub fn sub_number(&self, of: &str, letters: bool) -> String {
        let root = of.trim().trim_end_matches(|c: char| c.is_ascii_alphabetic());
        let root = if letters { root } else { root.split('.').next().unwrap_or(root) };
        let free = |n: &String| self.find_number(n).is_none();
        if letters {
            if let Some(n) = ('a'..='z').map(|c| format!("{root}{c}")).find(free) {
                return n;
            }
        }
        (1..).map(|k| format!("{root}.{k}")).find(free).unwrap_or_default()
    }
    /// Put the cues of a list in number order (27, 27.5, 27a, 28). Cues with no number stay
    /// after the one they follow.
    pub fn sort_numbers(&mut self, c: Container) {
        let Some(v) = self.container_mut(c) else { return };
        let mut key = String::new();
        let mut keyed: Vec<(String, Cue)> = v
            .drain(..)
            .map(|c| {
                if !c.cue_number.is_empty() {
                    key = c.cue_number.clone();
                }
                (key.clone(), c)
            })
            .collect();
        keyed.sort_by(|a, b| number_cmp(&a.0, &b.0));
        v.extend(keyed.into_iter().map(|x| x.1));
    }
    /// Number a list by scene: 101, 102… in the first scene, 201… once a cue goes to the
    /// second. Sub-cues keep their letter or decimal.
    pub fn number_by_scene(&mut self, c: Container) {
        let Some(v) = self.container_mut(c) else { return };
        let (mut scene, mut n, mut last) = (1, 0, String::new());
        for c in v.iter_mut() {
            if let CueAction::Stage { scene: Some(s), .. } = c.action {
                if s + 1 != scene {
                    (scene, n, last) = (s + 1, 0, String::new());
                }
            }
            let whole: String = c.cue_number.chars().take_while(|x| x.is_ascii_digit()).collect();
            let sub = c.cue_number[whole.len()..].to_string();
            if sub.is_empty() || whole != last || n == 0 {
                n += 1;
            }
            last = whole;
            c.cue_number = format!("{}{sub}", scene * 100 + n);
        }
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
        // 102b and 27.5 count too.
        let n = self.all_cues().iter().filter_map(|c| c.cue_number.trim_end_matches(|x: char| x.is_ascii_alphabetic()).parse::<f32>().ok()).fold(0.0f32, f32::max);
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
    /// The cue a sound or lighting cue would link with: the partner it was separated from,
    /// else the cue of the other kind right after it, else right before it.
    pub fn link_partner(&self, id: CueId) -> Option<CueId> {
        let c = self.find(id)?;
        let sound = matches!(c.action, CueAction::Audio(_));
        let light = matches!(c.action, CueAction::Lighting { .. });
        if !sound && !light {
            return None;
        }
        let fits = |o: &Cue| if sound { matches!(o.action, CueAction::Lighting { .. }) } else { matches!(o.action, CueAction::Audio(_)) };
        if let Some(p) = c.linked_cue_id.and_then(|p| self.find(p)).filter(|p| fits(p)) {
            return Some(p.id);
        }
        let loc = self.locate(id)?;
        let sib = self.siblings(&loc);
        if let Some(n) = sib.get(loc.index + 1).filter(|o| fits(o)) {
            return Some(n.id);
        }
        loc.index.checked_sub(1).and_then(|i| sib.get(i)).filter(|o| fits(o)).map(|o| o.id)
    }

    /// Link a sound cue and a lighting cue into one cue that a single GO fires (the sound
    /// cue keeps its place, number and timing; the lighting cue is folded into it).
    pub fn link(&mut self, id: CueId) -> Result<CueId, String> {
        let partner = self.link_partner(id).ok_or_else(|| "Put a lighting cue next to this sound cue (or a sound cue next to this lighting cue), then link them.".to_string())?;
        let a = self.find(id).cloned().ok_or("cue not found")?;
        let b = self.find(partner).cloned().ok_or("cue not found")?;
        let (sound, light) = if matches!(a.action, CueAction::Audio(_)) { (a, b) } else { (b, a) };
        let CueAction::Audio(audio) = sound.action.clone() else { return Err("no sound cue".into()) };
        let CueAction::Lighting { look } = light.action.clone() else { return Err("no lighting cue".into()) };
        self.remove(light.id);
        let c = self.find_mut(sound.id).ok_or("cue not found")?;
        c.action = CueAction::LinkedAudioLighting { audio, look, sound_offset: 0.0, light_offset: light.pre_wait.max(0.0), light_fade: light.duration.max(0.0) };
        c.link_mode = LinkMode::Linked;
        c.linked_cue_id = Some(light.id);
        c.duration = 0.0;
        if c.notes.is_empty() {
            c.notes = light.notes.clone();
        }
        Ok(sound.id)
    }

    /// Split a linked cue back into a sound cue and a separate lighting cue (right after it,
    /// with its own GO). Returns (sound cue, lighting cue).
    pub fn separate(&mut self, id: CueId) -> Result<(CueId, CueId), String> {
        let c = self.find(id).cloned().ok_or("cue not found")?;
        let CueAction::LinkedAudioLighting { audio, look, sound_offset, light_offset, light_fade } = c.action.clone() else {
            return Err("only a linked sound + lighting cue can be separated".into());
        };
        let light_id = match c.linked_cue_id {
            Some(l) if self.find(l).is_none() && l != id => l,
            _ => self.take_id(),
        };
        let number = if c.cue_number.is_empty() {
            String::new()
        } else {
            [".5", ".1", ".2", ".3", ".4", ".6", ".7", ".8", ".9"].iter().map(|s| format!("{}{s}", c.cue_number)).find(|n| self.find_number(n).is_none()).unwrap_or_else(|| self.next_number())
        };
        let mut l = Cue::new(light_id, &number, &format!("{} (lights)", c.name), CueAction::Lighting { look });
        l.pre_wait = light_offset;
        l.duration = light_fade;
        l.link_mode = LinkMode::Separate;
        l.linked_cue_id = Some(id);
        l.color = c.color;
        let s = self.find_mut(id).ok_or("cue not found")?;
        s.action = CueAction::Audio(audio);
        s.pre_wait += sound_offset;
        s.link_mode = LinkMode::Separate;
        s.linked_cue_id = Some(light_id);
        let container = self.locate(id).map(|l| l.container).unwrap_or(Container::List(0));
        self.insert_after(Some(id), container, l);
        self.next_id = self.next_id.max(light_id);
        Ok((id, light_id))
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
    fn link_and_separate_sound_and_lighting() {
        let mut ws = Workspace::default();
        let mut s = Cue::new(1, "4", "Thunder", CueAction::Audio(AudioParams { file: "thunder.wav".into(), ..Default::default() }));
        s.keep_audio_playing = false;
        let mut l = Cue::new(2, "5", "Lightning flash", CueAction::Lighting { look: vec![LightLevel { name: "Cyc".into(), intensity: 1.0, color: [1.0, 1.0, 1.0], pose: None }] });
        l.duration = 0.5;
        l.pre_wait = 0.2;
        ws.lists[0].cues = vec![s, l, Cue::new(3, "6", "After", CueAction::Memo)];
        assert_eq!(ws.link_partner(2), Some(1), "a lighting cue finds the sound before it");
        let id = ws.link(2).unwrap();
        assert_eq!(id, 1);
        let c = ws.find(1).unwrap();
        assert_eq!(c.link_mode, LinkMode::Linked);
        assert!(!c.keep_audio_playing, "the sound cue's own settings are kept");
        assert!(matches!(&c.action, CueAction::LinkedAudioLighting { light_offset, light_fade, look, .. } if *light_offset == 0.2 && *light_fade == 0.5 && look.len() == 1));
        assert_eq!(ws.lists[0].cues.len(), 2, "the lighting cue was folded in");
        let j = serde_json::to_value(c).unwrap();
        assert_eq!(j["type"], "linked_audio_lighting");
        assert_eq!(j["linkMode"], "linked");
        assert_eq!(j["lightFade"], 0.5);
        assert_eq!(serde_json::from_value::<Cue>(j).unwrap(), *c);

        let (s, l) = ws.separate(1).unwrap();
        assert_eq!((s, l), (1, 2), "the lighting cue gets its old id back");
        let rows: Vec<String> = ws.lists[0].cues.iter().map(|c| format!("{} {}", c.cue_number, c.action.type_name())).collect();
        assert_eq!(rows, vec!["4 Audio", "4.5 Lighting", "6 Memo"]);
        assert_eq!(ws.find(2).unwrap().linked_cue_id, Some(1));
        assert_eq!(ws.find(2).unwrap().duration, 0.5);
        assert!(ws.link(3).is_err(), "a memo has nothing to link with");
        assert_eq!(ws.link(1).unwrap(), 1, "linking again uses the remembered partner");
    }

    #[test]
    fn older_cues_keep_playing_by_default() {
        let j = serde_json::json!({"id": 1, "cueNumber": "1", "name": "Bed", "type": "audio", "file": "bed.wav"});
        let c: Cue = serde_json::from_value(j).unwrap();
        assert!(c.keep_audio_playing);
        assert_eq!(c.link_mode, LinkMode::Separate);
        let s: WorkspaceSettings = serde_json::from_value(serde_json::json!({"doubleGoProtection": 0.3, "panicDuration": 1.0, "stopFade": 0.2})).unwrap();
        assert_eq!(s.spacebar, SpacebarMode::StopAndGo);
        assert_eq!(s.light_back_fade, 0.5);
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

    #[test]
    fn sub_cues_have_decimals_or_letters_and_sort_where_they_belong() {
        let mut ws = Workspace::default();
        for (i, n) in ["28", "27", "102b", "27.5", "27a", "102a"].iter().enumerate() {
            ws.lists[0].cues.push(Cue::new(100 + i as u64 as CueId, n, n, CueAction::Memo));
        }
        assert_eq!((ws.sub_number("27", false), ws.sub_number("27", true)), ("27.1".to_string(), "27b".to_string()));
        assert_eq!((ws.sub_number("102a", true), ws.sub_number("27.5", false)), ("102c".to_string(), "27.1".to_string()));
        ws.sort_numbers(Container::List(0));
        let got: Vec<&str> = ws.lists[0].cues.iter().map(|c| c.cue_number.as_str()).collect();
        assert_eq!(got, ["27", "27.5", "27a", "28", "102a", "102b"]);
        assert_eq!(ws.find_number("Lx 27.5").map(|c| c.cue_number.as_str()), Some("27.5"));
        assert_eq!(ws.find_number("LX102B").map(|c| c.cue_number.as_str()), Some("102b"));
        ws.lists[0].cues[3].action = CueAction::Stage { scene: Some(1), moves: vec![] };
        ws.number_by_scene(Container::List(0));
        let got: Vec<&str> = ws.lists[0].cues.iter().map(|c| c.cue_number.as_str()).collect();
        assert_eq!(got, ["101", "101.5", "101a", "201", "202a", "202b"]);
    }
}
