# Changelog

## v0.16.0 – 2026-12-18

Grand pianos, a reorganised lighting library with barn doors, theatrical effects and
pyrotechnics, and a right-click menu for set pieces.

- **Grand pianos**: a Baby grand (5 ft, 1.52 m) and a Concert grand (9 ft, 2.74 m) in the Pieces
  library and in Text to Object ("baby grand", "concert grand", "grand piano"), gloss black, with
  a music desk, pedals and a matching bench, and a lid that is Closed, at Half stick or on the Full
  stick (buttons in the Inspector; "with the lid at half stick", "no bench").
- **Lighting library** in seven groups in the Lights tab: Follow Spots, Profiles (19°, 26°, 36°,
  50° and zooms), Spotlights (650W / 150W LED, 1.2kW / 250W LED and 2kW / 400W LED Fresnels and PCs;
  PAR 16, 38, 56, 64 and a Pinspot), Floodlights (4-cell Cycloramas, Ground Rows and Batten Floods
  and single Floods in 500W / 100W, 1kW / 200W and 2kW / 400W LED), and Practicals and Effects
  (practical lamps patched into the plot, neon, strobe, UV, mirror ball, LED wash, movers). Each
  model has its own housing, beam and lamp; four-cell floods have per-cell level and colour.
- **Barn doors** on every Fresnel and PC: attach or remove them, turn all four together through
  360°, and hinge each door (top, bottom, left, right) in and out. The doors are drawn on the
  lantern and the beam and the light on stage are cut to them. Open all, Reset and Shutter to a
  slot. Lighting cues remember barn doors and glide between them.
- **Theatrical Effects**: Silk Flames, Laser (Red, Green, Blue or RGB mixing), Haze and Fog.
- **Pyrotechnics**: Gerb, Mine, Comet, Airburst, Flash Pot, Smoke Puff, Coloured Cookies, Flame
  Projector, Fireball, Line Rocket, Maroon (Micro to Giant), Squib (with or without blood pack)
  and Microdet, plus non-pyro Cold Spark, CO2 Jet and Confetti Cannon (paper or metallic), each
  with the colours listed, a height and a duration. They play in the 3D view whenever their level
  is up – fire them from lighting cues and GO – with ▶ Preview in the Inspector, and optional
  dashed safety zones.
- **Right-click a set piece** (in the 3D view or the outliner) to mirror it, turn it, or open and
  close it.
- Build Keywords lists the pianos and the whole lighting, effects and pyro library; new manual
  chapter.

## v0.15.0 – 2026-12-16

Stairs that turn the way you say, mirroring for everything, and turning pieces with the mouse.

- **Curve Left and Curve Right, everywhere**: every turning stair stores its curve direction and
  the generator follows it. Curve Left bends to your left as you climb (anticlockwise from above,
  inner radius on your left); Curve Right bends to your right (clockwise, inner radius on your
  right). This now also works for L-shaped, switchback, winder and helical stairs and the spiral
  ramp, which used to turn only one way. Switching keeps the step height, step length, width,
  sweep and railings. A clear Curve direction control in the recipe, in the Text to Object window
  and the Inspector.
- **Mirror anything**: Mirror left / right (X), Mirror front / back (Z) and Flip upside down (Y)
  for any piece in the Inspector's new Turn & mirror section, plus a one-click ⇋ in the 3D view.
  Pieces made from words are rebuilt as true mirror images (hinges change sides, spiral rails
  climb the other way); stairs on their own just turn the other way with their railings swapped.
  Other pieces are drawn mirrored with their faces turned and shading worked out again, so
  nothing is inside out, and upside down stays on the floor. Saved with the scene, the project
  and library pieces, and covered by undo. ⇋ Mirror in the Text to Object recipe too.
- **Turn pieces left or right with the mouse**: a yellow ring round the selected piece's foot –
  drag anywhere on it – or hold Alt and drag the piece left or right. A label shows the angle and
  how far it has turned left or right; Shift snaps to the step.
- **Rotate left (CCW) / Rotate right (CW)** buttons in the Inspector, with a step of 1°, 5°, 15°,
  45°, 90° or any number, and ⟲ / ⟳ quick buttons at the top right of the 3D view.
