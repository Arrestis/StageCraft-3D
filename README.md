# Stagecraft 3D

*by Doug Rumble*

A simple desktop app for planning and previewing theatre sets in 3D. It's for directors,
stage managers and set designers: pick a real venue, drop in furniture and scenery,
fly bars in and out, light the scene and check sightlines before anything is built.
Free and open-source software under the GNU GPL v3.

## Features

- **Venue presets** – Armidale Playhouse, TAS Hoskins Centre, Lazenby Hall (UNE), Capitol Theatre
  Tamworth, Genesian Theatre (Rozelle, plus its former Kent Street church), a large West End /
  Broadway-style proscenium house, a flexible black box, and a Custom Stage. Each one has
  editable opening, depth, wings, fly grid / dead-hung pipes, rake, orchestra pit / pit lift,
  revolve and stage lift.
  - The *Armidale Playhouse* preset follows the venue's as-built floor plan: an 8.3 m x 3.75 m
    open end stage on a 450 mm riser, a 3.2 m ceiling sloping to 2.3 m on stage left, about
    120 raked seats with a house-right aisle, and its real lighting positions.
  - *Capitol Theatre Tamworth* uses the published technical specification, including its 17-line
    hanging plot, drapery sizes and lighting positions.
  - *TAS Hoskins Centre* follows its technical dossier: 12 m x 7.65 m proscenium, four lighting
    trusses, movable masking tabs, a 7.5 m x 2.5 m pit and 230 seats with side galleries.
  - *Genesian* (Rozelle and Kent Street) and *Lazenby Hall* take their room finishes, galleries,
    aisles and screens from venue photos.
  - Where no published data was found, the figures are estimates and the app says so.
- **3D stage** – deck with grid and metre/foot markings, proscenium or open end stage, wings,
  crossover, cyclorama, house steps, auditorium with raked seating.
- **Rigging** – house curtain, legs and borders, drops and tabs on battens that fly in and out
  with height readouts (or stay dead-hung where there is no fly tower).
- **Machinery** – revolve with angle control, orchestra pit lift and stage lift.
- **My venues** – add any theatre with the *Add new theatre* wizard: start from a preset or a
  blank stage, type the measurements in or paste the venue's tech spec and let the app read the
  numbers out (an optional *Look up online* button opens a web search). Your venues are kept
  on this computer, can be saved with their own rig, and import / export as `.venue.json` files.
- **Rigging you add** – FOH bars, LX bars, truss spans, side booms, floor stands, truss towers,
  motorised winches (which can carry a bar or truss and fly it in and out) and masking legs and
  borders, placed, turned and trimmed anywhere in the venue.
- **Lighting** – front-of-house, overhead bars and side positions with aimable lights, beam
  cones, colour and intensity, and a Work Light / Cue Lighting switch. Fixture library:
  profile / ellipsoidal, Fresnel, PAR, cyc flood, LED wash, moving head spot and beam, haze
  machine (beams show up more in haze) and PA speakers, each clamped to a bar, boom, truss or
  stand, with DMX universe, address and channel, gel (Lee numbers), gobo (projected in the
  preview) and focus notes.
- **Show control (QLab-style)** – a separate show-control engine (`crates/showcontrol`) with
  workspaces of cue lists (each with its own playhead) and cue carts; audio, fade, stage
  (scene changes, fly bars, curtains, revolve, lifts, winches), lighting-look, network (OSC),
  group (timeline, playlist, start first and enter, start first, random), stop, start, goto,
  arm, wait and memo cues; pre-wait, duration, post-wait, auto-continue / auto-follow, armed /
  skip if disarmed and second-trigger policies; GO with double-GO protection, Preview,
  Audition, Pause / Resume, Panic, Hard stop, Reset and Load to time. Sounds (WAV, MP3, OGG,
  FLAC) play to a Stereo FOH or Stage Monitor output with fades, pan, trims and loops.
- **Operator screen** – a four-zone layout: masthead (GO, standby cue and notes, search,
  load-to-time), cue list / cart, Cue Inspector (Basics, Triggers, type tab), and sidebar
  (Reset, Pause All, Resume All, Panic, masters, Override Controls, warnings) with the Active
  Cues progress list. **Edit Mode / Show Mode** locks editing during the performance.
- **Live Stage window** – a second window for a projector or second screen, synchronised with
  the running show, with fullscreen and borderless modes.
- **Local sound and live cue adding** – sound cues play straight from disk through the
  computer's own audio (no network or other software); **Add Sound Cue** (button, Ctrl+Shift+A or
  drag-and-drop) adds cues while rehearsing or during the show.
