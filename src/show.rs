// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Show control: the cue list and cue cart saved with the project, and the cue engine
//! (GO, pre-wait, action, post-wait, auto-continue / auto-follow, pause, panic) that plays
//! audio, fades, scenic moves, lighting looks, groups, stops and network messages.

use crate::model::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Follow {
    /// Waits for the next GO.
    #[default]
    None,
    /// Fires the next cue when this cue's post-wait ends (counted from its action start).
    AutoContinue,
    /// Fires the next cue when this cue's action finishes.
    AutoFollow,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Curve {
    Linear,
    #[default]
    SCurve,
    Exponential,
}

impl Curve {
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
    pub const ALL: [Curve; 3] = [Curve::Linear, Curve::SCurve, Curve::Exponential];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioCue {
    /// Path of the sound file (absolute, or next to the project file).
    pub file: String,
    /// The sound itself, kept inside the project (base64), so the project travels alone.
    #[serde(default)]
    pub embedded: Option<String>,
    pub volume_db: f32,
    pub pan: f32,
    pub route: Route,
    /// Start / end trim in seconds (end 0 = the end of the file).
    pub start: f32,
    pub end: f32,
    pub looped: bool,
    pub fade_in: f32,
    pub fade_out: f32,
    pub curve: Curve,
}

impl Default for AudioCue {
    fn default() -> Self {
        AudioCue { file: String::new(), embedded: None, volume_db: 0.0, pan: 0.0, route: Route::Foh, start: 0.0, end: 0.0, looped: false, fade_in: 0.0, fade_out: 0.0, curve: Curve::SCurve }
    }
}

/// Something on stage a scenic cue moves.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum MoveTarget {
    /// Fly bar trim (by index in the scene's fly lines).
    BattenHeight(usize),
    /// Curtain / tabs opening (0 closed .. 1 open).
    BattenOpen(usize),
    Revolve,
    PitLift,
    StageLift,
    /// A motorised winch's cable (by rig item id).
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CueKind {
    Audio(AudioCue),
    /// Ramp the volume and/or playback rate (pitch) of an audio cue (0 = every playing sound).
    Fade { target: u32, volume_db: f32, rate: Option<f32>, stop: bool },
    /// Change to a saved scene layout and/or move flies, curtains, revolve, lifts and winches.
    Scenic { scene: Option<usize>, moves: Vec<StageMove> },
    /// Crossfade to a recorded lighting look.
    Lighting { look: Vec<LightLevel> },
    /// Fire these cues together.
    Group { children: Vec<u32> },
    /// Stop a cue (0 = everything) with a short fade.
    Stop { target: u32 },
    /// Send an OSC message over the network (QLab, Eos, MultiPlay, SCS, Companion...).
    Network { host: String, port: u16, address: String, args: String },
}

impl CueKind {
    pub fn label(&self) -> &'static str {
        match self {
            CueKind::Audio(_) => "Audio",
            CueKind::Fade { .. } => "Fade",
            CueKind::Scenic { .. } => "Stage",
            CueKind::Lighting { .. } => "Lighting",
            CueKind::Group { .. } => "Group",
            CueKind::Stop { .. } => "Stop",
            CueKind::Network { .. } => "Network",
        }
    }
    pub fn icon(&self) -> &'static str {
        match self {
            CueKind::Audio(_) => "🔊",
            CueKind::Fade { .. } => "📉",
            CueKind::Scenic { .. } => "🎭",
            CueKind::Lighting { .. } => "💡",
            CueKind::Group { .. } => "🗂",
            CueKind::Stop { .. } => "⏹",
            CueKind::Network { .. } => "📡",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidiKind {
    Note,
    Cc,
}

/// A MIDI note or controller that fires a cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiTrigger {
    pub kind: MidiKind,
    /// 0 = any channel, else 1-16.
    pub channel: u8,
    pub number: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub id: u32,
    pub number: String,
    pub name: String,
    pub kind: CueKind,
    pub pre_wait: f32,
    /// Fade / move time (audio: ignored, the file sets it).
    pub duration: f32,
    pub post_wait: f32,
    pub follow: Follow,
    #[serde(default)]
    pub midi: Option<MidiTrigger>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShowSettings {
    pub osc_out_host: String,
    pub osc_out_port: u16,
    pub osc_in_enabled: bool,
    pub osc_in_port: u16,
    pub artnet_enabled: bool,
    pub sacn_enabled: bool,
    /// Local address to listen on ("0.0.0.0" = every network, "127.0.0.1" = this computer only).
    pub bind_ip: String,
    /// Let incoming DMX drive the fixtures in the 3D view.
    pub dmx_live: bool,
    pub midi_enabled: bool,
    pub midi_device: String,
    /// MSC device id this app answers to (0x7F = all-call answers always).
    pub msc_device: u8,
    pub foh_device: String,
    pub monitor_device: String,
}

impl Default for ShowSettings {
    fn default() -> Self {
        ShowSettings {
            osc_out_host: "127.0.0.1".into(),
            osc_out_port: 53000,
            osc_in_enabled: false,
            osc_in_port: 53100,
            artnet_enabled: false,
            sacn_enabled: false,
            bind_ip: "0.0.0.0".into(),
            dmx_live: true,
            midi_enabled: false,
            midi_device: String::new(),
            msc_device: 1,
            foh_device: String::new(),
            monitor_device: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Show {
    pub cues: Vec<Cue>,
    /// Cue cart pads (spot effects).
    #[serde(default)]
    pub cart: Vec<Cue>,
    #[serde(default)]
    pub settings: ShowSettings,
    #[serde(default)]
    pub next_id: u32,
}

impl Show {
    pub fn find(&self, id: u32) -> Option<&Cue> {
        self.cues.iter().chain(self.cart.iter()).find(|c| c.id == id)
    }
    pub fn take_id(&mut self) -> u32 {
        let max = self.cues.iter().chain(self.cart.iter()).map(|c| c.id).max().unwrap_or(0);
        self.next_id = self.next_id.max(max) + 1;
        self.next_id
    }
    /// The next free cue number after the last whole number in the list.
    pub fn next_number(&self) -> String {
        let n = self.cues.iter().filter_map(|c| c.number.parse::<f32>().ok()).fold(0.0f32, f32::max);
        format!("{}", n.floor() as i64 + 1)
    }
}

/// A cue being run.
#[derive(Clone, Debug)]
pub struct Active {
    pub cue: u32,
    pub t: f32,
    pub started: bool,
    pub finished: bool,
    pub followed: bool,
    /// Audio voice playing it.
    pub voice: Option<u64>,
    /// Action length in seconds (audio: the file's trimmed length; loops: None = endless).
    pub length: Option<f32>,
    /// Fired by another cue (auto-follow / group): keeps the playhead where it is.
    #[allow(dead_code)]
    pub chained: bool,
}

/// A stage value gliding to a new position (scenic cues, OSC fly commands).
#[derive(Clone, Debug)]
pub struct LiveMove {
    pub what: MoveTarget,
    pub from: f32,
    pub to: f32,
    pub t: f32,
    pub dur: f32,
}

/// Lighting crossfade towards a look.
#[derive(Clone, Debug)]
pub struct LightFade {
    pub from: Vec<(f32, [f32; 3])>,
    pub to: Vec<(f32, [f32; 3])>,
    pub t: f32,
    pub dur: f32,
}

/// Values the show is holding on stage instead of the scene's saved ones.
#[derive(Clone, Debug, Default)]
pub struct Hold {
    pub batten_h: Vec<Option<f32>>,
    pub batten_open: Vec<Option<f32>>,
    pub revolve: Option<f32>,
    pub pit: Option<f32>,
    pub lift: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerTab {
    #[default]
    List,
    Cart,
    Network,
}

/// Everything about the running show that isn't saved.
#[derive(Default)]
pub struct Runtime {
    pub playhead: usize,
    pub active: Vec<Active>,
    pub paused: bool,
    pub moves: Vec<LiveMove>,
    pub light_fade: Option<LightFade>,
    /// Live levels and colours shown instead of the scene's (cue lighting), per fixture.
    pub lights: Option<Vec<(f32, [f32; 3])>>,
    pub hold: Hold,
    /// Selected cue: (in the cart?, index).
    pub sel: Option<(bool, usize)>,
    pub tab: DrawerTab,
    pub drawer: bool,
    pub audio: Option<crate::audio::AudioSystem>,
    pub net: crate::net::Net,
    pub midi_parser: crate::midi::Parser,
    pub log: std::collections::VecDeque<String>,
    /// Sound output devices (for the Network tab's lists).
    pub out_devices: Vec<String>,
    pub midi_devices: Vec<String>,
    /// Waiting for a MIDI note / CC to become this cue's trigger.
    pub midi_learn: Option<u32>,
}

impl Runtime {
    pub fn is_running(&self) -> bool {
        !self.active.is_empty() || !self.moves.is_empty() || self.light_fade.is_some()
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.log.push_front(s.into());
        self.log.truncate(200);
    }
}

/// The playhead's next position after firing cue `i`: skip cues that the chain fires itself.
pub fn next_playhead(cues: &[Cue], i: usize) -> usize {
    let mut j = i + 1;
    while j < cues.len() && j > 0 && cues[j - 1].follow != Follow::None {
        j += 1;
    }
    j.min(cues.len())
}

/// Linear dB to gain (-60 dB and below = silent).
pub fn db_to_gain(db: f32) -> f32 {
    if db <= -59.9 {
        0.0
    } else {
        10f32.powf(db / 20.0)
    }
}

/// Current levels of every fixture: live overlay if any, else the scene's.
pub fn current_levels(lights: &[Light], live: &Option<Vec<(f32, [f32; 3])>>) -> Vec<(f32, [f32; 3])> {
    lights
        .iter()
        .enumerate()
        .map(|(i, l)| live.as_ref().and_then(|v| v.get(i).copied()).unwrap_or((l.intensity, l.color)))
        .collect()
}

/// A look applied to this rig: fixtures matched by name, others keep their current values.
pub fn look_for_rig(look: &[LightLevel], lights: &[Light], cur: &[(f32, [f32; 3])]) -> Vec<(f32, [f32; 3])> {
    lights
        .iter()
        .enumerate()
        .map(|(i, l)| {
            look.iter()
                .find(|x| x.name == l.name)
                .or_else(|| look.get(i).filter(|x| x.name.is_empty()))
                .map(|x| (x.intensity, x.color))
                .unwrap_or_else(|| cur.get(i).copied().unwrap_or((l.intensity, l.color)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(id: u32, follow: Follow) -> Cue {
        Cue {
            id,
            number: id.to_string(),
            name: String::new(),
            kind: CueKind::Stop { target: 0 },
            pre_wait: 0.0,
            duration: 0.0,
            post_wait: 0.0,
            follow,
            midi: None,
            notes: String::new(),
            color: None,
        }
    }

    #[test]
    fn playhead_skips_chained_cues() {
        let cues = vec![cue(1, Follow::AutoContinue), cue(2, Follow::AutoFollow), cue(3, Follow::None), cue(4, Follow::None)];
        assert_eq!(next_playhead(&cues, 0), 3);
        assert_eq!(next_playhead(&cues, 3), 4);
    }

    #[test]
    fn looks_match_fixtures_by_name() {
        let lights = vec![Light { name: "A".into(), ..Default::default() }, Light { name: "B".into(), ..Default::default() }];
        let cur = vec![(0.1, [1.0; 3]), (0.2, [1.0; 3])];
        let look = vec![LightLevel { name: "B".into(), intensity: 0.9, color: [1.0, 0.0, 0.0] }];
        let r = look_for_rig(&look, &lights, &cur);
        assert_eq!(r[0], (0.1, [1.0; 3]));
        assert_eq!(r[1], (0.9, [1.0, 0.0, 0.0]));
        assert_eq!(db_to_gain(0.0), 1.0);
        assert_eq!(db_to_gain(-60.0), 0.0);
    }

    #[test]
    fn older_projects_have_an_empty_show() {
        let s: Show = serde_json::from_str("{\"cues\":[]}").unwrap();
        assert!(s.cart.is_empty());
        assert_eq!(s.settings.osc_out_port, 53000);
    }
}
