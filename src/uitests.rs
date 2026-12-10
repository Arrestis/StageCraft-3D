// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The whole app driven by a pretend mouse and keyboard, with no window.

use crate::app::App;
use crate::gizmo::Handle;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

const BOX: &str = "create a box 1m x 2m with a door in the front and a house style triangular roof";

struct Sim {
    ctx: egui::Context,
    app: App,
    t: f64,
    mods: Modifiers,
}

impl Sim {
    fn new() -> Sim {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        // A test-picture run: never reads or writes this computer's settings.
        let app = App::new(&cc, Some("unused.png".into()));
        let mut s = Sim { ctx, app, t: 0.0, mods: Modifiers::NONE };
        s.app.state_mut().pieces.clear();
        s.idle(4);
        s.app.history.clear();
        s.idle(2);
        s
    }
    fn frame(&mut self, mut events: Vec<Event>) {
        events.insert(0, Event::ModifiersChanged(self.mods));
        self.t += 1.0 / 20.0;
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1480.0, 900.0))), time: Some(self.t), events, focused: true, ..Default::default() };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
    }
    fn idle(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![]);
        }
    }
    fn button(&mut self, pos: Pos2, pressed: bool) {
        self.frame(vec![Event::PointerMoved(pos), Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: self.mods }]);
    }
    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, true);
        self.button(pos, false);
        self.idle(1);
    }
    fn drag(&mut self, a: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(a)]);
        self.button(a, true);
        for i in 1..=8 {
            self.frame(vec![Event::PointerMoved(a + by * (i as f32 / 8.0))]);
        }
        self.button(a + by, false);
        // Long enough for undo to take note.
        self.idle(14);
    }
    fn key(&mut self, key: Key, mods: Modifiers) {
        self.mods = mods;
        let e = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: mods };
        self.frame(vec![e(true)]);
        self.frame(vec![e(false)]);
        self.mods = Modifiers::NONE;
        self.idle(1);
    }
    fn spot(&self, h: Handle) -> Pos2 {
        self.app.test_spots().into_iter().find(|s| s.handle == h).unwrap_or_else(|| panic!("no {h:?} handle")).at
    }
    fn built() -> Sim {
        let mut s = Sim::new();
        s.app.text.say(BOX, false);
        s.app.build_from_text(0.0);
        s.app.focus_selected();
        s.idle(30);
        s
    }
}

#[test]
fn type_a_description_press_enter_and_undo_it() {
    let mut s = Sim::new();
    // The prompt box, at the top of the Pieces tab.
    s.click(Pos2::new(150.0, 160.0));
    s.frame(vec![Event::Text(BOX.into())]);
    s.idle(1);
    assert_eq!(s.app.text.prompt, BOX, "typing goes in the prompt box");
    assert!(s.app.text.recipe.is_some(), "and is understood as you type");
    assert!(s.app.state().pieces.is_empty(), "nothing is built yet");
    s.key(Key::Enter, Modifiers::NONE);
    assert_eq!((s.app.state().pieces.len(), s.app.project.custom_library.len()), (1, 1), "on the stage and in the library");
    assert_eq!(s.app.text.prompt, BOX, "Enter doesn't add a line");
    let p = &s.app.state().pieces[0];
    assert!(p.recipe.is_some() && p.pos[1] == 0.0);
    assert_eq!(s.app.sel, crate::scene::OBJ_PIECE, "it is selected");
    s.key(Key::Z, Modifiers::COMMAND | Modifiers::CTRL);
    assert_eq!((s.app.state().pieces.len(), s.app.project.custom_library.len()), (0, 0), "Ctrl+Z takes it back");
    s.key(Key::Y, Modifiers::COMMAND | Modifiers::CTRL);
    assert_eq!((s.app.state().pieces.len(), s.app.project.custom_library.len()), (1, 1), "Ctrl+Y puts it back");
}

