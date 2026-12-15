// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Text to Object, the app's side (no screen code here). The separate `stagecraft-objectgen`
//! crate turns words into a recipe and the recipe into blocks; this turns the blocks into
//! Stagecraft's own set-piece parts, keeps finished objects in the Object Library and puts
//! them on the stage in a clear spot.

use crate::checks;
use crate::library;
use crate::math::*;
use crate::model::*;
use crate::scene::*;
use stagecraft_objectgen as gen;
use std::path::PathBuf;

/// The library heading generated objects are kept under.
pub const CATEGORY: &str = "Generated / Custom Scenic";

pub fn material(k: gen::FinishKind) -> Material {
    use gen::FinishKind as F;
    match k {
        F::Wood | F::Timber | F::Bark => Material::Timber,
        F::Brick | F::Stone | F::Plaster => Material::Stone,
        F::Painted => Material::PaintedWood,
        F::Metal | F::Steel => Material::Metal,
        F::Fabric | F::Curtain | F::Canvas | F::Velour => Material::Fabric,
        F::Foliage => Material::Foliage,
        F::Glass => Material::Glass,
    }
}

/// A generated block as one of Stagecraft's own building blocks.
pub fn part(b: &gen::Block) -> Part {
    let shape = match b.tool {
        gen::Tool::Box => Shape::Box,
        gen::Tool::Cylinder => Shape::Cylinder,
        gen::Tool::Cone => Shape::Cone,
        gen::Tool::Sphere => Shape::Sphere,
        gen::Tool::Ramp => Shape::Ramp,
        gen::Tool::Stairs(n) => Shape::Stairs(n),
        gen::Tool::ArchTop => Shape::ArchTop,
        gen::Tool::Gable => Shape::Gable,
        gen::Tool::GableShell(k) => Shape::GableShell(k),
        gen::Tool::Hip(r) => Shape::Hip(r),
        gen::Tool::Bevel(x, z) => Shape::Bevel(x, z),
        gen::Tool::Arc(i, s) => Shape::Arc(i, s),
        gen::Tool::ArcArch(i, s) => Shape::ArcArch(i, s),
        gen::Tool::Helix(i, s, t) => Shape::Helix(i, s, t),
        gen::Tool::Dome(s) => Shape::Dome(s),
        gen::Tool::Vault(k) => Shape::Vault(k),
        gen::Tool::GothicTop => Shape::GothicTop,
        gen::Tool::RoundHole => Shape::RoundHole,
        gen::Tool::Taper(k) => Shape::Taper(k),
        gen::Tool::Limb(a, b) => Shape::Limb(a, b),
        gen::Tool::Roll => Shape::Roll,
        gen::Tool::Slant(k) => Shape::Slant(k),
        gen::Tool::Drape(n) => Shape::Drape(n),
        gen::Tool::Swag(n) => Shape::Swag(n),
        gen::Tool::Stars(n, s) => Shape::Stars(n, s),
        gen::Tool::Leaves(n, s) => Shape::Leaves(n, s),
        gen::Tool::LeafBox(n, s) => Shape::LeafBox(n, s),
        gen::Tool::Blades(n, k) => Shape::Blades(n, k),
        gen::Tool::Rock(s) => Shape::Rock(s),
    };
    Part {
        shape,
        offset: b.at,
        size: b.size,
        rot: b.rot,
        color: b.finish.map(|f| f.color),
        material: b.finish.map(|f| material(f.kind)),
        hinge: b.swing.as_ref().map(|s| Hinge { side: s.side, open_deg: s.open_deg, outwards: s.outwards, max_deg: s.max_deg, label: s.label.clone(), pivot: s.pivot, slide: 0.0 }),
        opacity: b.opacity,
        glow: b.glow,
        pattern: b.paint.map(|p| paper_pattern(p.paper)).unwrap_or_default(),
        shine: None,
        paint: b.paint.map(|p| PartPaint { accent: p.accent, scale: p.scale }),
    }
}

