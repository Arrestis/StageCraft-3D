# Stagecraft 3D – show-control architecture

Stagecraft 3D is a Cargo workspace. The show-control / cue-playback engine is its own crate,
kept apart from the set, scene and drawing code, so a live show can be run, paused,
panicked or triggered from outside reliably – and tested on its own.

```
app/  (Cargo workspace, version shared through [workspace.package])
├── crates/showcontrol/        stagecraft-showcontrol – no UI, no audio, no platform code
│   ├── model.rs               Workspace, CueList, CueCart, Cue, GroupMode, settings
│   ├── engine.rs              the deterministic cue state machine
│   ├── lighting.rs            lighting state history (Lighting Back)
│   ├── command.rs             OSC command interface, permission scopes, replies, /listen
│   ├── bridge.rs              OSC over UDP + TCP (SLIP), plain-text UDP, sessions
│   └── osc.rs                 OSC 1.0 encode / decode
├── src/                       the desktop app (eframe / egui)
│   ├── show.rs                host glue: device settings, 0.7 project upgrade, Runtime
│   ├── showengine.rs          host executor: carries out engine Effects each frame
│   ├── showpanel.rs           four-zone operator screen (masthead, table, sidebar, active cues)
│   ├── showinspector.rs       Cue Inspector (Basics, Triggers, type tab)
│   ├── showsettings.rs        Show settings window
│   ├── livestage.rs           the Live Stage window (second native window)
│   ├── audio.rs midi.rs net.rs dmxin.rs   output / input drivers
│   └── …                      set, scenes, rigging, lighting, rendering (unchanged)
└── tools/manual/              stagecraft-manual – builds docs/Stagecraft-3D-Manual.pdf
```

## How the pieces talk

```
 keyboard / mouse ─┐
 OSC (UDP/TCP/text)┼─► Command ─► Engine (state machine) ─► Effect ─► host drivers
 MIDI / MSC ───────┘        ▲            │                         sound mixer, stage moves,
                            │            └─► Event ─► operator screen, /listen broadcasts
                 tick(dt) ──┘                                      lighting crossfades, OSC out
 host reports back: set_length(inst), action_finished(inst), set_flags(cue: broken / warning)
```

The engine never plays a sound or moves a fly bar. It receives commands, advances time only
when the host calls `tick(dt)`, and answers with effects (start / stop / pause / resume /
devamp an action, fade audio, arm a cue) and events (started, completed, stopped, skipped,
playhead moved, double-GO blocked, panic, reset). The same commands and ticks always give the
same results, so the sequencing is covered by plain unit tests.

## Data model (`model.rs`)

| Type | Holds |
|---|---|
| `Workspace` | id, name, `lists: Vec<CueList>`, `carts: Vec<CueCart>`, `settings`, `audio_patch`, `network_patches`, `next_id` |
| `CueList` | a linear sequence of cues; the engine keeps one playhead per list |
| `CueCart` | a grid (`columns`) of cues with no playhead and no continue chains |
| `Cue` | `id`, unique string `cueNumber`, `name`, `type` + its fields (`CueAction`), `preWait`, `duration`, `postWait`, `continueMode`, `armed`, `skipIfDisarmed`, `secondTrigger`, `notes`, `color`, `triggers` (MIDI, hotkey, OSC) |
| `CueAction` | `audio`, `fade`, `stage`, `lighting`, `network`, `group`, `stop`, `start`, `goto`, `arm`, `memo`, `wait`; `target()` gives the file, cue or patch it acts on |
| `GroupMode` | `timeline`, `playlist { crossfade, loop, shuffle }`, `start_first_and_enter`, `start_first`, `start_random` (round-robin per session) |
| `ContinueMode` | `do_not_continue`, `auto_continue`, `auto_follow` |
| `SecondTrigger` | `do_nothing`, `panic`, `stop`, `hard_stop`, `hard_stop_and_restart`, `devamp` |
| `WorkspaceSettings` | double-GO protection, panic duration, stop fade, `OscSettings`, `Overrides`, random seed |
| `OscSettings` | enabled, port (53000, UDP + TCP), reply port (53001), plain-text port (53535), bind address, passcodes with View / Edit / Control |
| `Overrides` | global Override Controls: OSC in / out, MIDI in, MSC in, DMX in, sound out |

