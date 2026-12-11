// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The host side of show control: each frame it feeds the cue engine (the separate
//! `stagecraft-showcontrol` crate) with time, OSC, MIDI and keyboard commands, then carries
//! out the engine's effects with Stagecraft's own drivers – the sound mixer, stage moves,
//! lighting crossfades and OSC out – and reports back when sounds end.

use crate::app::*;
use crate::audio::{PlayOpts, Source};
use crate::model::*;
use crate::osc::{OscArg, OscMsg};
use crate::show::*;
use stagecraft_showcontrol::command::HostRequest;
use std::path::PathBuf;

impl App {
    // ------------------------------------------------------------------ audio files

    /// Where a cue's sound comes from, and the key it is decoded under.
    pub fn audio_source(&self, cue_id: CueId, a: &AudioParams) -> Option<(String, Source)> {
        if let Some(e) = &a.embedded {
            let ext = PathBuf::from(&a.file).extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            return Some((format!("embedded:{cue_id}:{}", e.len()), Source::Bytes(crate::audio::b64_decode(e), ext)));
        }
        if a.file.is_empty() {
            return None;
        }
        Some((self.find_sound(&a.file).to_string_lossy().to_string(), Source::File(self.find_sound(&a.file))))
    }

    /// A sound file's path, or the same name next to the project file.
    fn find_sound(&self, file: &str) -> PathBuf {
        let p = PathBuf::from(file);
        if p.exists() {
            return p;
        }
        let name = p.file_name().map(|n| n.to_owned()).unwrap_or_default();
        self.project_dir.as_ref().map(|d| d.join(&name)).filter(|q| q.exists()).unwrap_or(p)
    }

    /// Start decoding every audio cue's sound so GO is instant.
    pub fn preload_audio(&mut self) {
        let srcs: Vec<(String, Source)> = self
            .project
            .workspace
            .all_cues()
            .into_iter()
            .filter_map(|c| c.action.audio().and_then(|a| self.audio_source(c.id, a)))
            .collect();
        if srcs.is_empty() {
            return;
        }
        let au = self.show_rt.audio.get_or_insert_with(Default::default);
        for (k, s) in srcs {
            au.load(&k, s);
        }
    }

    // ------------------------------------------------------------------ commands

    /// Send a command to the cue engine.
    pub fn cmd(&mut self, c: Command) {
        let ws = &self.project.workspace;
        self.show_rt.engine.command(ws, c);
    }

    /// GO on the active cue list.
    pub fn go(&mut self) {
        let list = self.show_rt.active_list.min(self.project.workspace.lists.len().saturating_sub(1));
        self.cmd(Command::Go { list });
    }

    pub fn panic(&mut self, now: f64) {
        self.cmd(Command::Panic);
        // Sounds that belong to no cue (test tones) go too.
        if let Some(a) = &self.show_rt.audio {
            let d = self.project.workspace.settings.panic_duration;
            a.mixer.lock().unwrap().fade(None, 0.0, None, d.max(0.05), Curve::Linear, true);
        }
        self.show_rt.moves.clear();
        self.show_rt.light_fade = None;
        self.show_rt.poses.stop(None);
        self.notify("Panic: everything fading out (Esc again = stop now)", now);
    }

    /// A new project: stop everything and start the show from the top.
    pub fn reset_show(&mut self) {
        if let Some(a) = &self.show_rt.audio {
            a.mixer.lock().unwrap().stop(None);
        }
        let ws = &self.project.workspace;
        self.show_rt.engine = Engine::default();
        self.show_rt.engine.rewind(ws);
        self.show_rt.voices.clear();
        self.show_rt.pending.clear();
        self.reset_stage();
        self.history.clear();
        self.show_rt.sel = None;
        self.show_rt.container = Container::List(0);
        self.show_rt.active_list = 0;
        self.project_dir = None;
    }

    /// Back to the scene as saved: drop held stage positions and live lighting.
    pub fn reset_stage(&mut self) {
        self.show_rt.light_history.clear();
        self.show_rt.light_label = SCENE_AS_SAVED.into();
        self.show_rt.hold = Hold::default();
        self.show_rt.structs.clear();
        self.show_rt.poses = Default::default();
        self.show_rt.lights = None;
        self.show_rt.moves.clear();
        self.show_rt.light_fade = None;
    }

    /// A look made of the levels and colours showing now.
    pub fn record_look(&self) -> Vec<LightLevel> {
        let lights = &self.state().lights;
        let poses = &self.show_rt.poses;
        current_levels(lights, &self.show_rt.lights)
            .into_iter()
            .zip(lights.iter())
            .enumerate()
            .map(|(n, ((i, c), l))| LightLevel { name: l.name.clone(), intensity: i, color: c, pose: crate::lightpose::moves(l.kind).then(|| poses.now(n).unwrap_or_else(|| crate::lightpose::of(l))) })
            .collect()
    }

    // ------------------------------------------------------------------ stage moves