/// The pattern a wallpaper is painted with.
pub fn paper_pattern(p: gen::Paper) -> TexturePattern {
    use gen::Paper as P;
    match p {
        P::None => TexturePattern::Plain,
        P::Damask => TexturePattern::DamaskPaper,
        P::Floral => TexturePattern::Floral,
        P::Striped => TexturePattern::Striped,
        P::Brick => TexturePattern::BrickVeneer,
        P::Wainscot => TexturePattern::Wainscot,
        P::Plaster => TexturePattern::Plaster,
        P::Peeling => TexturePattern::Peeling,
        P::Paint => TexturePattern::ScenicPaint,
    }
}

/// The library object a recipe makes.
pub fn item(r: &gen::Recipe) -> LibItem {
    let finish = r.units.first().map(|u| u.finish).unwrap_or(gen::Finish::of(gen::FinishKind::Painted));
    LibItem {
        name: r.name.clone(),
        category: CATEGORY.into(),
        material: material(finish.kind),
        color: finish.color,
        parts: gen::build(r).iter().map(part).collect(),
        template: None,
        recipe: Some(r.clone()),
        assembly: None,
        structure: None,
        roof: None,
        practical: None,
        // Left/right and front/back are built into the parts; upside down is drawn.
        mirror: [false, r.mirror[1], false],
    }
}

/// Keep an object in the project's library. Replaces number `at`, or adds it under a name of
/// its own. Returns its number.
pub fn keep(p: &mut Project, mut it: LibItem, at: Option<usize>) -> usize {
    if let Some(i) = at.filter(|i| *i < p.custom_library.len()) {
        p.custom_library[i] = it;
        return i;
    }
    let base = it.name.clone();
    let mut n = 2;
    while p.custom_library.iter().any(|x| x.name == it.name) {
        it.name = format!("{base} {n}");
        n += 1;
    }
    if let Some(r) = it.recipe.as_mut() {
        r.name = it.name.clone();
    }
    p.custom_library.push(it);
    p.custom_library.len() - 1
}

/// Put an object on the stage in the current scene: at a point, or in the clearest spot near
/// the middle. Returns the piece's number.
pub fn place(p: &mut Project, disp: &Display, it: &LibItem, at: Option<[f32; 2]>) -> usize {
    let id = p.next_id;
    p.next_id += 1;
    let mut piece = library::make_piece(it, id, [0.0, 0.0, 0.0]);
    // Borders and battens hang at their trim height; everything else stands on the deck.
    let hang = it.recipe.as_ref().map(|r| r.hang()).unwrap_or(0.0);
    piece.pos[1] = hang;
    let [x, z] = at.unwrap_or_else(|| usual_spot(p, disp, &piece));
    piece.pos = [x, hang, z];
    let cur = p.current.min(p.scenes.len() - 1);
    let pieces = &mut p.scenes[cur].state.pieces;
    pieces.push(piece);
    pieces.len() - 1
}

/// Where a new piece goes: cloths across the stage, other things in a clear spot near the
/// middle (or near where the words asked for).
pub fn usual_spot(p: &Project, disp: &Display, piece: &Piece) -> [f32; 2] {
    let v = &p.venue;
    let (hw, depth) = (v.pros_width * 0.5, v.stage_depth);
    let first = piece.recipe.as_ref().and_then(|r| r.units.first()).map(|u| u.base);
    let asked = piece.recipe.as_ref().and_then(|r| r.spot);
    let half = piece.size[2] * 0.5;
    let back = -(depth - half - 0.35).max(half);
    match (first, asked) {
        (Some(gen::Base::Backdrop | gen::Base::Cyc), None) => {
            // In front of any cyclorama or drop already hanging at the back.
            let st = &p.scenes[p.current.min(p.scenes.len() - 1)].state;
            let hung = st.battens.iter().enumerate().filter(|(i, b)| {
                let h = disp.batten_h.get(*i).copied().unwrap_or(b.height);
                b.visible && matches!(b.kind, BattenKind::Cyclorama | BattenKind::Drop) && b.dist > depth * 0.5 && h - b.goods_h < 2.0
            });
            let z = hung.fold(back, |z, (_, b)| z.max(0.25 + half - b.dist));
            return [0.0, z];
        }
        // Overhead, a little behind the curtain line.
        (Some(gen::Base::Border | gen::Base::Batten), None) => return [0.0, -(depth * 0.2).max(half + 0.2)],
        _ => {}
    }
    let near = match asked {
        Some((x, z)) => [x as f32 * hw * 0.6, (-depth * (0.45 - 0.33 * z as f32)).clamp(back, -half)],
        None => [0.0, -depth * 0.45],
    };
    clear_spot(p, disp, piece, near)
}

