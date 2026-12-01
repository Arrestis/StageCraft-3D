// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Runs the show every frame: fires cues, plays their actions, follows chains, glides stage
//! moves and lighting crossfades, and answers OSC, MIDI / MSC and DMX coming in.

use crate::app::*;
use crate::audio::{PlayOpts, Source};
use crate::model::*;
use crate::osc::{OscArg, OscMsg};
use crate::show::*;
use std::path::PathBuf;

impl App {
    // ------------------------------------------------------------------ audio files

    /// Where a cue's sound comes from, and the key it is decoded under.
    pub fn audio_source(&self, cue_id: u32, a: &AudioCue) -> Option<(String, Source)> {
        if let Some(e) = &a.embedded {
            let ext = PathBuf::from(&a.file).extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            return Some((format!("embedded:{cue_id}:{}", e.len()), Source::Bytes(crate::audio::b64_decode(e), ext)));
        }
        if a.file.is_empty() {
            return None;
        }
        let p = PathBuf::from(&a.file);
        let found = if p.exists() {
            p
        } else {
            // Sound files that travel with the project sit next to it.
            let name = p.file_name().map(|n| n.to_owned()).unwrap_or_default();
            self.project_dir.as_ref().map(|d| d.join(&name)).filter(|q| q.exists()).unwrap_or(p)
        };
        Some((found.to_string_lossy().to_string(), Source::File(found)))
    }

    /// Start decoding every audio cue's sound so GO is instant.
    pub fn preload_audio(&mut self) {
        let srcs: Vec<(String, Source)> = self
            .project
            .show
            .cues
            .iter()
            .chain(self.project.show.cart.iter())
            .filter_map(|c| match &c.kind {
                CueKind::Audio(a) => self.audio_source(c.id, a),
                _ => None,
            })
            .collect();
        if srcs.is_empty() {
            return;
        }
        let au = self.show_rt.audio.get_or_insert_with(Default::default);
        for (k, s) in srcs {
            au.load(&k, s);
        }
    }

    // ------------------------------------------------------------------ transport

    /// GO: fire the cue at the playhead and move the playhead on.
    pub fn go(&mut self, now: f64) {
        let cues = &self.project.show.cues;
        let i = self.show_rt.playhead;
        if i >= cues.len() {
            self.notify("End of the cue list – click a cue to set the playhead", now);
            return;
        }
        let id = cues[i].id;
        self.show_rt.playhead = next_playhead(cues, i);
        if self.show_rt.paused {
            self.pause(false);
        }
        self.fire(id, false, now);
    }

    /// Fire a cue (from the list or the cart). `chained` = fired by another cue.
    pub fn fire(&mut self, id: u32, chained: bool, now: f64) {
        let Some(c) = self.project.show.find(id).cloned() else { return };
        if let CueKind::Audio(a) = &c.kind {
            if let Some((k, s)) = self.audio_source(id, a) {
                self.show_rt.audio.get_or_insert_with(Default::default).load(&k, s);
            }
        }
        self.show_rt.active.push(Active { cue: id, t: 0.0, started: false, finished: false, followed: false, voice: None, length: Some(c.duration), chained });
        let what = format!("GO {} {} {}", c.number, c.kind.icon(), c.name);
        self.show_rt.note(what.clone());
        let _ = now;
    }

    pub fn pause(&mut self, p: bool) {
        self.show_rt.paused = p;
        if let Some(a) = &self.show_rt.audio {
            a.mixer.lock().unwrap().pause_all(p);
        }
    }

    /// Esc: fade every sound out over a second and stop all running cues and moves.
    pub fn panic(&mut self, now: f64) {
        if let Some(a) = &self.show_rt.audio {
            let mut m = a.mixer.lock().unwrap();
            m.pause_all(false);
            m.fade(None, 0.0, None, 1.0, Curve::Linear, true);
        }
        self.show_rt.active.clear();
        self.show_rt.moves.clear();
        self.show_rt.light_fade = None;
        self.show_rt.paused = false;
        self.show_rt.note("PANIC – everything faded and stopped");
        self.notify("Panic: all sound faded out, all cues stopped", now);
    }

