// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The app's side of show control. The cue engine itself lives in the separate
//! `stagecraft-showcontrol` crate (workspace, cue lists, carts, the cue state machine, the OSC
//! bridge). This module keeps:
//! - the show-network and device settings saved with the project (`Project.show.settings`),
//! - the cue format of Stagecraft 0.7 (read only, converted to a workspace when a project opens),
//! - [`Runtime`]: everything about the running show that isn't saved (engine, bridge, sound,
//!   network, stage holds, live lighting and the operator screen's state).

use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use stagecraft_showcontrol::bridge::Bridge;
pub use stagecraft_showcontrol::engine::{CueState, Effect, Engine, Event, Flags};
pub use stagecraft_showcontrol::model::{
    AudioParams, Container, ContinueMode, Cue, CueAction, CueId, CueList, Curve, GroupMode, LightLevel, MidiKind, MidiTrigger, MoveTarget, Route, SecondTrigger, StageMove, Workspace,
};
pub use stagecraft_showcontrol::Command;
pub use stagecraft_showcontrol::model::SpacebarMode;

/// An earlier lighting state for Lighting Back: None = the scene's own levels.
pub type LightEntry = stagecraft_showcontrol::lighting::LightEntry<Option<Vec<(f32, [f32; 3])>>>;
pub type LightHistory = stagecraft_showcontrol::lighting::LightingHistory<Option<Vec<(f32, [f32; 3])>>>;
/// The lighting label before any lighting cue has run.
pub const SCENE_AS_SAVED: &str = "Scene as saved";

/// Show-network and device settings (saved with the project).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShowSettings {
    pub osc_out_host: String,
    pub osc_out_port: u16,
    /// Stagecraft 0.7's own OSC listener (now replaced by the workspace's OSC bridge).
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

// ---------------------------------------------------------------------------- 0.7 cues