- **New words**: curve left, curve right, turn left, turn right, curving to the left, left curved
  stairs; mirrored, mirror left, mirror right, flipped, mirror image, mirrored front to back,
  upside down. In the Build Keywords guide and the manual's new chapter, Turning and mirroring any
  piece.

## v0.14.0 – 2026-12-15

Curved stairs that turn either way, hinged flats that open and close, set dressing, and building
plans.

- **Curved stairs turning left or right**: "curved stairs curving left", "right-hand stairs",
  "anticlockwise". The recipe has the turn, the sweep (30° to 360°; past 300° the treads stand on
  posts), the inner radius, the step height (riser), the step length (tread depth) and the number
  of steps. With "keep the step height" ticked, more steps make the stairs taller instead of
  steeper. Say "step height 18cm" or "tread depth 28cm" in the words.
- **Banisters and railings** on the left, the right or both sides (as you climb), in three styles:
  traditional turned balusters with newel posts, a modern timber rail on iron balusters, or steel
  stage pipe. Railing height, baluster spacing and newel posts can be changed. Straight, curved
  and spiral stairs all have them.
- **Hinged flats**: a flat hinged on its left or right edge, a book flat that folds down the
  middle, and bi-parting flats that meet in the middle. Open angle from 0° to 180°, swinging
  outward or inward.
- **Two flats on a box, meeting in the middle**: "box 3m x 2m with 2 hinged flats in the front
  meeting in the middle that open outward". They hang on the box's corners and meet exactly in
  the middle. Share the width 50/50 or unevenly, open both together or each on its own, on any
  side of a box. Double doors in walls have the same settings.
- **Open / Close with one click**: a button at the top right of the 3D view (and in the
  Inspector, or press O) swings doors and flats open or shut smoothly. Each leaf has its own
  button and angle. Changing scene swings them to that scene's angles.
- **Set dressing**: eight wallpapers and wall treatments (Victorian damask, floral vintage,
  striped parlour, brick veneer, wood wainscoting, plaster, peeling aged wallpaper, solid scenic
  paint) with main and accent colours, pattern size, and inside / outside / both sides. Wallpaper
  on a hinged flat swings with it. Plants: potted plants either side of the way in, ferns along
  the foot, ivy draped along the top and climbing one end (on hinged flats it swings with them),
  and window boxes under windows.
- **New words**: curving left/right, step height, riser height, step length, tread depth,
  banister(s), railing, handrail, balustrade, pipe rail, hinged flat, opening flat, bi-parting
  flats, double flat doors, French flats, two flats meeting in the middle, outward/inward
  opening, wallpaper (damask, floral, striped, brick veneer, peeling, scenic paint), inside,
  outside, with plants, potted plants, climbing ivy, hanging vines, window box, ferns, dressed.
  Build Keywords has a new group for them and three new ready-to-run examples.
- **Building plans**: File › Export building plans for set pieces (and Building plan… in the
  Inspector) saves a printable A3 PDF: a plan, a front and a side drawn to a standard scale, the
  overall sizes, a 3D view, a parts / cut list, and suggested timber framing and ply sheets for
  flats and decks. Identical pieces share one sheet.
- **Ground Plan view** now looks like a drawn plan on paper, without beam cones.
- New chapter in the manual: Curved stairs, hinged flats and set dressing.

## v0.13.0 – 2026-12-11

A timeline, pianos and props, theatre lighting conventions, and building by plain description.

- **Timeline**: lights, sound, cloths, effects and set pieces as bars along a clock. Drag a bar to
  change when it starts, drag its end to change how long it takes, and play, pause or reset it.
  Any set piece can now move, turn and open on a cue, and lighting cues remember where moving
  lights and follow spots point.
- **Pianos of every sort**: spinet, console, studio, full upright, six grands from 1.4 m to 3.7 m,
  a period square grand, stage keyboards, a digital piano and a toy piano, with lids and
  fallboards that open and a choice of finishes.
- **Chandeliers and wall sconces** that hang up or go on the nearest wall, and are patched into
  the lighting plot with a channel, a dimmer and a gel.
