# Stagecraft 3D – show-control architecture

Stagecraft 3D is a Cargo workspace. The show-control / cue-playback engine is its own crate,
kept apart from the set, scene and drawing code, so a live show can be run, paused,
panicked or triggered from outside reliably – and tested on its own.

```
app/  (Cargo workspace, version shared through [workspace.package])
├── crates/showcontrol/        stagecraft-showcontrol – no UI, no audio, no platform code
│   ├── model.rs               Workspace, CueList, CueCart, Cue, GroupMode, settings
│   ├── engine.rs              the deterministic cue state machine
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