/// Stagecraft 0.7 cue kinds (only read, to convert older projects).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LegacyKind {
    Audio(LegacyAudio),
    Fade { target: u32, volume_db: f32, rate: Option<f32>, stop: bool },
    Scenic { scene: Option<usize>, moves: Vec<StageMove> },
    Lighting { look: Vec<LightLevel> },
    Group { children: Vec<u32> },
    Stop { target: u32 },
    Network { host: String, port: u16, address: String, args: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LegacyAudio {
    pub file: String,
    #[serde(default)]
    pub embedded: Option<String>,
    pub volume_db: f32,
    pub pan: f32,
    pub route: Route,
    pub start: f32,
    pub end: f32,
    pub looped: bool,
    pub fade_in: f32,
    pub fade_out: f32,
    pub curve: Curve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LegacyFollow {
    #[default]
    None,
    AutoContinue,
    AutoFollow,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LegacyCue {
    pub id: u32,
    pub number: String,
    pub name: String,
    pub kind: LegacyKind,
    pub pre_wait: f32,
    pub duration: f32,
    pub post_wait: f32,
    pub follow: LegacyFollow,
    #[serde(default)]
    pub midi: Option<MidiTrigger>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
}

/// `Project.show`: device / network settings, plus 0.7 cues still to be converted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Show {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<LegacyCue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cart: Vec<LegacyCue>,
    #[serde(default)]
    pub settings: ShowSettings,
    #[serde(default)]
    pub next_id: u32,
}

fn convert(c: &LegacyCue, all: &[LegacyCue]) -> Cue {
    let action = match &c.kind {
        LegacyKind::Audio(a) => CueAction::Audio(AudioParams {
            file: a.file.clone(),
            embedded: a.embedded.clone(),
            volume_db: a.volume_db,
            pan: a.pan,
            route: a.route,
            start: a.start,
            end: a.end,
            looped: a.looped,
            fade_in: a.fade_in,
            fade_out: a.fade_out,
            curve: a.curve,
        }),
        LegacyKind::Fade { target, volume_db, rate, stop } => CueAction::Fade { target: *target, volume_db: *volume_db, rate: *rate, stop: *stop },
        LegacyKind::Scenic { scene, moves } => CueAction::Stage { scene: *scene, moves: moves.clone() },
        LegacyKind::Lighting { look } => CueAction::Lighting { look: look.clone() },
        // 0.7 groups pointed at other cues: start them together with Start cues in a timeline.
        LegacyKind::Group { children } => CueAction::Group {
            mode: GroupMode::Timeline,
            children: children
                .iter()
                .enumerate()
                .map(|(k, id)| {
                    let name = all.iter().find(|x| x.id == *id).map(|x| format!("Start {} {}", x.number, x.name)).unwrap_or_else(|| "Start".into());
                    Cue::new(100_000 + c.id * 100 + k as u32, "", &name, CueAction::Start { target: *id })
                })
                .collect(),
        },
        LegacyKind::Stop { target } => CueAction::Stop { target: *target, hard: false },
        LegacyKind::Network { host, port, address, args } => CueAction::Network { patch: String::new(), host: host.clone(), port: *port, address: address.clone(), args: args.clone() },
    };
    let mut n = Cue::new(c.id, &c.number, &c.name, action);
    n.pre_wait = c.pre_wait;
    n.duration = c.duration;
    n.post_wait = c.post_wait;
    n.continue_mode = match c.follow {
        LegacyFollow::None => ContinueMode::DoNotContinue,
        LegacyFollow::AutoContinue => ContinueMode::AutoContinue,
        LegacyFollow::AutoFollow => ContinueMode::AutoFollow,
    };
    n.triggers.midi = c.midi;
    n.notes = c.notes.clone();
    n.color = c.color;
    n
}

impl Show {
    /// Turn 0.7 cues into a workspace (None when there are none).
    pub fn take_legacy(&mut self) -> Option<Workspace> {
        if self.cues.is_empty() && self.cart.is_empty() {
            return None;
        }
        let all: Vec<LegacyCue> = self.cues.iter().chain(self.cart.iter()).cloned().collect();
        let mut ws = Workspace::default();
        ws.lists[0].cues = self.cues.iter().map(|c| convert(c, &all)).collect();
        ws.carts[0].cues = self.cart.iter().map(|c| convert(c, &all)).collect();
        ws.network_patches.insert(0, stagecraft_showcontrol::model::NetworkPatch { name: "Test target".into(), host: self.settings.osc_out_host.clone(), port: self.settings.osc_out_port });
        ws.audio_patch.foh = self.settings.foh_device.clone();
        ws.audio_patch.monitor = self.settings.monitor_device.clone();
        ws.next_id = 0;
        ws.take_id();
        self.cues.clear();
        self.cart.clear();
        Some(ws)
    }
}

/// Convert an opened project's 0.7 cues (if any) into its workspace.
pub fn upgrade(p: &mut Project) {
    let has_ws = p.workspace.lists.iter().any(|l| !l.cues.is_empty()) || p.workspace.carts.iter().any(|c| !c.cues.is_empty());
    if let Some(ws) = p.show.take_legacy() {
        if !has_ws {
            p.workspace = ws;
        }
    }
    // 0.8 projects: keep the connections they had switched on.
    let s = &p.show.settings;
    let c = &mut p.workspace.connections;
    if c.mode == stagecraft_showcontrol::connections::ConnectionMode::Local && c.custom.is_empty() && (p.workspace.settings.osc.enabled || s.artnet_enabled || s.sacn_enabled) {
        c.mode = stagecraft_showcontrol::connections::ConnectionMode::Custom;
        c.custom_osc = p.workspace.settings.osc.enabled;
        c.custom_dmx_in = s.artnet_enabled || s.sacn_enabled;
    }
    if s.midi_enabled {
        c.midi = true;
    }
    if p.workspace.lists.is_empty() {
        p.workspace.lists.push(CueList { id: 1, name: "Main Cue List".into(), cues: Vec::new() });
    }
}

// ---------------------------------------------------------------------------- runtime

/// A stage value gliding to a new position (stage cues, OSC fly commands).
#[derive(Clone, Debug)]
pub struct LiveMove {
    pub what: MoveTarget,
    pub from: f32,
    pub to: f32,
    pub t: f32,
    pub dur: f32,
    /// The cue instance moving it (0 = an OSC command).
    pub inst: u64,
    pub paused: bool,
}

/// Lighting crossfade towards a look.
#[derive(Clone, Debug)]
pub struct LightFade {
    pub from: Vec<(f32, [f32; 3])>,
    pub to: Vec<(f32, [f32; 3])>,
    pub t: f32,
    pub dur: f32,
    pub inst: u64,
    pub paused: bool,
}

/// Values the show holds on stage instead of the scene's saved ones.
#[derive(Clone, Debug, Default)]
pub struct Hold {
    pub batten_h: Vec<Option<f32>>,
    pub batten_open: Vec<Option<f32>>,
    pub revolve: Option<f32>,
    pub pit: Option<f32>,
    pub lift: Option<f32>,
    /// Lamps, bells and telephones switched by cues, by piece id.
    pub props: HashMap<u32, f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Basics,
    Triggers,
    Action,
}

/// A sound waiting to be decoded before it can start.
#[derive(Clone, Debug)]
pub struct PendingSound {
    pub inst: u64,
    pub cue: CueId,
    pub offset: f32,
    pub audition: bool,
    /// Not before this time (a linked cue's sound offset).
    pub at: f64,
}

/// Everything about the running show that isn't saved.
pub struct Runtime {
    pub engine: Engine,
    pub bridge: Bridge,
    pub audio: Option<crate::audio::AudioSystem>,
    pub net: crate::net::Net,
    pub midi_parser: crate::midi::Parser,
    /// Cue instance → sound voice.
    pub voices: HashMap<u64, u64>,
    pub pending: Vec<PendingSound>,
    pub moves: Vec<LiveMove>,
    pub light_fade: Option<LightFade>,
    /// Earlier lighting states for Lighting Back (Backspace / Shift+Left).
    pub light_history: LightHistory,
    /// What produced the lighting showing now (a cue label, or the scene as saved).
    pub light_label: String,
    /// Live levels and colours shown instead of the scene's, per fixture.
    pub lights: Option<Vec<(f32, [f32; 3])>>,
    pub hold: Hold,
    /// Structures the show is moving or holding, by their id.
    pub structs: HashMap<String, crate::structcue::Held>,
    /// Where cues have the moving lights.
    pub poses: crate::lightpose::PoseRun,
    pub timeline: crate::timeline::Timeline,
    /// The Show workspace (operator screen) is showing.
    pub operator: bool,
    /// Show Mode: editing locked; GO, stop and panic still work.
    pub show_mode: bool,
    /// Which list or cart the table shows (GO acts on the last list shown).
    pub container: Container,
    pub active_list: usize,
    pub sel: Option<CueId>,
    pub search: String,
    pub load_time: f32,
    pub tab: InspectorTab,
    pub settings_open: bool,
    /// Lighting grand master (0..1).
    pub grand_master: f32,
    pub sound_master: f32,
    pub log: std::collections::VecDeque<String>,
    pub out_devices: Vec<String>,
    pub midi_devices: Vec<String>,
    pub midi_learn: Option<CueId>,
    pub last_check: f64,
    pub warnings: Vec<String>,
    pub live: crate::livestage::LiveStage,
    pub collapsed: Vec<CueId>,
    /// DMX output (Art-Net / sACN / USB DMX).
    pub dmx_out: crate::dmxout::DmxSender,
    /// Replies from custom endpoints (filled by background sends).
    pub custom_results: crate::custom::Results,
    /// Last result per custom endpoint (name → worked?, message).
    pub custom_status: HashMap<String, (bool, String)>,
    /// Results of the Venue tab's Test Connection.
    pub conn_test: Vec<(String, bool, String)>,
    /// Rehearsal / Live Add Sound: allow adding sound cues while in Show Mode.
    pub live_add: bool,
    /// A just-added sound cue being set up in the quick window.
    pub quick_cue: Option<CueId>,
    /// The Show Player is in its own window.
    pub player_detached: bool,
    /// The detached Show Player's own stage preview.
    pub player_view: crate::livestage::LiveStage,
    /// Started with --show-player: the window is only the Show Player.
    pub standalone: bool,
    /// Asking before closing while the show runs.
    pub close_prompt: bool,
    pub quit_ok: bool,
    pub help_open: bool,
    pub help_chapter: usize,
    pub help_search: String,
    /// When the show timer started (first GO), in app seconds.
    pub show_started: Option<f64>,
}

impl Default for Runtime {
    fn default() -> Self {
        Runtime {
            engine: Engine::with_seed(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)),
            bridge: Bridge::default(),
            audio: None,
            net: Default::default(),
            midi_parser: Default::default(),
            voices: HashMap::new(),
            pending: Vec::new(),
            moves: Vec::new(),
            light_fade: None,
            light_history: LightHistory::default(),
            light_label: SCENE_AS_SAVED.into(),
            lights: None,
            hold: Hold::default(),
            structs: HashMap::new(),
            poses: Default::default(),
            timeline: Default::default(),
            operator: false,
            show_mode: false,
            container: Container::List(0),
            active_list: 0,
            sel: None,
            search: String::new(),
            load_time: 0.0,
            tab: InspectorTab::Basics,
            settings_open: false,
            grand_master: 1.0,
            sound_master: 1.0,
            log: Default::default(),
            out_devices: Vec::new(),
            midi_devices: Vec::new(),
            midi_learn: None,
            last_check: -10.0,
            warnings: Vec::new(),
            live: Default::default(),
            collapsed: Vec::new(),
            dmx_out: Default::default(),
            custom_results: Default::default(),
            custom_status: HashMap::new(),
            conn_test: Vec::new(),
            live_add: false,
            quick_cue: None,
            player_detached: false,
            player_view: crate::livestage::LiveStage { preset: crate::app::CamPreset::Director, ..Default::default() },
            standalone: false,
            close_prompt: false,
            quit_ok: false,
            help_open: false,
            help_chapter: 0,
            help_search: String::new(),
            show_started: None,
        }
    }
}

impl Runtime {
    /// Anything running (cues, moves, fades, sound).
    pub fn is_running(&self) -> bool {
        self.engine.is_running() || !self.moves.is_empty() || self.light_fade.is_some() || self.audio.as_ref().map(|a| !a.mixer.lock().unwrap().voices.is_empty()).unwrap_or(false)
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.log.push_front(s.into());
        self.log.truncate(200);
    }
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
    lights.iter().enumerate().map(|(i, l)| live.as_ref().and_then(|v| v.get(i).copied()).unwrap_or((l.intensity, l.color))).collect()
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

    #[test]
    fn a_0_7_project_converts_to_a_workspace() {
        let json = r#"{"cues":[
            {"id":1,"number":"1","name":"Thunder","kind":{"Audio":{"file":"t.wav","embedded":null,"volume_db":-3.0,"pan":0.0,"route":"Foh","start":0.0,"end":0.0,"looped":false,"fade_in":0.0,"fade_out":1.0,"curve":"SCurve"}},"pre_wait":0.5,"duration":0.0,"post_wait":0.0,"follow":"AutoContinue","midi":null,"notes":"n","color":null},
            {"id":2,"number":"2","name":"Both","kind":{"Group":{"children":[1]}},"pre_wait":0.0,"duration":0.0,"post_wait":0.0,"follow":"None"}
        ],"cart":[],"settings":{"osc_out_host":"10.0.0.5","osc_out_port":53000,"osc_in_enabled":false,"osc_in_port":53100,"artnet_enabled":false,"sacn_enabled":false,"bind_ip":"0.0.0.0","dmx_live":true,"midi_enabled":false,"midi_device":"","msc_device":1,"foh_device":"","monitor_device":""},"next_id":2}"#;
        let mut s: Show = serde_json::from_str(json).unwrap();
        let ws = s.take_legacy().unwrap();
        let c = &ws.lists[0].cues[0];
        assert_eq!((c.cue_number.as_str(), c.continue_mode, c.pre_wait), ("1", ContinueMode::AutoContinue, 0.5));
        assert!(matches!(&c.action, CueAction::Audio(a) if a.file == "t.wav" && a.volume_db == -3.0));
        assert!(matches!(&ws.lists[0].cues[1].action, CueAction::Group { children, .. } if matches!(children[0].action, CueAction::Start { target: 1 })));
        assert!(s.cues.is_empty());
        assert_eq!(ws.network_patches[0].host, "10.0.0.5");
        // Saved again, the old cue fields are gone.
        assert!(!serde_json::to_string(&s).unwrap().contains("\"cues\""));
    }
}