- **Type a gel**: L201, Rosco 80 or congo. Colour wheels on moving heads. Groundrow position.
- **Say what you want done**: the description box builds whole units ("a box 2m x 1.5m x 2m with
  a front door, a porch with columns, hinged side flats and caster wheels") and takes orders
  ("swap the left wall for an archway", "open the door on Lx 27.5", "fly out the gauze"). It says
  what it assumed, and only asks when it has to.
- **Swap any wall** for a solid flat, hinged flats, a door, a window, an archway or nothing. **A
  roof on anything.** Colours, patterns (brick, boards, tiles, wallpaper...) and shine per side.
- **Furniture and props**: cabinets, tables, seats, rugs, pictures, clocks,
  lamps, telephones, luggage, tableware, books and stage weapons. Drawers, lids and doors move;
  lamps, bells and telephones can be switched by a cue.
- **Lighting plot conventions**: FOH1... and LX1... out from the proscenium, lanterns numbered from
  the furthest FOH on PS. PCs, follow spots (five positions, iris from Head to Group, tracking),
  hard and soft edges, prism and effects, 30 more Lee and Rosco gels, window, arch, door and cross
  gobos. Lighting ladders and floor stands.
- **Cloths tab**: FOH curtain, stage cloths, scrims, gauzes, legs, borders, portals, tormentors.
- **Audio & FX tab**: hazers, foggers with bursts, speakers, stacks and line arrays, microphones.
- **Sub-cues** like 27.1 or 27a, sorting, and numbering by scene.
- **House on Wheels**: one set piece with a porch, columns, doors, hinged walls, sliding windows,
  drawers and working lamps. Swap between nine roofs (with suggestions), roll it on wheels with
  brakes, keep it inside a floor area, and have cues roll it, turn it and open its doors.
  Built-in lamps can follow a light in the lighting plot.
- **Build Custom Piece has a picture catalogue**: type a plain name ("spiral staircase", "chimney")
  or pick a heading, and click a picture to add it. Each part keeps its own sizes, colours and
  place, so a saved piece can be opened and changed again.
- **About 150 new named pieces of architecture**: stairs, ladders and bridges; arches, columns and
  ruins; walls and fences; doors and windows; roofs, towers and buildings; fireplaces, fountains
  and trim. Text to Object and Build Keywords know them too.

## v0.12.0 – 2026-12-10

Text to Object learns the whole stage: curved scenery, backdrops and curtains, trees and
plants, stairs, arches and furniture. Still offline, and still built by Stagecraft itself.

- **More than 120 kinds of scenery from plain English**, with several words for most: flats,
  facades and box sets; curved and serpentine walls, bays, apses, revolves, rings, domes, vaults
  and rotundas; backdrops, cycloramas, scrims, star drops, curtains, legs, borders, valances and
  swags; trees (oak, pine, willow, birch, palm, dead), hedges, topiary, flowers, grass, ivy and
  rocks; platforms, steeldeck, balconies and wagons; straight, curved and spiral stairs;
  proscenium, gothic and elliptical arches, columns and truss; tables, chairs, sofas, beds,
  bookshelves, bars, barrels and chests.
- **Curves**: give an arc in degrees, a radius or a chord. Doors, windows and arches follow the
  bend, and a round tower can have a door in it. Things can stand in the hollow of a curve
  without an overlap warning.
- **Backdrops and curtains**: painted skies, hills, forests and cities; lit stars; see-through
  scrim and gauze; pleats. Backdrops go across the back of the stage, and borders hang overhead.
- **Trees and plants** grow from one size, and the same words always grow the same tree.
- **Openings and trim**: rose windows, shutters, deep reveals, wainscoting and cornices. Stairs
  over 75 cm high get handrails by themselves.
- **Stage directions**: upstage, downstage, stage left and right, and DSL, USR and so on say
  where it goes.
- **Recipe**: sliders for how far round, radius, how leafy, how full the folds are, how
  see-through it is and its height off the stage, with a choice of kinds.
- **Object Library**: every object is tagged (Architecture, Curved Pieces, Backdrops & Soft
  Goods, Foliage & Nature, Platforms & Stairs, Furniture); click a tag to show only that sort.
- **Build Keywords** has ten groups, every word can be clicked, and the manual has the same
  tables.
- New tests check every word, sizes in metric and imperial, angles and radii, curved walls and
  arches, cloths, trees, the library and placing on the stage. Objects and projects from earlier
  versions open as before.

## v0.11.0 – 2026-12-10

Text to Object: describe it in plain English and Stagecraft builds it. Plus undo / redo and handles.

- **Text to Object (offline)**: type what you want in the Pieces tab – *"create a box 1m x 2m
  with a door in the front and a house style triangular roof"* – and press Enter. Stagecraft
  builds it from its own modelling tools, keeps it in the **Object Library** (Generated /
  Custom Scenic, with a picture) and puts one on the stage in the current scene, in a clear
  spot or where you last clicked. Nothing is sent anywhere.
- Understands boxes, walls, flats, platforms, stairs, ramps, arches, columns, tables, crates,
  frames, houses, rooms (box sets) and towers; sizes in m, cm, mm, feet and inches; doors,
  double doors, doorways, archways, windows, holes, curtains and open sides on any face;
  triangular, hip, pyramid, cone, flat and sloped roofs; bevels; materials and colours; and
  objects of several parts. Words it doesn't know are listed, never guessed at.
- **Recipe**: a live picture, the build steps in plain words, and every size, opening, roof and
  finish to change before building or after – in the window, or in the inspector for one
  already on stage. Objects can be renamed, changed, duplicated and reused in any scene, venue
  or (on this computer) project.
- **Build Keywords**: every word it understands, in the app, with one-click words and examples;
  the same tables are in the manual.
- **Undo and redo** (Ctrl+Z / Ctrl+Y, and buttons): pieces, scenes, rigging, lights, the venue
  and the library. Cues are never touched, and it is off in Show Mode.
- **Handles** round the selected piece: arrows to move it, squares to push and pull its sides
  and top (doors keep their size), a ring to turn it. **Snap to surface** stands a piece on the
  floor or on whatever is under it.
- The piece builder gained gable, hip and bevelled blocks.
- Manual: new Text to Object and Build Keywords chapters; tables in the app and PDF; icons no
  longer print as question marks in the PDF.
- The generator is its own tested crate (`crates/objectgen`, no screen code). New tests cover
  reading descriptions, sizes, door cut-outs, roof geometry, every keyword, the library, scene
  placement, undo, and the app driven by a pretend mouse and keyboard.
- Projects from earlier versions open as before.

## v0.10.0 – 2026-12-09

Linked sound + lighting cues, Spacebar stop-and-advance, Lighting Back, Show States, macOS 10.15.

- **Link or separate sound and lighting**: a new *Sound + Lights* cue plays a local sound and
  fades the lights to a look with one GO, each after its own offset, with its own light fade
  time. **🔗 Link** (masthead or Cue Inspector) folds a sound cue and the lighting cue next to
  it into one linked cue; **✂ Separate** splits a linked cue back into a sound cue and a lighting
  cue with their own GO. *Add cue* and the quick Add Sound Cue window can make linked cues
  straight away. LINKED / SEPARATE badges in the cue list.
- **Spacebar: stop audio and advance, or keep playing**: each sound has *Keep audio playing
  across next cues* (default, for beds and underscore) or *Stop audio on Space / next cue* with
  its own fade-out time (0 = stop at once). Show settings › *Spacebar* picks one press (the
  sound fades and the next cue fires) or two presses (the first only stops the sound, the next
  fires the standby cue). KEEP PLAYING / STOP ON GO badges in the list and Show States.
  Keep-playing sounds carry on until a Stop / Fade cue, Panic or Hard Stop.
- **Lighting Back**: Backspace or Shift+Left (choose in Show settings), a masthead and sidebar
  button, and OSC `/lightingBack` step the lights back to the previous state with a crossfade
  (or snap). Sound is never stopped. The history keeps every lighting change by cues.
- **View › Time / Masthead** and **View › Show States**: hide the masthead (a slim bar keeps GO,
  Lighting Back and the standby cue) or show a Show States panel with the lighting now, earlier
  lighting states (click one to go back to it), the sounds playing and whether each keeps
  playing or stops on the next GO, the stage scene, and every cue's state and flags. Both
  choices are remembered.
- **Masthead clocks**: time of day, show time since the first GO and the running cue's
  countdown next to GO.
- **macOS 10.15.7 Catalina and later**: the Mac app no longer says it needs macOS 11.0
  (`LSMinimumSystemVersion` 10.15, `MACOSX_DEPLOYMENT_TARGET=10.15` in the build, CI and cargo
  config, and an `otool` check in `build-macos.sh`).
- **Previous builds kept and rebuildable**: `docs/BUILDS.md` lists where every earlier version
  lives; `scripts/previous-builds.ps1` / `.sh` list, inspect or rebuild any tag in its own
  folder; `stage-release.ps1` refuses to overwrite an existing `releases/v…` folder.
- Genesian Theatre (Rozelle) venue notes now describe its speaker patch.
- New tests: linking / separating, Spacebar one-press and two-press modes, linked cues ending
  only when sound and lights are both done, lighting history, the clock (76 tests in all).

## v0.9.0 – live sound cues, detachable Show Player, venue connections

- **Add Sound Cue on the fly**: a masthead button, Ctrl / Cmd + Shift + A, or dropping sound
  files on any Stagecraft window makes local audio cues (WAV, MP3, OGG, FLAC, AIFF) after the
  selected cue – numbered in between (3 → 3.1) – or as cart pads, even while the show runs,
  with a quick set-up window (number, name, waits, continue mode, second trigger, volume,
  fades, output, loop, notes, Audition). In Show Mode it needs the new **Live Add Sound
  (rehearsal)** switch; nothing existing can be changed there.
- **Detachable Show Player**: pop the four-zone Show Player out into its own window (with its
  own stage view) for a separate monitor, and dock it back – the show never stops. Closing the
  main window while cues run or while the player is out asks first and can keep the show going.
  `--show-player` starts straight into the Show Player.
- **Venue tab › Show Control & Connections**: a per-venue connection mode – Local (no network
  at all), External / Network (OSC bridge on 53000 / 53001 / 53535 and network cues), DMX
  (Art-Net / sACN in and out) or Custom – plus MIDI / MSC, status lights and **Test Connection**.
  The Show Player sidebar shows the matching connection badge.
- **DMX out**: lighting cues and the grand master drive real fixtures over Art-Net, sACN or an
  Enttec DMX USB Pro–compatible interface, using the Patch tab's addresses (levels, colour,
  moving-head pan / tilt).
