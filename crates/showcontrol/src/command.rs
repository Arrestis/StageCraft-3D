// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The OSC command interface: QLab-style addresses, permission scopes, Show Mode locking,
//! replies and `/listen` updates.
//!
//! | Address | Scope | Does |
//! |---|---|---|
//! | `/go` `[cue number]` | Control | GO on the active list (or from that cue) |
//! | `/stop` `/hardStop` `/pause` `/resume` `/panic` `/reset` | Control | transport |
//! | `/playhead/{number}` | Control | stand by on a cue (`/playhead` alone: View, replies the number) |
//! | `/cue/{number}/start` `stop` `hardStop` `pause` `resume` `preview` `audition` `panic` `devamp` `go` | Control | one cue |
//! | `/cue/{number}/load {seconds}` | Control | load to time |
//! | `/cue/{number}/{name, notes, number, armed, preWait, duration, postWait, continueMode, skipIfDisarmed}` | View (no argument) / Edit (with a value) | read / change a property |
//! | `/cue/{number}/type` `/cue/{number}/state` | View | |
//! | `/cueLists` `/runningCues` `/version` | View | JSON replies |
//! | `/connect {passcode}` `/disconnect` `/udpReplyPort {port}` `/listen [0/1]` `/alwaysReply [0/1]` `/thump` | – | session |
//! | `/scene/{n or name}` `/fly/{bar}/height {m} [s]` `/revolve {deg} [s]` `/light/{channel}/level {0-1}` `/ping` | Control | Stagecraft stage controls (handled by the host) |
//!
//! Any address may start with `/workspace/{id}` (QLab style) or `/stagecraft` (older Stagecraft
//! versions); `/cue_id/{id}/…` works like `/cue/{number}/…`.

use crate::engine::{Command, Engine, Event};
use crate::model::*;
use crate::osc::{OscArg, OscMsg};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    View,
    Edit,
    Control,
}

/// One connected client.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub view: bool,
    pub edit: bool,
    pub control: bool,
    /// UDP replies go to this port on the client (None = the workspace reply port).
    pub reply_port: Option<u16>,
    pub listen: bool,
    pub always_reply: bool,
}

impl Session {
    /// A new client: full access when no passcodes are set, none until `/connect` otherwise.
    pub fn new(ws: &Workspace) -> Self {
        let open = ws.settings.osc.passcodes.is_empty();
        Session { view: open, edit: open, control: open, reply_port: None, listen: false, always_reply: false }
    }
    pub fn allows(&self, s: Scope) -> bool {
        match s {
            Scope::View => self.view,
            Scope::Edit => self.edit,
            Scope::Control => self.control,
        }
    }
}

/// Things only the host can do (they change the stage, not the cue engine).
#[derive(Clone, Debug, PartialEq)]
pub enum HostRequest {
    Scene(String),
    Fly { bar: String, height: f32, secs: f32 },
    Revolve { degrees: f32, secs: f32 },
    LightLevel { channel: u32, level: f32 },
    /// Step the lighting back to the previous state (`/lightingBack`).
    LightingBack,
    Pong(String),
}

#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// Send this back to the client.
    pub reply: Option<OscMsg>,
    pub host: Vec<HostRequest>,
    /// The workspace changed (save / redraw).
    pub edited: bool,
}

pub struct Context<'a> {
    pub ws: &'a mut Workspace,
    pub engine: &'a mut Engine,
    /// Show Mode: edits are refused, control still works.
    pub show_mode: bool,
    /// The cue list GO acts on.
    pub list: usize,
}

fn reply(ws: &Workspace, addr: &str, status: &str, data: Value) -> OscMsg {
    let body = json!({ "workspace_id": ws.id, "address": addr, "status": status, "data": data });
    OscMsg::new(&format!("/reply{addr}"), vec![OscArg::Str(body.to_string())])
}

fn cue_json(c: &Cue) -> Value {
    json!({
        "uniqueID": c.id.to_string(),
        "number": c.cue_number,
        "name": c.name,
        "type": c.action.type_name(),
        "armed": c.armed,
        "cues": c.children().iter().map(cue_json).collect::<Vec<_>>(),
    })
}

fn arg_str(a: &[OscArg]) -> Option<String> {
    a.first().map(|x| match x {
        OscArg::Str(s) => s.clone(),
        o => o.text(),
    })
}

fn arg_f(a: &[OscArg], k: usize) -> Option<f32> {
    a.get(k).and_then(|x| x.as_f32())
}