#[cfg(test)]
mod local_audio_tests {
    use super::*;
    use crate::audio::{Mixer, PlayOpts};
    use std::sync::Arc;

    /// Local sound cues through the real mixer (no network, no device): an auto-follow sound
    /// starts the next cue when it has played out, and a broken sound keeps the chain's timing.
    #[test]
    fn local_sound_cues_sequence_through_the_mixer() {
        let mut ws = Workspace::default();
        ws.settings.double_go_protection = 0.0;
        let mut a = Cue::new(1, "1", "Door", CueAction::Audio(AudioParams { file: "door.wav".into(), ..Default::default() }));
        a.continue_mode = ContinueMode::AutoFollow;
        let mut b = Cue::new(2, "2", "Missing", CueAction::Audio(AudioParams { file: "missing.wav".into(), ..Default::default() }));
        b.duration = 0.5;
        b.continue_mode = ContinueMode::AutoFollow;
        let c = Cue::new(3, "3", "After", CueAction::Memo);
        ws.lists[0].cues = vec![a, b, c];
        let clip = Arc::new(crate::audio::Clip { data: vec![0.1; 2 * 4800], rate: 48_000, secs: 0.1 });
        let mut e = Engine::default();
        e.set_flags(2, Flags { broken: Some("sound file not found".into()), ..Default::default() });
        let mut m = Mixer::default();
        let mut voices: HashMap<u64, u64> = HashMap::new();
        e.command(&ws, Command::Go { list: 0 });
        let mut buf = vec![0f32; 960];
        let mut t: f64 = 0.0;
        let mut started_3 = None;
        while t < 1.0 {
            for fx in e.drain_effects() {
                if let Effect::Start { inst, .. } = fx {
                    let o = PlayOpts { gain: 1.0, pan: 0.0, route: Route::Foh, start: 0.0, end: 0.0, looped: false, fade_in: 0.0, fade_out: 0.0, curve: Curve::Linear };
                    voices.insert(inst, m.play(1, clip.clone(), &o));
                    e.set_length(inst, clip.secs);
                }
            }
            m.render(&[Route::Foh], &mut buf);
            let done: Vec<u64> = voices.iter().filter(|(_, v)| !m.is_playing(**v)).map(|(i, _)| *i).collect();
            for i in done {
                voices.remove(&i);
                e.action_finished(i);
            }
            e.tick(&ws, 0.01);
            t += 0.01;
            if started_3.is_none() && e.status(3).0 != CueState::Idle {
                started_3 = Some(t);
            }
        }
        let s = started_3.expect("the chain reached cue 3");
        assert!((s - 0.6).abs() < 0.05, "0.1 s of sound + 0.5 s kept by the broken cue, got {s}");
    }
}