- **Custom endpoints and Custom cues**: raw messages (with \r \n \xNN escapes) to relay boards,
  Arduino bridges, projectors or other software over UDP, TCP or a serial port.
- **Elapsed and remaining times** for playing cues in the cue list and Active Cues.
- **Built-in User & Operator Manual** (F1): the full manual inside the app, with chapters and
  search. The manual is rewritten and expanded (sound cues, live adding, windows, connections,
  safety, maintainers' release guide) and now also published as `docs/MANUAL.md`.
- More tests: local sound sequencing through the mixer, cues added mid-show, DMX out
  round trips, custom endpoints, shared window state and the manual's coverage.

## v0.8.0 – QLab-style show control, Live Stage window, light theme and manual

- **A separate show-control engine** (`crates/showcontrol`): workspaces with several cue
  lists (each with its own playhead) and cue carts, cues with unique cue numbers, targets,
  pre-wait, duration, post-wait, continue mode, armed / skip if disarmed, second-trigger
  policy and notes, and group cues (timeline, playlist with crossfade / loop / shuffle, start
  first and enter, start first, start random). A deterministic state machine (idle, loaded,
  pre-wait, running, paused, tailing out, panicked, completed, with broken / warning /
  disarmed / overridden flags) runs it; broken and disarmed cues keep the chain's timing.
- **Transport**: GO with double-GO protection, Preview, Audition (sound to the monitor
  output, stage untouched), Pause / Resume, Panic (fade over the panic time; twice = stop now),
  Hard stop, Reset and Load to time. New cue types: Start, Goto, Arm, Wait and Memo.
- **Four-zone operator screen** (Show workspace): masthead with GO, standby cue and notes,
  search and load-to-time; cue list table with status discs and continue modes, or the cue
  cart grid; Cue Inspector with Basics, Triggers and type tabs; sidebar with Reset, Pause All,
  Resume All, Panic, sound and lighting masters, Override Controls, warnings, and the Active
  Cues progress list.
- **Edit Mode / Show Mode**: Show Mode locks cue, setting and set editing during a
  performance; GO, stop, panic and outside control keep working.
- **Live Stage window**: a second window for a projector or second screen, with its own camera,
  fullscreen (F11) and borderless (B) modes and optional cue information (I).
- **OSC bridge** like QLab's: UDP and TCP (SLIP) on port 53000, replies on 53001 (or
  `/udpReplyPort`), plain-text commands on 53535, View / Edit / Control passcodes, `/listen`
  updates, `/cueLists` and `/runningCues` queries, and Override Controls for OSC, MIDI, MSC,
  DMX and sound.
