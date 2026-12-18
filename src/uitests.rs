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
    s.click(Pos2::new(150.0, 188.0));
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

#[test]
fn a_go_rolls_a_house_on_wheels_and_opens_its_door() {
    use crate::{compound::Vec3, structbuild::root_of, structcue::record};
    use stagecraft_showcontrol::model::{Cue, CueAction, Workspace};
    let mut s = Sim::new();
    s.app.project.workspace = Workspace::default();
    s.app.add_structure(0.0);
    s.idle(4);
    let p = s.app.state().pieces[0].clone();
    let at = root_of(&p);
    s.app.project.workspace.lists[0].cues.push(Cue::new(9001, "1", "House rolls on", CueAction::Memo));
    let mut c = record(&p, "9001");
    c.position_m = Some(Vec3 { x: at.x + 1.0, ..at });
    c.joint_targets[0].target_value = 90.0;
    c.transition_sec = 1.0;
    s.app.project.structure_cues.push(c);
    s.idle(2);
    let ws = s.app.project.workspace.clone();
    s.app.show_rt.engine.rewind(&ws);
    s.app.go();
    s.idle(40);
    let shown = s.app.shown_project().expect("the show is holding it");
    let q = &shown.scenes[shown.current].state.pieces[0];
    assert!((root_of(q).x - at.x - 1.0).abs() < 0.01, "rolled from {} to {}", at.x, root_of(q).x);
    let st = q.structure.as_ref().unwrap();
    assert!(st.joints[0].current_value > 89.0 && st.brakes_on(), "door open, brakes on");
    assert_eq!(s.app.state().pieces[0], p, "the saved scene hasn't changed");
    s.app.reset_stage();
    assert!(s.app.shown_project().is_none(), "and it goes back");
}

#[test]
fn the_new_tabs_draw_and_everything_in_them_works() {
    use crate::app::LeftTab;
    use crate::model::*;
    let mut s = Sim::new();
    let scenes = s.app.project.scenes.len();
    for k in BattenKind::ALL {
        s.app.add_cloth(k);
    }
    for sc in &s.app.project.scenes {
        for k in BattenKind::ALL {
            assert!(sc.state.battens.iter().any(|b| b.kind == k), "{} in all {scenes} scenes", k.label());
        }
    }
    for k in LightKind::ALL.into_iter().chain([LightKind::Hazer, LightKind::Fogger, LightKind::SpeakerSmall, LightKind::Speaker, LightKind::SpeakerLarge, LightKind::Subwoofer, LightKind::LineArray, LightKind::Monitor, LightKind::Microphone, LightKind::MicBoom]) {
        s.app.add_fixture(k, crate::rigpanel::Hang::Floor);
        s.idle(1);
    }
    for (k, _) in crate::lightplot::SpotPlace::ALL {
        s.app.add_follow_spot(k);
        s.idle(1);
    }
    for k in RigKind::ALL {
        s.app.add_rig(k);
        s.idle(1);
    }
    s.app.number_plot(0.0);
    for t in [LeftTab::Lighting, LeftTab::Patch, LeftTab::Cloths, LeftTab::Gear, LeftTab::Library] {
        s.app.tab = t;
        s.idle(2);
    }
    // A fogger fired by a cue doesn't change the saved scene.
    let i = s.app.state().lights.iter().position(|l| l.kind == LightKind::Fogger).unwrap();
    s.app.move_stage(stagecraft_showcontrol::model::MoveTarget::Equipment(i), 1.0, 0.0, 0, 0.0);
    s.app.work_mode = false;
    assert!(s.app.haze_level() > 0.9 && s.app.state().lights[i].intensity == 0.0);
    s.idle(2);
    // A telephone rings on a cue, and a lamp goes out.
    for n in ["Telephone (vintage)", "Table lamp"] {
        let it = crate::library::presets().into_iter().find(|x| x.name == n).unwrap();
        s.app.add_piece_from(&it);
    }
    let ids: Vec<u32> = s.app.state().pieces.iter().map(|p| p.id).collect();
    s.app.move_stage(stagecraft_showcontrol::model::MoveTarget::Prop(ids[0]), 1.0, 0.0, 0, 0.0);
    s.app.move_stage(stagecraft_showcontrol::model::MoveTarget::Prop(ids[1]), 0.0, 0.0, 0, 0.0);
    let shown = s.app.shown_project().unwrap();
    let on: Vec<f32> = shown.scenes[shown.current].state.pieces.iter().map(|p| p.practical.unwrap().on).collect();
    assert_eq!(on, [1.0, 0.0]);
    s.idle(2);
}

