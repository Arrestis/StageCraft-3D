// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The Stagecraft 3D application: state, camera, 3D viewport and interaction.

use crate::checks::{self, Warning};
use crate::library;
use crate::math::*;
use crate::model::*;
use crate::raster::{self, Cam, CamMats, Frame};
use crate::scene::{self, *};
use crate::venues;
use egui::{Color32, Pos2, Rect, Sense, Vec2};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CamPreset {
    Director,
    Overview,
    TopDown,
    WingSL,
    WingSR,
    Free,
}

impl CamPreset {
    pub fn label(self) -> &'static str {
        match self {
            CamPreset::Director => "🎬 Director / Audience",
            CamPreset::Overview => "🧊 3/4 Overview",
            CamPreset::TopDown => "🗺 Ground Plan",
            CamPreset::WingSL => "◀ SL Wing",
            CamPreset::WingSR => "▶ SR Wing",
            CamPreset::Free => "✋ Free Orbit",
        }
    }
    pub const ALL: [CamPreset; 6] = [
        CamPreset::Director,
        CamPreset::Overview,
        CamPreset::TopDown,
        CamPreset::WingSL,
        CamPreset::WingSR,
        CamPreset::Free,
    ];
}

#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    pub target: V3,
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub fov: f32,
    pub ortho: bool,
    pub ortho_h: f32,
}