- **Light and dark themes** (sun / moon button), remembered on this computer.
- **PDF manual** in plain language (`docs/Stagecraft-3D-Manual.pdf`, also in each release).
- **Versioned builds**: `scripts/bump-version` keeps every version number in step and starts
  the changelog; `scripts/check` runs every test, a release build and the manual offline; a new
  `release.yml` workflow builds and publishes a release when a `v*` tag is pushed.
- Projects from 0.7 open with their cue list converted.

## v0.7.0 – show control: cue stack, sound and network

- **Workspaces**: *Set*, *Rig* and *Show* buttons switch between set design, lighting & rigging,
  and show & cue control, so the 3D view stays uncluttered.
- **Cue stack drawer** (Show workspace): a QLab-style cue list with cue number, name, type,
  pre-wait, fade / move time, post-wait and *Then* (wait for GO, auto-continue after the
  post-wait, or auto-follow when the cue ends). Big **GO** button and the **Space** bar, **P**
  to pause / resume, **Esc** panic (every sound fades out in a second, every cue stops) and
  *Reset stage*. Click a cue to stand by on it; running cues show their progress.
- **Cue types**: Audio (WAV, MP3, OGG, FLAC; volume, pan, Stereo FOH or Stage Monitor output,
  start / end trim, loop, fade in / out with linear, S or exponential curves; the sound can be
  kept inside the project file), Fade (volume and playback speed / pitch of one sound or all,
  optionally stopping it), Stage (change to a saved scene layout and / or glide fly bars,
  curtains, revolve, pit lift, stage lift and winches), Lighting (crossfade to a recorded look),
  Group (fire several cues together), Stop, and Network (OSC to QLab, ETC Eos, MultiPlay, SCS,
  Companion, with ready-made messages).