/// A spot on the stage where the piece doesn't run into anything: the nearest one to the
/// point asked for with no warnings, or failing that the one with the fewest.
pub fn clear_spot(p: &Project, disp: &Display, piece: &Piece, near: [f32; 2]) -> [f32; 2] {
    let v = &p.venue;
    let [mx, mz] = near;
    let hw = v.pros_width * 0.5;
    let step = 0.25;
    let mut spots: Vec<[f32; 2]> = Vec::new();
    let (nx, nz) = ((hw / step) as i32, (v.stage_depth / step) as i32);
    for i in -nx..=nx {
        for j in 0..=nz {
            spots.push([i as f32 * step, -(j as f32) * step]);
        }
    }
    let far = |s: &[f32; 2]| (s[0] - mx).powi(2) + (s[1] - mz).powi(2);
    spots.sort_by(|a, b| far(a).total_cmp(&far(b)));
    // Try it out on a copy with nothing but the stage in it.
    let mut trial = Project { workspace: Default::default(), show: Default::default(), custom_library: Vec::new(), scenes: vec![p.scenes[p.current.min(p.scenes.len() - 1)].clone()], current: 0, ..p.clone_stage() };
    let pieces = &mut trial.scenes[0].state.pieces;
    pieces.push(piece.clone());
    let n = pieces.len() - 1;
    let mut best = (f32::MAX, [mx, mz]);
    for s in spots.iter().take(1500) {
        trial.scenes[0].state.pieces[n].pos = [s[0], piece.pos[1], s[1]];
        let mut bad = 0.0;
        for w in checks::check(&trial, disp).iter().filter(|w| w.piece == n) {
            bad += if w.text.starts_with("Overlaps") || w.text.starts_with("Extends") || w.text.starts_with("Hangs") { 100.0 } else { 1.0 };
        }
        if bad == 0.0 {
            return *s;
        }
        let score = bad + far(s) * 0.001;
        if score < best.0 {
            best = (score, *s);
        }
    }
    best.1
}

impl Project {
    /// The venue and rig only, to try things out on.
    fn clone_stage(&self) -> Project {
        Project {
            app: String::new(),
            version: self.version,
            name: String::new(),
            venue: self.venue.clone(),
            scenes: Vec::new(),
            current: 0,
            custom_library: Vec::new(),
            next_id: self.next_id,
            rig: self.rig.clone(),
            show: Default::default(),
            workspace: Default::default(),
            structure_cues: Vec::new(),
        }
    }
}

/// Rebuild a placed object from a changed recipe. It stays where it is, keeps any stretch,
/// and doors that were open stay open.
pub fn apply_recipe(p: &mut Piece, r: gen::Recipe) {
    let it = item(&r);
    let np = library::make_piece(&it, p.id, p.pos);
    let k = [0, 1, 2].map(|i| p.size[i] / p.base_size[i].max(1e-3));
    let open: Vec<(String, f32)> = p.parts.iter().filter_map(|q| q.hinge.as_ref().map(|h| (h.label.clone(), h.open_deg))).collect();
    let was_default = p.recipe.as_ref().map(|old| old.units.iter().map(|u| u.openings.iter().map(|o| o.open_deg).collect::<Vec<_>>()).collect::<Vec<_>>());
    let is_default = r.units.iter().map(|u| u.openings.iter().map(|o| o.open_deg).collect::<Vec<_>>()).collect::<Vec<_>>();
    p.parts = np.parts;
    // Upside down is drawn, so it lives on the piece too.
    p.mirror[1] = np.mirror[1];
    if was_default.as_ref() == Some(&is_default) {
        for h in p.parts.iter_mut().filter_map(|q| q.hinge.as_mut()) {
            if let Some((_, deg)) = open.iter().find(|o| o.0 == h.label) {
                h.open_deg = *deg;
            }
        }
    }
    p.base_size = np.base_size;
    p.size = [0, 1, 2].map(|i| np.base_size[i] * k[i]);
    // A colour picked in the inspector stays until the recipe's own finish changes.
    let finish = |r: &gen::Recipe| r.units.first().map(|u| u.finish);
    if p.recipe.as_ref().map(finish) != Some(finish(&r)) {
        p.material = it.material;
        p.color = it.color;
    }
    // Hung higher or lower.
    if let Some(old) = &p.recipe {
        p.pos[1] = (p.pos[1] + r.hang() - old.hang()).max(0.0);
    }
    p.recipe = Some(r);
    p.assembly = None;
    p.structure = None;
}