Cues are saved in the project file under `workspace` with the spec's field names
(`cueNumber`, `preWait`, `continueMode`…). Projects from Stagecraft 0.7 are upgraded when they
open (`show::upgrade`).

## Execution states and flags (`engine.rs`)

Each firing of a cue is an `Instance` with a `CueState`:

| State | Meaning |
|---|---|
| `idle` | not running (shown when the cue has no instance) |
| `loaded` | loaded to a time; the next GO starts it there |
| `pre_wait` | waiting `preWait` before acting |
| `running` | its action is running (`run_t` counts from 0) |
| `paused` | paused; resumes into the state it came from |
| `tailing_out` | stopping with a fade |
| `panicked` | fading out because of Panic |
| `completed` | finished (kept in `completed` for the ✔ in the list) |

Flags reported by the host per cue: `broken` (with the reason), `warning`, `disarmed`,
`overridden` (its output is off in Override Controls).

### Transitions

```
idle ──load to time──► loaded ──GO──► running
idle ──GO / trigger──► pre_wait ──preWait elapsed──► running ──action done──► completed
running / pre_wait ──pause──► paused ──resume──► (previous state)
running ──stop (fade)──► tailing_out ──fade done──► completed
any live ──panic──► panicked ──panic time──► completed      (2nd panic during it: hard stop)
any live ──hard stop──► completed
reset: hard stop everything, playheads to the top, completed and random bags cleared
```

### Timing and sequencing rules

- `preWait` runs before the action. A cue with no pre-wait acts in the same tick as GO.
- `auto_continue`: the next cue fires when `run_t ≥ postWait`; the post-wait starts with the
  duration (i.e. at the action start).
- `auto_follow`: the next cue fires when the action completes (timed actions: after
  `duration`; sounds: when the host reports the sound finished; groups: when their children
  have finished).
- GO moves the playhead past every cue its chain will fire; `start_first_and_enter` moves it
  into the group.
- **Broken** and **disarmed** cues don't act, but keep their timing (their `duration`) so the
  chain carries on. With `skipIfDisarmed`, a disarmed cue is skipped outright.
- **Double-GO protection** ignores a GO within the protection time of the last one.
- **Preview** runs one cue alone: no pre-wait, no chain, the playhead stays, not marked
  completed. **Audition** is a preview whose sound goes to the audition (monitor) output and
  whose other actions are only timed, so the live stage is untouched.
- **Second trigger** on a running cue applies its policy (`do_nothing`, `panic`, `stop`,
  `hard_stop`, `hard_stop_and_restart`, `devamp`).
- Groups: `timeline` starts all children (pre-waits are offsets) and completes when all have;
  `playlist` plays children in order (shuffled each pass if asked), starting the next
  `crossfade` seconds before the current one ends, looping if asked; `start_first(_and_enter)`
  starts the first child and lets the children's own continue modes chain inside the group;
  `start_random` draws from a shuffled bag so each child plays once before any repeats.
- Carts never chain and have no playhead.

## Command interface (`command.rs`, `bridge.rs`)

OSC over UDP and TCP (SLIP framed) on port 53000; replies to the client's reply port (53001,
or the port set with `/udpReplyPort`); plain-text lines on UDP 53535. Every address may be
prefixed with `/workspace/{id}` or `/stagecraft`.

| Address | Scope |
|---|---|
| `/go [cue number]`, `/stop`, `/hardStop`, `/pause`, `/resume`, `/panic`, `/reset` | Control |
| `/playhead/{number}` (set) · `/playhead` (get) | Control · View |
| `/cue/{number}/start, stop, hardStop, pause, resume, preview, audition, panic, devamp, go, load {s}` | Control |
| `/cue/{number}/{name, notes, number, armed, preWait, duration, postWait, continueMode, skipIfDisarmed}` | View (get) / Edit (set) |
| `/cue/{number}/type`, `/cue/{number}/state`, `/cueLists`, `/runningCues`, `/version` | View |
| `/connect {passcode}`, `/disconnect`, `/udpReplyPort {port}`, `/listen [0/1]`, `/alwaysReply [0/1]`, `/thump` | session |
| `/scene/{n}`, `/fly/{bar}/height {m} [s]`, `/revolve {deg} [s]`, `/light/{channel}/level {v}`, `/ping` | Control (stage, done by the host) |