#[test]
fn push_pull_handles_resize_it_and_undo_in_one_step() {
    let mut s = Sim::built();
    let before = s.app.state().pieces[0].clone();
    let h = s.spot(Handle::Size(1, 1.0));
    s.drag(h, Vec2::new(0.0, -60.0));
    let after = s.app.state().pieces[0].clone();
    let (a, b) = (&before.recipe.as_ref().unwrap().units[0], &after.recipe.as_ref().unwrap().units[0]);
    assert!(b.h > a.h + 0.1, "taller: {} then {}", a.h, b.h);
    assert_eq!(a.openings[0].w, b.openings[0].w, "the door keeps its size");
    assert_eq!(after.pos, before.pos, "and it stays where it was");
    s.key(Key::Z, Modifiers::COMMAND | Modifiers::CTRL);
    assert_eq!(s.app.state().pieces[0], before, "one undo");
}

#[test]
fn arrows_move_it_and_the_ring_turns_it() {
    let mut s = Sim::built();
    let p0 = s.app.state().pieces[0].clone();
    let h = s.spot(Handle::MoveX);
    s.drag(h, Vec2::new(60.0, 10.0));
    let p1 = s.app.state().pieces[0].clone();
    assert!((p1.pos[0] - p0.pos[0]).abs() > 0.2 && p1.pos[2] == p0.pos[2], "only across: {:?} then {:?}", p0.pos, p1.pos);
    let h = s.spot(Handle::Turn);
    s.drag(h, Vec2::new(-80.0, 30.0));
    let p2 = s.app.state().pieces[0].clone();
    assert!(p2.rot != p1.rot && p2.pos == p1.pos && p2.size == p1.size, "only turned: {} then {}", p1.rot, p2.rot);
    assert!((p2.rot / 15.0 - (p2.rot / 15.0).round()).abs() < 1e-3, "in 15 degree steps");
    let h = s.spot(Handle::MoveY);
    s.drag(h, Vec2::new(0.0, -50.0));
    assert!(s.app.state().pieces[0].pos[1] > 0.05);
    for _ in 0..3 {
        s.key(Key::Z, Modifiers::COMMAND | Modifiers::CTRL);
    }
    assert_eq!(s.app.state().pieces[0], p0, "three undos, three changes");
}

#[test]
fn handles_are_hidden_when_they_should_be() {
    let mut s = Sim::built();
    assert!(!s.app.test_spots().is_empty());
    // A click on a handle keeps the piece selected.
    let h = s.spot(Handle::MoveX);
    s.click(h);
    assert_eq!(s.app.sel, crate::scene::OBJ_PIECE);
    s.app.state_mut().pieces[0].locked = true;
    assert!(s.app.test_spots().is_empty(), "locked");
    s.app.state_mut().pieces[0].locked = false;
    s.app.show_rt.show_mode = true;
    assert!(s.app.test_spots().is_empty(), "Show Mode");
    s.idle(2);
    s.key(Key::Z, Modifiers::COMMAND | Modifiers::CTRL);
    assert_eq!(s.app.state().pieces.len(), 1, "no undo in Show Mode");
    s.app.build_from_text(0.0);
    assert_eq!(s.app.state().pieces.len(), 1, "and no building");
}

#[test]
fn every_window_of_it_draws() {
    let mut s = Sim::built();
    s.app.text.open = true;
    s.idle(3);
    s.app.text.keywords = true;
    s.idle(3);
    for e in stagecraft_objectgen::keywords::EXAMPLES {
        s.app.text.say(e, false);
        s.idle(1);
    }
    s.app.text.say("a sparkly nothing", false);
    s.idle(2);
    s.app.edit_piece_words(0);
    assert_eq!(s.app.text.prompt, BOX);
    s.app.show_rt.help_open = true;
    s.app.show_rt.help_search = "gable".into();
    s.idle(3);
    // The Generated category on its own.
    s.app.lib_cat = crate::library::CATEGORIES.len() + 1;
    s.idle(2);
    let it = s.app.project.custom_library[0].clone();
    s.app.place_item(&it, 0.0);
    s.idle(2);
    assert_eq!(s.app.state().pieces.len(), 2);
    assert_ne!(s.app.state().pieces[0].pos, s.app.state().pieces[1].pos, "each in its own spot");
}