    /// A new project: stop everything and start the show from the top.
    pub fn reset_show(&mut self) {
        if let Some(a) = &self.show_rt.audio {
            a.mixer.lock().unwrap().stop(None);
        }
        self.show_rt.active.clear();
        self.reset_stage();
        self.show_rt.playhead = 0;
        self.show_rt.sel = None;
        self.show_rt.paused = false;
        self.project_dir = None;
    }

    /// Back to the scene as saved: drop held stage positions and live lighting.
    pub fn reset_stage(&mut self) {
        self.show_rt.hold = Hold::default();
        self.show_rt.lights = None;
        self.show_rt.moves.clear();
        self.show_rt.light_fade = None;
    }

    /// A look made of the levels and colours showing now.
    pub fn record_look(&self) -> Vec<LightLevel> {
        let lights = &self.state().lights;
        current_levels(lights, &self.show_rt.lights).into_iter().zip(lights.iter()).map(|((i, c), l)| LightLevel { name: l.name.clone(), intensity: i, color: c }).collect()
    }

    /// The value on stage right now of something a scenic cue moves.
    pub fn stage_value(&self, w: MoveTarget) -> f32 {
        match w {
            MoveTarget::BattenHeight(i) => self.disp.batten_h.get(i).copied().unwrap_or(0.0),
            MoveTarget::BattenOpen(i) => self.disp.batten_open.get(i).copied().unwrap_or(0.0),
            MoveTarget::Revolve => self.disp.revolve,
            MoveTarget::PitLift => self.disp.pit,
            MoveTarget::StageLift => self.disp.lift,
            MoveTarget::Winch(id) => self.project.rig.iter().find(|r| r.id == id).map(|r| r.drop).unwrap_or(0.0),
        }
    }