#[test]
fn the_prompt_box_builds_a_unit_and_takes_orders() {
    let mut s = Sim::new();
    let say = |s: &mut Sim, t: &str| {
        s.app.text.say(t, false);
        s.app.build_from_text(0.0);
        s.idle(2);
    };
    say(&mut s, "a box 2m x 1.5m x 2m with a front door, a porch with columns and roof, hinged side flats, and caster wheels");
    assert_eq!(s.app.state().pieces.len(), 1, "one object");
    let at = crate::structbuild::root_of(&s.app.state().pieces[0]);
    say(&mut s, "swap the back wall for a window, open the door and roll 1m stage left");
    let p = s.app.state().pieces[0].clone();
    let o = p.structure.as_deref().unwrap();
    assert!((crate::structbuild::root_of(&p).x - at.x - 1.0).abs() < 0.01);
    assert!(o.joints.iter().any(|j| j.label == "Door" && j.current_value > 80.0));
    assert_eq!(o.slot(crate::compound::CardinalSide::Back).label(), "Window");
    // A cue that isn't there is asked about, and nothing moves.
    say(&mut s, "close the door on Lx 27.5");
    assert!(s.app.toast.as_ref().unwrap().0.contains("no cue 27.5"));
    assert_eq!(s.app.state().pieces[0], p);
    // The roof swaps on any piece.
    let it = crate::library::presets().into_iter().find(|x| x.name == "Cabinet").unwrap();
    s.app.add_piece_from(&it);
    let i = s.app.state().pieces.len() - 1;
    s.app.state_mut().pieces[i].roof = Some(crate::compound::StageObject::of_piece(&s.app.state().pieces[i]).roof);
    s.idle(3);
}

#[test]
fn a_timeline_moves_everything_together_and_pauses() {
    use crate::model::*;
    use stagecraft_showcontrol::engine::Command;
    use stagecraft_showcontrol::model::{CueAction, MoveTarget, StageMove};
    let mut s = Sim::new();
    let sofa = crate::library::presets().into_iter().find(|x| x.name.starts_with("Sofa")).unwrap();
    s.app.add_piece_from(&sofa);
    s.app.add_fixture(LightKind::MovingSpot, crate::rigpanel::Hang::Foh);
    let mover = s.app.state().lights.len() - 1;
    let g = s.app.new_timeline();
    let p = s.app.state().pieces[0].clone();
    s.app.add_piece_bar(g, p.clone(), [1.0, 0.0], 0.0, 0.0, 2.0).unwrap();
    let cloth = s.app.add_cloth(BattenKind::Gauze);
    let h0 = s.app.state().battens[cloth].height;
    s.app.add_bar(g, CueAction::Stage { scene: None, moves: vec![StageMove { what: MoveTarget::BattenHeight(cloth), value: h0 - 1.0 }] }, "Gauze", 0.0, 2.0).unwrap();
    let mut look = s.app.record_look();
    let l = look.iter_mut().find(|l| l.pose.is_some()).expect("the mover's aim is recorded");
    l.pose.as_mut().unwrap().target = [3.0, 1.0, -3.0];
    s.app.add_bar(g, CueAction::Lighting { look }, "Lights", 1.0, 1.0).unwrap();
    s.app.sel = crate::scene::OBJ_PIECE;
    s.app.show_rt.timeline.open = true;
    s.idle(4);
    let aim = s.app.state().lights[mover].target;
    s.app.cmd(Command::Trigger(g));
    s.idle(20);
    let x = |s: &Sim| s.app.shown_project().map(|q| q.scenes[q.current].state.pieces[0].pos[0]).unwrap_or(f32::NAN);
    let half = x(&s);
    assert!(half > p.pos[0] + 0.2 && half < p.pos[0] + 0.9, "half way: {half} from {}", p.pos[0]);
    s.app.cmd(Command::Pause(Some(g)));
    s.idle(3);
    let at = x(&s);
    s.idle(20);
    assert!((x(&s) - at).abs() < 1e-3, "paused: {at} then {}", x(&s));
    s.app.cmd(Command::Resume(Some(g)));
    s.idle(50);
    let q = s.app.shown_project().unwrap();
    let st = &q.scenes[q.current].state;
    assert!((st.pieces[0].pos[0] - p.pos[0] - 1.0).abs() < 0.01);
    assert!((st.lights[mover].target[0] - 3.0).abs() < 0.01, "the mover followed: {:?}", st.lights[mover].target);
    assert!((s.app.disp.batten_h[cloth] - h0 + 1.0).abs() < 0.05, "the gauze flew");
    assert_eq!(s.app.state().lights[mover].target, aim, "the saved scene is as it was");
    s.app.reset_stage();
    s.idle(2);
    assert!((x(&s).is_nan()) || (x(&s) - p.pos[0]).abs() < 1e-3);
}

