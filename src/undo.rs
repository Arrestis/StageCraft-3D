// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Undo and redo for set design: pieces, scenes, rigging, lights, the venue and the Object
//! Library. The app watches the project and remembers it each time a change settles, so every
//! tool is covered without each one having to say so. Cue lists and the running show are left
//! alone: undoing a set change never touches a cue.

use crate::app::*;
use crate::model::*;

const MAX: usize = 100;
/// A change is remembered once nothing has moved for this long (seconds).
const SETTLE: f64 = 0.4;

/// The parts of a project undo covers.
#[derive(Clone, Debug)]
pub struct Snapshot {
    scenes: Vec<SceneState>,
    current: usize,
    venue: Venue,
    rig: Vec<RigItem>,
    custom_library: Vec<LibItem>,
}

impl Snapshot {
    pub fn of(p: &Project) -> Snapshot {
        Snapshot { scenes: p.scenes.clone(), current: p.current, venue: p.venue.clone(), rig: p.rig.clone(), custom_library: p.custom_library.clone() }
    }
    /// Nothing has changed (looking at another scene isn't a change).
    fn same(&self, p: &Project) -> bool {
        self.scenes == p.scenes && self.venue == p.venue && self.rig == p.rig && self.custom_library == p.custom_library
    }
    fn restore(self, p: &mut Project) {
        p.scenes = self.scenes;
        p.current = self.current.min(p.scenes.len().saturating_sub(1));
        p.venue = self.venue;
        p.rig = self.rig;
        p.custom_library = self.custom_library;
    }
}

#[derive(Default)]
pub struct History {
    last: Option<Snapshot>,
    /// A change still going on, and when it last moved.
    pending: Option<(Snapshot, f64)>,
    undo: Vec<(String, Snapshot)>,
    redo: Vec<(String, Snapshot)>,
}

impl History {
    /// A new project: nothing to undo.
    pub fn clear(&mut self) {
        *self = History::default();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.pending.is_some()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// What Undo would undo.
    pub fn next_undo(&self) -> &str {
        match (&self.pending, self.undo.last()) {
            (None, Some((l, _))) => l,
            _ => "the last change",
        }
    }
    pub fn next_redo(&self) -> &str {
        self.redo.last().map(|x| x.0.as_str()).unwrap_or("")
    }
    /// Remember the project as it is now if it has changed.
    pub fn commit(&mut self, p: &Project, label: &str) {
        self.pending = None;
        match &self.last {
            None => self.last = Some(Snapshot::of(p)),
            Some(l) if l.same(p) => {}
            Some(_) => {
                let mut before = self.last.take().unwrap();
                // Undo takes you to the scene the change was made in.
                before.current = p.current.min(before.scenes.len().saturating_sub(1));
                self.undo.push((label.into(), before));
                if self.undo.len() > MAX {
                    self.undo.remove(0);
                }
                self.redo.clear();
                self.last = Some(Snapshot::of(p));
            }
        }
    }
    /// Take the project as it is as the starting point, without a step to undo.
    pub fn rebase(&mut self, p: &Project) {
        self.pending = None;
        if !self.last.as_ref().map(|l| l.same(p)).unwrap_or(false) {
            self.last = Some(Snapshot::of(p));
        }
    }
    /// Cues moved some rigging: that isn't an edit.
    pub fn rebase_rig(&mut self, p: &Project) {
        if let Some(l) = self.last.as_mut() {
            if l.rig != p.rig {
                l.rig = p.rig.clone();
            }
        }
    }
    /// Watch the project, every frame. `busy` = the mouse is down. Returns true while a change
    /// is waiting to settle.
    pub fn watch(&mut self, p: &Project, now: f64, busy: bool) -> bool {
        let Some(last) = &self.last else {
            self.last = Some(Snapshot::of(p));
            return false;
        };
        if last.same(p) {
            self.pending = None;
            return false;
        }
        match &self.pending {
            Some((s, t)) if s.same(p) => {
                if !busy && now - t > SETTLE {
                    self.commit(p, "the last change");
                    return false;
                }
            }
            _ => self.pending = Some((Snapshot::of(p), now)),
        }
        true
    }
    pub fn undo(&mut self, p: &mut Project) -> Option<String> {
        if self.pending.is_some() {
            self.commit(p, "the last change");
        }
        let (label, s) = self.undo.pop()?;
        self.redo.push((label.clone(), Snapshot::of(p)));
        s.restore(p);
        self.last = Some(Snapshot::of(p));
        Some(label)
    }
    pub fn redo(&mut self, p: &mut Project) -> Option<String> {
        if self.pending.is_some() {
            // Something changed since the undo: there is nothing to redo any more.
            self.commit(p, "the last change");
        }
        let (label, s) = self.redo.pop()?;
        self.undo.push((label.clone(), Snapshot::of(p)));
        s.restore(p);
        self.last = Some(Snapshot::of(p));
        Some(label)
    }
}

impl App {
    /// Every frame, after everything has had its chance to change the project.
    pub fn watch_changes(&mut self, ctx: &egui::Context, now: f64) {
        if !self.show_rt.moves.is_empty() {
            self.history.rebase_rig(&self.project);
        }
        if self.show_rt.show_mode {
            // Nothing can be edited in Show Mode.
            self.history.rebase(&self.project);
            return;
        }
        let busy = ctx.input(|i| i.pointer.any_down());
        if self.history.watch(&self.project, now, busy) {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
    }

    pub fn undo(&mut self, now: f64) {
        if self.show_rt.show_mode {
            return;
        }
        match self.history.undo(&mut self.project) {
            Some(l) => {
                self.after_undo();
                self.notify(format!("Undone: {l}"), now);
            }
            None => self.notify("Nothing to undo", now),
        }
    }

    pub fn redo(&mut self, now: f64) {
        if self.show_rt.show_mode {
            return;
        }
        match self.history.redo(&mut self.project) {
            Some(l) => {
                self.after_undo();
                self.notify(format!("Redone: {l}"), now);
            }
            None => self.notify("Nothing to redo", now),
        }
    }

    fn after_undo(&mut self) {
        // Keep the selection if it is still there.
        let i = (self.sel & !crate::scene::OBJ_MASK) as usize;
        if self.sel & crate::scene::OBJ_MASK != crate::scene::OBJ_PIECE || i >= self.state().pieces.len() {
            self.sel = 0;
        }
        self.snap_display();
    }

    /// Undo and redo keys (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z). Returns true if one was pressed.
    pub fn undo_keys(&mut self, ctx: &egui::Context, now: f64) -> bool {
        let (z, y, shift) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::Z), i.modifiers.command && i.key_pressed(egui::Key::Y), i.modifiers.shift));
        if y || (z && shift) {
            self.redo(now);
        } else if z {
            self.undo(now);
        }
        z || y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textobj;
    use stagecraft_objectgen as gen;