- **Cue cart**: a grid of coloured pads for spot effects, fired with a click (click again to stop).
- **MIDI**: any cue can be fired by a MIDI note or controller (with *Learn*), and MIDI Show
  Control GO / STOP / RESUME / ALL_OFF / RESET is understood (GO with a cue number fires that cue).
- **Network I/O tab**: this computer's addresses; Art-Net and sACN (E1.31) input that drives the
  3D fixtures' intensity, colour and moving-head pan / tilt live from ETC Eos / Nomad, MagicQ,
  grandMA3 onPC, QLC+, Lightkey or Daslight (on this computer or the theatre network), with a
  universe monitor; an OSC listener (`/stagecraft/go`, `/cue/{n}/go`, `/scene/{n}`,
  `/fly/{bar}/height`, `/revolve`, `/light/{channel}/level`, `/ping`...); a message monitor;
  *Test ping*, *Test cue* and test tones for each sound output.
- Sound plays through each system's own audio service (Windows multimedia, PulseAudio / PipeWire
  on Linux, the Mac's audio queue) and MIDI through each system's own MIDI service, so the app
  stays a single program that works offline.
- The sample production comes with a short cue list.

## v0.6.0 – expandable venues, rigging and fixtures

- **Add new theatre**: a four-step wizard (name and starting point, stage, flying and machinery,
  auditorium). Start from any preset or the Custom Stage, type the measurements in, or paste a
  technical specification and press *Read measurements*: the app finds opening width / height,
  stage depth, wings, apron, grid height, fly lines, seats, rake, pit and revolve sizes (metres,
  millimetres or feet). *Look up online* opens a web search for the venue's specs in your
  browser; nothing else needs the internet.