Replies are `/reply{address}` with a JSON string `{"workspace_id", "address", "status", "data"}`.
Clients that send `/listen` get `/update/workspace/{id}/cue_id/{id}`, `/update/cue/{number}/state`
and `/update/workspace/{id}/cueList/{id}/playbackPosition` as things change.

**Permissions**: with no passcodes every client may View, Edit and Control; otherwise a client
gets the scopes of the passcode it `/connect`s with. **Show Mode** refuses edits (from the
screen and over OSC) while control and panic keep working. **Override Controls** switch whole
kinds of input or output off.

## Live Stage window (`livestage.rs`)

A second native window (egui immediate viewport) with its own camera and its own framebuffer,
drawn by the same software renderer from `App::shown_project()` – the project as the show has
it now (live lighting overlay, grand master, incoming DMX, stage holds). Fullscreen (F11 / F)
and borderless (B) toggles, optional cue information (I).

## Builds and releases

- `scripts/bump-version.(ps1|sh) patch|minor|major|x.y.z [-Pre beta.1]` – one version for
  every crate, the Windows resource file, any package.json / tauri.conf.json, and a new
  CHANGELOG section.
- `scripts/check.(ps1|sh)` – all tests, a release build and the PDF manual (offline).
- `packaging/build-all.ps1` – every Windows and Linux download, on one Windows PC.
- `.github/workflows/release.yml` – on a `v*` tag: tests, Windows / Linux / Mac builds, manual,
  release created or completed. `publish-release.yml` publishes a pushed `releases/v*` folder.
  See RELEASING.md for the exact git and gh commands.

## v0.9.0 additions

### Local, non-network audio

```
Audio cue ──Effect::Start──► showengine.rs ──► audio::AudioSystem
                                 │                 ├── decode: Symphonia (WAV, MP3, OGG, FLAC, AIFF) on a background thread,
                                 │                 │   cached per file (or per embedded sound)
                                 │                 ├── Mixer: any number of voices, per-cue gain, pan, route (FOH / Monitor),
                                 │                 │   trims, loops, fade curves, speed, master gain, peak meters
                                 │                 └── output: the OS's own audio service – Windows waveOut (Win 7+),
                                 │                     PulseAudio / PipeWire (loaded at run time), macOS Audio Queue
                                 └── engine.set_length(inst) / engine.action_finished(inst) when a voice ends
```

No network sockets are involved. Stagecraft is a native eframe / egui program (not Tauri):
file dialogs are the operating system's own, through `rfd`; sound is decoded with Symphonia and
mixed by Stagecraft's own mixer, which talks to each OS's audio API directly (instead of
`rodio` / `cpal`) so the same single program cross-compiles for every platform without extra
system libraries. Sound files are referenced by path (looked for next to the project file when
moved) or embedded in the `.stagecraft` file as base64.

### Live cue insertion

`App::add_sound_files` (Add Sound Cue button, Ctrl/Cmd+Shift+A, files dropped on any window)
creates `audio` cues with `Workspace::insert_after` – after the selected cue, else the standby
cue – numbered between neighbours (3 → 3.1, 3.2) or as cart pads, then calls `Engine::sync`.
The engine looks up `next_sibling` at the moment a chain continues, so a cue inserted while the
show runs joins the chain naturally and running instances are never touched (tested in
`engine::tests::cues_added_while_the_show_runs_join_the_chain_without_disturbing_it`).
In Show Mode, insertion needs the **Live Add Sound (rehearsal)** switch; edits to existing cues
stay locked while GO / Pause / Resume / Panic / Hard Stop / Reset always work.

### Windows: main, detachable Show Player, Live Stage