    fn project() -> Project {
        crate::sample::sample_project(crate::venues::presets().into_iter().find(|v| v.key == "capitol_tamworth").unwrap())
    }

    #[test]
    fn undo_and_redo_a_generated_object() {
        let mut p = project();
        let mut h = History::default();
        h.watch(&p, 0.0, false);
        assert!(!h.can_undo());
        let n = p.scenes[0].state.pieces.len();
        let r = gen::parse("a box 1m x 2m with a door in the front and a house style triangular roof", &gen::ParseOptions::default()).unwrap().recipe;
        let it = textobj::item(&r);
        textobj::keep(&mut p, it.clone(), None);
        textobj::place(&mut p, &Default::default(), &it, Some([0.0, -2.0]));
        h.commit(&p, "Text to Object");
        assert_eq!((p.scenes[0].state.pieces.len(), p.custom_library.len()), (n + 1, 1));
        assert_eq!(h.next_undo(), "Text to Object");
        // A look at another scene isn't a change; undo comes back to where the change was.
        p.current = 1;
        assert!(!h.watch(&p, 1.0, false));
        p.current = 0;
        h.undo(&mut p).unwrap();
        assert_eq!((p.scenes[0].state.pieces.len(), p.custom_library.len()), (n, 0));
        h.redo(&mut p).unwrap();
        assert_eq!((p.scenes[0].state.pieces.len(), p.custom_library.len()), (n + 1, 1));
        assert!(h.redo(&mut p).is_none());
    }

    #[test]
    fn a_drag_is_one_step_and_cues_are_never_touched() {
        let mut p = project();
        let mut h = History::default();
        h.watch(&p, 0.0, false);
        let x0 = p.scenes[0].state.pieces[0].pos[0];
        // Dragging for a second, mouse down all the while.
        for i in 1..=10 {
            p.scenes[0].state.pieces[0].pos[0] = x0 + i as f32 * 0.1;
            assert!(h.watch(&p, i as f64 * 0.1, true));
        }
        h.watch(&p, 1.1, false);
        h.watch(&p, 2.0, false);
        assert!(h.can_undo());
        // Meanwhile a cue is added.
        let cues = p.workspace.lists[0].cues.len();
        p.workspace.lists[0].cues.remove(0);
        h.undo(&mut p).unwrap();
        assert_eq!(p.scenes[0].state.pieces[0].pos[0], x0, "the whole drag in one step");
        assert!(h.undo(&mut p).is_none());
        assert_eq!(p.workspace.lists[0].cues.len(), cues - 1);
        // A new change after an undo forgets the redo.
        assert!(h.can_redo());
        p.scenes[0].state.pieces[0].pos[2] -= 1.0;
        h.commit(&p, "Move");
        assert!(!h.can_redo());
    }

    #[test]
    fn rigging_moved_by_a_cue_is_not_an_edit() {
        let mut p = project();
        p.rig.push(RigItem { id: 1, name: "Winch".into(), kind: RigKind::Winch, pos: [0.0, 8.0, -2.0], rot: 0.0, length: 1.0, drop: 1.0, color: [0; 3], visible: true, carries: None });
        let mut h = History::default();
        h.watch(&p, 0.0, false);
        p.rig[0].drop = 3.0;
        h.rebase_rig(&p);
        assert!(!h.watch(&p, 1.0, false) && !h.can_undo());
    }
}