- **My venues**: theatres you add or save are kept on this computer (in the Stagecraft 3D
  settings folder) and listed in the Venue tab. *Save this venue* keeps either its dimensions
  or the whole rig (fly lines, lights, your rigging and the patch). Venues import and export as
  `.venue.json` files to share with other venues or companies.
- **Add rigging** (Lights tab): FOH bars, LX bars, truss spans, side booms, floor stands, truss
  towers, motorised winches and masking legs and borders. Drag them in the view (Shift-drag to
  trim), nudge with the arrow keys and Page Up / Down, turn with Q / E or the Inspector, set
  their length, height, drop and colour, duplicate (with their fixtures) or delete them.
  A winch can carry a bar or truss: run it up and down to fly the truss in and out.
- **Fixture library**: profile / ellipsoidal, Fresnel, PAR, cyc flood, LED wash, moving head
  spot, moving head beam, haze machine and PA speaker. Add one to any bar, boom, truss, tower,
  fly bar, the floor or FOH, or re-hang it later. Each has a DMX channel, universe and address
  (with its channel footprint), a gel from the Lee range, a gobo for profiles and movers
  (leaf breakup, window, stars, ripple, blinds, dots – projected in the preview), and focus notes.
  A running hazer makes beams show up more strongly in Cue Lighting.
- **Patch tab**: every fixture's channel, universe and address in one list, with clashes flagged,
  *Patch new fixtures*, *Re-patch everything*, and CSV export / import (Channel, Universe,
  Address, Footprint, Type, Label, Position, Gel, Gobo, ...) for ETC Eos, ChamSys MagicQ, QLC+
  or paperwork. Patch details stay the same in every scene; levels and colours stay per scene.
- Projects now save as `.stagecraft` files (the same JSON inside; `.json` files still open).

## v0.5.0 – adjustable pieces, hinged flats, start-up screen

- Every library piece now has its own settings in the Inspector instead of one overall stretch:
  a door flat sets flat width / height / thickness, door width, height and position, single or
  double doors, hinge side, swing direction, architrave and how far the door is open (0–110°).
- Window flats (casements that open), sofas and chairs (seat cushions, arms), tables (round,
  shelf), desks (drawers, top drawer pulls out), beds, bookshelves (shelves, cupboard doors),
  piano lid, stairs, risers, trap-door rostrums, arches, columns, trees, fences with a gate and
  rehearsal figures all have their own settings.
- New pieces: Wardrobe, Chest / trunk, Double doors flat, Garden gate in fence.
- One-click **Open / Shut** button (or the O key) for anything with doors, lids, gates or drawers.
- Build Custom Piece: new Door leaf and Lid / trapdoor blocks, and any block can be hinged.
- "Stretch overall" is still there for squashing or stretching a whole piece.
- **Hinged flats**: hinge a new flat to either edge of a flat or wall, or hinge two existing
  flats together, from the new *Hinges – join flats* section of the Inspector. A hinged flat
  folds about the hinge line from in line (0°) to folded shut (180°), towards the audience or
  back, with the Fold slider, quick buttons or Q / E. Dragging any flat moves the whole group.
  The hinges are drawn on the flats and are saved with the project.
- **Flat type**: switch any flat between plain, door, double doors, window and archway; its
  width, height and thickness stay the same.
- **Start-up screen**: the app's donkey picture large, or your own logo or poster (PNG or JPG),
  with your theatre company's name, "Stagecraft 3D" and "by Doug Rumble". Set the company name,
  picture and how long it shows in File › Start-up screen (kept on this computer).
- **About and licence**: File › About shows the version, author, copyright and the full GNU
  GPL v3 licence. The source files, Windows program details and Mac app now carry the
  copyright notice too.