- **Text to Object (offline)** – type *"a box 1m x 2m with a door in the front and a house style
  triangular roof"*, *"curved wall 4m wide 3m tall with a 90 degree arc and arched doorway"*,
  *"pleated red velour curtain 6m wide"* or *"oak tree 3.5m tall"* and Stagecraft builds it from
  its own tools, keeps it in the Object Library with a picture, and puts it on the stage. More
  than 120 kinds of walls, curves, backdrops, plants, stairs, arches and furniture. Every object has an editable recipe; a **Build
  Keywords** guide lists every word it understands. No internet, no AI service.
- **Curved stairs, hinged flats and set dressing** – *"curved stairs curving right 3m tall with
  banisters on both sides"*: stairs that turn left or right, with step height, tread depth and
  railings (turned banisters, modern rail or stage pipe) on either or both sides. Hinged flats,
  book flats and two flats on a box meeting in the middle like doors open and close with one
  click, smoothly. Wallpapers (damask, floral, striped, brick veneer, wainscoting, plaster,
  peeling, scenic paint) and plants (potted plants, ivy, ferns, window boxes) dress flats, boxes
  and stairs.
- **Turn and mirror any piece** – curved stairs curve left or right exactly as set (Curve Left =
  anticlockwise as you climb, Curve Right = clockwise); mirror any piece left/right, front/back or
  upside down; turn pieces with a ring handle, Alt + drag, or Rotate left / right buttons.
- **Grand pianos and a full lighting library** – 5 ft and 9 ft grand pianos with lid states and
  bench; Follow Spots, Profiles, Spotlights (Fresnels and PCs with rotating, trimmable barn doors,
  PARs, pinspot), Floodlights (cyc, ground row, batten, single), Practicals and Effects; Theatrical
  Effects (silk flames, lasers, haze, fog) and Pyrotechnics (gerbs to confetti cannons) that fire on
  lighting cues, with safety zones.
- **Building plans** – a printable A3 PDF for each set piece: plan, front and side to scale,
  sizes, a cut list and suggested framing.
- **Handles, undo and redo** – move, turn and push-pull the selected piece in the 3D view;
  Ctrl+Z / Ctrl+Y for every change to the set.
- **Linked or separate sound and lighting** – one GO can play a sound and fade the lights (each
  with its own offset), or run them as two cues; **Link** / **Separate** with one click.
- **Space to stop and advance, or keep playing** – per sound: keep playing across later cues, or
  fade out on the next GO (one press stops and fires, or two presses); **Lighting Back**
  (Backspace / Shift+Left) steps the lights back without touching sound.
- **View › Time / Masthead and Show States** – hide the masthead, or show a panel with the lighting
  now and its history, the sounds playing and every cue's state; clocks for time of day, show time
  and the running cue.
- **Detachable Show Player** – pop the operator screen out into its own window for another
  monitor and dock it back without stopping the show; `--show-player` starts straight into it.
- **Venue connections** – Venue tab › Show Control & Connections: Local, External / Network,
  DMX (Art-Net / sACN in and out, USB DMX) or Custom, MIDI / MSC, custom UDP / TCP / serial
  endpoints, status lights and Test Connection.
- **User & Operator Manual** – inside the app (F1), as [docs/MANUAL.md](docs/MANUAL.md) and as a PDF.
- **Show network (no internet needed)** – a QLab-style OSC bridge (UDP and TCP on 53000,
  replies on 53001, plain text on 53535, View / Edit / Control passcodes, `/listen` updates);
  Art-Net and sACN input so a lighting desk or PC software (Eos, MagicQ, grandMA3 onPC, QLC+,
  Lightkey, Daslight) drives the 3D fixtures live; OSC out to QLab, Eos, MultiPlay, SCS or
  Companion; MIDI notes / CCs and MIDI Show Control; Override Controls.
- **Light and dark themes**, and a plain-language **PDF manual**
  ([docs/Stagecraft-3D-Manual.pdf](docs/Stagecraft-3D-Manual.pdf)).
- **DMX patch** – the Patch tab lists every fixture's channel, universe and address, flags
  overlapping addresses, patches new fixtures automatically, and exports or imports the patch
  as a CSV file for ETC Eos, ChamSys MagicQ, QLC+ or your paperwork.