/// Pull or push one face of a piece: `axis` 0 = width, 1 = height, 2 = depth; `sign` = which
/// end moves; `by` = metres outwards. The opposite face stays where it is.
pub fn push_pull(start: &Piece, axis: usize, sign: f32, by: f32) -> Piece {
    let mut p = start.clone();
    let want = (start.size[axis] + by).clamp(0.03, 30.0);
    let grow = (want - start.size[axis]) / (start.size[axis] / start.base_size[axis].max(1e-3)).max(1e-3);
    let mut done = false;
    // How deep a curve is comes from how far round it goes, so that way it just stretches.
    let bent = |r: &gen::Recipe| axis == 2 && r.units.first().map(|u| u.arc > 0.5 && u.arc < 300.0 && u.base.is_thin()).unwrap_or(false);
    if let Some(s) = start.structure.as_deref() {
        // The walls move; doors, porch and roof keep their own sizes.
        let mut s = s.clone();
        let d = &mut s.dimensions;
        match axis {
            0 => d.width_m += by,
            1 => d.height_m += by,
            _ => d.depth_m += by,
        }
        crate::structbuild::change(&mut p, s);
        done = true;
    } else if let Some(r) = start.recipe.as_ref().filter(|r| !bent(r)) {
        // Its recipe changes, so doors and roofs keep their shape.
        let mut r = r.clone();
        if let Some(u) = r.units.first_mut() {
            match axis {
                0 => {
                    let round = u.base.is_round();
                    u.w = (u.w + grow / u.count.max(1) as f32).max(gen::MIN_SIZE);
                    if round {
                        u.d = u.w;
                    }
                }
                1 => u.h = (u.h + grow).max(gen::MIN_SIZE),
                _ => {
                    if u.base == gen::Base::CurvedWall {
                        u.w = (u.w + grow).max(gen::MIN_SIZE);
                    } else {
                        u.d = (u.d + grow).max(0.02);
                    }
                    if u.base.is_round() {
                        u.w = u.d;
                    }
                }
            }
        }
        r.fit();
        apply_recipe(&mut p, r);
        done = true;
    } else if let Some(t) = &start.template {
        // A library piece with a setting for this size.
        let key = ["width", "height", "depth"][axis];
        if t.params.iter().any(|q| q.key == key) {
            library::set_param(&mut p, key, t.get(key) + grow);
            done = true;
        }
    }
    if !done {
        p.size[axis] = want;
    }
    p.pos = start.pos;
    if axis != 1 {
        let d = sign * (p.size[axis] - start.size[axis]) * 0.5;
        let d = if axis == 0 { v3(d, 0.0, 0.0) } else { v3(0.0, 0.0, d) }.rot_y(start.rot);
        p.pos[0] += d.x;
        p.pos[2] += d.z;
    }
    p
}