/// Handle one message from a client.
pub fn handle(cx: &mut Context, sess: &mut Session, msg: &OscMsg) -> Outcome {
    let addr = msg.addr.clone();
    let mut parts: Vec<&str> = addr.trim_start_matches('/').split('/').filter(|p| !p.is_empty()).collect();
    if parts.first() == Some(&"workspace") && parts.len() >= 2 {
        parts.drain(..2);
    }
    if parts.first() == Some(&"stagecraft") {
        parts.remove(0);
    }
    let a = &msg.args;
    let mut out = Outcome::default();
    let ok = |cx: &Context, data: Value| reply(cx.ws, &addr, "ok", data);

    // Session commands need no scope.
    match parts.as_slice() {
        ["connect"] => {
            let pass = arg_str(a).unwrap_or_default();
            let codes = &cx.ws.settings.osc.passcodes;
            let st = if codes.is_empty() {
                "ok"
            } else if let Some(p) = codes.iter().find(|p| p.code == pass) {
                sess.view = p.view;
                sess.edit = p.edit;
                sess.control = p.control;
                "ok"
            } else {
                *sess = Session::new(cx.ws);
                "badpass"
            };
            out.reply = Some(reply(cx.ws, &addr, st, json!(format!("view:{} edit:{} control:{}", sess.view, sess.edit, sess.control))));
            return out;
        }
        ["disconnect"] => {
            *sess = Session::new(cx.ws);
            out.reply = Some(ok(cx, Value::Null));
            return out;
        }
        ["udpReplyPort"] | ["udpReplyPort", _] => {
            let p = parts.get(1).and_then(|x| x.parse::<u16>().ok()).or_else(|| arg_f(a, 0).map(|f| f as u16));
            sess.reply_port = p.filter(|p| *p > 0);
            out.reply = Some(ok(cx, json!(sess.reply_port)));
            return out;
        }
        ["listen"] | ["updates"] => {
            sess.listen = arg_f(a, 0).map(|f| f != 0.0).unwrap_or(true);
            out.reply = Some(ok(cx, json!(sess.listen)));
            return out;
        }
        ["alwaysReply"] => {
            sess.always_reply = arg_f(a, 0).map(|f| f != 0.0).unwrap_or(true);
            out.reply = Some(ok(cx, json!(sess.always_reply)));
            return out;
        }
        ["thump"] => {
            out.reply = Some(ok(cx, json!("thump")));
            return out;
        }
        ["ping"] => {
            out.reply = Some(OscMsg::new("/stagecraft/pong", vec![OscArg::Str("Stagecraft 3D".into())]));
            return out;
        }
        ["pong"] => {
            out.host.push(HostRequest::Pong(arg_str(a).unwrap_or_default()));
            return out;
        }
        _ => {}
    }

    let (scope, query) = classify(&parts, a);
    if !sess.allows(scope) {
        out.reply = Some(reply(cx.ws, &addr, "denied", json!(format!("needs {:?} permission – send /connect with a passcode", scope))));
        return out;
    }
    if scope == Scope::Edit && cx.show_mode {
        out.reply = Some(reply(cx.ws, &addr, "error", json!("Show Mode: editing is locked")));
        return out;
    }
    let list = cx.list.min(cx.ws.lists.len().saturating_sub(1));
    let mut data = Value::Null;
    let mut status = "ok";
    let cue_of = |ws: &Workspace, kind: &str, key: &str| -> Option<CueId> {
        if kind == "cue_id" {
            key.parse().ok().filter(|id| ws.find(*id).is_some())
        } else {
            ws.find_number(key).map(|c| c.id)
        }
    };
    match parts.as_slice() {
        ["go"] => match arg_str(a).and_then(|n| cx.ws.find_number(&n).map(|c| c.id)) {
            Some(id) => cx.engine.command(cx.ws, Command::GoFrom(id)),
            None => cx.engine.command(cx.ws, Command::Go { list }),
        },
        ["stop"] => cx.engine.command(cx.ws, Command::Stop(None)),
        ["hardStop"] => cx.engine.command(cx.ws, Command::HardStop(None)),
        ["pause"] => cx.engine.command(cx.ws, Command::Pause(None)),
        ["resume"] => cx.engine.command(cx.ws, Command::Resume(None)),
        ["panic"] => cx.engine.command(cx.ws, Command::Panic),
        ["reset"] => cx.engine.command(cx.ws, Command::Reset),
        ["version"] => data = json!(env!("CARGO_PKG_VERSION")),
        ["playhead"] => {
            if let Some(n) = arg_str(a) {
                let id = cx.ws.find_number(&n).map(|c| c.id);
                cx.engine.command(cx.ws, Command::SetPlayhead { list, cue: id });
            }
            data = json!(cx.engine.playhead(list).and_then(|id| cx.ws.find(id)).map(|c| c.cue_number.clone()));
        }
        ["playhead", n] => {
            let id = cx.ws.find_number(n).map(|c| c.id);
            if id.is_none() {
                status = "error";
                data = json!(format!("no cue numbered {n}"));
            }
            cx.engine.command(cx.ws, Command::SetPlayhead { list, cue: id });
        }
        ["cueLists"] => {
            data = json!(cx.ws.lists.iter().map(|l| json!({ "uniqueID": l.id.to_string(), "name": l.name, "type": "Cue List", "cues": l.cues.iter().map(cue_json).collect::<Vec<_>>() })).chain(cx.ws.carts.iter().map(|l| json!({ "uniqueID": l.id.to_string(), "name": l.name, "type": "Cart", "cues": l.cues.iter().map(cue_json).collect::<Vec<_>>() }))).collect::<Vec<_>>());
        }
        ["runningCues"] => {
            data = json!(cx.engine.active().iter().filter_map(|i| cx.ws.find(i.cue).map(|c| json!({ "number": c.cue_number, "name": c.name, "state": i.state.label(), "progress": i.progress() }))).collect::<Vec<_>>());
        }
        ["cart", n, "go"] | ["cart", n, "start"] => {
            let k: usize = n.parse().unwrap_or(0);
            match cx.ws.carts.first().and_then(|c| c.cues.get(k.saturating_sub(1))).map(|c| c.id) {
                Some(id) => cx.engine.command(cx.ws, Command::Trigger(id)),
                None => status = "error",
            }
        }
        [kind @ ("cue" | "cue_id"), key, prop] => {
            let Some(id) = cue_of(cx.ws, kind, key) else {
                out.reply = Some(reply(cx.ws, &addr, "error", json!(format!("no cue {key}"))));
                return out;
            };
            match *prop {
                "start" => cx.engine.command(cx.ws, Command::Trigger(id)),
                "go" => cx.engine.command(cx.ws, Command::GoFrom(id)),
                "stop" => cx.engine.command(cx.ws, Command::Stop(Some(id))),
                "hardStop" => cx.engine.command(cx.ws, Command::HardStop(Some(id))),
                "pause" => cx.engine.command(cx.ws, Command::Pause(Some(id))),
                "resume" => cx.engine.command(cx.ws, Command::Resume(Some(id))),
                "preview" => cx.engine.command(cx.ws, Command::Preview(id)),
                "audition" => cx.engine.command(cx.ws, Command::Audition(id)),
                "devamp" => cx.engine.command(cx.ws, Command::Devamp(id)),
                "panic" => cx.engine.command(cx.ws, Command::Stop(Some(id))),
                "load" => cx.engine.command(cx.ws, Command::LoadToTime { cue: id, time: arg_f(a, 0).unwrap_or(0.0) }),
                "state" => data = json!(cx.engine.status(id).0.label()),
                _ => {
                    let set = !a.is_empty();
                    let Some(c) = cx.ws.find_mut(id) else { return out };
                    let num = |v: f32| json!(v);
                    data = match *prop {
                        "type" => json!(c.action.type_name()),
                        "name" => {
                            if set {
                                c.name = arg_str(a).unwrap_or_default();
                            }
                            json!(c.name)
                        }
                        "notes" => {
                            if set {
                                c.notes = arg_str(a).unwrap_or_default();
                            }
                            json!(c.notes)
                        }
                        "number" => {
                            if set {
                                c.cue_number = arg_str(a).unwrap_or_default();
                            }
                            json!(c.cue_number)
                        }
                        "armed" => {
                            if set {
                                c.armed = arg_f(a, 0).map(|f| f != 0.0).unwrap_or(true);
                            }
                            json!(c.armed)
                        }
                        "skipIfDisarmed" => {
                            if set {
                                c.skip_if_disarmed = arg_f(a, 0).map(|f| f != 0.0).unwrap_or(true);
                            }
                            json!(c.skip_if_disarmed)
                        }
                        "preWait" => {
                            if let Some(v) = arg_f(a, 0) {
                                c.pre_wait = v.max(0.0);
                            }
                            num(c.pre_wait)
                        }
                        "duration" => {
                            if let Some(v) = arg_f(a, 0) {
                                c.duration = v.max(0.0);
                            }
                            num(c.duration)
                        }
                        "postWait" => {
                            if let Some(v) = arg_f(a, 0) {
                                c.post_wait = v.max(0.0);
                            }
                            num(c.post_wait)
                        }
                        "continueMode" => {
                            if let Some(v) = arg_f(a, 0) {
                                c.continue_mode = ContinueMode::from_code(v as i32);
                            }
                            json!(c.continue_mode.code())
                        }
                        _ => {
                            status = "error";
                            json!(format!("unknown property {prop}"))
                        }
                    };
                    out.edited = set && status == "ok";
                }
            }
        }
        ["lightingBack"] | ["lighting", "back"] => out.host.push(HostRequest::LightingBack),
        ["scene", n] => out.host.push(HostRequest::Scene(n.replace('_', " "))),
        ["fly", bar, "height"] => match arg_f(a, 0) {
            Some(h) => out.host.push(HostRequest::Fly { bar: bar.replace('_', " "), height: h, secs: arg_f(a, 1).unwrap_or(3.0) }),
            None => status = "error",
        },
        ["revolve"] => match arg_f(a, 0) {
            Some(d) => out.host.push(HostRequest::Revolve { degrees: d, secs: arg_f(a, 1).unwrap_or(4.0) }),
            None => status = "error",
        },
        ["light", ch, "level"] => match (ch.parse::<u32>(), arg_f(a, 0)) {
            (Ok(ch), Some(v)) => out.host.push(HostRequest::LightLevel { channel: ch, level: if v > 1.0 { v / 100.0 } else { v }.clamp(0.0, 1.0) }),
            _ => status = "error",
        },
        _ => {
            status = "error";
            data = json!("unknown command");
        }
    }
    if query || status != "ok" || sess.always_reply {
        out.reply = Some(reply(cx.ws, &addr, status, data));
    }
    out
}