- **Set pieces** – a library of furniture and scenery, plus a Custom Piece Builder (boxes, flats,
  columns, ramps, stairs, hinged doors and lids, with exact sizes, position, rotation and material).
  Every library piece has its own settings (a door flat's door width, height, position, hinge
  side and swing; shelves, drawers, treads, gates...), and doors, lids, gates and drawers open
  and shut with one click or the O key. Any flat can be switched between plain, door, double
  doors, window and archway while keeping its size.
- **Hinged flats** – join flats together with hinges, edge to edge: book flats, folding
  screens, a door flat hinged to a wall. Fold them from in line to folded shut (towards the
  audience or back); the group moves together and the hinges are drawn on the flats.
- **Start-up screen** – the app's donkey picture (or your own logo or poster) with your theatre
  company's name, set in File › Start-up screen.
- **Easy controls** – Director, 3/4 Overview, Ground Plan, SL / SR Wing and Free Orbit cameras;
  click or outliner selection, drag, nudge, rotate in 15° or 1° steps, snap to grid, and
  warnings for pieces off the stage, in the sightlines, on the curtain line or too tall.
- **Scenes and export** – save several scenes or act states, save/open a project file (`.stagecraft`, plain JSON) and
  export a PNG snapshot of the view.

## Download and install

Ready-made versions for every system are on the
[Releases page](https://github.com/Arrestis/StageCraft-3D/releases): nothing to compile.

| System | Versions |
| --- | --- |
| **Windows 10 / 11** | 64-bit (`x64`), 32-bit (`x86`) and ARM (`arm64`), each as an `.msi` installer, a portable `.zip` and a plain `.exe` |
| **Windows 7, 8, 8.1** | 64-bit and 32-bit (`windows7-x64`, `windows7-x86`): `.msi`, portable `.zip`, `.exe` |
| **macOS 10.15.7 Catalina or later** | One universal app for Apple Silicon and Intel Macs: `.dmg` and `.zip` |
| **Linux, PC and ARM** | For `x86_64` and `aarch64` (Raspberry Pi 4/5): AppImage and `.tar.gz` (any distribution), `.deb` (Debian, Ubuntu, Mint, Raspberry Pi OS), `.rpm` (Fedora, openSUSE, RHEL) and `.pkg.tar.zst` (Arch, Manjaro) |

Each release lists exactly which file to pick and how to install it. The files aren't
code-signed: Windows may say *More info › Run anyway*, and on a Mac right-click › **Open** the
first time.

### Making a new release

**Pushing with GitHub Desktop publishes the release.** `packaging\build-all.ps1` builds every
Windows and Linux file on a Windows PC and puts them in `releases/v<version>/`; commit and push
that folder and GitHub creates the release from those ready-made files, then builds and adds the
Mac version (a Mac app can only be built on a Mac). Step by step: [RELEASING.md](RELEASING.md).

The build needs Rust stable (targets `x86_64-pc-windows-msvc`, `i686-pc-windows-msvc`,
`aarch64-pc-windows-gnullvm`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`), Rust
nightly with `rust-src` (Windows 7 builds) and the WiX Toolset v5. Zig, llvm-mingw and the
AppImage runtime are downloaded automatically into `.tools\`.
## Building, testing and releasing

You need [Rust](https://www.rust-lang.org/tools/install). Then, in this folder:

```
cargo run --release                         # run the app
cargo test --workspace                      # every test, including the show-control state machine
scripts/check.sh   (or scripts\check.ps1)   # tests + release build + PDF manual, offline
scripts/bump-version.sh minor               # one version everywhere + a new CHANGELOG section
cargo run -p stagecraft-manual --release    # rebuild docs/Stagecraft-3D-Manual.pdf
```

`--screenshot picture.png` opens the window, draws about 120 frames, saves a picture and exits.
How the show-control engine is put together: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
Releasing (local builds, tags, GitHub Actions and `gh` commands): [RELEASING.md](RELEASING.md).
## Made with

Rust, [eframe / egui](https://github.com/emilk/egui) for the window and controls, and a small
built-in 3D renderer.

## License

Copyright © 2026 Doug Rumble.

Stagecraft 3D is free and open-source software: you can use it, share it and change it under
the terms of the [GNU General Public License, version 3](LICENSE) (`GPL-3.0-only`), as
published by the Free Software Foundation. It comes with no warranty. The app shows the same
notice, and the full licence, in File › About Stagecraft 3D.

The app icon is the project's own artwork. The folders in `vendor/` are two libraries (eframe,
MIT/Apache-2.0; rfd, MIT) with a small Windows 7 fix, described in each folder.