    /// The value on stage right now of something a stage cue moves.
    pub fn stage_value(&self, w: MoveTarget) -> f32 {
        match w {
            MoveTarget::BattenHeight(i) => self.disp.batten_h.get(i).copied().unwrap_or(0.0),
            MoveTarget::BattenOpen(i) => self.disp.batten_open.get(i).copied().unwrap_or(0.0),
            MoveTarget::Revolve => self.disp.revolve,
            MoveTarget::PitLift => self.disp.pit,
            MoveTarget::StageLift => self.disp.lift,
            MoveTarget::Winch(id) => self.project.rig.iter().find(|r| r.id == id).map(|r| r.drop).unwrap_or(0.0),
            MoveTarget::Prop(id) => self.show_rt.hold.props.get(&id).copied().unwrap_or_else(|| self.state().pieces.iter().find(|p| p.id == id).and_then(|p| p.practical).map(|k| k.on).unwrap_or(0.0)),
            MoveTarget::Equipment(i) => current_levels(&self.state().lights, &self.show_rt.lights).get(i).map(|x| x.0).unwrap_or(0.0),
        }
    }

    fn set_stage_value(&mut self, w: MoveTarget, v: f32) {
        let n = self.state().battens.len();
        let h = &mut self.show_rt.hold;
        h.batten_h.resize(n, None);
        h.batten_open.resize(n, None);
        match w {
            MoveTarget::BattenHeight(i) if i < n && i < self.disp.batten_h.len() => {
                h.batten_h[i] = Some(v);
                self.disp.batten_h[i] = v;
            }
            MoveTarget::BattenOpen(i) if i < n && i < self.disp.batten_open.len() => {
                h.batten_open[i] = Some(v);
                self.disp.batten_open[i] = v;
            }
            MoveTarget::Revolve => {
                h.revolve = Some(v);
                self.disp.revolve = v;
            }
            MoveTarget::PitLift => {
                h.pit = Some(v);
                self.disp.pit = v;
            }
            MoveTarget::StageLift => {
                h.lift = Some(v);
                self.disp.lift = v;
            }
            MoveTarget::Prop(id) => {
                h.props.insert(id, v.clamp(0.0, 1.0));
            }
            MoveTarget::Equipment(i) => {
                let mut now = current_levels(&self.state().lights, &self.show_rt.lights);
                if let Some(x) = now.get_mut(i) {
                    x.0 = v.clamp(0.0, 1.0);
                    self.show_rt.lights = Some(now);
                }
            }
            MoveTarget::Winch(id) => {
                if let Some(r) = self.project.rig.iter_mut().find(|r| r.id == id) {
                    r.drop = v.max(0.0);
                }
            }
            _ => {}
        }
    }

    /// Glide something on stage to a value over `secs` (started `t0` seconds in).
    pub fn move_stage(&mut self, what: MoveTarget, to: f32, secs: f32, inst: u64, t0: f32) {
        let from = self.stage_value(what);
        self.show_rt.moves.retain(|m| m.what != what);
        if secs <= t0 {
            self.set_stage_value(what, to);
        } else {
            self.show_rt.moves.push(LiveMove { what, from, to, t: t0, dur: secs, inst, paused: false });
        }
    }

    // ------------------------------------------------------------------ every frame