```
one process, one App (engine, mixer, network, DMX)
├── main window (root viewport)    set editor, or the docked Show Player
├── Show Player (immediate viewport "stagecraft_show_player")   operator_ui(detached = true)
│        with its own stage view (LiveStage "player_view")
└── Live Stage (immediate viewport "stagecraft_live_stage")      its own camera and framebuffer
```

All windows render from the same `App` state in the same frame, so they can't drift apart
(`livestage::snapshot` is the shared read-out; tested in
`livestage::tests::every_window_sees_the_same_show`). Detaching and docking only change which
viewport draws `operator_ui`; the engine keeps ticking. Closing the main window while cues run or
while the player is detached raises a show-protection prompt (keep running = minimise the main
window; or hard-stop and quit). `--show-player` starts straight into the Show Player.

### Venue connection profiles

`connections::ConnectionProfile` (saved in `Workspace.connections`):

| Field | |
|---|---|
| `mode` | `local` · `network` · `dmx` · `custom` |
| `customOsc`, `customDmxIn` | Custom mode switches |
| `midi` | MIDI / MSC in (any mode) |
| `dmxOut` | `enabled`, `protocol` (`art_net` · `sacn` · `usb_dmx`), `dest`, `usbPort`, `rate` |
| `custom` | `CustomEndpoint { name, kind (udp · tcp · serial), address, port, enabled, testMessage }` |

`ConnectionProfile::effective()` turns the profile into what actually runs (OSC bridge, network
cues, DMX in, DMX out, custom endpoints, MIDI). Local mode opens no sockets at all and flags
network / custom cues as `overridden`. DMX out (`dmxout.rs`) builds Art-Net ArtDmx, E1.31 and
Enttec DMX USB Pro frames from the live, grand-mastered rig using the same channel layouts as
DMX in (round-trip tested); custom endpoints (`custom.rs`) send raw messages over UDP, TCP or a
serial device on a background thread. The Venue tab's **Show Control & Connections** section
shows a status light per connection and a **Test Connection** button; the Show Player's sidebar
shows the matching badge.

## v0.10.0 additions

### Linked and separate sound + lighting

`CueAction::LinkedAudioLighting { audio, look, soundOffset, lightOffset, lightFade }` (JSON `type: linked_audio_lighting`) is one cue that one GO fires. The engine emits a single `Effect::Start`; the host (`showengine.rs`) queues the sound for `now + soundOffset` and starts a `LightFade` whose clock begins at `-lightOffset`. The engine's instance gets `min_len = lightOffset + lightFade`, so the cue completes only when the host reports the sound finished **and** the lights are done. `Workspace::link` folds an adjacent (or remembered, via `linkedCueId`) sound + lighting pair into one linked cue; `Workspace::separate` splits it back into an audio cue and a lighting cue right after it with its own GO. `Cue.linkMode` is `linked` / `separate`.

### Spacebar transport policy

`Cue.keepAudioPlaying` (default true) and `Cue.stopFadeDuration`; `WorkspaceSettings.spacebar` = `stop_and_go` | `stop_then_go`. On `Command::Go` / `GoFrom` the engine first finds live sound instances whose cue has `keepAudioPlaying = false`: plain audio cues get `stop_inst` with their own fade; linked cues get `Effect::StopSound` (sound only; lights carry on) and `sound_stopped`. It then emits `Event::SoundStoppedForGo { cues, fired }`. In `stop_then_go` mode that press does not fire the standby cue. Chains (auto-continue / auto-follow) never trigger the policy, only GO.

### Lighting history

`lighting::LightingHistory<T>` stores the state showing **before** each lighting change (`record`), and `back` / `back_to` pop it; going back never records, so repeated Lighting Back walks further back. The app's `T` is `Option<Vec<(level, rgb)>>` (None = the scene's own levels). It is cleared when the scene changes. Inputs: Backspace / Shift+Left (`WorkspaceSettings.lightBackKey`), buttons, and OSC `/lightingBack` (`HostRequest::LightingBack`). Crossfade time: `lightBackFade`.

### View options

`Prefs.show_masthead` / `Prefs.show_states` (saved in settings.json) switch the masthead and the Show States panel; a slim view bar above the masthead always holds the View menu.