/// How high off the floor a piece has to be to stand on whatever is under its middle.
pub fn surface_under(p: &Project, disp: &Display, idx: usize) -> f32 {
    let st = &p.scenes[p.current.min(p.scenes.len() - 1)].state;
    let Some(me) = st.pieces.get(idx) else { return 0.0 };
    let (base, _) = piece_world(me, &p.venue, disp, &st.battens);
    let floor = base.y - me.pos[1];
    let mut top: f32 = floor;
    for (i, q) in st.pieces.iter().enumerate() {
        if i == idx || !q.visible || q.flown_on.is_some() || q.hinged_to.is_some() {
            continue;
        }
        let (qb, qr) = piece_world(q, &p.venue, disp, &st.battens);
        let l = (base - qb).rot_y(-qr);
        if l.x.abs() <= q.size[0] * 0.5 && l.z.abs() <= q.size[2] * 0.5 {
            top = top.max(qb.y + q.size[1]);
        }
    }
    top - floor
}

// ------------------------------------------------------------------ kept on this computer

fn shelf_file() -> Option<PathBuf> {
    crate::startup::settings_dir().map(|d| d.join("generated-objects.json"))
}

/// Objects generated in any project on this computer.
pub fn load_shelf() -> Vec<LibItem> {
    shelf_file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_shelf(v: &[LibItem]) -> Result<(), String> {
    let f = shelf_file().ok_or("this system has no settings folder")?;
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let txt = serde_json::to_string(v).map_err(|e| e.to_string())?;
    std::fs::write(f, txt).map_err(|e| e.to_string())
}

/// Put an object on the shelf, replacing one with the same name.
pub fn shelve(v: &mut Vec<LibItem>, it: &LibItem) {
    v.retain(|x| x.name != it.name);
    v.insert(0, it.clone());
    v.truncate(200);
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE_BOX: &str = "create a box 1m x 2m with a door in the front and a house style triangular roof";

    fn recipe(s: &str) -> gen::Recipe {
        gen::parse(s, &gen::ParseOptions::default()).unwrap().recipe
    }
    fn project(key: &str) -> Project {
        crate::sample::sample_project(crate::venues::presets().into_iter().find(|v| v.key == key).unwrap())
    }
    fn shown(p: &Project) -> Display {
        let s = &p.scenes[p.current].state;
        Display { batten_h: s.battens.iter().map(|b| b.height).collect(), batten_open: s.battens.iter().map(|b| b.open).collect(), revolve: s.revolve_angle, pit: s.pit_lift, lift: s.stage_lift }
    }

    #[test]
    fn flat_doors_open_and_shut_on_stage_and_keep_their_wallpaper() {
        let r = recipe("box 3m x 2m with 2 hinged flats in the front meeting in the middle that open outward, floral wallpaper inside and potted plants");
        let it = item(&r);
        let mut p = library::make_piece(&it, 1, [0.0; 3]);
        assert!(library::has_moving_parts(&p));
        assert!(!library::is_open(&p), "made shut");
        library::toggle_open(&mut p);
        assert!(library::is_open(&p));
        let leaves: Vec<&Hinge> = p.parts.iter().filter_map(|q| q.hinge.as_ref()).filter(|h| h.label.ends_with("flat")).collect();
        assert!(leaves.iter().all(|h| h.outwards && h.open_deg > 80.0 && h.max_deg >= 180.0));
        library::toggle_open(&mut p);
        assert!(!library::is_open(&p));
        // The floral paper is a two-colour pattern with its accent.
        let paper: Vec<&Part> = p.parts.iter().filter(|q| q.pattern == TexturePattern::Floral).collect();
        assert!(!paper.is_empty() && paper.iter().all(|q| q.paint.is_some()));
        // It survives saving.
        let back: Piece = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.parts, p.parts);
    }

    #[test]
    fn curved_stairs_rebuild_from_the_recipe_with_their_settings() {
        let mut r = recipe("curved stairs curving left 2m tall with banisters on the right");
        r.units[0].riser = 0.16;
        r.fit();
        let it = item(&r);
        assert_eq!(it.recipe.as_ref().unwrap().units[0].treads, 13);
        assert!(it.recipe.as_ref().unwrap().units[0].turn_left);
        assert!(!it.parts.is_empty());
    }

    #[test]
    fn words_become_a_set_piece_made_of_native_parts() {
        let it = item(&recipe(HOUSE_BOX));
        assert_eq!(it.category, CATEGORY);
        assert!(it.parts.iter().any(|p| p.shape == Shape::Gable), "a triangular roof");
        assert!(it.parts.iter().any(|p| p.hinge.as_ref().map(|h| h.label == "Door").unwrap_or(false)), "a hinged door");
        let p = library::make_piece(&it, 7, [1.0, 0.0, -2.0]);
        // Footprint 1 m x 2 m plus the roof's overhang, base on the floor, centred on its spot.
        assert!((p.size[0] - 1.24).abs() < 0.12 && (p.size[2] - 2.2).abs() < 0.02, "{:?}", p.size);
        let (lo, hi) = parts_bounds(&p.parts);
        assert!(lo[1].abs() < 1e-4 && (lo[0] + hi[0]).abs() < 1e-3 && (lo[2] + hi[2]).abs() < 1e-3);
        // Its door opens and shuts like any other.
        let mut p = p;
        assert!(library::has_moving_parts(&p) && !library::is_open(&p));
        library::toggle_open(&mut p);
        assert!(library::is_open(&p));
    }

    #[test]
    fn generated_objects_go_into_the_library_and_can_be_made_again() {
        let mut p = project("armidale_playhouse");
        let a = keep(&mut p, item(&recipe(HOUSE_BOX)), None);
        let b = keep(&mut p, item(&recipe(HOUSE_BOX)), None);
        assert_eq!(p.custom_library[a].name, "Box with door and gable roof");
        assert_eq!(p.custom_library[b].name, "Box with door and gable roof 2", "names stay different");
        let mut r = recipe("a wall 4m x 3m with a window");
        r.name = "Changed".into();
        assert_eq!(keep(&mut p, item(&r), Some(a)), a, "editing replaces it");
        assert_eq!(p.custom_library.len(), 2);
        // Saved with the project: every scene, every venue, and after opening it again.
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.custom_library, p.custom_library);
        let it = &back.custom_library[b];
        assert_eq!(it.recipe.as_ref().unwrap().prompt, HOUSE_BOX);
        assert_eq!(item(it.recipe.as_ref().unwrap()).parts, it.parts, "its recipe makes the same thing");
        let mut p = back;
        p.current = 1;
        let (d, it) = (shown(&p), p.custom_library[b].clone());
        let i = place(&mut p, &d, &it, None);
        assert_eq!(p.scenes[1].state.pieces[i].name, "Box with door and gable roof 2");
    }

    #[test]
    fn older_projects_without_recipes_still_open() {
        let p = project("tas_hoskins");
        let mut j = serde_json::to_value(&p).unwrap();
        assert!(!j.to_string().contains("\"recipe\""), "pieces without a recipe save as before");
        j["custom_library"] = serde_json::json!([{"name": "Old", "category": "Custom", "material": "Timber", "color": [1, 2, 3], "parts": []}]);
        let back: Project = serde_json::from_value(j).unwrap();
        assert!(back.custom_library[0].recipe.is_none());
    }

    #[test]
    fn it_is_placed_on_the_stage_in_a_clear_spot_in_the_current_scene() {
        for key in ["armidale_playhouse", "capitol_tamworth", "grand_proscenium", "black_box", "custom"] {
            let mut p = project(key);
            p.scenes[0].state.pieces.truncate(5);
            let d = shown(&p);
            let it = item(&recipe("a box 60cm x 60cm x 60cm"));
            let (n0, n1) = (p.scenes[0].state.pieces.len(), p.scenes[1].state.pieces.len());
            let i = place(&mut p, &d, &it, None);
            assert_eq!((p.scenes[0].state.pieces.len(), p.scenes[1].state.pieces.len()), (n0 + 1, n1), "{key}: only the current scene");
            let q = &p.scenes[0].state.pieces[i];
            assert!(q.pos[1] == 0.0 && q.pos[2] <= 0.0 && q.pos[2] >= -p.venue.stage_depth, "{key}: on the stage floor, {:?}", q.pos);
            let hits: Vec<String> = checks::check(&p, &d).into_iter().filter(|w| w.piece == i && (w.text.starts_with("Overlaps") || w.text.starts_with("Extends"))).map(|w| w.text).collect();
            assert!(hits.is_empty(), "{key}: {hits:?}");
            // Or exactly where asked.
            let i = place(&mut p, &d, &it, Some([0.5, -1.0]));
            assert_eq!(p.scenes[0].state.pieces[i].pos, [0.5, 0.0, -1.0]);
            let ids: std::collections::HashSet<u32> = p.scenes[0].state.pieces.iter().map(|q| q.id).collect();
            assert_eq!(ids.len(), p.scenes[0].state.pieces.len(), "{key}: ids stay unique");
        }
    }

    #[test]
    fn cloths_go_where_cloths_go() {
        for key in ["armidale_playhouse", "capitol_tamworth", "black_box"] {
            let mut p = project(key);
            p.scenes[0].state.pieces.clear();
            let d = shown(&p);
            let i = place(&mut p, &d, &item(&recipe("curved cyclorama backdrop 8m wide 5m tall")), None);
            let cyc = p.scenes[0].state.pieces[i].clone();
            assert!(cyc.pos[0] == 0.0 && cyc.pos[1] == 0.0, "{key}: across the middle, on the deck");
            assert!(cyc.pos[2] - cyc.size[2] * 0.5 >= -p.venue.stage_depth - 0.01 && cyc.pos[2] < -p.venue.stage_depth * 0.3, "{key}: upstage, {:?}", cyc.pos);
            // A border hangs at its trim height, and moves when that is changed.
            let i = place(&mut p, &d, &item(&recipe("a border 8m wide hung at 4m")), None);
            let b = &mut p.scenes[0].state.pieces[i];
            assert_eq!((b.pos[0], b.pos[1]), (0.0, 4.0), "{key}");
            let mut r = b.recipe.clone().unwrap();
            r.units[0].hang = 5.0;
            apply_recipe(b, r);
            assert_eq!(b.pos[1], 5.0);
            // "Upstage left" is further from the audience, on their right.
            let i = place(&mut p, &d, &item(&recipe("a pine tree 2m tall upstage left")), None);
            let t = &p.scenes[0].state.pieces[i];
            assert!(t.pos[0] > 0.5 && t.pos[2] < -p.venue.stage_depth * 0.4, "{key}: {:?}", t.pos);
        }
    }

    #[test]
    fn every_example_makes_a_piece_that_can_be_drawn_and_saved() {
        let mut p = project("armidale_playhouse");
        let d = shown(&p);
        for e in gen::keywords::EXAMPLES {
            let it = item(&recipe(e));
            let n = keep(&mut p, it.clone(), None);
            let i = place(&mut p, &d, &it, None);
            let q = &p.scenes[0].state.pieces[i];
            let mut g = crate::raster::Geo::default();
            piece_geo(&mut g, q, V3::ZERO, 0.0, OBJ_PIECE, false);
            assert!(!g.tris.is_empty(), "{e}");
            assert!(g.tris.len() < 60_000, "{e}: {} triangles is too slow", g.tris.len());
            assert_eq!(p.custom_library[n].recipe.as_ref().unwrap().prompt, *e);
        }
        let tags: Vec<&str> = p.custom_library.iter().map(|x| x.recipe.as_ref().unwrap().tag().label()).collect();
        for t in ["Architecture", "Curved Pieces", "Backdrops & Soft Goods", "Foliage & Nature", "Platforms & Stairs"] {
            assert!(tags.contains(&t), "nothing tagged {t}");
        }
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.custom_library, p.custom_library);
    }

    #[test]
    fn things_can_stand_in_the_hollow_of_a_curve() {
        let mut p = project("black_box");
        p.scenes[0].state.pieces.clear();
        let d = shown(&p);
        place(&mut p, &d, &item(&recipe("a curved wall 4m wide 2.4m tall with a 180 degree arc")), Some([0.0, -3.0]));
        let i = place(&mut p, &d, &item(&recipe("a cube 40cm")), Some([0.0, -3.0]));
        let hits = |p: &Project| checks::check(p, &d).iter().any(|w| w.piece == i && w.text.starts_with("Overlaps"));
        assert!(!hits(&p), "in the middle of it");
        p.scenes[0].state.pieces[i].pos[2] = -3.95;
        assert!(hits(&p), "stuck through it");
    }

    #[test]
    fn curves_push_and_pull() {
        let p = library::make_piece(&item(&recipe("a curved wall 4m wide 3m tall with a 90 degree arc")), 1, [0.0; 3]);
        let q = push_pull(&p, 0, 1.0, 1.0);
        let u = &q.recipe.as_ref().unwrap().units[0];
        assert!((u.w - 5.0).abs() < 0.01 && u.arc == 90.0, "wider, just as curved");
        assert!((q.size[0] - p.size[0] - 1.0).abs() < 0.05);
        let t = push_pull(&p, 1, 1.0, 0.5);
        assert!((t.size[1] - 3.5).abs() < 0.01);
    }

    #[test]
    fn push_pull_changes_the_recipe_and_holds_the_other_side_still() {
        let it = item(&recipe("a box 2m x 2m x 2.4m with a door in the front and a gable roof"));
        let mut p = library::make_piece(&it, 1, [1.0, 0.0, -3.0]);
        p.rot = 90.0;
        let q = push_pull(&p, 0, 1.0, 1.0);
        let u = &q.recipe.as_ref().unwrap().units[0];
        assert!((u.w - 3.0).abs() < 1e-3);
        assert!((u.openings[0].w - 0.8).abs() < 1e-3, "the door keeps its size");
        assert!((q.size[0] - p.size[0] - 1.0).abs() < 0.02);
        // Turned 90 degrees, its right-hand face points upstage: the downstage face stays put.
        let end = |p: &Piece| p.pos[2] + p.size[0] * 0.5;
        assert!((end(&p) - end(&q)).abs() < 0.01, "{} {}", end(&p), end(&q));
        let t = push_pull(&p, 1, 1.0, 0.6);
        assert!((t.recipe.as_ref().unwrap().units[0].h - 3.0).abs() < 1e-3 && t.pos == p.pos);
        // Ordinary pieces: a library flat changes its width setting; others stretch.
        let lib = library::presets();
        let flat = library::make_piece(lib.iter().find(|i| i.name.starts_with("Flat")).unwrap(), 2, [0.0; 3]);
        let f2 = push_pull(&flat, 0, -1.0, 0.5);
        assert!((f2.size[0] - flat.size[0] - 0.5).abs() < 0.02 && (f2.pos[0] + 0.25).abs() < 0.02);
    }

    #[test]
    fn an_edited_instance_keeps_its_place_and_its_open_door() {
        let mut p = library::make_piece(&item(&recipe(HOUSE_BOX)), 1, [2.0, 0.0, -1.0]);
        library::toggle_open(&mut p);
        let mut r = p.recipe.clone().unwrap();
        r.units[0].h = 3.0;
        r.fit();
        apply_recipe(&mut p, r);
        assert_eq!(p.pos, [2.0, 0.0, -1.0]);
        assert!(library::is_open(&p));
        assert!(p.size[1] > 3.2);
    }

    #[test]
    fn snap_to_surface_stands_things_on_other_things() {
        let mut p = project("black_box");
        p.scenes[0].state.pieces.clear();
        let d = shown(&p);
        let plat = place(&mut p, &d, &item(&recipe("a platform 2m x 2m x 0.5m")), Some([0.0, -3.0]));
        let on = place(&mut p, &d, &item(&recipe("a cube 40cm")), Some([0.3, -3.2]));
        let off = place(&mut p, &d, &item(&recipe("a cube 40cm")), Some([3.0, -3.0]));
        assert!((surface_under(&p, &d, on) - 0.5).abs() < 1e-3);
        assert!(surface_under(&p, &d, off).abs() < 1e-3);
        assert!(surface_under(&p, &d, plat).abs() < 1e-3 || surface_under(&p, &d, plat) > 0.0);
    }
}