/// The permission an address needs, and whether it is a question (always answered).
fn classify(parts: &[&str], a: &[OscArg]) -> (Scope, bool) {
    let set = !a.is_empty();
    match parts {
        ["cueLists"] | ["runningCues"] | ["version"] => (Scope::View, true),
        ["playhead"] if !set => (Scope::View, true),
        ["cue" | "cue_id", _, "type" | "state"] => (Scope::View, true),
        ["cue" | "cue_id", _, "name" | "notes" | "number" | "armed" | "preWait" | "duration" | "postWait" | "continueMode" | "skipIfDisarmed"] => {
            if set {
                (Scope::Edit, false)
            } else {
                (Scope::View, true)
            }
        }
        _ => (Scope::Control, false),
    }
}

/// `/listen` updates for what the engine reported (QLab-style addresses).
pub fn updates(ws: &Workspace, events: &[Event]) -> Vec<OscMsg> {
    let mut out = Vec::new();
    let wid = &ws.id;
    for e in events {
        match e {
            Event::Started { cue } | Event::Completed { cue } | Event::Stopped { cue } => {
                let state = match e {
                    Event::Started { .. } => "started",
                    Event::Completed { .. } => "completed",
                    _ => "stopped",
                };
                out.push(OscMsg::new(&format!("/update/workspace/{wid}/cue_id/{cue}"), vec![]));
                if let Some(c) = ws.find(*cue) {
                    out.push(OscMsg::new(&format!("/update/cue/{}/state", if c.cue_number.is_empty() { cue.to_string() } else { c.cue_number.clone() }), vec![OscArg::Str(state.into())]));
                }
            }
            Event::Playhead { list, cue } => {
                let lid = ws.lists.get(*list).map(|l| l.id).unwrap_or(0);
                out.push(OscMsg::new(&format!("/update/workspace/{wid}/cueList/{lid}/playbackPosition"), vec![OscArg::Str(cue.map(|c| c.to_string()).unwrap_or_default())]));
            }
            Event::Panic | Event::Reset => out.push(OscMsg::new(&format!("/update/workspace/{wid}"), vec![])),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::CueState;

    fn setup() -> (Workspace, Engine) {
        let mut ws = Workspace::default();
        ws.settings.double_go_protection = 0.0;
        let mut a = Cue::new(1, "1", "Lights up", CueAction::Wait);
        a.duration = 5.0;
        let mut b = Cue::new(2, "2", "Thunder", CueAction::Wait);
        b.duration = 0.0;
        ws.lists[0].cues = vec![a, b];
        (ws, Engine::default())
    }

    fn send(ws: &mut Workspace, e: &mut Engine, s: &mut Session, show: bool, addr: &str, args: Vec<OscArg>) -> Outcome {
        let mut cx = Context { ws, engine: e, show_mode: show, list: 0 };
        handle(&mut cx, s, &OscMsg::new(addr, args))
    }

    #[test]
    fn go_and_cue_commands_drive_the_engine() {
        let (mut ws, mut e) = setup();
        let mut s = Session::new(&ws);
        send(&mut ws, &mut e, &mut s, false, "/go", vec![]);
        assert_eq!(e.status(1).0, CueState::Running);
        send(&mut ws, &mut e, &mut s, false, "/workspace/abc/cue/2/start", vec![]);
        e.tick(&ws, 0.01);
        assert_eq!(e.status(2).0, CueState::Completed, "a 0 s wait completes on the next tick");
        let r = send(&mut ws, &mut e, &mut s, false, "/playhead", vec![]).reply.unwrap();
        assert_eq!(r.addr, "/reply/playhead");
        assert!(matches!(&r.args[0], OscArg::Str(j) if j.contains("\"data\":\"2\"")));
        send(&mut ws, &mut e, &mut s, false, "/stagecraft/panic", vec![]);
        assert!(!e.is_running(), "a wait has nothing to fade, so panic ends it at once");
    }

    #[test]
    fn passcodes_scopes_and_show_mode() {
        let (mut ws, mut e) = setup();
        ws.settings.osc.passcodes = vec![Passcode { code: "1234".into(), view: true, edit: false, control: true }];
        let mut s = Session::new(&ws);
        let r = send(&mut ws, &mut e, &mut s, false, "/go", vec![]);
        assert!(r.reply.unwrap().args[0].text().contains("denied"));
        assert!(!e.is_running());
        send(&mut ws, &mut e, &mut s, false, "/connect", vec![OscArg::Str("1234".into())]);
        send(&mut ws, &mut e, &mut s, false, "/go", vec![]);
        assert!(e.is_running());
        let r = send(&mut ws, &mut e, &mut s, false, "/cue/1/name", vec![OscArg::Str("New".into())]);
        assert!(r.reply.unwrap().args[0].text().contains("denied"), "no edit permission");
        let mut open = Session { edit: true, ..s.clone() };
        let r = send(&mut ws, &mut e, &mut open, true, "/cue/1/name", vec![OscArg::Str("New".into())]);
        assert!(r.reply.unwrap().args[0].text().contains("Show Mode"));
        let r = send(&mut ws, &mut e, &mut open, false, "/cue/1/name", vec![OscArg::Str("New".into())]);
        assert!(r.edited);
        assert_eq!(ws.find(1).unwrap().name, "New");
        // Control still works in show mode.
        send(&mut ws, &mut e, &mut open, true, "/hardStop", vec![]);
        assert!(!e.is_running());
    }

    #[test]
    fn queries_reply_json_and_legacy_stage_commands_reach_the_host() {
        let (mut ws, mut e) = setup();
        let mut s = Session::new(&ws);
        let r = send(&mut ws, &mut e, &mut s, false, "/cueLists", vec![]).reply.unwrap();
        let OscArg::Str(j) = &r.args[0] else { panic!() };
        let v: Value = serde_json::from_str(j).unwrap();
        assert_eq!(v["data"][0]["cues"][1]["name"], "Thunder");
        let o = send(&mut ws, &mut e, &mut s, false, "/stagecraft/fly/LX_1/height", vec![OscArg::Float(4.5)]);
        assert_eq!(o.host, vec![HostRequest::Fly { bar: "LX 1".into(), height: 4.5, secs: 3.0 }]);
        assert!(o.reply.is_none(), "commands only reply with /alwaysReply");
        let r = send(&mut ws, &mut e, &mut s, false, "/nonsense", vec![]).reply.unwrap();
        assert!(r.args[0].text().contains("error"));
        let p = send(&mut ws, &mut e, &mut s, false, "/stagecraft/ping", vec![]).reply.unwrap();
        assert_eq!(p.addr, "/stagecraft/pong");
    }

    #[test]
    fn updates_for_listeners() {
        let (ws, _) = setup();
        let u = updates(&ws, &[Event::Started { cue: 2 }, Event::Playhead { list: 0, cue: Some(2) }]);
        assert_eq!(u[0].addr, "/update/workspace/workspace/cue_id/2");
        assert_eq!(u[1].addr, "/update/cue/2/state");
        assert!(u[2].addr.ends_with("/playbackPosition"));
    }
}