## v0.4.1 – venues from their own documents

- **TAS Hoskins Centre** rebuilt from its technical specifications: 12 m x 7.65 m proscenium on a
  12.2 m x 7.35 m stage, four lighting trusses (two motorised), movable masking tabs, a 7.5 m x
  2.5 m pit, 230 seats with East and West side galleries, and its FOH gallery, perches and booms.
- **Capitol Theatre Tamworth** now hangs its real 17-line hanging plot: gold house curtain, false
  proscenium, legs and borders at 4.7 m x 10 m, four LX bars, two sets of black tabs and the white
  cyc; 402 seats with the centre cross aisle; FOH bridge, perches and box booms on the side walls.
- **Genesian Theatre**: Rozelle gets its teal-and-gold room, light timber proscenium and steep
  seating with carpeted aisle stairs both sides; the old Kent Street church gets oak panelling,
  a timber roof, red velvet seats and its rear gallery.
- **Lazenby Hall** gets its timber hall look, side gallery and screens beside the stage; the
  benchmark house gets red and gilt with a balcony.
- New Venue settings: room look, side galleries, rear gallery, aisle stairs on both sides, cross
  aisle and screens. The Director view now sits far enough back to see the whole opening.

## v0.4.0 – new home: StageCraft-3D

- New app icon (the project's donkey-head artwork) on every system.
- Windows: 64-bit, 32-bit and **ARM64** for Windows 10/11, plus **Windows 7, 8 and 8.1** (64- and
  32-bit, drawing with OpenGL) – each as installer, portable zip and plain exe. The C runtime is
  built in, so no Visual C++ redistributable is needed.
- Linux: PC (x86_64) and **ARM (aarch64)** builds, each as AppImage, tar.gz, .deb, .rpm and a new
  **Arch Linux** package.
- macOS: universal app (.dmg, .zip) built by GitHub for every release.
- Licensed under the GNU GPL v3.
- `STAGECRAFT_OPENGL=1` forces the OpenGL renderer for older graphics drivers.

## v0.3.1

- Complete release: Windows (64- and 32-bit installer, portable zip and .exe), Linux (AppImage,
  .tar.gz, .deb, .rpm) and macOS (.dmg, .zip) for the same version.
- Linux versions are now built ready-to-run on Windows; only the Mac version is built by GitHub.
- New "Add files to latest release" shortcut, a step-by-step release guide (RELEASING.md),
  bug-report and feature-request forms, and an automatic build check.
- Stray copies of git's own system files (committed by mistake in "updated files") are now
  ignored, so they can't be committed again.

## v0.3.0 – first public release

### Venues
- Stage presets for Armidale Playhouse, TAS Hoskins Centre, Lazenby Hall (UNE), Capitol Theatre
  Tamworth, Genesian Theatre (Rozelle and its former Kent Street church), a large proscenium
  house, a flexible black box and a Custom Stage – all with editable dimensions.
- Armidale Playhouse rebuilt from the venue's as-built floor plan and photos: 8.3 m x 3.75 m open
  end stage on a 450 mm riser, 3.2 m ceiling sloping to 2.3 m on stage left, sound lock and green
  room behind, about 120 raked seats with a house-right aisle, control box and the real lighting
  positions. The app opens on this venue.
- Capitol Theatre Tamworth follows its published technical specification.

### Stage and set
- 3D stage with proscenium or open end stage, wings, crossover, cyclorama, steps, raked seating.
- Fly bars, curtains, legs, borders and drops with height readouts; revolve, pit lift, stage lift.
- Lighting rig with aimable lights, beam cones, colour and intensity; Work Light / Cue Lighting.
- Furniture and scenery library plus a Custom Piece Builder.
- Warnings for pieces off the stage, outside sightlines, on curtain lines or too tall for the ceiling.
- Scenes, project save/open (JSON) and PNG snapshots.

### Downloads
- Windows 64-bit and 32-bit: installer (.msi), portable zip and standalone .exe.
- Linux x86_64: AppImage, portable .tar.gz, .deb and .rpm.
- macOS universal (Apple Silicon and Intel): .dmg and .zip, built by GitHub for each release.