    pub fn show_frame(&mut self, ctx: &egui::Context, dt: f32, now: f64) {
        self.net_poll(now);
        // OSC bridge (QLab-style): on only when the venue's connection mode allows it.
        let eff = self.connections_live();
        if !self.test_mode {
            let mut s = self.project.workspace.settings.osc.clone();
            s.enabled = eff.osc;
            self.show_rt.bridge.apply(&s);
        }
        // DMX out: the rig's live levels to real fixtures.
        if eff.dmx_out && !self.test_mode {
            let u = self.dmx_universes();
            let cfg = self.project.workspace.connections.dmx_out.clone();
            self.show_rt.dmx_out.tick(&cfg, &u, now, false);
        }
        // Results from custom endpoints.
        let results: Vec<(String, bool, String)> = std::mem::take(&mut *self.show_rt.custom_results.lock().unwrap());
        for (name, ok, msg) in results {
            self.show_rt.net.logline(now, "OUT", format!("{name}: {}{msg}", if ok { "" } else { "FAILED " }));
            if !ok {
                self.show_rt.note(format!("{name}: {msg}"));
            }
            if let Some(t) = self.show_rt.conn_test.iter_mut().find(|t| t.0 == name) {
                *t = (name.clone(), ok, msg.clone());
            }
            self.show_rt.custom_status.insert(name, (ok, msg));
        }
        let list = self.show_rt.active_list;
        let show_mode = self.show_rt.show_mode;
        let (host, _edited) = {
            let rt = &mut self.show_rt;
            rt.bridge.process(&mut self.project.workspace, &mut rt.engine, show_mode, list)
        };
        for h in host {
            self.host_request(h, now);
        }
        if now - self.show_rt.last_check > 0.5 {
            self.show_rt.last_check = now;
            self.check_cues();
        }
        self.show_rt.engine.sync(&self.project.workspace);
        self.show_rt.engine.tick(&self.project.workspace, dt as f64);
        if self.show_rt.show_started.is_none() && self.show_rt.engine.is_running() {
            self.show_rt.show_started = Some(now);
        }
        self.run_effects(now);
        self.retry_pending(now);
        // Sounds that played out finish their cue.
        let done: Vec<u64> = match &self.show_rt.audio {
            Some(a) => {
                let m = a.mixer.lock().unwrap();
                self.show_rt.voices.iter().filter(|(_, v)| !m.is_playing(**v)).map(|(i, _)| *i).collect()
            }
            None => Vec::new(),
        };
        for inst in done {
            self.show_rt.voices.remove(&inst);
            self.show_rt.engine.action_finished(inst);
        }
        let events = self.show_rt.engine.drain_events();
        for e in &events {
            match e {
                Event::DoubleGoBlocked => self.notify("GO ignored (double-GO protection)", now),
                Event::SoundStoppedForGo { cues, fired } => {
                    let names: Vec<String> = cues.iter().filter_map(|c| self.project.workspace.find(*c)).map(|c| c.label()).collect();
                    let msg = if *fired { format!("Stopped {}", names.join(", ")) } else { format!("Stopped {} – press GO (Space) again for the next cue", names.join(", ")) };
                    self.show_rt.note(msg.clone());
                    self.notify(msg, now);
                }
                Event::Warning(w) => self.notify(w.clone(), now),
                Event::Skipped { cue, reason } => {
                    let n = self.project.workspace.find(*cue).map(|c| c.label()).unwrap_or_default();
                    self.show_rt.note(format!("Skipped {n}: {reason}"));
                }
                Event::Started { cue } => {
                    let n = self.project.workspace.find(*cue).map(|c| c.label()).unwrap_or_default();
                    self.show_rt.note(format!("GO {n}"));
                    if let Some(wait) = self.project.workspace.find(*cue).filter(|c| c.armed).map(|c| c.pre_wait) {
                        self.structure_cue(&cue.to_string(), wait, now);
                    }
                }
                Event::Stopped { cue } => {
                    let id = cue.to_string();
                    for h in self.show_rt.structs.values_mut().filter(|h| h.moving() && h.cue == id) {
                        h.stop();
                    }
                }
                Event::Panic => {
                    // Everything rolling stops where it is.
                    for h in self.show_rt.structs.values_mut().filter(|h| h.moving()) {
                        h.stop();
                    }
                }
                _ => {}
            }
        }
        let ups = stagecraft_showcontrol::command::updates(&self.project.workspace, &events);
        if self.project.workspace.settings.overrides.osc_out {
            self.show_rt.bridge.broadcast(&ups);
        }
        let paused_all = !self.show_rt.engine.active().is_empty() && self.show_rt.engine.active().iter().all(|i| i.state == CueState::Paused);
        if !paused_all {
            self.tick_moves(dt);
        }
        if let Some(a) = &self.show_rt.audio {
            a.mixer.lock().unwrap().master = if self.project.workspace.settings.overrides.audio_out { self.show_rt.sound_master } else { 0.0 };
        }
        if self.show_rt.is_running() || self.show_rt.net.listening() || self.show_rt.bridge.running() || self.show_rt.live.open {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }

    /// Which connections the venue's connection mode switches on right now.
    pub fn connections_live(&self) -> stagecraft_showcontrol::connections::Effective {
        let s = &self.project.show.settings;
        self.project.workspace.connections.effective(s.artnet_enabled || s.sacn_enabled)
    }

    /// The rig's live levels (cue lighting, grand master) as DMX universes.
    pub fn dmx_universes(&self) -> crate::dmxout::Universes {
        let shown = self.shown_project();
        let p = shown.as_ref().unwrap_or(&self.project);
        let st = &p.scenes[p.current.min(p.scenes.len() - 1)].state;
        let pos: Vec<_> = st.lights.iter().map(|l| crate::scene::light_pos(l, &st.battens, &p.rig, &self.disp)).collect();
        crate::dmxout::universes(&st.lights, &pos)
    }

    /// Send a custom cue's message (background thread).
    pub fn send_custom(&mut self, endpoint: &str, message: &str, now: f64) {
        match self.project.workspace.connections.custom.iter().find(|e| e.name == endpoint).cloned() {
            Some(ep) => {
                self.show_rt.net.logline(now, "OUT", format!("{} ← {}", ep.name, message));
                crate::custom::send(&ep, message, &self.show_rt.custom_results);
            }
            None => self.show_rt.note(format!("No custom endpoint called \"{endpoint}\"")),
        }
    }

    /// Flag cues that can't run (broken) or look wrong (warnings) for the engine and the list.
    fn check_cues(&mut self) {
        let eff = self.connections_live();
        let ws = &self.project.workspace;
        let ov = ws.settings.overrides.clone();
        let dups = ws.duplicate_numbers();
        let n_scenes = self.project.scenes.len();
        let mut out: Vec<(CueId, Flags)> = Vec::new();
        let mut warns = Vec::new();
        for c in ws.all_cues() {
            let mut f = Flags { disarmed: !c.armed, ..Default::default() };
            let missing = |t: CueId| t != 0 && ws.find(t).is_none();
            match &c.action {
                CueAction::Audio(a) => {
                    if a.file.is_empty() && a.embedded.is_none() {
                        f.broken = Some("no sound file".into());
                    } else if a.embedded.is_none() && !self.find_sound(&a.file).exists() {
                        f.broken = Some("sound file not found".into());
                    } else if let Some(Err(e)) = self.audio_source(c.id, a).and_then(|(k, _)| self.show_rt.audio.as_ref().and_then(|au| au.clip(&k))) {
                        f.broken = Some(e);
                    }
                    f.overridden = !ov.audio_out;
                }
                CueAction::LinkedAudioLighting { audio: a, look, .. } => {
                    if a.file.is_empty() && a.embedded.is_none() {
                        f.warning = Some("no sound file – lights only".into());
                    } else if a.embedded.is_none() && !self.find_sound(&a.file).exists() {
                        f.broken = Some("sound file not found".into());
                    } else if let Some(Err(e)) = self.audio_source(c.id, a).and_then(|(k, _)| self.show_rt.audio.as_ref().and_then(|au| au.clip(&k))) {
                        f.broken = Some(e);
                    } else if look.is_empty() {
                        f.warning = Some("no look recorded".into());
                    }
                    f.overridden = !ov.audio_out;
                }
                CueAction::Fade { target, .. } | CueAction::Stop { target, .. } if missing(*target) => f.broken = Some("its target cue is gone".into()),
                CueAction::Start { target } | CueAction::Goto { target } | CueAction::Arm { target, .. } if *target == 0 || missing(*target) => f.broken = Some("no target cue".into()),
                CueAction::Stage { scene: Some(s), .. } if *s >= n_scenes => f.broken = Some("that scene no longer exists".into()),
                CueAction::Network { patch, host, .. } => {
                    if patch.is_empty() && host.is_empty() {
                        f.broken = Some("no destination".into());
                    } else if !patch.is_empty() && !ws.network_patches.iter().any(|p| &p.name == patch) {
                        f.broken = Some(format!("no network patch \"{patch}\""));
                    }
                    f.overridden = !ov.osc_out || !eff.network_cues;
                }
                CueAction::Custom { endpoint, .. } => match ws.connections.custom.iter().find(|e| &e.name == endpoint) {
                    None => f.broken = Some(format!("no custom endpoint \"{endpoint}\" (Venue tab › Show Control & Connections)")),
                    Some(e) => f.overridden = !eff.custom || !e.enabled || !ov.osc_out,
                },
                CueAction::Group { children, .. } if children.is_empty() => f.warning = Some("empty group".into()),
                CueAction::Lighting { look } if look.is_empty() => f.warning = Some("no look recorded".into()),
                _ => {}
            }
            if dups.contains(&c.cue_number) {
                f.warning = Some(format!("cue number {} is used twice", c.cue_number));
            }
            if let Some(b) = &f.broken {
                warns.push(format!("✖ {}: {b}", c.label()));
            } else if let Some(w) = &f.warning {
                warns.push(format!("⚠ {}: {w}", c.label()));
            }
            out.push((c.id, f));
        }
        for (id, f) in out {
            self.show_rt.engine.set_flags(id, f);
        }
        self.show_rt.warnings = warns;
    }

    fn run_effects(&mut self, now: f64) {
        for fx in self.show_rt.engine.drain_effects() {
            match fx {
                Effect::Start { inst, cue, offset, audition } => {
                    let Some(c) = self.project.workspace.find(cue).cloned() else { continue };
                    match &c.action {
                        CueAction::Audio(a) => {
                            if let Some((k, s)) = self.audio_source(cue, a) {
                                self.show_rt.audio.get_or_insert_with(Default::default).load(&k, s);
                            }
                            self.show_rt.pending.push(PendingSound { inst, cue, offset, audition, at: 0.0 });
                        }
                        CueAction::LinkedAudioLighting { audio, look, sound_offset, light_offset, light_fade } => {
                            // The sound, after its own offset.
                            match self.audio_source(cue, audio) {
                                Some((k, s)) => {
                                    self.show_rt.audio.get_or_insert_with(Default::default).load(&k, s);
                                    let wait = (sound_offset - offset).max(0.0);
                                    let into = (offset - sound_offset).max(0.0);
                                    self.show_rt.pending.push(PendingSound { inst, cue, offset: into, audition, at: now + wait as f64 });
                                }
                                None => self.show_rt.engine.action_finished(inst),
                            }
                            // The lights (not in an audition), after theirs.
                            if !audition {
                                self.record_light_history(&c.label());
                                let lights = self.state().lights.clone();
                                let from = current_levels(&lights, &self.show_rt.lights);
                                let to = look_for_rig(look, &lights, &from);
                                let t = offset - light_offset;
                                self.poses_go(look, t, *light_fade, inst);
                                if *light_fade <= t {
                                    self.show_rt.lights = Some(to);
                                    self.show_rt.light_fade = None;
                                } else {
                                    self.show_rt.light_fade = Some(LightFade { from, to, t, dur: *light_fade, inst, paused: false });
                                }
                                self.work_mode = false;
                            }
                        }
                        CueAction::Stage { scene, moves } => {
                            if let Some(i) = scene {
                                if *i < self.project.scenes.len() && *i != self.project.current {
                                    self.reset_stage();
                                    let anim = self.animate;
                                    self.animate = true;
                                    self.go_to_scene(*i);
                                    self.animate = anim;
                                }
                            }
                            for m in moves {
                                self.move_stage(m.what, m.value, c.duration, inst, offset);
                            }
                        }
                        CueAction::Lighting { look } => {
                            self.poses_go(look, offset, c.duration, inst);
                            self.record_light_history(&c.label());
                            let lights = self.state().lights.clone();
                            let from = current_levels(&lights, &self.show_rt.lights);
                            let to = look_for_rig(look, &lights, &from);
                            if c.duration <= offset {
                                self.show_rt.lights = Some(to);
                                self.show_rt.light_fade = None;
                            } else {
                                self.show_rt.light_fade = Some(LightFade { from, to, t: offset, dur: c.duration, inst, paused: false });
                            }
                            self.work_mode = false;
                        }
                        CueAction::Network { patch, host, port, address, args } => {
                            let (h, p) = match self.project.workspace.network_patches.iter().find(|x| &x.name == patch) {
                                Some(x) if !patch.is_empty() => (x.host.clone(), x.port),
                                _ => (host.clone(), *port),
                            };
                            let m = OscMsg::new(address, crate::osc::parse_args(args));
                            let txt = format!("→ {h}:{p} {}", m.text());
                            match self.show_rt.net.send_osc(&h, p, &m) {
                                Ok(_) => self.show_rt.net.logline(now, "OUT", txt),
                                Err(e) => {
                                    self.show_rt.net.logline(now, "OUT", format!("{txt}  FAILED: {e}"));
                                    self.show_rt.note(format!("{}: couldn't send ({e})", c.label()));
                                }
                            }
                        }
                        CueAction::Custom { endpoint, message } => {
                            let (e, m) = (endpoint.clone(), message.clone());
                            self.send_custom(&e, &m, now);
                        }
                        _ => {}
                    }
                }
                Effect::Stop { inst, fade, .. } => {
                    if let (Some(v), Some(a)) = (self.show_rt.voices.get(&inst), &self.show_rt.audio) {
                        a.mixer.lock().unwrap().fade_voice(*v, 0.0, fade, Curve::Linear, true);
                    }
                    self.show_rt.pending.retain(|p| p.inst != inst);
                    self.show_rt.moves.retain(|m| m.inst != inst);
                    self.show_rt.poses.stop(Some(inst));
                    if self.show_rt.light_fade.as_ref().map(|f| f.inst == inst).unwrap_or(false) {
                        self.show_rt.light_fade = None;
                    }
                }
                Effect::HardStop { inst, .. } => {
                    if let Some(v) = self.show_rt.voices.remove(&inst) {
                        if let Some(a) = &self.show_rt.audio {
                            a.mixer.lock().unwrap().stop_voice(v);
                        }
                    }
                    self.show_rt.pending.retain(|p| p.inst != inst);
                    self.show_rt.moves.retain(|m| m.inst != inst);
                    self.show_rt.poses.stop(Some(inst));
                    if self.show_rt.light_fade.as_ref().map(|f| f.inst == inst).unwrap_or(false) {
                        self.show_rt.light_fade = None;
                    }
                }
                Effect::StopSound { inst, fade, .. } => {
                    self.show_rt.pending.retain(|p| p.inst != inst);
                    match (self.show_rt.voices.get(&inst), &self.show_rt.audio) {
                        (Some(v), Some(a)) => a.mixer.lock().unwrap().fade_voice(*v, 0.0, fade, Curve::Linear, true),
                        _ => self.show_rt.engine.action_finished(inst),
                    }
                }
                Effect::Pause { inst, .. } | Effect::Resume { inst, .. } => {
                    let p = matches!(fx, Effect::Pause { .. });
                    if let (Some(v), Some(a)) = (self.show_rt.voices.get(&inst), &self.show_rt.audio) {
                        a.mixer.lock().unwrap().pause_voice(*v, p);
                    }
                    for m in self.show_rt.moves.iter_mut().filter(|m| m.inst == inst) {
                        m.paused = p;
                    }
                    if let Some(f) = self.show_rt.light_fade.as_mut().filter(|f| f.inst == inst) {
                        f.paused = p;
                    }
                    self.show_rt.poses.pause(inst, p);
                }
                Effect::Devamp { inst, .. } => {
                    if let (Some(v), Some(a)) = (self.show_rt.voices.get(&inst), &self.show_rt.audio) {
                        a.mixer.lock().unwrap().devamp(*v);
                    }
                }
                Effect::FadeAudio { target, volume_db, rate, secs, curve } => {
                    if let Some(a) = &self.show_rt.audio {
                        a.mixer.lock().unwrap().fade(target, db_to_gain(volume_db), rate, secs, curve, false);
                    }
                }
                Effect::Arm { target, arm } => {
                    if let Some(c) = self.project.workspace.find_mut(target) {
                        c.armed = arm;
                    }
                    self.show_rt.last_check = -10.0;
                }
            }
        }
    }

    /// Start sounds whose files have finished decoding.
    fn retry_pending(&mut self, now: f64) {
        let pending = std::mem::take(&mut self.show_rt.pending);
        let ap = self.project.workspace.audio_patch.clone();
        for p in pending {
            let Some(c) = self.project.workspace.find(p.cue).cloned() else { continue };
            let Some(a) = c.action.audio() else { continue };
            if now < p.at {
                self.show_rt.pending.push(p);
                continue;
            }
            let Some((key, _)) = self.audio_source(c.id, a) else {
                self.show_rt.engine.action_finished(p.inst);
                continue;
            };
            let au = self.show_rt.audio.get_or_insert_with(Default::default);
            match au.clip(&key) {
                None => self.show_rt.pending.push(p),
                Some(Err(e)) => {
                    self.show_rt.note(format!("{}: {e}", c.label()));
                    self.show_rt.engine.action_finished(p.inst);
                }
                Some(Ok(clip)) => {
                    au.start(&ap.foh, &ap.monitor);
                    let route = if p.audition { Route::Monitor } else { a.route };
                    let o = PlayOpts { gain: db_to_gain(a.volume_db), pan: a.pan, route, start: a.start + p.offset, end: a.end, looped: a.looped, fade_in: if p.offset > 0.0 { 0.0 } else { a.fade_in }, fade_out: a.fade_out, curve: a.curve };
                    let v = au.mixer.lock().unwrap().play(c.id, clip.clone(), &o);
                    self.show_rt.voices.insert(p.inst, v);
                    if !a.looped {
                        let end = if a.end > a.start { a.end } else { clip.secs };
                        self.show_rt.engine.set_length(p.inst, (end - a.start - p.offset).max(0.0));
                    }
                }
            }
        }
    }

    fn tick_moves(&mut self, dt: f32) {
        let mut moves = std::mem::take(&mut self.show_rt.moves);
        for m in moves.iter_mut().filter(|m| !m.paused) {
            m.t += dt;
            let x = (m.t / m.dur.max(1e-3)).min(1.0);
            let v = m.from + (m.to - m.from) * Curve::SCurve.shape(x);
            self.set_stage_value(m.what, v);
        }
        moves.retain(|m| m.t < m.dur);
        moves.extend(std::mem::take(&mut self.show_rt.moves));
        self.show_rt.moves = moves;
        if let Some(f) = self.show_rt.light_fade.as_mut() {
            if f.paused {
                return;
            }
            f.t += dt;
            if f.t < 0.0 {
                // A linked cue's lights waiting for their offset.
                return;
            }
            let x = Curve::SCurve.shape((f.t / f.dur.max(1e-3)).min(1.0));
            let v: Vec<(f32, [f32; 3])> = f
                .from
                .iter()
                .zip(f.to.iter())
                .map(|((ia, ca), (ib, cb))| (ia + (ib - ia) * x, [ca[0] + (cb[0] - ca[0]) * x, ca[1] + (cb[1] - ca[1]) * x, ca[2] + (cb[2] - ca[2]) * x]))
                .collect();
            let done = f.t >= f.dur;
            self.show_rt.lights = Some(v);
            if done {
                self.show_rt.light_fade = None;
            }
        }
    }

    // ------------------------------------------------------------------ lighting back

    /// The lighting state showing now (the target of a fade in progress), for the history.
    fn light_state_now(&self) -> Option<Vec<(f32, [f32; 3])>> {
        match &self.show_rt.light_fade {
            Some(f) => Some(f.to.clone()),
            None => self.show_rt.lights.clone(),
        }
    }

    /// Remember what was showing before a lighting change by `label`.
    pub fn record_light_history(&mut self, label: &str) {
        let before = self.light_state_now();
        let was = std::mem::replace(&mut self.show_rt.light_label, label.to_string());
        self.show_rt.light_history.record(was, before);
    }

    /// Lighting Back: fade to the previous lighting state. Sound keeps playing.
    pub fn lighting_back(&mut self, now: f64) {
        match self.show_rt.light_history.back() {
            Some(e) => self.restore_light(e, now),
            None => self.notify("Lighting Back: no earlier lighting state", now),
        }
    }

    /// Go back to one of the earlier lighting states (0 = oldest) listed in Show States.
    pub fn lighting_back_to(&mut self, index: usize, now: f64) {
        if let Some(e) = self.show_rt.light_history.back_to(index) {
            self.restore_light(e, now);
        }
    }

    fn restore_light(&mut self, e: LightEntry, now: f64) {
        let lights = self.state().lights.clone();
        let from = current_levels(&lights, &self.show_rt.lights);
        let to: Vec<(f32, [f32; 3])> = match &e.state {
            Some(v) if v.len() == lights.len() => v.clone(),
            _ => lights.iter().map(|l| (l.intensity, l.color)).collect(),
        };
        let fade = self.project.workspace.settings.light_back_fade.max(0.0);
        if fade <= 0.0 {
            self.show_rt.lights = e.state.clone().filter(|v| v.len() == lights.len());
            self.show_rt.light_fade = None;
        } else {
            self.show_rt.light_fade = Some(LightFade { from, to, t: 0.0, dur: fade, inst: 0, paused: false });
        }
        if e.state.is_some() {
            self.work_mode = false;
        }
        self.show_rt.light_label = e.label.clone();
        self.show_rt.note(format!("Lighting Back → {}", e.label));
        self.notify(format!("Lighting Back → {}", e.label), now);
    }

    // ------------------------------------------------------------------ stage controls from OSC

    fn host_request(&mut self, h: HostRequest, now: f64) {
        match h {
            HostRequest::Scene(n) => {
                let i = n.parse::<usize>().ok().map(|x| x.saturating_sub(1)).or_else(|| self.project.scenes.iter().position(|s| s.name.eq_ignore_ascii_case(&n)));
                if let Some(i) = i.filter(|i| *i < self.project.scenes.len()) {
                    self.reset_stage();
                    self.go_to_scene(i);
                }
            }
            HostRequest::Fly { bar, height, secs } => {
                let i = bar.parse::<usize>().ok().map(|x| x.saturating_sub(1)).or_else(|| self.state().battens.iter().position(|x| x.name.eq_ignore_ascii_case(&bar)));
                if let Some(i) = i.filter(|i| *i < self.state().battens.len()) {
                    let max = self.project.venue.max_trim();
                    self.move_stage(MoveTarget::BattenHeight(i), height.clamp(0.3, max), secs, 0, 0.0);
                }
            }
            HostRequest::Revolve { degrees, secs } => self.move_stage(MoveTarget::Revolve, degrees, secs, 0, 0.0),
            HostRequest::LightLevel { channel, level } => {
                let lights = self.state().lights.clone();
                let mut cur = current_levels(&lights, &self.show_rt.lights);
                if let Some(i) = lights.iter().position(|l| l.dmx.channel == channel) {
                    cur[i].0 = level;
                    self.show_rt.lights = Some(cur);
                    self.work_mode = false;
                }
            }
            HostRequest::LightingBack => self.lighting_back(now),
            HostRequest::Pong(from) => self.notify(format!("Pong {from} – the connection works"), now),
        }
    }

    // ------------------------------------------------------------------ DMX and MIDI in

    fn net_poll(&mut self, now: f64) {
        let universes: Vec<u16> = {
            let mut u: Vec<u16> = self.state().lights.iter().filter(|l| l.kind.footprint() > 0 && l.dmx.address > 0).map(|l| l.dmx.universe).collect();
            u.sort_unstable();
            u.dedup();
            u
        };
        // OSC in is the workspace's OSC bridge now; this listener stays off.
        let mut s = self.project.show.settings.clone();
        s.osc_in_enabled = false;
        // The venue's connection mode decides what listens.
        let eff = self.connections_live();
        if !eff.dmx_in {
            s.artnet_enabled = false;
            s.sacn_enabled = false;
        }
        s.midi_enabled = eff.midi;
        if !self.test_mode {
            self.show_rt.net.apply(&s, &universes);
        }
        let mut bytes: Vec<u8> = Vec::new();
        if let Some(rx) = &self.show_rt.net.midi_rx {
            while let Ok(b) = rx.try_recv() {
                bytes.extend(b);
            }
        }
        if !bytes.is_empty() {
            let evs = self.show_rt.midi_parser.feed(&bytes);
            for e in evs {
                self.show_rt.net.logline(now, "MIDI", e.text());
                self.handle_midi(&e, now);
            }
        }
    }

    fn handle_midi(&mut self, e: &crate::midi::MidiEvent, now: f64) {
        use crate::midi::MidiEvent;
        let ov = self.project.workspace.settings.overrides.clone();
        if let Some(id) = self.show_rt.midi_learn {
            let trig = match e {
                MidiEvent::NoteOn { ch, note, .. } => Some(MidiTrigger { kind: MidiKind::Note, channel: ch + 1, number: *note }),
                MidiEvent::Cc { ch, num, .. } => Some(MidiTrigger { kind: MidiKind::Cc, channel: ch + 1, number: *num }),
                _ => None,
            };
            if let Some(t) = trig {
                if let Some(c) = self.project.workspace.find_mut(id) {
                    c.triggers.midi = Some(t);
                }
                self.show_rt.midi_learn = None;
                self.notify("MIDI trigger learned", now);
                return;
            }
        }
        match e {
            MidiEvent::Msc { device, command, cue, .. } => {
                if !ov.msc_in {
                    return;
                }
                let me = self.project.show.settings.msc_device;
                if *device != me && *device != 0x7F {
                    return;
                }
                let id = cue.as_ref().and_then(|n| self.project.workspace.find_number(n)).map(|c| c.id);
                match (command, id) {
                    (0x01, Some(id)) => self.cmd(Command::GoFrom(id)),
                    (0x01, None) => self.go(),
                    (0x02, Some(id)) => self.cmd(Command::Stop(Some(id))),
                    (0x02, None) => self.cmd(Command::Pause(None)),
                    (0x03, _) => self.cmd(Command::Resume(None)),
                    (0x0A, _) => self.panic(now),
                    (0x0C, _) => self.cmd(Command::Reset),
                    _ => {}
                }
            }
            MidiEvent::NoteOn { ch, note, .. } if ov.midi_in => self.midi_fire(MidiKind::Note, *ch, *note),
            MidiEvent::Cc { ch, num, val } if *val > 0 && ov.midi_in => self.midi_fire(MidiKind::Cc, *ch, *num),
            _ => {}
        }
    }

    fn midi_fire(&mut self, kind: MidiKind, ch: u8, num: u8) {
        let hits: Vec<CueId> = self
            .project
            .workspace
            .all_cues()
            .into_iter()
            .filter(|c| c.triggers.midi.map(|m| m.kind == kind && m.number == num && (m.channel == 0 || m.channel == ch + 1)).unwrap_or(false))
            .map(|c| c.id)
            .collect();
        for id in hits {
            self.cmd(Command::Trigger(id));
        }
    }

    /// Cue hotkeys typed on the keyboard (when nothing else wants the keys).
    pub fn cue_hotkeys(&mut self, ctx: &egui::Context) {
        let typed: Vec<String> = ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Text(t) = e { Some(t.to_lowercase()) } else { None }).collect());
        if typed.is_empty() {
            return;
        }
        let hits: Vec<CueId> = self
            .project
            .workspace
            .all_cues()
            .into_iter()
            .filter(|c| !c.triggers.hotkey.is_empty() && typed.iter().any(|t| *t == c.triggers.hotkey.to_lowercase()))
            .map(|c| c.id)
            .collect();
        for id in hits {
            self.cmd(Command::Trigger(id));
        }
    }

    /// Send a test OSC message.
    pub fn send_test(&mut self, host: &str, port: u16, addr: &str, now: f64) {
        let m = OscMsg::new(addr, vec![OscArg::Str("Stagecraft 3D".into())]);
        let r = self.show_rt.net.send_osc(host, port, &m);
        self.show_rt.net.logline(now, "OUT", format!("{addr} → {host}:{port}{}", r.err().map(|e| format!("  FAILED: {e}")).unwrap_or_default()));
    }

    // ------------------------------------------------------------------ what the views show

    /// The project as the show has it right now (live lighting, grand master, DMX from a
    /// desk), if that differs from the saved scene.
    pub fn shown_project(&self) -> Option<Project> {
        let s = &self.project.show.settings;
        let dmx = s.dmx_live && self.connections_live().dmx_in && self.project.workspace.settings.overrides.dmx_in;
        let inbox = if dmx { Some(self.show_rt.net.inbox.lock().unwrap()) } else { None };
        let have_dmx = inbox.as_ref().map(|ib| !ib.universes.is_empty()).unwrap_or(false);
        let gm = self.show_rt.grand_master;
        if self.show_rt.lights.is_none() && !have_dmx && gm >= 0.999 && self.show_rt.structs.is_empty() && self.show_rt.hold.props.is_empty() && self.show_rt.poses.held.iter().all(|p| p.is_none()) {
            return None;
        }
        let mut p = self.project.clone();
        let cur = p.current.min(p.scenes.len() - 1);
        self.show_structures(&mut p);
        for (l, h) in p.scenes[cur].state.lights.iter_mut().zip(&self.show_rt.poses.held) {
            if let Some(h) = h {
                crate::lightpose::set(l, h);
            }
        }
        for q in &mut p.scenes[cur].state.pieces {
            if let (Some(k), Some(v)) = (q.practical.as_mut(), self.show_rt.hold.props.get(&q.id)) {
                k.on = *v;
            }
        }
        if let Some(live) = &self.show_rt.lights {
            for (l, (i, c)) in p.scenes[cur].state.lights.iter_mut().zip(live.iter()) {
                l.intensity = *i;
                l.color = *c;
            }
        }
        if let Some(ib) = inbox.filter(|_| have_dmx) {
            let st = &p.scenes[cur].state;
            let pos: Vec<_> = st.lights.iter().map(|l| crate::scene::light_pos(l, &st.battens, &p.rig, &self.disp)).collect();
            for (l, ps) in p.scenes[cur].state.lights.iter_mut().zip(pos) {
                if let Some(u) = ib.universes.get(&l.dmx.universe) {
                    if let Some(d) = crate::dmxin::drive(l.kind, l.dmx.address, &u.data, ps) {
                        l.intensity = d.intensity;
                        if let Some(c) = d.color {
                            l.color = c;
                        }
                        if let Some(t) = d.target {
                            l.target = t;
                        }
                    }
                }
            }
        }
        if gm < 0.999 {
            for l in p.scenes[cur].state.lights.iter_mut() {
                l.intensity *= gm;
            }
        }
        Some(p)
    }
}