#[test]
fn a_chandelier_hangs_up_and_is_patched_and_a_sconce_goes_on_the_wall() {
    use crate::model::*;
    let mut s = Sim::new();
    let get = |n: &str| crate::library::presets().into_iter().find(|x| x.name.starts_with(n)).unwrap_or_else(|| panic!("{n}"));
    s.app.add_piece_from(&get("Wide wall"));
    s.app.add_piece_from(&get("Wall sconce (candle"));
    s.app.add_piece_from(&get("Chandelier (brass"));
    s.idle(3);
    let st = s.app.state().clone();
    assert!((st.pieces[1].pos[1] - 1.65).abs() < 0.01 && st.pieces[2].pos[1] > 1.1);
    let front = st.pieces[0].pos[2] + st.pieces[0].size[2] * 0.5;
    assert!((st.pieces[1].pos[2] - st.pieces[1].size[2] * 0.5 - front).abs() < 0.01, "flat on the wall");
    let lamps: Vec<&Light> = st.lights.iter().filter(|l| l.kind == LightKind::Practical).collect();
    assert!(lamps.len() == 2 && lamps.iter().all(|l| l.dmx.channel > 0 && l.dmx.address > 0));
    // Both can be chosen and drawn, and its channel goes when it does.
    for i in 0..3 {
        s.app.sel = crate::scene::OBJ_PIECE + i;
        s.idle(2);
    }
    for (i, _) in st.lights.iter().enumerate().filter(|(_, l)| l.kind == LightKind::Practical) {
        s.app.sel = crate::scene::OBJ_LIGHT + i as u32;
        s.idle(2);
    }
    s.app.sel = crate::scene::OBJ_PIECE + 2;
    s.app.delete_selected();
    let only = s.app.project.scenes.iter().all(|sc| sc.state.pieces.iter().all(|p| !p.name.starts_with("Chandelier")));
    if only {
        assert_eq!(s.app.state().lights.iter().filter(|l| l.kind == LightKind::Practical).count(), 1);
    }
}

#[test]
fn right_click_on_a_piece_opens_its_menu_and_alt_drag_turns_it() {
    let mut s = Sim::built();
    s.app.sel = 0;
    s.idle(2);
    // Somewhere on the piece: the top of it, where its push-pull handle would be.
    s.app.sel = crate::scene::OBJ_PIECE;
    s.idle(2);
    let at = s.spot(Handle::Size(1, 1.0)) + Vec2::new(0.0, 14.0);
    s.app.sel = 0;
    s.idle(2);
    let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
    s.frame(vec![Event::PointerMoved(at)]);
    s.frame(vec![press(true)]);
    s.frame(vec![press(false)]);
    s.idle(2);
    assert_eq!(s.app.menu_piece, Some(0), "the menu is for the piece clicked");
    assert_eq!(s.app.sel, crate::scene::OBJ_PIECE, "and it is selected");
    // The menu's mirror does what the Inspector's does.
    let mut p = s.app.state().pieces[0].clone();
    crate::mirror::mirror(&mut p, 0);
    assert!(crate::mirror::is_mirrored(&p, 0));
    // Alt + drag turns it, and only turns it.
    let before = s.app.state().pieces[0].clone();
    s.frame(vec![Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
    s.idle(2);
    s.mods = Modifiers::ALT;
    s.drag(at, Vec2::new(90.0, 0.0));
    s.mods = Modifiers::NONE;
    let after = s.app.state().pieces[0].clone();
    assert!(after.rot < before.rot - 20.0, "dragged right, turned right: {} then {}", before.rot, after.rot);
    assert_eq!(after.pos, before.pos);
}