    fn set_stage_value(&mut self, w: MoveTarget, v: f32) {
        let n = self.state().battens.len();
        let h = &mut self.show_rt.hold;
        h.batten_h.resize(n, None);
        h.batten_open.resize(n, None);
        match w {
            MoveTarget::BattenHeight(i) if i < n => {
                h.batten_h[i] = Some(v);
                self.disp.batten_h[i] = v;
            }
            MoveTarget::BattenOpen(i) if i < n => {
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
            MoveTarget::Winch(id) => {
                if let Some(r) = self.project.rig.iter_mut().find(|r| r.id == id) {
                    r.drop = v.max(0.0);
                }
            }
            _ => {}
        }
    }

    /// Glide something on stage to a value over `secs`.
    pub fn move_stage(&mut self, what: MoveTarget, to: f32, secs: f32) {
        let from = self.stage_value(what);
        self.show_rt.moves.retain(|m| m.what != what);
        if secs <= 0.0 {
            self.set_stage_value(what, to);
        } else {
            self.show_rt.moves.push(LiveMove { what, from, to, t: 0.0, dur: secs });
        }
    }

    // ------------------------------------------------------------------ actions

    /// Start a cue's action. Returns false to try again next frame (sound still loading).
    fn start_action(&mut self, c: &Cue, ai: usize, now: f64) -> bool {
        match &c.kind {
            CueKind::Audio(a) => {
                let Some((key, _)) = self.audio_source(c.id, a) else {
                    self.show_rt.note(format!("Cue {}: no sound file chosen", c.number));
                    self.show_rt.active[ai].length = Some(0.0);
                    return true;
                };
                let s = self.project.show.settings.clone();
                let au = self.show_rt.audio.get_or_insert_with(Default::default);
                match au.clip(&key) {
                    None => return false,
                    Some(Err(e)) => {
                        self.show_rt.note(format!("Cue {}: {e}", c.number));
                        self.show_rt.active[ai].length = Some(0.0);
                    }
                    Some(Ok(clip)) => {
                        au.start(&s.foh_device, &s.monitor_device);
                        let err = au.error.clone();
                        let o = PlayOpts { gain: db_to_gain(a.volume_db), pan: a.pan, route: a.route, start: a.start, end: a.end, looped: a.looped, fade_in: a.fade_in, fade_out: a.fade_out, curve: a.curve };
                        let v = au.mixer.lock().unwrap().play(c.id, clip.clone(), &o);
                        if let Some(e) = err {
                            self.show_rt.note(e);
                        }
                        let len = if a.end > a.start { a.end - a.start } else { clip.secs - a.start.min(clip.secs) };
                        let act = &mut self.show_rt.active[ai];
                        act.voice = Some(v);
                        act.length = if a.looped { None } else { Some(len.max(0.0)) };
                    }
                }
            }
            CueKind::Fade { target, volume_db, rate, stop } => {
                if let Some(au) = &self.show_rt.audio {
                    let t = if *target == 0 { None } else { Some(*target) };
                    au.mixer.lock().unwrap().fade(t, db_to_gain(*volume_db), *rate, c.duration, Curve::SCurve, *stop);
                }
            }
            CueKind::Scenic { scene, moves } => {
                if let Some(i) = scene {
                    if *i < self.project.scenes.len() {
                        self.reset_stage();
                        let anim = self.animate;
                        self.animate = true;
                        self.go_to_scene(*i);
                        self.animate = anim;
                    }
                }
                for m in moves {
                    self.move_stage(m.what, m.value, c.duration);
                }
            }
            CueKind::Lighting { look } => {
                let lights = self.state().lights.clone();
                let from = current_levels(&lights, &self.show_rt.lights);
                let to = look_for_rig(look, &lights, &from);
                if c.duration <= 0.0 {
                    self.show_rt.lights = Some(to);
                    self.show_rt.light_fade = None;
                } else {
                    self.show_rt.light_fade = Some(LightFade { from, to, t: 0.0, dur: c.duration });
                }
                self.work_mode = false;
            }
            CueKind::Group { children } => {
                for ch in children.clone() {
                    self.fire(ch, true, now);
                }
            }
            CueKind::Stop { target } => {
                if *target == 0 {
                    let me = c.id;
                    if let Some(au) = &self.show_rt.audio {
                        au.mixer.lock().unwrap().fade(None, 0.0, None, c.duration.max(0.3), Curve::Linear, true);
                    }
                    self.show_rt.active.retain(|a| a.cue == me);
                    self.show_rt.moves.clear();
                    self.show_rt.light_fade = None;
                    return true;
                }
                let t = *target;
                if let Some(au) = &self.show_rt.audio {
                    au.mixer.lock().unwrap().fade(Some(t), 0.0, None, c.duration.max(0.1), Curve::Linear, true);
                }
                self.show_rt.active.retain(|a| a.cue != t);
            }
            CueKind::Network { host, port, address, args } => {
                let m = OscMsg::new(address, crate::osc::parse_args(args));
                let txt = format!("→ {host}:{port} {}", m.text());
                match self.show_rt.net.send_osc(host, *port, &m) {
                    Ok(_) => self.show_rt.net.logline(now, "OUT", txt),
                    Err(e) => {
                        self.show_rt.net.logline(now, "OUT", format!("{txt}  FAILED: {e}"));
                        self.show_rt.note(format!("Cue {}: couldn't send ({e})", c.number));
                    }
                }
            }
        }
        true
    }

    // ------------------------------------------------------------------ every frame

    pub fn show_frame(&mut self, ctx: &egui::Context, dt: f32, now: f64) {
        self.net_poll(now);
        if !self.show_rt.paused {
            self.tick_cues(dt, now);
            self.tick_moves(dt);
        }
        if self.show_rt.is_running() || self.show_rt.net.listening() {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
        let playing = self.show_rt.audio.as_ref().map(|a| !a.mixer.lock().unwrap().voices.is_empty()).unwrap_or(false);
        if playing {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
    }

    fn tick_cues(&mut self, dt: f32, now: f64) {
        let mut i = 0;
        while i < self.show_rt.active.len() {
            let a = self.show_rt.active[i].clone();
            let Some(c) = self.project.show.find(a.cue).cloned() else {
                self.show_rt.active.remove(i);
                continue;
            };
            let t = a.t + dt;
            self.show_rt.active[i].t = t;
            if !a.started && t >= c.pre_wait {
                if !self.start_action(&c, i, now) {
                    i += 1;
                    continue;
                }
                // The action may have removed cues before this one.
                let Some(j) = self.show_rt.active.iter().position(|x| x.cue == a.cue && !x.started) else { continue };
                i = j;
                self.show_rt.active[i].started = true;
            }
            let a = self.show_rt.active[i].clone();
            if !a.started {
                i += 1;
                continue;
            }
            let action_t = a.t - c.pre_wait;
            let done = match (&c.kind, a.voice) {
                (CueKind::Audio(_), Some(v)) => !self.show_rt.audio.as_ref().map(|au| au.mixer.lock().unwrap().is_playing(v)).unwrap_or(false),
                (CueKind::Audio(_), None) => true,
                (CueKind::Fade { .. } | CueKind::Scenic { .. } | CueKind::Lighting { .. }, _) => action_t >= c.duration,
                _ => true,
            };
            let in_list = self.project.show.cues.iter().position(|x| x.id == c.id);
            let mut followed = a.followed;
            if !followed {
                let fire_next = match c.follow {
                    Follow::AutoContinue => action_t >= c.post_wait,
                    Follow::AutoFollow => done,
                    Follow::None => {
                        followed = true;
                        false
                    }
                };
                if fire_next {
                    followed = true;
                    if let Some(k) = in_list {
                        if let Some(n) = self.project.show.cues.get(k + 1).map(|x| x.id) {
                            self.fire(n, true, now);
                        }
                    }
                }
                if in_list.is_none() {
                    followed = true;
                }
            }
            if let Some(x) = self.show_rt.active.get_mut(i) {
                x.finished = done;
                x.followed = followed;
            }
            if done && followed {
                self.show_rt.active.remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn tick_moves(&mut self, dt: f32) {
        let mut moves = std::mem::take(&mut self.show_rt.moves);
        for m in moves.iter_mut() {
            m.t += dt;
            let x = (m.t / m.dur.max(1e-3)).min(1.0);
            let v = m.from + (m.to - m.from) * Curve::SCurve.shape(x);
            self.set_stage_value(m.what, v);
        }
        moves.retain(|m| m.t < m.dur);
        // A move started by a cue during this tick is already in show_rt.moves.
        moves.extend(std::mem::take(&mut self.show_rt.moves));
        self.show_rt.moves = moves;
        if let Some(f) = self.show_rt.light_fade.as_mut() {
            f.t += dt;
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

    // ------------------------------------------------------------------ network in

    fn net_poll(&mut self, now: f64) {
        let universes: Vec<u16> = {
            let mut u: Vec<u16> = self.state().lights.iter().filter(|l| l.kind.footprint() > 0 && l.dmx.address > 0).map(|l| l.dmx.universe).collect();
            u.sort_unstable();
            u.dedup();
            u
        };
        let s = self.project.show.settings.clone();
        if !self.test_mode {
            self.show_rt.net.apply(&s, &universes);
        }
        let msgs: Vec<_> = std::mem::take(&mut self.show_rt.net.inbox.lock().unwrap().osc);
        for (from, m) in msgs {
            self.show_rt.net.logline(now, "IN", format!("{} ← {}", m.text(), from));
            self.handle_osc(&m, from, now);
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

    /// Fire the list cue with this number (and put the playhead after it).
    pub fn fire_number(&mut self, number: &str, now: f64) -> bool {
        let cues = &self.project.show.cues;
        if let Some(i) = cues.iter().position(|c| c.number == number) {
            let id = cues[i].id;
            self.show_rt.playhead = next_playhead(cues, i);
            self.fire(id, false, now);
            true
        } else {
            false
        }
    }

    pub fn handle_osc(&mut self, m: &OscMsg, from: std::net::SocketAddr, now: f64) {
        let parts: Vec<&str> = m.addr.trim_start_matches('/').split('/').collect();
        if parts.first() != Some(&"stagecraft") {
            return;
        }
        let arg = |k: usize| m.args.get(k).and_then(|a| a.as_f32());
        let p: Vec<&str> = parts[1..].to_vec();
        match p.as_slice() {
            ["go"] => self.go(now),
            ["pause"] => self.pause(true),
            ["resume"] => self.pause(false),
            ["panic"] | ["stop"] => self.panic(now),
            ["cue", n, "go"] | ["cue", n, "start"] => {
                if !self.fire_number(n, now) {
                    self.show_rt.note(format!("OSC: no cue numbered {n}"));
                }
            }
            ["playhead", n] => {
                if let Some(i) = self.project.show.cues.iter().position(|c| c.number == *n) {
                    self.show_rt.playhead = i;
                }
            }
            ["cart", n, "go"] => {
                let k: usize = n.parse().unwrap_or(0);
                if let Some(id) = self.project.show.cart.get(k.saturating_sub(1)).map(|c| c.id) {
                    self.fire(id, true, now);
                }
            }
            ["scene", n] => {
                let i = n.parse::<usize>().ok().map(|x| x.saturating_sub(1)).or_else(|| self.project.scenes.iter().position(|s| s.name.eq_ignore_ascii_case(&n.replace('_', " "))));
                if let Some(i) = i.filter(|i| *i < self.project.scenes.len()) {
                    self.reset_stage();
                    self.go_to_scene(i);
                }
            }
            ["fly", b, "height"] => {
                let i = b.parse::<usize>().ok().map(|x| x.saturating_sub(1)).or_else(|| self.state().battens.iter().position(|x| x.name.eq_ignore_ascii_case(&b.replace('_', " "))));
                if let (Some(i), Some(h)) = (i, arg(0)) {
                    if i < self.state().battens.len() {
                        let max = self.project.venue.max_trim();
                        self.move_stage(MoveTarget::BattenHeight(i), h.clamp(0.3, max), arg(1).unwrap_or(3.0));
                    }
                }
            }
            ["revolve"] => {
                if let Some(a) = arg(0) {
                    self.move_stage(MoveTarget::Revolve, a, arg(1).unwrap_or(4.0));
                }
            }
            ["light", ch, "level"] => {
                let ch: u32 = ch.parse().unwrap_or(0);
                if let Some(v) = arg(0) {
                    let v = if v > 1.0 { v / 100.0 } else { v }.clamp(0.0, 1.0);
                    let lights = self.state().lights.clone();
                    let mut cur = current_levels(&lights, &self.show_rt.lights);
                    if let Some(i) = lights.iter().position(|l| l.dmx.channel == ch) {
                        cur[i].0 = v;
                        self.show_rt.lights = Some(cur);
                        self.work_mode = false;
                    }
                }
            }
            ["ping"] => {
                let reply = OscMsg::new("/stagecraft/pong", vec![OscArg::Str("Stagecraft 3D".into())]);
                let ip = from.ip().to_string();
                match self.show_rt.net.send_osc(&ip, from.port(), &reply) {
                    Ok(_) => self.show_rt.net.logline(now, "OUT", format!("/stagecraft/pong → {from}")),
                    Err(e) => self.show_rt.net.logline(now, "OUT", format!("pong failed: {e}")),
                }
            }
            ["pong"] => self.notify(format!("Pong from {from} – the connection works"), now),
            _ => self.show_rt.note(format!("OSC: unknown command {}", m.addr)),
        }
    }

    fn handle_midi(&mut self, e: &crate::midi::MidiEvent, now: f64) {
        use crate::midi::MidiEvent;
        if let Some(id) = self.show_rt.midi_learn {
            let trig = match e {
                MidiEvent::NoteOn { ch, note, .. } => Some(MidiTrigger { kind: MidiKind::Note, channel: ch + 1, number: *note }),
                MidiEvent::Cc { ch, num, .. } => Some(MidiTrigger { kind: MidiKind::Cc, channel: ch + 1, number: *num }),
                _ => None,
            };
            if let Some(t) = trig {
                if let Some(c) = self.project.show.cues.iter_mut().chain(self.project.show.cart.iter_mut()).find(|c| c.id == id) {
                    c.midi = Some(t);
                }
                self.show_rt.midi_learn = None;
                self.notify("MIDI trigger learned", now);
                return;
            }
        }
        match e {
            MidiEvent::Msc { device, command, cue, .. } => {
                let me = self.project.show.settings.msc_device;
                if *device != me && *device != 0x7F {
                    return;
                }
                match command {
                    0x01 => match cue {
                        Some(n) => {
                            if !self.fire_number(n, now) {
                                self.show_rt.note(format!("MSC GO: no cue numbered {n}"));
                            }
                        }
                        None => self.go(now),
                    },
                    0x02 => match cue.as_ref().and_then(|n| self.project.show.cues.iter().find(|c| &c.number == n).map(|c| c.id)) {
                        Some(id) => {
                            if let Some(au) = &self.show_rt.audio {
                                au.mixer.lock().unwrap().fade(Some(id), 0.0, None, 0.3, Curve::Linear, true);
                            }
                            self.show_rt.active.retain(|a| a.cue != id);
                        }
                        None => self.pause(true),
                    },
                    0x03 => self.pause(false),
                    0x0A => self.panic(now),
                    0x0C => {
                        self.panic(now);
                        self.show_rt.playhead = 0;
                    }
                    _ => {}
                }
            }
            MidiEvent::NoteOn { ch, note, .. } => self.midi_fire(MidiKind::Note, *ch, *note, now),
            MidiEvent::Cc { ch, num, val } if *val > 0 => self.midi_fire(MidiKind::Cc, *ch, *num, now),
            _ => {}
        }
    }

    fn midi_fire(&mut self, kind: MidiKind, ch: u8, num: u8, now: f64) {
        let hits: Vec<u32> = self
            .project
            .show
            .cues
            .iter()
            .chain(self.project.show.cart.iter())
            .filter(|c| c.midi.map(|m| m.kind == kind && m.number == num && (m.channel == 0 || m.channel == ch + 1)).unwrap_or(false))
            .map(|c| c.id)
            .collect();
        for id in hits {
            self.fire(id, true, now);
        }
    }

    // ------------------------------------------------------------------ what the view shows

    /// The project as the show has it right now (live lighting, DMX from a desk), if that
    /// differs from the saved scene.
    pub fn shown_project(&self) -> Option<Project> {
        let s = &self.project.show.settings;
        let dmx = s.dmx_live && (s.artnet_enabled || s.sacn_enabled);
        let inbox = if dmx { Some(self.show_rt.net.inbox.lock().unwrap()) } else { None };
        let have_dmx = inbox.as_ref().map(|ib| !ib.universes.is_empty()).unwrap_or(false);
        if self.show_rt.lights.is_none() && !have_dmx {
            return None;
        }
        let mut p = self.project.clone();
        let cur = p.current.min(p.scenes.len() - 1);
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
        Some(p)
    }
}