## v0.11.0 additions

### Text to Object

```
words ──parse──► Recipe ──build──► Blocks ──textobj::item──► LibItem ──place──► Piece
        crates/objectgen (no UI, no I/O)        src/textobj.rs (no UI)
```

`crates/objectgen` (`stagecraft-objectgen`) is pure Rust with no UI, network or file access:

| File | What it does |
| --- | --- |
| `lex.rs` | words, numbers, units (m, cm, mm, ft, in, 6'6", 1x2m, two metres) |
| `vocab.rs`, `items.rs` | known words and phrases; sizes with their labels |
| `draft.rs`, `parse.rs` | nouns start parts, describing words attach to the noun they sit by |
| `shape.rs` | which size is which, usual sizes, doors, windows and roofs |
| `recipe.rs` | `Recipe` / `Unit` / `Opening` / `Roof`: the saved, editable result; `fit`, `tool_steps` |
| `build.rs` | a recipe as `Block`s, one per native modelling tool (no imported meshes) |
| `keywords.rs` | the Build Keywords list: drives the in-app guide, the manual and the tests |

The app maps `Block` to `Part` (`Shape` gained `Gable`, `GableShell`, `Hip`, `Bevel`) and stores the
recipe on `LibItem.recipe` / `Piece.recipe` (absent in older files, and only saved when present).
`textobj::apply_recipe` rebuilds a placed piece; `textobj::push_pull` changes the recipe rather than
stretching, so doors keep their size. `textpanel.rs` / `recipepanel.rs` are the screens. Objects are
also kept in `<settings>/generated-objects.json` for other projects.

### Undo (`undo.rs`)

Snapshots of scenes, venue, rig and library, compared every frame and remembered when a change
settles (mouse up, 0.4 s). Cue lists and the running show are never included; rigging moved by a
cue is rebased, not recorded. Off in Show Mode, cleared when a project opens.

### Handles (`gizmo.rs`)

Screen-space handles for the selected piece, projected with the same camera as the picture.

## v0.12.0 additions

### The scenic lexicon

`crates/objectgen/src/lexicon.rs` holds `TERMS`: one `Term` per thing (its words, `Base`, `Style`,
usual size, finish and arc, and an example). The parser (`lexicon::longest` finds the longest name,
plurals included), the Build Keywords guide, the manual's tables and the tests all read it. To add a
thing: add a `Term`; if no existing `Base` builds it, add one in `kinds.rs` and a builder.

| File | What it builds |
| --- | --- |
| `kinds.rs` | `Base` (what it is), `Style` (variety), `Tag` (library heading), usual sizes and finishes |
| `curves.rs` | curved walls, platforms, stairs, vaults, domes, rotundas, truss; `arc_box`, `arc_outline` |
| `cloth.rs` | backdrops, cycs, scrims, curtains, borders, battens |
| `nature.rs` | trees, hedges, plants, grass, ivy, rocks |
| `furniture.rs` | furniture, wagons, legged decks, rails, balconies |

A curve bulges upstage unless `convex`. `Tool::Arc(inner, sweep)` is a ring sector stretched to its
box like every other shape; `arc_box` gives that box, so the generator and `src/mesh_scenic.rs` (which
draws the new shapes) agree. New `Shape`s: Arc, ArcArch, Helix, Dome, Vault, GothicTop, RoundHole,
Taper, Limb, Roll, Slant, Drape, Swag, Stars, Leaves, LeafBox, Blades, Rock.

`Part.opacity` (scrim: a screen-door weave in the depth pass, so it needs no sorting) and `Part.glow`
(lit stars and windows) are only saved when used. `Unit`'s new settings (`style, arc, convex, density,
pleats, opacity, hang, rail, cornice, dado, seed`) and `Recipe.spot` have defaults, so v0.11 recipes open.

`textobj::usual_spot` puts backdrops at the back, borders overhead at `Recipe::hang()`, and everything
else in a clear spot (near `Recipe.spot` if the words said where). `checks::curve_slices` lets things
stand in the hollow of a curve.

`cargo test contact_sheets -- --ignored` draws every example to `target/sheets/*.png`.