impl Orbit {
    pub fn eye(&self) -> V3 {
        let (sy, cy) = self.yaw.to_radians().sin_cos();
        let (sp, cp) = self.pitch.to_radians().sin_cos();
        self.target + v3(cp * sy, sp, cp * cy) * self.dist
    }
    pub fn cam(&self) -> Cam {
        Cam { eye: self.eye(), target: self.target, fov: self.fov, ortho: self.ortho, ortho_h: self.ortho_h }
    }
    pub fn from_eye(eye: V3, target: V3, fov: f32) -> Orbit {
        let d = eye - target;
        let dist = d.len().max(0.5);
        let pitch = (d.y / dist).clamp(-1.0, 1.0).asin().to_degrees();
        let yaw = d.x.atan2(d.z).to_degrees();
        Orbit { target, yaw, pitch, dist, fov, ortho: false, ortho_h: 10.0 }
    }
    fn lerp(&self, o: &Orbit, t: f32) -> Orbit {
        let mut dy = o.yaw - self.yaw;
        while dy > 180.0 {
            dy -= 360.0;
        }
        while dy < -180.0 {
            dy += 360.0;
        }
        Orbit {
            target: self.target.lerp(o.target, t),
            yaw: self.yaw + dy * t,
            pitch: self.pitch + (o.pitch - self.pitch) * t,
            dist: self.dist + (o.dist - self.dist) * t,
            fov: self.fov + (o.fov - self.fov) * t,
            ortho: o.ortho,
            ortho_h: self.ortho_h + (o.ortho_h - self.ortho_h) * t,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LeftTab {
    Venue,
    Library,
    Lighting,
    Patch,
    Scenes,
    Cloths,
    Gear,
}

pub struct Builder {
    pub item: LibItem,
    pub editing_piece: Option<u32>,
    pub editing_lib: Option<usize>,
    pub preview_on_stage: bool,
    /// What it's made of (the item's blocks are made from this).
    pub made_of: crate::assembly::Assembly,
    pub picker: crate::partpicker::Picker,
    /// Looking at its parts, rather than at what can be added.
    pub show_parts: bool,
}

impl Builder {
    pub fn new(item: LibItem) -> Builder {
        let made_of = crate::assembly::Assembly::of(&item);
        Builder { show_parts: !made_of.is_empty(), made_of, item, editing_piece: None, editing_lib: None, preview_on_stage: true, picker: Default::default() }
    }
}

enum Drag {
    Orbit,
    Pan,
    Piece { idx: usize, offset: V3, plane_y: f32, vertical: bool, start_elev: f32 },
    Batten { idx: usize },
    LightAim { idx: usize },
    Rig { idx: usize, offset: V3, plane_y: f32, vertical: bool },
    /// One of the handles round the selected piece.
    Handle(Box<crate::gizmo::Grab>),
    /// Alt + drag on a piece: turn it left or right.
    Spin { idx: usize, start_rot: f32, start_x: f32 },
    Revolve,
    Pit,
    Lift,
}

struct Shot {
    path: String,
    frames: u32,
    requested: bool,
    /// Crop to the viewport (snapshot export) or keep the whole window.
    crop: Option<Rect>,
    ppp: f32,
}

pub struct App {
    pub project: Project,
    pub venues: Vec<Venue>,
    pub library: Vec<LibItem>,
    pub disp: Display,
    pub orbit: Orbit,
    pub orbit_goal: Option<Orbit>,
    pub cam_preset: CamPreset,
    fb: Frame,
    tex: Option<egui::TextureHandle>,
    last_cm: Option<CamMats>,
    last_view_rect: Rect,
    pub render_scale: f32,
    pub sel: u32,
    pub work_mode: bool,
    pub show_beams: bool,
    pub snap: bool,
    pub snap_step: f32,
    pub rot_step: f32,
    /// Show safety zones round pyrotechnics.
    pub show_pyro_zones: bool,
    /// Effects being previewed from the Inspector: light index and when the preview ends.
    pub fx_preview: Vec<(usize, f64)>,
    /// The set piece whose right-click menu is open.
    pub menu_piece: Option<usize>,
    /// Shift is held (for snapping while turning).
    pub held_shift: bool,
    pub show_warnings: bool,
    pub show_labels: bool,
    pub show_grid: bool,
    pub show_sightlines: bool,
    pub show_rigging: bool,
    pub feet: bool,
    pub animate: bool,
    /// Hinged parts on their way open or shut.
    pub swings: crate::swinganim::Swings,
    pub tab: LeftTab,
    pub builder: Option<Builder>,
    drag: Option<Drag>,
    pub aim_mode: bool,
    pub toast: Option<(String, f64)>,
    shot: Option<Shot>,
    shot_slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    pub warnings: Vec<Warning>,
    pub lib_cat: usize,
    pub lib_filter: String,
    pub show_warn_list: bool,
    last_render_ms: f32,
    exit_after_shot: bool,
    /// The app icon, shown next to the name in the top bar.
    pub logo: Option<egui::TextureHandle>,
    /// Settings kept on this computer (start-up screen, theatre company name).
    pub prefs: crate::startup::Prefs,
    /// The start-up screen, while it is showing.
    pub splash: Option<crate::startup::Splash>,
    pub show_startup_win: bool,
    pub show_about: bool,
    /// The large app picture (start-up screen and About box), loaded when first needed.
    pub big_logo: Option<egui::TextureHandle>,
    /// Your own start-up picture: the file it came from, and the picture (None if it can't be read).
    pub own_picture: Option<(String, Option<egui::TextureHandle>)>,
    /// Making test pictures (`--screenshot`): don't read or write this computer's settings.
    pub test_mode: bool,
    /// Venues you added, kept on this computer.
    pub my_venues: Vec<crate::venue_lib::VenueFile>,
    /// The Add New Theatre wizard, while it is open.
    pub wizard: Option<crate::wizard::Wizard>,
    /// The running show: playhead, running cues, sound, network and MIDI.
    pub show_rt: crate::show::Runtime,
    /// Folder of the project file last opened or saved (sound files are looked for there).
    pub project_dir: Option<std::path::PathBuf>,
    /// The app icon for extra windows (Live Stage).
    pub icon_data: Option<std::sync::Arc<egui::IconData>>,
    /// Undo and redo for set design.
    pub history: crate::undo::History,
    /// Show the drag handles round the selected piece.
    pub show_handles: bool,
    /// The Text to Object prompt and window.
    pub text: crate::textpanel::TextPanel,
    /// Generated objects kept on this computer for every project.
    pub shelf: Vec<LibItem>,
    /// Small pictures of library objects.
    pub thumbs: std::collections::HashMap<u64, egui::TextureHandle>,
    /// Where the stage floor was last clicked (x, z).
    pub stage_point: Option<[f32; 2]>,
}

fn load_icon_data() -> Option<std::sync::Arc<egui::IconData>> {
    let img = image::load_from_memory(include_bytes!("../assets/icon-256.png")).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(std::sync::Arc::new(egui::IconData { rgba: img.into_raw(), width: w, height: h }))
}

fn load_logo(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(include_bytes!("../assets/icon-256.png")).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("stagecraft-logo", color, egui::TextureOptions::LINEAR))
}

pub fn deg_wrap(a: f32) -> f32 {
    let mut a = a % 360.0;
    if a > 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<String>) -> Self {
        let venues = venues::presets();
        let venue = venues.iter().find(|v| v.key == "armidale_playhouse").cloned().unwrap_or_else(|| venues[0].clone());
        let project = crate::sample::sample_project(venue);
        let test_mode = screenshot.is_some();
        let prefs = if test_mode { crate::startup::Prefs::default() } else { crate::startup::Prefs::load() };
        crate::style::apply(&cc.egui_ctx, !prefs.light_mode);
        let splash = (!test_mode && prefs.show_splash).then(|| crate::startup::Splash::new(false));
        let mut app = App {
            project,
            venues,
            library: library::presets(),
            disp: Display::default(),
            orbit: Orbit::from_eye(v3(10.0, 10.0, 18.0), v3(0.0, 1.0, -4.0), 50.0),
            orbit_goal: None,
            cam_preset: CamPreset::Overview,
            fb: Frame::new(),
            tex: None,
            last_cm: None,
            last_view_rect: Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0)),
            render_scale: 1.0,
            sel: 0,
            work_mode: true,
            show_beams: true,
            snap: true,
            snap_step: 0.25,
            rot_step: 15.0,
            held_shift: false,
            menu_piece: None,
            show_pyro_zones: true,
            fx_preview: Vec::new(),
            show_warnings: true,
            show_labels: true,
            show_grid: true,
            show_sightlines: false,
            show_rigging: true,
            feet: false,
            animate: true,
            swings: Default::default(),
            tab: LeftTab::Library,
            builder: None,
            drag: None,
            aim_mode: false,
            toast: None,
            shot: None,
            shot_slot: Arc::new(Mutex::new(None)),
            warnings: Vec::new(),
            lib_cat: 0,
            lib_filter: String::new(),
            show_warn_list: false,
            last_render_ms: 0.0,
            exit_after_shot: false,
            logo: load_logo(&cc.egui_ctx),
            prefs,
            splash,
            show_startup_win: false,
            show_about: false,
            big_logo: None,
            own_picture: None,
            test_mode,
            my_venues: if test_mode { Vec::new() } else { crate::venue_lib::load_all() },
            wizard: None,
            show_rt: Default::default(),
            icon_data: load_icon_data(),
            project_dir: None,
            history: Default::default(),
            show_handles: true,
            text: Default::default(),
            shelf: if test_mode { Vec::new() } else { crate::textobj::load_shelf() },
            thumbs: Default::default(),
            stage_point: None,
        };
        app.snap_display();
        app.apply_cam_preset(CamPreset::Overview, false, 1.6);
        // Optional start-up state for testing views, e.g. STAGECRAFT_DEMO="venue=black_box,cue,cam=director".
        if let Ok(demo) = std::env::var("STAGECRAFT_DEMO") {
            for tok in demo.split(',') {
                let (k, val) = tok.split_once('=').unwrap_or((tok, ""));
                match k {
                    "venue" => {
                        if let Some(v) = app.venues.iter().find(|v| v.key == val).cloned() {
                            app.project = crate::sample::sample_project(v);
                            app.snap_display();
                        }
                    }
                    "cue" => app.work_mode = false,
                    "nobeams" => app.show_beams = false,
                    "sightlines" => app.show_sightlines = true,
                    "feet" => app.feet = true,
                    "scene" => {
                        app.project.current = val.parse::<usize>().unwrap_or(0).min(app.project.scenes.len() - 1);
                        app.snap_display();
                    }
                    "sel" => {
                        let (kind, i) = val.split_once(':').unwrap_or((val, "0"));
                        let i: u32 = i.parse().unwrap_or(0);
                        app.sel = match kind {
                            "piece" => OBJ_PIECE + i,
                            "batten" => OBJ_BATTEN + i,
                            "light" => OBJ_LIGHT + i,
                            "rig" => crate::rig::OBJ_RIG + i,
                            "revolve" => OBJ_REVOLVE,
                            "pit" => OBJ_PIT,
                            _ => 0,
                        };
                    }
                    "tab" => {
                        app.tab = match val {
                            "venue" => LeftTab::Venue,
                            "lights" => LeftTab::Lighting,
                            "patch" => LeftTab::Patch,
                            "scenes" => LeftTab::Scenes,
                            "cloths" => LeftTab::Cloths,
                            "gear" => LeftTab::Gear,
                            _ => LeftTab::Library,
                        }
                    }
                    "timeline" => {
                        // A test picture of the timeline, playing.
                        use stagecraft_showcontrol::model::*;
                        let g = app.new_timeline();
                        let ps: Vec<crate::model::Piece> = app.state().pieces.iter().take(6).cloned().collect();
                        for (k, p) in ps.iter().enumerate().skip(3).take(2) {
                            app.add_piece_bar(g, p.clone(), [0.0, -1.0], 45.0, k as f32 * 0.8, 4.0);
                        }
                        let look = app.record_look();
                        app.add_bar(g, CueAction::Lighting { look: look.clone() }, "Moonlight", 0.5, 3.0);
                        app.add_bar(g, CueAction::Lighting { look }, "Dawn", 6.0, 4.0);
                        app.add_bar(g, CueAction::Stage { scene: None, moves: vec![StageMove { what: MoveTarget::BattenHeight(4), value: 5.0 }] }, "Cloth flies in", 2.0, 4.0);
                        app.add_bar(g, CueAction::Audio(AudioParams::default()), "Thunder", 1.5, 3.5);
                        app.show_rt.timeline.open = true;
                    }
                    "add" => {
                        if let Some(it) = library::presets().into_iter().find(|x| x.name.to_lowercase().starts_with(&val.replace('_', " "))) {
                            app.add_piece_from(&it);
                        }
                    }
                    "gear" => {
                        // A test picture: follow spot on an actor, window gobo, fog, speakers, a scrim.
                        use crate::model::*;
                        app.add_cloth(BattenKind::Portal);
                        app.add_cloth(BattenKind::Gauze);
                        for k in [LightKind::Fogger, LightKind::LineArray, LightKind::LineArray, LightKind::Subwoofer, LightKind::MicBoom, LightKind::Monitor] {
                            app.add_fixture(k, crate::rigpanel::Hang::Floor);
                        }
                        app.add_fixture(LightKind::Profile, crate::rigpanel::Hang::Foh);
                        app.add_follow_spot(crate::lightplot::SpotPlace::BioBox);
                        let who = app.state().pieces.iter().find(|p| p.name.starts_with("Actor")).map(|p| p.id);
                        let n = app.state().lights.len();
                        for (i, l) in app.state_mut().lights.iter_mut().enumerate() {
                            match l.kind {
                                LightKind::Fogger => l.intensity = 1.0,
                                LightKind::FollowSpot => (l.track, l.iris, l.intensity) = (who, Iris::FullBody, 1.0),
                                _ if i + 2 == n => (l.gobo, l.intensity, l.target, l.beam_deg) = (8, 1.0, [-1.5, 1.5, -3.4], 14.0),
                                k if k.is_lantern() => l.intensity *= 0.15,
                                _ => {}
                            }
                        }
                        app.sel = 0;
                    }
                    "structure" => {
                        // A test picture of a structure; "open" opens it, a number picks its roof.
                        app.add_structure(0.0);
                        let i = app.state().pieces.len() - 1;
                        let p = &mut app.state_mut().pieces[i];
                        if let Some(mut s) = p.structure.as_deref().cloned() {
                            for w in val.split('+') {
                                if w == "open" {
                                    s.toggle_open();
                                }
                                if let Some(k) = w.parse::<usize>().ok().and_then(|n| crate::compound::RoofStyle::ALL.get(n)) {
                                    s.roof.active_style = *k;
                                    s.roof.pitch_deg = k.usual_pitch();
                                }
                            }
                            crate::structbuild::change(p, s);
                        }
                        app.focus_selected();
                    }
                    "builder" => app.open_builder(None),
                    "bparts" => {
                        // Test pictures: parts already in the builder, and what's typed in its search.
                        app.open_builder(None);
                        if let Some(b) = &mut app.builder {
                            for w in val.split('+') {
                                if let Some(i) = stagecraft_objectgen::lexicon::find(&w.replace('_', " ")) {
                                    b.made_of.add(stagecraft_objectgen::Unit::of_term(i));
                                }
                            }
                            b.made_of.store(&mut b.item);
                        }
                    }
                    "bsearch" => {
                        if let Some(b) = &mut app.builder {
                            b.picker.query = val.replace('_', " ");
                        }
                    }
                    "blist" => {
                        if let Some(b) = &mut app.builder {
                            b.show_parts = true;
                        }
                    }
                    // join=<flat>:<to flat>:<-1 left | 1 right edge>:<fold degrees> (piece numbers)
                    "join" => {
                        let n: Vec<f32> = val.split(':').filter_map(|x| x.parse().ok()).collect();
                        if n.len() >= 3 {
                            let (c, p) = (n[0] as usize, n[1] as usize);
                            let side = if n[2] < 0.0 { -1 } else { 1 };
                            if crate::joins::join(app.state_mut(), c, p, side).is_ok() {
                                if let Some(j) = app.state_mut().pieces[c].hinged_to.as_mut() {
                                    j.angle = n.get(3).copied().unwrap_or(0.0);
                                }
                                crate::joins::apply(app.state_mut());
                            }
                        }
                    }
                    // Close-up of the selected piece (dist = how far back, metres).
                    "focus" => {
                        app.focus_selected();
                        if let Some(mut g) = app.orbit_goal.take() {
                            if let Ok(dist) = val.parse::<f32>() {
                                g.dist = dist;
                            }
                            app.orbit = g;
                        }
                    }
                    "yaw" => app.orbit.yaw = val.parse().unwrap_or(app.orbit.yaw),
                    "pitch" => app.orbit.pitch = val.parse().unwrap_or(app.orbit.pitch),
                    "splash" => app.splash = Some(crate::startup::Splash::new(true)),
                    "company" => app.prefs.company = val.replace('_', " "),
                    "picture" => {
                        app.prefs.picture = val.to_string();
                        app.prefs.use_own_picture = true;
                    }
                    "about" => app.show_about = true,
                    "wizard" => app.wizard = Some(crate::wizard::Wizard::new(&app.project.venue, val.parse().unwrap_or(1))),
                    // A truss on a winch, a boom and a tower, with movers, an LED wash, a hazer and a gobo.
                    "demorig" => app.demo_rig(),
                    // Show control: show[=cart] (operator screen), cuesel=<row>, go=<how many GOs>,
                    // tick=<seconds to run the show>, showmode, settings, live (Live Stage, drawn in
                    // the main window for test pictures), light (light theme).
                    "show" => {
                        app.show_rt.operator = true;
                        app.work_mode = false;
                        if val == "cart" {
                            app.show_rt.container = crate::show::Container::Cart(0);
                        }
                    }
                    "cuesel" => {
                        let rows = app.project.workspace.rows(crate::show::Container::List(0));
                        app.show_rt.sel = val.parse::<usize>().ok().and_then(|i| rows.get(i)).map(|(_, c)| c.id);
                    }
                    "go" => {
                        for _ in 0..val.parse::<usize>().unwrap_or(1) {
                            app.go();
                            let ws = &app.project.workspace;
                            app.show_rt.engine.tick(ws, 0.35);
                        }
                    }
                    // player (detached Show Player, embedded for test pictures), help, connmode=local|network|dmx|custom, liveadd
                    "player" => {
                        app.detach_player();
                        cc.egui_ctx.set_embed_viewports(true);
                    }
                    "help" => {
                        app.show_rt.help_open = true;
                        app.show_rt.help_chapter = val.parse().unwrap_or(0);
                    }
                    "addsound" => {
                        app.add_sound_files(vec![std::path::PathBuf::from(val)], 0.0);
                    }
                    "tabvenue" => app.tab = LeftTab::Venue,
                    "liveadd" => app.show_rt.live_add = true,
                    "connmode" => {
                        use stagecraft_showcontrol::connections::ConnectionMode as M;
                        app.project.workspace.connections.mode = match val { "network" => M::Network, "dmx" => M::Dmx, "custom" => M::Custom, _ => M::Local };
                    }
                    "tick" => {
                        let secs: f64 = val.parse().unwrap_or(1.0);
                        for _ in 0..(secs * 20.0) as usize {
                            let ws = &app.project.workspace;
                            app.show_rt.engine.tick(ws, 0.05);
                        }
                    }
                    "showmode" => app.show_rt.show_mode = true,
                    // 0.11 Text to Object: t2o=words_with_underscores (the prompt), t2owin (its
                    // window), t2okeys (Build Keywords), t2obuild (build it), undo, clear
                    "t2o" => app.text.say(&val.replace('_', " "), app.feet),
                    "t2owin" => app.text.open = true,
                    "t2okeys" => {
                        app.text.open = true;
                        app.text.keywords = true;
                    }
                    "t2obuild" => app.build_from_text(0.0),
                    "undo" => app.undo(0.0),
                    "clear" => app.state_mut().pieces.clear(),
                    // 0.10: states (Show States panel), nomast (masthead hidden), link (link /
                    // separate the selected cue), keep=0|1 (selected cue's sound policy)
                    "states" => app.prefs.show_states = true,
                    "nomast" => app.prefs.show_masthead = false,
                    "link" => {
                        if let Some(id) = app.show_rt.sel {
                            app.toggle_link(id, 0.0);
                        }
                    }
                    "keep" => {
                        if let Some(c) = app.show_rt.sel.and_then(|id| app.project.workspace.find_mut(id)) {
                            c.keep_audio_playing = val != "0";
                        }
                    }
                    "settings" => app.show_rt.settings_open = true,
                    "live" => {
                        app.show_rt.live.open = true;
                        app.show_rt.live.show_info = true;
                        cc.egui_ctx.set_embed_viewports(true);
                    }
                    "light" => {
                        app.prefs.light_mode = true;
                        crate::style::apply(&cc.egui_ctx, false);
                    }
                    "startup" => app.show_startup_win = true,
                    "open" => {
                        let i = (app.sel & !OBJ_MASK) as usize;
                        if app.sel & OBJ_MASK == OBJ_PIECE && i < app.state().pieces.len() {
                            crate::library::toggle_open(&mut app.state_mut().pieces[i]);
                        }
                    }
                    // fixture=<library key>: hang one (first place it can go, or the floor) and select it.
                    "fixture" => {
                        if let Some(m) = crate::fixtures::find(val) {
                            let l = crate::fixtures::light(m, 1);
                            let h = if l.kind.is_effect() { crate::rigpanel::Hang::Floor } else { app.hang_places().into_iter().map(|x| x.1).next().unwrap_or(crate::rigpanel::Hang::Floor) };
                            app.hang_fixture(l, h);
                        }
                    }
                    // level=<0..1>: the selected light's level. door=<i>:<deg>, barnrot=<deg>.
                    "level" | "door" | "barnrot" | "colour" => {
                        let i = (app.sel & !OBJ_MASK) as usize;
                        if app.sel & OBJ_MASK == OBJ_LIGHT && i < app.state().lights.len() {
                            let l = &mut app.state_mut().lights[i];
                            match k {
                                "level" => l.intensity = val.parse().unwrap_or(1.0),
                                "colour" => {
                                    if let Some(e) = l.effect.as_mut() {
                                        e.colour = val.replace('_', " ");
                                    }
                                }
                                "barnrot" => {
                                    if let Some(b) = l.barn.as_mut() {
                                        b.rot = val.parse().unwrap_or(0.0);
                                    }
                                }
                                _ => {
                                    let (d, a) = val.split_once(':').unwrap_or(("0", "60"));
                                    if let Some(b) = l.barn.as_mut() {
                                        b.doors[d.parse::<usize>().unwrap_or(0).min(3)] = a.parse().unwrap_or(60.0);
                                    }
                                }
                            }
                        }
                    }
                    // mirror=x|y|z: mirror the selected piece.
                    "mirror" => {
                        let i = (app.sel & !OBJ_MASK) as usize;
                        if app.sel & OBJ_MASK == OBJ_PIECE && i < app.state().pieces.len() {
                            for c in val.chars() {
                                if let Some(k) = "xyz".find(c) {
                                    crate::mirror::mirror(&mut app.state_mut().pieces[i], k);
                                }
                            }
                        }
                    }
                    "plans" => app.write_plans_to(None, val),
                    "plan1" => app.write_plans_to(Some(0), val),
                    "cam" => {
                        let p = match val {
                            "director" => CamPreset::Director,
                            "plan" => CamPreset::TopDown,
                            "sl" => CamPreset::WingSL,
                            "sr" => CamPreset::WingSR,
                            _ => CamPreset::Overview,
                        };
                        app.apply_cam_preset(p, false, 1.05);
                    }
                    _ => {}
                }
            }
        }
        // --show-player: open straight into the Show Player (no set editor needed).
        if std::env::args().any(|a| a == "--show-player") {
            app.show_rt.operator = true;
            app.show_rt.standalone = true;
            app.work_mode = false;
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Title("Stagecraft 3D – Show Player".into()));
        }
        if let Some(path) = screenshot {
            app.shot = Some(Shot { path, frames: 0, requested: false, crop: None, ppp: 1.0 });
            app.exit_after_shot = true;
        }
        app
    }

    pub fn state(&self) -> &StageState {
        let i = self.project.current.min(self.project.scenes.len() - 1);
        &self.project.scenes[i].state
    }
    pub fn state_mut(&mut self) -> &mut StageState {
        let i = self.project.current.min(self.project.scenes.len() - 1);
        &mut self.project.scenes[i].state
    }

    /// The drag handles on screen now.
    #[cfg(test)]
    pub fn test_spots(&self) -> Vec<crate::gizmo::Spot> {
        let rect = self.last_view_rect;
        let port = crate::gizmo::Port { rect, scale: 1.0, w: rect.width().floor(), h: rect.height().floor() };
        self.last_cm.as_ref().map(|cm| self.handle_spots(cm, &port)).unwrap_or_default()
    }

    pub fn view_rect(&self) -> Rect {
        self.last_view_rect
    }

    pub fn notify(&mut self, msg: impl Into<String>, now: f64) {
        self.toast = Some((msg.into(), now + 3.5));
    }

    // ---------------------------------------------------------------- display animation

    pub fn snap_display(&mut self) {
        let s = self.state().clone();
        self.disp.batten_h = s.battens.iter().map(|b| b.height).collect();
        self.disp.batten_open = s.battens.iter().map(|b| b.open).collect();
        self.disp.revolve = s.revolve_angle;
        self.disp.pit = s.pit_lift;
        self.disp.lift = s.stage_lift;
        let h = &self.show_rt.hold;
        for (i, v) in h.batten_h.iter().enumerate() {
            if let (Some(v), Some(d)) = (v, self.disp.batten_h.get_mut(i)) {
                *d = *v;
            }
        }
        for (i, v) in h.batten_open.iter().enumerate() {
            if let (Some(v), Some(d)) = (v, self.disp.batten_open.get_mut(i)) {
                *d = *v;
            }
        }
        self.disp.revolve = h.revolve.unwrap_or(self.disp.revolve);
        self.disp.pit = h.pit.unwrap_or(self.disp.pit);
        self.disp.lift = h.lift.unwrap_or(self.disp.lift);
    }

    /// Glide shown values towards the scene's values. Returns true while moving.
    fn animate_display(&mut self, dt: f32) -> bool {
        let s = self.state().clone();
        let n = s.battens.len();
        if self.disp.batten_h.len() != n {
            self.disp.batten_h.resize(n, 0.0);
            self.disp.batten_open.resize(n, 1.0);
            for (i, b) in s.battens.iter().enumerate() {
                self.disp.batten_h[i] = b.height;
                self.disp.batten_open[i] = b.open;
            }
        }
        if !self.animate {
            self.snap_display();
            return false;
        }
        let mut moving = false;
        let step = |cur: &mut f32, goal: f32, speed: f32, moving: &mut bool| {
            let d = goal - *cur;
            if d.abs() > 1e-4 {
                let m = speed * dt;
                *cur += d.clamp(-m, m);
                *moving = true;
            } else {
                *cur = goal;
            }
        };
        // The show may be holding things where a cue put them.
        let hold = self.show_rt.hold.clone();
        for (i, b) in s.battens.iter().enumerate() {
            let gh = hold.batten_h.get(i).copied().flatten().unwrap_or(b.height);
            let go = hold.batten_open.get(i).copied().flatten().unwrap_or(b.open);
            step(&mut self.disp.batten_h[i], gh, 1.6, &mut moving);
            step(&mut self.disp.batten_open[i], go, 0.9, &mut moving);
        }
        // Revolve takes the short way round.
        let goal = hold.revolve.unwrap_or(s.revolve_angle);
        let mut cur = self.disp.revolve;
        let diff = goal - cur;
        if diff.abs() > 1e-3 {
            let m = 40.0 * dt;
            cur += diff.clamp(-m, m);
            moving = true;
        } else {
            cur = goal;
        }
        self.disp.revolve = cur;
        step(&mut self.disp.pit, hold.pit.unwrap_or(s.pit_lift), 0.6, &mut moving);
        step(&mut self.disp.lift, hold.lift.unwrap_or(s.stage_lift), 0.6, &mut moving);
        moving
    }

    // ---------------------------------------------------------------- camera

    pub fn apply_cam_preset(&mut self, p: CamPreset, animate: bool, aspect: f32) {
        let v = &self.project.venue;
        let depth = v.stage_depth;
        let hw = v.stage_width() * 0.5;
        let pw = v.pros_width * 0.5;
        let sh = v.stage_height;
        let goal = match p {
            CamPreset::Director => {
                let rows = v.rows() as f32;
                // Sit far enough back to see the whole opening (and a little of the room)
                // across the view, like a director at the production desk.
                let hfov = 2.0 * ((23.0f32).to_radians().tan() * aspect.max(0.5)).atan();
                let need = (v.pros_width + 2.5) / (2.0 * (hfov * 0.5).tan());
                let mut r = (rows * 0.4).floor().min(12.0);
                while r < rows - 1.0 && v.house_start_z() + v.row_offset(r as u32) + 0.6 < need {
                    r += 1.0;
                }
                let z = v.house_start_z() + v.row_offset(r as u32) + 0.6;
                let y = -sh + v.row_rise(r as u32) + 1.15;
                let tz = -depth * 0.38;
                Orbit::from_eye(v3(0.0, y, z), v3(0.0, 1.5 + v.deck_y(tz), tz), 46.0)
            }
            CamPreset::Overview => {
                let big = (v.stage_width().max(depth + v.apron_depth)).max(6.0);
                let big = if big < 11.0 { big * 0.8 } else { big };
                // Low rooms have lighting bars over the house: look from higher and further back.
                let big = if v.open_end_stage { big.max(13.0) } else { big };
                let mut eye = v3(hw * 0.55 + big * 0.2, v.pros_height * 0.6 + big * 0.62, v.apron_depth + big * 0.72);
                // A room with a ceiling has roof trusses and an arch header: look under them,
                // or they hide the set from the overview.
                if v.palette().ceiling.is_some() && !v.open_end_stage {
                    let under = (v.pros_height - 0.3).max(2.4);
                    if eye.y > under {
                        let drop = eye.y - under;
                        eye.y = under;
                        eye.z += drop * 0.7;
                    }
                }
                Orbit::from_eye(eye, v3(0.0, 0.6, -depth * 0.45), 48.0)
            }
            CamPreset::TopDown => {
                let cz = (v.apron_depth + 1.0 - depth) * 0.5;
                let span_z = depth + v.apron_depth + 2.5;
                let span_x = v.stage_width().max(v.house_width * 0.6) + 1.0;
                let half = (span_z * 0.5).max(span_x * 0.5 / aspect.max(0.3)) * 1.08;
                let mut o = Orbit::from_eye(v3(0.0, 80.0, cz + 0.001), v3(0.0, 0.0, cz), 40.0);
                o.yaw = 0.0;
                o.pitch = 89.9;
                o.ortho = true;
                o.ortho_h = half;
                o
            }
            CamPreset::WingSL => Orbit::from_eye(
                v3(hw - 0.25, 2.3 + v.deck_y(-depth * 0.3), -depth * 0.3),
                v3(-pw * 0.5, 0.9, -depth * 0.5),
                64.0,
            ),
            CamPreset::WingSR => Orbit::from_eye(
                v3(-hw + 0.25, 2.3 + v.deck_y(-depth * 0.3), -depth * 0.3),
                v3(pw * 0.5, 0.9, -depth * 0.5),
                64.0,
            ),
            CamPreset::Free => {
                self.cam_preset = CamPreset::Free;
                let mut o = self.orbit;
                o.ortho = false;
                self.orbit = o;
                return;
            }
        };
        self.cam_preset = p;
        if animate {
            if self.orbit.ortho != goal.ortho {
                self.orbit = goal;
                self.orbit_goal = None;
            } else {
                self.orbit_goal = Some(goal);
            }
        } else {
            self.orbit = goal;
            self.orbit_goal = None;
        }
    }

    // ---------------------------------------------------------------- pieces

    pub fn add_piece_from(&mut self, item: &LibItem) {
        self.history.commit(&self.project, "the last change");
        let id = self.project.next_id;
        self.project.next_id += 1;
        let v = &self.project.venue;
        let n = self.state().pieces.len() as f32;
        let x = ((n * 0.9) % 3.0) - 1.0;
        let z = -v.stage_depth * 0.45 + ((n * 0.6) % 1.8);
        let p = library::make_piece(item, id, [x, 0.0, z]);
        self.state_mut().pieces.push(p);
        let idx = self.state().pieces.len() - 1;
        self.sel = OBJ_PIECE + idx as u32;
        self.place_fitting(idx, 0.0);
    }

    pub fn duplicate_piece(&mut self, idx: usize) {
        if let Some(p) = self.state().pieces.get(idx).cloned() {
            let mut q = p;
            q.id = self.project.next_id;
            self.project.next_id += 1;
            q.pos[0] += 0.5;
            q.pos[2] += 0.5;
            q.name = format!("{} copy", q.name);
            // The copy stands on its own (its original keeps the hinge).
            q.hinged_to = None;
            if let Some(s) = q.structure.as_mut() {
                s.id = format!("structure-{}", q.id);
            }
            self.state_mut().pieces.push(q);
            self.sel = OBJ_PIECE + (self.state().pieces.len() - 1) as u32;
        }
    }

    pub fn delete_selected(&mut self) {
        let sel = self.sel;
        let kind = sel & OBJ_MASK;
        let idx = (sel & !OBJ_MASK) as usize;
        if kind == OBJ_PIECE && idx < self.state().pieces.len() {
            let id = self.state_mut().pieces.remove(idx).id;
            // Its channel in the plot goes with it, once no scene has it.
            if !self.project.scenes.iter().any(|s| s.state.pieces.iter().any(|p| p.id == id)) {
                for sc in self.project.scenes.iter_mut() {
                    sc.state.lights.retain(|l| l.piece != Some(id));
                }
            }
            self.sel = 0;
        } else if kind == OBJ_LIGHT && idx < self.state().lights.len() {
            self.remove_light(idx);
            self.sel = 0;
        } else if kind == OBJ_BATTEN && idx < self.state().battens.len() {
            self.remove_batten(idx);
            self.sel = 0;
        } else if kind == crate::rig::OBJ_RIG && idx < self.project.rig.len() {
            self.remove_rig(idx);
            self.sel = 0;
        }
    }

    pub fn remove_batten(&mut self, idx: usize) {
        let s = self.state_mut();
        s.battens.remove(idx);
        s.lights.retain(|l| !matches!(l.mount, LightMount::Batten { index, .. } if index == idx));
        for l in s.lights.iter_mut() {
            if let LightMount::Batten { index, .. } = &mut l.mount {
                if *index > idx {
                    *index -= 1;
                }
            }
        }
        for p in s.pieces.iter_mut() {
            match p.flown_on {
                Some(b) if b == idx => p.flown_on = None,
                Some(b) if b > idx => p.flown_on = Some(b - 1),
                _ => {}
            }
        }
        self.snap_display();
    }

    /// Set a piece's world X/Z (handles revolve-relative storage).
    pub fn set_piece_world_xz(&mut self, idx: usize, x: f32, z: f32) {
        let v = self.project.venue.clone();
        let rev = self.disp.revolve;
        if let Some(p) = self.state_mut().pieces.get_mut(idx) {
            if p.on_revolve && v.has_revolve {
                let l = v3(x, 0.0, z - v.revolve_z).rot_y(-rev);
                p.pos[0] = l.x;
                p.pos[2] = l.z;
            } else {
                p.pos[0] = x;
                p.pos[2] = z;
            }
        }
    }

    pub fn set_on_revolve(&mut self, idx: usize, on: bool) {
        let v = self.project.venue.clone();
        let d = self.disp.clone();
        let battens = self.state().battens.clone();
        let Some(p) = self.state().pieces.get(idx).cloned() else { return };
        if p.on_revolve == on {
            return;
        }
        let (base, rot) = piece_world(&p, &v, &d, &battens);
        let pm = &mut self.state_mut().pieces[idx];
        pm.on_revolve = on;
        if on {
            let l = v3(base.x, 0.0, base.z - v.revolve_z).rot_y(-d.revolve);
            pm.pos[0] = l.x;
            pm.pos[2] = l.z;
            pm.rot = deg_wrap(rot - d.revolve);
        } else {
            pm.pos[0] = base.x;
            pm.pos[2] = base.z;
            pm.rot = deg_wrap(rot);
        }
    }

    fn snapv(&self, x: f32) -> f32 {
        if self.snap {
            (x / self.snap_step).round() * self.snap_step
        } else {
            x
        }
    }

    // ---------------------------------------------------------------- main frame

    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let dt = ctx.input(|i| i.stable_dt).min(0.1);

        if self.animate_display(dt) {
            ctx.request_repaint();
        }
        if self.step_swings(dt) {
            ctx.request_repaint();
        }
        // Flames, sparks, strobes and smoke move by themselves.
        if self.fx_running(now) {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
        if let Some(goal) = self.orbit_goal {
            let t = (dt * 6.0).min(1.0);
            self.orbit = self.orbit.lerp(&goal, t);
            if (self.orbit.target - goal.target).len() < 0.01 && (self.orbit.dist - goal.dist).abs() < 0.01 && (self.orbit.yaw - goal.yaw).abs() < 0.05 {
                self.orbit = goal;
                self.orbit_goal = None;
            }
            ctx.request_repaint();
        }
        crate::joins::apply(self.state_mut());
        crate::structbuild::follow(self.state_mut());
        self.show_frame(&ctx, dt, now);
        self.structures_frame(&ctx, dt);
        self.lights_frame(&ctx);
        self.poses_frame(&ctx, dt);
        self.warnings = checks::check(&self.project, &self.disp);

        // While the start-up screen shows, a key press only closes it.
        if self.splash.is_none() {
            self.global_keys(&ctx, now);
            self.keyboard(&ctx, now);
        }

        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui, now));
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));
        if self.show_rt.operator && !self.show_rt.player_detached {
            // Show & Cue Control: the four-zone operator screen.
            self.operator_ui(ui, now, false);
        } else {
            egui::Panel::left("left").resizable(true).default_size(390.0).min_size(350.0).show(ui, |ui| {
                self.left_panel(ui, now);
            });
            egui::Panel::right("right").resizable(true).default_size(300.0).min_size(250.0).show(ui, |ui| {
                self.right_panel(ui, now);
            });
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_rgb(10, 11, 14))).show(ui, |ui| {
                self.viewport(ui, now);
            });
        }
        self.show_settings_window(&ctx, now);
        self.timeline_window(&ctx, now);
        self.live_stage_window(&ctx);
        self.show_player_window(&ctx, now);
        self.quick_cue_window(&ctx);
        self.help_window(&ctx);
        self.close_protection(&ctx);
        self.builder_window(&ctx, now);
        self.startup_window(&ctx, now);
        self.about_window(&ctx);
        self.wizard_window(&ctx, now);
        self.text_object_window(&ctx, now);
        self.watch_changes(&ctx, now);

        // Toast.
        if let Some((msg, until)) = self.toast.clone() {
            if now < until {
                let r = self.last_view_rect;
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("toast")));
                let g = painter.layout_no_wrap(msg, egui::FontId::proportional(15.0), Color32::WHITE);
                let pos = Pos2::new(r.center().x - g.size().x * 0.5, r.bottom() - 54.0);
                painter.rect_filled(Rect::from_min_size(pos - Vec2::new(12.0, 7.0), g.size() + Vec2::new(24.0, 14.0)), 8.0, Color32::from_rgba_unmultiplied(20, 22, 30, 235));
                painter.galley(pos, g, Color32::WHITE);
                ctx.request_repaint();
            } else {
                self.toast = None;
            }
        }

        self.splash_overlay(&ctx, now);
        self.handle_shot(&ctx);
    }

    fn handle_shot(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else { return };
        ctx.request_repaint();
        shot.frames += 1;
        if self.exit_after_shot && shot.frames % 30 == 0 && std::env::var("STAGECRAFT_TIMING").is_ok() {
            eprintln!("frame {} render {:.1} ms buffer {}x{}", shot.frames, self.last_render_ms, self.fb.w, self.fb.h);
            if shot.frames == 30 {
                let st = &self.project.scenes[self.project.current].state;
                for w in &self.warnings {
                    eprintln!("  warn: {} -> {}", st.pieces.get(w.piece).map(|p| p.name.as_str()).unwrap_or("?"), w.text);
                }
            }
        }
        if !shot.requested && shot.frames >= if self.exit_after_shot { 120 } else { 2 } {
            shot.requested = true;
            let slot = self.shot_slot.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap() = Some(img);
            });
        }
        let img = self.shot_slot.lock().unwrap().take();
        if let Some(img) = img {
            let shot = self.shot.take().unwrap();
            let [w, h] = img.size;
            let (mut x0, mut y0, mut x1, mut y1) = (0usize, 0usize, w, h);
            if let Some(r) = shot.crop {
                x0 = ((r.min.x * shot.ppp) as usize).min(w);
                y0 = ((r.min.y * shot.ppp) as usize).min(h);
                x1 = ((r.max.x * shot.ppp) as usize).clamp(x0 + 1, w);
                y1 = ((r.max.y * shot.ppp) as usize).clamp(y0 + 1, h);
            }
            let mut buf = image::RgbaImage::new((x1 - x0) as u32, (y1 - y0) as u32);
            for y in y0..y1 {
                for x in x0..x1 {
                    let c = img.pixels[y * w + x];
                    buf.put_pixel((x - x0) as u32, (y - y0) as u32, image::Rgba([c.r(), c.g(), c.b(), 255]));
                }
            }
            if let Some(parent) = std::path::Path::new(&shot.path).parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            let res = buf.save(&shot.path);
            if self.exit_after_shot {
                if let Err(e) = res {
                    eprintln!("Could not save screenshot: {e}");
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                let now = ctx.input(|i| i.time);
                match res {
                    Ok(_) => self.notify(format!("Snapshot saved: {}", shot.path), now),
                    Err(e) => self.notify(format!("Could not save snapshot: {e}"), now),
                }
            }
        }
    }

    pub fn export_png(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new().add_filter("PNG image", &["png"]).set_file_name("stagecraft-view.png").save_file() {
            let ppp = ctx.pixels_per_point();
            self.shot = Some(Shot {
                path: path.to_string_lossy().to_string(),
                frames: 0,
                requested: false,
                crop: Some(self.last_view_rect),
                ppp,
            });
        }
    }

    pub fn save_json(&mut self, now: f64) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Stagecraft project", &["stagecraft", "json"])
            .set_file_name(format!("{}.stagecraft", self.project.name.replace(['/', '\\', ':'], "-")))
            .save_file()
        {
            match serde_json::to_string_pretty(&self.project) {
                Ok(txt) => match std::fs::write(&path, txt) {
                    Ok(_) => {
                        self.project_dir = path.parent().map(|p| p.to_path_buf());
                        self.notify("Project saved", now)
                    }
                    Err(e) => self.notify(format!("Save failed: {e}"), now),
                },
                Err(e) => self.notify(format!("Save failed: {e}"), now),
            }
        }
    }

    pub fn open_json(&mut self, now: f64) {
        if let Some(path) = rfd::FileDialog::new().add_filter("Stagecraft project", &["stagecraft", "json"]).pick_file() {
            match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Project>(&t).map_err(|e| e.to_string())) {
                Ok(mut p) => {
                    if p.scenes.is_empty() {
                        p.scenes.push(SceneState { name: "Scene 1".into(), state: venues::fresh_state(&p.venue) });
                    }
                    p.current = p.current.min(p.scenes.len() - 1);
                    // Stagecraft 0.7 cue lists become a show-control workspace.
                    crate::show::upgrade(&mut p);
                    self.project = p;
                    self.sel = 0;
                    self.reset_show();
                    self.project_dir = path.parent().map(|p| p.to_path_buf());
                    self.snap_display();
                    self.apply_cam_preset(self.cam_preset, false, 1.6);
                    self.preload_audio();
                    self.notify("Project opened", now);
                }
                Err(e) => self.notify(format!("Couldn't open that file: {e}"), now),
            }
        }
    }

    pub fn set_venue(&mut self, v: Venue, now: f64) {
        // Rebuilding the same venue keeps the rigging you added and the fixtures on it;
        // a different venue starts with its own house rig.
        let same = venues::base_key(&self.project.venue).trim_end_matches("_edited") == venues::base_key(&v).trim_end_matches("_edited");
        if !same {
            self.project.rig.clear();
        }
        self.project.venue = v;
        let venue = self.project.venue.clone();
        for sc in self.project.scenes.iter_mut() {
            let fresh = venues::fresh_state(&venue);
            sc.state.battens = fresh.battens;
            let kept: Vec<Light> = if same { sc.state.lights.iter().filter(|l| matches!(l.mount, LightMount::Rig { .. })).cloned().collect() } else { Vec::new() };
            sc.state.lights = fresh.lights;
            sc.state.lights.extend(kept);
            crate::patch::auto_patch(&mut sc.state.lights);
            sc.state.pit_lift = fresh.pit_lift;
            sc.state.stage_lift = 0.0;
            for p in sc.state.pieces.iter_mut() {
                p.flown_on = None;
                if !venue.has_revolve {
                    p.on_revolve = false;
                }
            }
        }
        self.sel = 0;
        self.snap_display();
        self.apply_cam_preset(if self.cam_preset == CamPreset::Free { CamPreset::Overview } else { self.cam_preset }, true, 1.6);
        self.notify(format!("Venue: {} – rigging and lights rebuilt", venue.name), now);
    }

    pub fn go_to_scene(&mut self, i: usize) {
        if i < self.project.scenes.len() {
            self.project.current = i;
            self.sel = 0;
            // A new scene brings its own positions and lighting.
            self.show_rt.hold = Default::default();
            self.show_rt.structs.clear();
            self.show_rt.poses = Default::default();
            self.show_rt.lights = None;
            self.show_rt.light_fade = None;
            // Earlier looks belong to the old scene's rig.
            self.show_rt.light_history.clear();
            self.show_rt.light_label = crate::show::SCENE_AS_SAVED.into();
            // Displayed values glide to the new scene's values (fly cues, revolve, lifts).
            if !self.animate {
                self.snap_display();
            }
        }
    }

    // ---------------------------------------------------------------- keyboard

    fn keyboard(&mut self, ctx: &egui::Context, now: f64) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (left, right, up, down, pgup, pgdn, q, e, del, dup, esc, f) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::PageUp),
                i.key_pressed(egui::Key::PageDown),
                i.key_pressed(egui::Key::Q),
                i.key_pressed(egui::Key::E),
                i.key_pressed(egui::Key::Delete),
                i.modifiers.command && i.key_pressed(egui::Key::D),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::F),
            )
        });
        let fine = ctx.input(|i| i.modifiers.shift);
        let step = if fine { 0.01 } else if self.snap { self.snap_step } else { 0.05 };
        let rstep = if fine { 1.0 } else { self.rot_step };
        // Show control: Space = GO, P = pause / resume, Esc = panic while anything runs.
        let (space, pkey) = ctx.input(|i| (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::P) && !i.modifiers.command));
        if space && self.project.workspace.lists.iter().any(|l| !l.cues.is_empty()) {
            self.go();
        }
        if pkey {
            let active = self.show_rt.engine.active();
            let paused = !active.is_empty() && active.iter().all(|i| i.state == crate::show::CueState::Paused);
            self.cmd(if paused { crate::show::Command::Resume(None) } else { crate::show::Command::Pause(None) });
            self.notify(if paused { "Resumed" } else { "Paused (P to resume)" }, now);
        }
        // Lighting Back: Backspace anywhere; Shift+Left in the Show workspace or Show Mode
        // (elsewhere Shift+Left nudges the selected piece finely).
        let show_keys = self.show_rt.operator || self.show_rt.show_mode;
        if self.back_key_pressed(ctx, show_keys) {
            self.lighting_back(now);
            if show_keys {
                return;
            }
        }
        self.cue_hotkeys(ctx);
        if esc {
            if self.show_rt.is_running() {
                self.panic(now);
            }
            self.sel = 0;
            self.aim_mode = false;
        }
        // Show Mode: the set can't be changed by the keyboard either.
        if self.show_rt.show_mode {
            if f {
                self.focus_selected();
            }
            return;
        }
        if self.undo_keys(ctx, now) {
            return;
        }
        let kind = self.sel & OBJ_MASK;
        let idx = (self.sel & !OBJ_MASK) as usize;
        if kind == OBJ_PIECE && idx < self.state().pieces.len() {
            // O opens / shuts the selected piece's doors, lids, gates and drawers (even when locked).
            if ctx.input(|i| i.key_pressed(egui::Key::O) && !i.modifiers.command) {
                let p = &mut self.state_mut().pieces[idx];
                if crate::library::toggle_open(p) {
                    let msg = if crate::library::is_open(p) { "Opened" } else { "Shut" };
                    let name = p.name.clone();
                    self.notify(format!("{msg}: {name}"), now);
                }
            }
            if self.state().pieces[idx].locked {
                return;
            }
            // A hinged flat moves its whole group (the flat at the top of the chain); Q / E fold it.
            let mv = crate::joins::root_of(self.state(), idx);
            let group_locked = self.state().pieces[mv].locked;
            let (mut dx, mut dz, mut dy, mut dr) = (0.0, 0.0, 0.0, 0.0);
            if left {
                dx -= step;
            }
            if right {
                dx += step;
            }
            if up {
                dz -= step;
            }
            if down {
                dz += step;
            }
            if pgup {
                dy += step;
            }
            if pgdn {
                dy -= step;
            }
            if q {
                dr += rstep;
            }
            if e {
                dr -= rstep;
            }
            if (dx != 0.0 || dz != 0.0) && !group_locked {
                let v = self.project.venue.clone();
                let d = self.disp.clone();
                let b = self.state().battens.clone();
                let (base, _) = piece_world(&self.state().pieces[mv], &v, &d, &b);
                self.set_piece_world_xz(mv, base.x + dx, base.z + dz);
            }
            if !group_locked {
                let p = &mut self.state_mut().pieces[mv];
                p.pos[1] = (p.pos[1] + dy).max(-3.0);
            }
            if dr != 0.0 {
                let p = &mut self.state_mut().pieces[idx];
                if let Some(j) = p.hinged_to.as_mut() {
                    // Fold the same way a free piece would turn.
                    j.angle = (j.angle - j.side.signum() as f32 * dr).clamp(-180.0, 180.0);
                } else if !group_locked {
                    p.rot = deg_wrap(p.rot + dr);
                }
                crate::joins::apply(self.state_mut());
            }
            if del {
                self.delete_selected();
            } else if dup {
                self.duplicate_piece(idx);
                self.notify("Duplicated", now);
            }
        } else if kind == crate::rig::OBJ_RIG && idx < self.project.rig.len() {
            let (mut dx, mut dz, mut dy, mut dr) = (0.0, 0.0, 0.0, 0.0);
            if left {
                dx -= step;
            }
            if right {
                dx += step;
            }
            if up {
                dz -= step;
            }
            if down {
                dz += step;
            }
            if pgup {
                dy += step;
            }
            if pgdn {
                dy -= step;
            }
            if q {
                dr += rstep;
            }
            if e {
                dr -= rstep;
            }
            if dx != 0.0 || dz != 0.0 {
                let p = self.project.rig[idx].pos;
                self.move_rig(idx, p[0] + dx, p[2] + dz);
            }
            let id = self.project.rig[idx].id;
            if dy != 0.0 {
                if let Some(w) = crate::rig::carried_by(&self.project.rig, id) {
                    self.project.rig[w].drop = (self.project.rig[w].drop - dy).max(0.0);
                } else {
                    self.project.rig[idx].pos[1] += dy;
                }
            }
            if dr != 0.0 {
                self.project.rig[idx].rot = deg_wrap(self.project.rig[idx].rot + dr);
            }
            if del {
                self.delete_selected();
            } else if dup {
                self.duplicate_rig(idx);
                self.notify("Duplicated", now);
            }
        } else if del && self.sel != 0 {
            self.delete_selected();
        }
        if f {
            self.focus_selected();
        }
        if kind == OBJ_REVOLVE && (q || e) {
            let s = self.state_mut();
            s.revolve_angle += if q { rstep } else { -rstep };
        }
    }

    pub fn focus_selected(&mut self) {
        let kind = self.sel & OBJ_MASK;
        let idx = (self.sel & !OBJ_MASK) as usize;
        let mut target = None;
        if kind == OBJ_PIECE {
            if let Some(p) = self.state().pieces.get(idx) {
                let (b, _) = piece_world(p, &self.project.venue, &self.disp, &self.state().battens);
                target = Some(b + v3(0.0, p.size[1] * 0.5, 0.0));
            }
        } else if kind == OBJ_LIGHT {
            if let Some(l) = self.state().lights.get(idx) {
                target = Some(V3::from_arr(l.target));
            }
        } else if kind == crate::rig::OBJ_RIG {
            if let Some(r) = self.project.rig.get(idx) {
                target = Some(V3::from_arr(r.pos) + if r.kind.is_upright() { v3(0.0, r.length * 0.5, 0.0) } else { V3::ZERO });
            }
        }
        if let Some(t) = target {
            let mut g = self.orbit;
            g.target = t;
            if !g.ortho {
                g.dist = g.dist.min(9.0);
            }
            self.orbit_goal = Some(g);
            self.cam_preset = CamPreset::Free;
        }
    }

    // ---------------------------------------------------------------- viewport

    pub fn viewport(&mut self, ui: &mut egui::Ui, now: f64) {
        let rect = ui.max_rect();
        self.last_view_rect = rect;
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let ppp = ui.ctx().pixels_per_point();
        let scale = ppp * self.render_scale;
        let bw = ((rect.width() * scale) as usize).max(16);
        let bh = ((rect.height() * scale) as usize).max(16);

        // ---- interaction (uses the previous frame's buffers) ----
        let to_buf = |p: Pos2| -> (f32, f32) { ((p.x - rect.min.x) * scale, (p.y - rect.min.y) * scale) };
        let ray_at = |cm: &CamMats, p: Pos2| -> (V3, V3) {
            let (x, y) = to_buf(p);
            cm.ray(x, y, bw as f32, bh as f32)
        };
        let port = crate::gizmo::Port { rect, scale, w: bw as f32, h: bh as f32 };
        let hit_plane = |o: V3, d: V3, y: f32| -> Option<V3> {
            if d.y.abs() < 1e-5 {
                return None;
            }
            let t = (y - o.y) / d.y;
            if t < 0.0 {
                return None;
            }
            Some(o + d * t)
        };

        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.0 {
                let f = (-scroll * 0.0015).exp();
                self.orbit_goal = None;
                if self.orbit.ortho {
                    self.orbit.ortho_h = (self.orbit.ortho_h * f).clamp(1.0, 80.0);
                } else {
                    self.orbit.dist = (self.orbit.dist * f).clamp(0.6, 120.0);
                }
            }
        }

        let shift = ui.input(|i| i.modifiers.shift);
        let alt = ui.input(|i| i.modifiers.alt);
        self.held_shift = shift;
        if resp.drag_started() {
            self.orbit_goal = None;
            let pos = resp.interact_pointer_pos().unwrap_or(rect.center());
            let primary = ui.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
            let (bx, by) = to_buf(pos);
            let picked = if self.fb.w == bw && self.fb.h == bh { self.fb.pick(bx as usize, by as usize) } else { 0 };
            let kind = if self.show_rt.show_mode { 0 } else { picked & OBJ_MASK };
            let idx = (picked & !OBJ_MASK) as usize;
            // The press may have started on a handle of the selected piece.
            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
            let grab = if primary { self.last_cm.as_ref().and_then(|cm| self.grab_handle(cm, &port, origin)) } else { None };
            let turnable = |s: &Self, i: usize| i < s.state().pieces.len() && !s.state().pieces[i].locked && s.state().pieces[i].hinged_to.is_none();
            self.drag = Some(if !primary {
                Drag::Pan
            } else if let Some(g) = grab {
                Drag::Handle(Box::new(g))
            } else if alt && kind == OBJ_PIECE && turnable(self, idx) {
                // Alt + drag: turn it left or right.
                self.sel = picked;
                Drag::Spin { idx, start_rot: self.state().pieces[idx].rot, start_x: origin.x }
            } else if kind == OBJ_PIECE
                && idx < self.state().pieces.len()
                && !self.state().pieces[idx].locked
                && !self.state().pieces[crate::joins::root_of(self.state(), idx)].locked
            {
                self.sel = picked;
                // Dragging a hinged flat moves its whole group: drag the flat at the top of the chain.
                let mv = crate::joins::root_of(self.state(), idx);
                let p = self.state().pieces[mv].clone();
                let (base, _) = piece_world(&p, &self.project.venue, &self.disp, &self.state().battens);
                let mut offset = V3::ZERO;
                if let Some(cm) = &self.last_cm {
                    let (o, d) = ray_at(cm, pos);
                    if let Some(h) = hit_plane(o, d, base.y) {
                        offset = base - h;
                    }
                }
                Drag::Piece { idx: mv, offset, plane_y: base.y, vertical: shift, start_elev: p.pos[1] }
            } else if kind == OBJ_BATTEN {
                self.sel = picked;
                Drag::Batten { idx }
            } else if kind == OBJ_LIGHT {
                self.sel = picked;
                Drag::LightAim { idx }
            } else if kind == crate::rig::OBJ_RIG && idx < self.project.rig.len() {
                self.sel = picked;
                let base = V3::from_arr(self.project.rig[idx].pos);
                let mut offset = V3::ZERO;
                if let Some(cm) = &self.last_cm {
                    let (o, d) = ray_at(cm, pos);
                    if let Some(h) = hit_plane(o, d, base.y) {
                        offset = base - h;
                    }
                }
                Drag::Rig { idx, offset, plane_y: base.y, vertical: shift }
            } else if kind == OBJ_REVOLVE {
                self.sel = picked;
                Drag::Revolve
            } else if kind == OBJ_PIT {
                self.sel = picked;
                Drag::Pit
            } else if kind == OBJ_LIFT {
                self.sel = picked;
                Drag::Lift
            } else if shift {
                Drag::Pan
            } else {
                Drag::Orbit
            });
        }
        if resp.dragged() {
            let delta = resp.drag_delta();
            let pos = resp.interact_pointer_pos().unwrap_or(rect.center());
            let max_trim = self.project.venue.max_trim();
            match self.drag.take() {
                Some(Drag::Orbit) => {
                    if self.orbit.ortho {
                        // In plan view, dragging empty space pans.
                        let k = self.orbit.ortho_h * 2.0 / rect.height();
                        self.orbit.target = self.orbit.target + v3(-delta.x * k, 0.0, -delta.y * k);
                    } else {
                        self.orbit.yaw -= delta.x * 0.3;
                        self.orbit.pitch = (self.orbit.pitch + delta.y * 0.3).clamp(-10.0, 89.0);
                        self.cam_preset = CamPreset::Free;
                    }
                    self.drag = Some(Drag::Orbit);
                }
                Some(Drag::Pan) => {
                    let cam = self.orbit.cam();
                    let f = (cam.target - cam.eye).norm();
                    let right = f.cross(cam.up()).norm();
                    let up = right.cross(f).norm();
                    let k = if self.orbit.ortho { self.orbit.ortho_h * 2.0 / rect.height() } else { self.orbit.dist * 0.0018 };
                    self.orbit.target = self.orbit.target - right * (delta.x * k) + up * (delta.y * k);
                    if !self.orbit.ortho {
                        self.cam_preset = CamPreset::Free;
                    }
                    self.drag = Some(Drag::Pan);
                }
                Some(Drag::Piece { idx, offset, plane_y, vertical, start_elev }) => {
                    if vertical {
                        if let Some(p) = self.state_mut().pieces.get_mut(idx) {
                            p.pos[1] = (p.pos[1] - delta.y * 0.01).max(-3.0);
                        }
                    } else if let Some(cm) = &self.last_cm {
                        let (o, d) = ray_at(cm, pos);
                        if let Some(h) = hit_plane(o, d, plane_y) {
                            let x = self.snapv(h.x + offset.x);
                            let z = self.snapv(h.z + offset.z);
                            let flown = self.state().pieces.get(idx).map(|p| p.flown_on.is_some()).unwrap_or(false);
                            if flown {
                                if let Some(p) = self.state_mut().pieces.get_mut(idx) {
                                    p.pos[0] = x;
                                }
                            } else {
                                self.set_piece_world_xz(idx, x, z);
                            }
                        }
                    }
                    let _ = start_elev;
                    self.drag = Some(Drag::Piece { idx, offset, plane_y, vertical, start_elev });
                }
                Some(Drag::Batten { idx }) => {
                    if let Some(b) = self.state_mut().battens.get_mut(idx) {
                        b.height = (b.height - delta.y * 0.02).clamp(0.3, max_trim);
                    }
                    if let Some(h) = self.disp.batten_h.get_mut(idx) {
                        *h = self.project.scenes[self.project.current].state.battens[idx].height;
                    }
                    self.drag = Some(Drag::Batten { idx });
                }
                Some(Drag::LightAim { idx }) => {
                    if let Some(cm) = &self.last_cm {
                        let (o, d) = ray_at(cm, pos);
                        if let Some(h) = hit_plane(o, d, 0.0) {
                            if let Some(l) = self.state_mut().lights.get_mut(idx) {
                                l.target = [h.x, 0.0, h.z];
                            }
                        }
                    }
                    self.drag = Some(Drag::LightAim { idx });
                }
                Some(Drag::Rig { idx, offset, plane_y, vertical }) => {
                    let carried = crate::rig::carried_by(&self.project.rig, self.project.rig.get(idx).map(|r| r.id).unwrap_or(0));
                    if vertical {
                        // Shift-drag: trim (height). A bar on a winch is trimmed by its winch.
                        let dy = -delta.y * 0.01;
                        if let Some(w) = carried {
                            let r = &mut self.project.rig[w];
                            r.drop = (r.drop - dy).clamp(0.0, 40.0);
                        } else if let Some(r) = self.project.rig.get_mut(idx) {
                            let lo = if r.kind.is_upright() || r.kind == RigKind::MaskingLeg { -3.0 } else { 0.3 };
                            r.pos[1] = (r.pos[1] + dy).clamp(lo, 40.0);
                        }
                    } else if let Some(cm) = &self.last_cm {
                        let (o, d) = ray_at(cm, pos);
                        if let Some(h) = hit_plane(o, d, plane_y) {
                            let x = self.snapv(h.x + offset.x);
                            let z = self.snapv(h.z + offset.z);
                            self.move_rig(idx, x, z);
                        }
                    }
                    self.drag = Some(Drag::Rig { idx, offset, plane_y, vertical });
                }
                Some(Drag::Spin { idx, start_rot, start_x }) => {
                    // Drag right to turn right (clockwise from above), left to turn left.
                    let raw = start_rot - (pos.x - start_x) * 0.6;
                    let snapped = if shift || self.snap { (raw / self.rot_step).round() * self.rot_step } else { raw };
                    if let Some(p) = self.state_mut().pieces.get_mut(idx) {
                        p.rot = deg_wrap(snapped);
                    }
                    self.drag = Some(Drag::Spin { idx, start_rot, start_x });
                }
                Some(Drag::Handle(g)) => {
                    if let Some(cm) = self.last_cm.take() {
                        self.drag_handle(&g, &cm, &port, pos);
                        self.last_cm = Some(cm);
                    }
                    self.drag = Some(Drag::Handle(g));
                }
                Some(Drag::Revolve) => {
                    let s = self.state_mut();
                    s.revolve_angle += delta.x * 0.4;
                    self.disp.revolve = self.state().revolve_angle;
                    self.drag = Some(Drag::Revolve);
                }
                Some(Drag::Pit) => {
                    let lo = -(self.project.venue.stage_height + 2.5);
                    let s = self.state_mut();
                    s.pit_lift = (s.pit_lift - delta.y * 0.01).clamp(lo, 0.0);
                    self.disp.pit = self.state().pit_lift;
                    self.drag = Some(Drag::Pit);
                }
                Some(Drag::Lift) => {
                    let s = self.state_mut();
                    s.stage_lift = (s.stage_lift - delta.y * 0.01).clamp(-3.0, 2.5);
                    self.disp.lift = self.state().stage_lift;
                    self.drag = Some(Drag::Lift);
                }
                None => {}
            }
        }
        if resp.drag_stopped() {
            // Snap rotation-free placement height to snap grid for tidy numbers.
            if let Some(Drag::Piece { idx, vertical: true, .. }) = self.drag {
                let snap = self.snap;
                let step = self.snap_step;
                if let Some(p) = self.state_mut().pieces.get_mut(idx) {
                    if snap {
                        p.pos[1] = (p.pos[1] / (step * 0.2)).round() * step * 0.2;
                    }
                }
            }
            self.drag = None;
        }
        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let (bx, by) = to_buf(pos);
                if self.aim_mode && (self.sel & OBJ_MASK) == OBJ_LIGHT {
                    let idx = (self.sel & !OBJ_MASK) as usize;
                    if let Some(cm) = &self.last_cm {
                        let i = by as usize * self.fb.w + bx as usize;
                        if self.fb.w == bw && i < self.fb.depth.len() && self.fb.depth[i] < f32::MAX {
                            let nx = (bx + 0.0) / bw as f32 * 2.0 - 1.0;
                            let ny = 1.0 - by / bh as f32 * 2.0;
                            let p = cm.unproject(nx, ny, self.fb.depth[i]);
                            if let Some(l) = self.state_mut().lights.get_mut(idx) {
                                l.target = p.arr();
                            }
                            self.notify("Light re-aimed", now);
                        }
                    }
                    self.aim_mode = false;
                } else if self.last_cm.as_ref().map(|cm| self.grab_handle(cm, &port, pos).is_some()).unwrap_or(false) {
                    // A click on a handle keeps the piece selected.
                } else if self.fb.w == bw && self.fb.h == bh {
                    self.sel = self.fb.pick(bx as usize, by as usize);
                    if self.sel == OBJ_DRAFT {
                        self.sel = 0;
                    }
                    if self.sel & OBJ_MASK != OBJ_PIECE {
                        // Remember the spot on the floor (Text to Object can build there).
                        if let Some(h) = self.last_cm.as_ref().map(|cm| ray_at(cm, pos)).and_then(|(o, d)| hit_plane(o, d, 0.0)) {
                            if h.x.abs() < 30.0 && h.z.abs() < 30.0 {
                                self.stage_point = Some([self.snapv(h.x), self.snapv(h.z)]);
                            }
                        }
                    }
                }
            }
        }
        if resp.secondary_clicked() {
            // Right-click on a set piece: select it and open its menu (mirror, turn, open).
            self.sel = 0;
            self.menu_piece = None;
            if let Some(pos) = resp.interact_pointer_pos() {
                let (bx, by) = to_buf(pos);
                let picked = if self.fb.w == bw && self.fb.h == bh { self.fb.pick(bx as usize, by as usize) } else { 0 };
                let i = (picked & !OBJ_MASK) as usize;
                if !self.show_rt.show_mode && picked & OBJ_MASK == OBJ_PIECE && i < self.state().pieces.len() {
                    self.sel = picked;
                    self.menu_piece = Some(i);
                }
            }
        }
        if self.menu_piece.is_some() {
            let step = self.rot_step;
            resp.context_menu(|ui| match self.menu_piece {
                Some(i) if i < self.state().pieces.len() => crate::mirror::piece_menu(ui, &mut self.state_mut().pieces[i], step),
                _ => ui.close(),
            });
        }

        // ---- render ----
        // Hinged flats follow anything just moved; bars follow their winches.
        crate::joins::apply(self.state_mut());
        crate::rig::apply(&mut self.project.rig);
        let mut opts = BuildOpts {
            show_beams: self.show_beams && !self.orbit.ortho,
            plan_view: self.orbit.ortho,
            work_mode: self.work_mode,
            show_sightlines: self.show_sightlines,
            show_labels: self.show_labels,
            show_rigging: self.show_rigging,
            selected: self.sel,
            draft: None,
            feet: self.feet,
            show_pyro_zones: self.show_pyro_zones,
        };
        if let Some(b) = &self.builder {
            if b.preview_on_stage && !b.item.parts.is_empty() {
                let pos = [0.0, 0.0, -self.project.venue.stage_depth * 0.5];
                opts.draft = Some(library::make_piece(&b.item, 0, pos));
            }
        }
        let mut shown = self.shown_project();
        if !self.fx_preview.is_empty() {
            let p = shown.get_or_insert_with(|| self.project.clone());
            self.apply_fx_preview(p);
        }
        if self.swings_moving() {
            // Doors and flats part way open or shut.
            let p = shown.get_or_insert_with(|| self.project.clone());
            self.apply_swings(p);
        }
        let (geo, labels) = scene::build(shown.as_ref().unwrap_or(&self.project), &self.disp, &opts);
        let mut flagged: Vec<u32> = if self.show_warnings { self.warnings.iter().map(|w| OBJ_PIECE + w.piece as u32).collect() } else { vec![] };
        flagged.sort_unstable();
        flagged.dedup();
        let settings = raster::Settings {
            work_mode: self.work_mode,
            grid: self.show_grid,
            grid_step: if self.feet { 0.3048 * 2.0 } else { 1.0 },
            selected: self.sel,
            flagged,
            house_lights: if self.work_mode { 1.0 } else { self.state().house_lights },
            show_beams: self.show_beams,
            outlines: true,
            haze: self.haze_level(),
            plan: self.orbit.ortho,
        };
        let cam = self.orbit.cam();
        let t0 = std::time::Instant::now();
        let cm = raster::render(&geo, &cam, &settings, bw, bh, &mut self.fb);
        self.last_render_ms = t0.elapsed().as_secs_f32() * 1000.0;
        let img = egui::ColorImage { size: [self.fb.w, self.fb.h], source_size: Vec2::new(self.fb.w as f32, self.fb.h as f32), pixels: self.fb.color.clone() };
        match &mut self.tex {
            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
            None => self.tex = Some(ui.ctx().load_texture("viewport", img, egui::TextureOptions::LINEAR)),
        }
        let painter = ui.painter_at(rect);
        if let Some(t) = &self.tex {
            painter.image(t.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }

        // ---- labels ----
        if self.show_labels {
            let font = egui::FontId::proportional(11.5);
            for l in &labels {
                if let Some((x, y, z)) = cm.project(l.pos, bw as f32, bh as f32) {
                    if z > 1.0 || x < 0.0 || y < 0.0 || x >= bw as f32 || y >= bh as f32 {
                        continue;
                    }
                    // Hide labels that sit behind scenery.
                    let di = y as usize * self.fb.w + x as usize;
                    if let Some(&dz) = self.fb.depth.get(di) {
                        if dz < 1.0 && cm.lin_depth(dz) < cm.lin_depth(z) - 0.35 {
                            continue;
                        }
                    }
                    let p = Pos2::new(rect.min.x + x / scale, rect.min.y + y / scale);
                    let g = painter.layout_no_wrap(l.text.clone(), font.clone(), l.color);
                    let r = Rect::from_min_size(p - Vec2::new(g.size().x * 0.5 + 4.0, g.size().y * 0.5 + 2.0), g.size() + Vec2::new(8.0, 4.0));
                    painter.rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(8, 10, 16, 170));
                    painter.galley(r.min + Vec2::new(4.0, 2.0), g, l.color);
                }
            }
        }
        // ---- handles ----
        let mouse = ui.input(|i| i.pointer.hover_pos()).filter(|p| rect.contains(*p) && resp.contains_pointer());
        if self.text.open {
            // Where the next object goes, if the stage was clicked.
            if let Some((x, y, _)) = self.stage_point.and_then(|s| cm.project(v3(s[0], 0.0, s[1]), bw as f32, bh as f32)) {
                let p = Pos2::new(rect.min.x + x / scale, rect.min.y + y / scale);
                painter.circle_stroke(p, 7.0, egui::Stroke::new(2.0, Color32::from_rgb(255, 190, 70)));
                painter.circle_filled(p, 2.0, Color32::from_rgb(255, 190, 70));
            }
        }
        let grab = match &self.drag {
            Some(Drag::Handle(g)) => Some(g.as_ref()),
            _ => None,
        };
        if grab.is_some() || self.drag.is_none() {
            self.paint_handles(&painter, &cm, &port, mouse, grab);
        }
        // Turning with Alt + drag: how far, and which way.
        if let (Some(Drag::Spin { idx, start_rot, .. }), Some(m)) = (&self.drag, mouse) {
            if let Some(p) = self.state().pieces.get(*idx) {
                let by = deg_wrap(p.rot - start_rot);
                let txt = format!("↻ {:.0}°  ({:.0}° {})", p.rot, by.abs(), if by >= 0.0 { "left" } else { "right" });
                let g = painter.layout_no_wrap(txt, egui::FontId::proportional(13.0), Color32::WHITE);
                let r = Rect::from_min_size(m + Vec2::new(14.0, -26.0), g.size() + Vec2::new(12.0, 6.0));
                painter.rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(14, 16, 22, 230));
                painter.galley(r.min + Vec2::new(6.0, 3.0), g, Color32::WHITE);
            }
        }
        self.last_cm = Some(cm);

        // ---- HUD ----
        let hud = format!(
            "{}  ·  {}  ·  {}",
            self.project.venue.name,
            self.project.scenes[self.project.current].name,
            if self.work_mode { "Work light" } else { "Cue lighting" }
        );
        let g = painter.layout_no_wrap(hud, egui::FontId::proportional(14.0), Color32::from_rgb(235, 225, 205));
        let r = Rect::from_min_size(rect.min + Vec2::new(10.0, 10.0), g.size() + Vec2::new(16.0, 10.0));
        painter.rect_filled(r, 6.0, Color32::from_rgba_unmultiplied(12, 14, 20, 200));
        painter.galley(r.min + Vec2::new(8.0, 5.0), g, Color32::WHITE);
        let view = self.cam_preset.label();
        let g = painter.layout_no_wrap(view.to_string(), egui::FontId::proportional(12.0), Color32::from_rgb(180, 190, 210));
        let r2 = Rect::from_min_size(Pos2::new(rect.min.x + 10.0, r.max.y + 6.0), g.size() + Vec2::new(12.0, 6.0));
        painter.rect_filled(r2, 5.0, Color32::from_rgba_unmultiplied(12, 14, 20, 170));
        painter.galley(r2.min + Vec2::new(6.0, 3.0), g, Color32::WHITE);
        if self.orbit.ortho {
            // Scale bar for the ground plan.
            let px_per_m = rect.height() / (self.orbit.ortho_h * 2.0);
            let len_m = if self.feet { 3.048 } else { 2.0 };
            let x0 = rect.max.x - 30.0 - px_per_m * len_m;
            let y0 = rect.max.y - 30.0;
            painter.line_segment([Pos2::new(x0, y0), Pos2::new(x0 + px_per_m * len_m, y0)], egui::Stroke::new(3.0, Color32::WHITE));
            painter.text(Pos2::new(x0, y0 - 6.0), egui::Align2::LEFT_BOTTOM, if self.feet { "10 ft" } else { "2 m" }, egui::FontId::proportional(12.0), Color32::WHITE);
            painter.text(Pos2::new(rect.center().x, rect.max.y - 14.0), egui::Align2::CENTER_CENTER, "▼ AUDIENCE ▼", egui::FontId::proportional(12.0), Color32::from_rgb(220, 190, 140));
        }
        if self.aim_mode {
            painter.text(rect.center_top() + Vec2::new(0.0, 24.0), egui::Align2::CENTER_CENTER, "Click on the stage to aim the selected light (Esc to cancel)", egui::FontId::proportional(15.0), Color32::from_rgb(255, 210, 90));
        }
        // Quick actions: turn the selected piece left or right by the step, or mirror it.
        let (kind, idx) = (self.sel & OBJ_MASK, (self.sel & !OBJ_MASK) as usize);
        if kind == OBJ_PIECE && idx < self.state().pieces.len() && !self.show_rt.show_mode && !self.state().pieces[idx].locked && self.state().pieces[idx].hinged_to.is_none() {
            let y = rect.min.y + 46.0;
            let step = self.rot_step;
            let mut x = rect.max.x - 10.0;
            let mut put = |ui: &mut egui::Ui, w: f32, txt: String, tip: &str| {
                x -= w;
                let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w - 4.0, 26.0));
                ui.put(r, egui::Button::new(egui::RichText::new(txt).size(13.0))).on_hover_text(tip).clicked()
            };
            let mirror = put(ui, 44.0, "⇋".into(), "Mirror left / right (more in the Inspector)");
            let right = put(ui, 74.0, format!("⟳ {step:.0}°"), "Rotate right (clockwise). Change the step in the toolbar or Inspector.");
            let left = put(ui, 74.0, format!("⟲ {step:.0}°"), "Rotate left (anticlockwise)");
            if let Some(p) = self.state_mut().pieces.get_mut(idx) {
                if left {
                    crate::mirror::turn(p, step);
                }
                if right {
                    crate::mirror::turn(p, -step);
                }
                if mirror {
                    crate::mirror::mirror(p, 0);
                }
            }
        }
        // Quick action: open or close the selected piece's doors and hinged flats.
        if kind == OBJ_PIECE && idx < self.state().pieces.len() && !self.show_rt.show_mode && crate::library::has_moving_parts(&self.state().pieces[idx]) {
            let open = crate::library::is_open(&self.state().pieces[idx]);
            let flats = self.state().pieces[idx].parts.iter().any(|q| q.hinge.as_ref().map(|h| h.label.contains("flat") || h.label.contains("leaf") || h.label == "Flat").unwrap_or(false));
            let what = if flats { "doors / flats" } else { "doors & lids" };
            let txt = if open { format!("🚪 Close {what}") } else { format!("🚪 Open {what}") };
            let br = Rect::from_min_size(Pos2::new(rect.max.x - 200.0, rect.min.y + 10.0), Vec2::new(190.0, 30.0));
            let b = egui::Button::new(egui::RichText::new(txt).size(14.0).strong()).fill(Color32::from_rgb(150, 96, 30));
            if ui.put(br, b).on_hover_text("Swing them open or shut (key O). Each leaf has its own slider in the Inspector.").clicked() {
                let p = &mut self.state_mut().pieces[idx];
                crate::library::toggle_open(p);
            }
        }
    }
}
