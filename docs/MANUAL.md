<!-- Made by tools/manual from docs/manual/manual.txt – edit that file, then run: cargo run -p stagecraft-manual --release -->

# Stagecraft 3D – User & Operator Manual

Version 0.9.0 · by Doug Rumble · also as a [PDF](Stagecraft-3D-Manual.pdf) and inside the app (F1).


## Welcome

Stagecraft 3D helps you plan a show and then run it. You pick a real theatre, put furniture and scenery on the stage, fly bars in and out, light the scene, and then run the whole show from a cue list – sound, lighting, scene changes and messages to other equipment – with one GO button.

Everything happens on your own computer. Sound files play straight from your disk through the computer's own sound output: no internet, no network and no other sound software are needed. You can use Stagecraft backstage, in a hall with no Wi-Fi, or on a laptop on the stage manager's desk.

This is the User & Operator Manual for version 0.9.0. It is written for directors, stage managers, operators and technicians. You don't need to know anything about computers, 3D design or show-control software. The same manual is built into the program: press F1, or File › User & Operator Manual.


### What you can do

- Choose one of the built-in theatres, or add your own.
- Build the set from ready-made furniture and scenery, or make your own pieces.
- Hang lights, aim them, colour them and patch them to a lighting desk.
- Save different scenes, such as Act 1 Scene 1 and Act 1 Scene 2.
- Run the show from cue lists and cue carts, with sound cues that play straight from your computer.
- Add sound cues on the fly, even while you rehearse or while the show runs.
- Pop the Show Player out into its own window, and show the live stage on a projector or second screen.
- Connect to lighting desks, QLab, Companion, MIDI equipment and relay boxes – or run fully on your own.


### Getting started

Download Stagecraft 3D from the project's GitHub page and pick the file for your computer: the .msi installer for Windows, the .dmg for a Mac, or the AppImage or package for Linux. Open it like any other program. The start-up screen shows for a few seconds; press any key to skip it.

> Tip: the app opens with a sample production, The Lamplighter's Daughter, so you can try everything straight away. File › New project starts an empty one.

To open Stagecraft straight into the Show Player – for example on the operator's computer – start it with --show-player (on Windows, add --show-player to the end of the shortcut's Target).


## The screen at a glance

![The set design screen: pieces on the left, the 3D stage in the middle, the inspector on the right](manual/images/after.png)

The top bar has the File menu, the production name and the camera views. Under it are three workspace buttons:

- Set – venue, furniture, scenery and scenes.
- Rig – lights, rigging and the DMX patch.
- Show – the Show Player, for running the show.

The sun or moon button next to them switches between the dark and light themes. The light theme is easier to read in a bright rehearsal room. Stagecraft remembers your choice.


### Moving around the 3D view

- Drag with the left mouse button to turn around the stage.
- Drag with the right mouse button to slide the view.
- Scroll the mouse wheel to zoom.
- The view buttons jump to the Director (audience) view, a 3/4 overview, the ground plan from above, or the view from either wing.


### The built-in manual

![The built-in manual: chapters on the left, search at the top](manual/images/help.png)

Press F1 (or the Manual button in the Show Player) to open this manual inside Stagecraft. Pick a chapter on the left or type in the search box; matching chapters show how many times your words appear.


## Choosing a theatre

Open the Venue tab on the left. Click a theatre in the list to move your set into it. Stagecraft keeps your furniture and rebuilds the fly bars, curtains and lights for that theatre.

![Add new theatre: type in the measurements, or paste a technical specification](manual/images/wizard1.png)


### Adding your own theatre

Click Add new theatre. Give it a name, choose the built-in theatre most like it, then change the measurements on the next pages. If you have the theatre's technical specification, paste the text into the box and press Read measurements – Stagecraft finds the stage width, height, depth, grid height, seats and more for you.

Your theatres are kept in My venues. You can save a theatre with its whole lighting rig, and share it with others as a .venue.json file.


## Building the set

Open the Pieces tab and click any piece to add it to the stage. Drag a piece to move it. Hold Shift while dragging to raise it. The arrow keys nudge it, Q and E turn it, and Delete removes it.

- The inspector on the right changes the selected piece: its size, colour, doors and drawers.
- Build Custom Piece lets you make your own scenery from boxes, columns, ramps, stairs and doors.
- Hinged flats can be joined edge to edge and folded like a book flat.
- Red outlines warn you when a piece is off the stage, in the audience's sightlines, on a curtain line or too tall.


### Flying, curtains and machinery

Click a fly bar or curtain in the 3D view, or in the outliner, to fly it in or out. The height is shown as you go. If the theatre has a revolve, pit lift or stage lift, you can turn or raise it the same way.


### Scenes

The Scenes tab keeps different layouts of the stage, for example the parlour and the garden. Each scene remembers where every piece is, the fly heights, the curtains, the revolve and the lighting. Click a scene to watch the stage change.


## Lights and rigging

![Rigging you add: a truss on a motorised winch, a truss tower, moving lights and haze](manual/images/rig-bb2.png)

Press Rig to open the Lights tab. Add fixtures (spotlights, wash lights, moving heads, haze machines and speakers) and hang them on any bar, boom, truss or stand. Click a light to aim it, colour it, give it a gobo pattern and set its level.

![A gobo pattern projected on the stage](manual/images/gobo.png)

Work Light shows the set evenly lit so you can build it. Cue Lighting shows what your lights really do.


### The DMX patch

![The Patch tab lists every light's channel and DMX address](manual/images/patch.png)

The Patch tab gives every light a channel and a DMX address, and warns you if two lights overlap. You can save the patch as a spreadsheet file (CSV) for a lighting desk such as ETC Eos, ChamSys MagicQ or QLC+. The same addresses are used when Stagecraft sends DMX to real lights (see Venue connections).


## Running the show: the Show Player

Press Show to open the Show Player. It has four parts (zones), the same whether it is inside the main window or popped out on its own.

![The Show Player: GO and the standby cue at the top, the cue list in the middle, the inspector and active cues on the right, transport and connection on the left](manual/images/operator.png)

- Masthead (top): the big green GO button, the cue on standby with its notes, search, Load to time, Add Sound Cue, Detach Show Player, Live Stage window, Edit Mode / Show Mode, Show settings and the Manual.
- Cue List / Cart table (middle): the cue list with its standby arrow, status lights, times and continue modes – or a cue cart's pads. The stage is shown underneath.
- Cue Inspector (right): the selected cue's Basics, Triggers and its own tab (for example Audio). Under it, Active Cues shows everything playing, with elapsed and remaining times.
- Sidebar (left): Reset, Pause All, Resume All, PANIC and Hard stop, Preview and Audition, the sound and lighting masters, Edit Mode / Show Mode, Live Add Sound, the venue's connection badge, Override Controls and any warnings.


### GO

The cue with the arrow is on standby. Press GO, or the Space bar, to start it. The arrow then moves to the next cue. Click any cue to stand by on it instead.


### Cue lists and cue carts

A cue list runs in order, one GO at a time. You can have several cue lists – for example one per act – and each has its own standby arrow. Use List / cart › New cue list.

![The cue cart: a grid of pads for spot effects](manual/images/cart.png)

A cue cart is a grid of pads for spot effects such as a doorbell or thunder. Click a pad to fire it and click it again to stop it. Carts have no standby arrow and never chain one cue into the next.


### Kinds of cue

- Audio plays a sound file from your computer (WAV, MP3, OGG, FLAC or AIFF), with volume, pan, output, start and end points, loops and fades.
- Fade changes the volume – and if you like the speed and pitch – of a sound that is playing.
- Stage changes to a saved scene and glides fly bars, curtains, the revolve, lifts and winches.
- Lighting crossfades to a look you recorded.
- Network sends an OSC message to other show software, such as QLab or a lighting desk.
- Custom sends a raw message to a custom endpoint – a relay box, an Arduino or a projector.
- Group holds other cues (see Group cues).
- Stop, Start, Goto and Arm control other cues. Wait just waits, and Memo is a note.


## Sound cues

Sound cues play straight from your computer's disk through its own sound output. Nothing is sent over a network and no other software is needed.


### Making a sound cue

- Press Add Sound Cue in the masthead (or Ctrl+Shift+A, Cmd+Shift+A on a Mac) and choose one or more sound files.
- Or drag sound files from a folder onto any Stagecraft window.
- Or use Add cue › Audio in the cue list toolbar.

![A sound cue added on the fly: the new cue 3.1 sits after cue 3, with its quick set-up window](manual/images/addsound.png)

New cues go straight after the selected cue (or after the standby cue) and are numbered in between – after cue 3 you get 3.1, 3.2 and so on. If a cart is showing, they become cart pads. A small New sound cue window opens so you can set the number, name, waits, continue mode, second trigger, volume, fades, output, loop and notes straight away – or press Done and tweak it later in the Cue Inspector.


### Sound settings (the Audio tab)

- File: the sound file (📂 to choose another). The cue shows how long it plays.
- Keep the sound inside the project file: the project then works on any computer without the original file (the project file gets bigger).
- Volume: in decibels; 0 dB is the file's own level.
- Pan: left to right.
- Output: Stereo FOH (the audience speakers) or Stage monitor (foldback). Audition also uses the monitor output.
- Start and end: play only part of the file.
- Fade in and fade out, with a linear, S-curve or exponential shape.
- Loop: keeps playing until stopped, faded or devamped.

Several sounds can play at once – a rain bed, a wind loop and a thunder clap together. The Sound master in the sidebar turns everything up or down together.


### Times while it plays

While a sound plays, its Duration column shows the time gone and the time left (for example 0:12.0 / −0:18.0). The Active Cues list shows the same with a progress bar, and buttons to pause, stop with a fade, or stop at once.


### Where Stagecraft finds your sound files

The project remembers where each file is. If you move the project and its sounds to another computer, keep the sound files in the same folder as the .stagecraft file: Stagecraft looks there too. A cue whose file can't be found shows a red cross and is listed under Warnings.


### Adding sound during a rehearsal or a show

Add Sound Cue works while cues are running: nothing that is playing is touched. In Edit Mode you can always add sound cues. In Show Mode the button is locked unless you tick Live Add Sound (rehearsal) in the sidebar – then you can add new sound cues, but nothing that already exists can be changed or deleted. GO, Pause, Resume, Panic, Hard stop and Reset always work.


## Timing, chains and safety


### Pre-wait, duration and post-wait

Every cue has three times:

- Pre-wait (preWait): how long it waits after GO before it acts.
- Duration: how long its fade or move takes. For a sound cue it is only used if the sound can't play, so a chain keeps its timing.
- Post-wait (postWait): used with auto-continue.


### Continue modes

- Do not continue (do_not_continue, shown as Manual): waits for the next GO.
- Auto-continue (auto_continue): starts the next cue when the post-wait ends. The post-wait starts at the same moment as the duration (when the cue's action starts).
- Auto-follow (auto_follow): starts the next cue when this one has finished.

GO moves the standby arrow past every cue that a chain will start by itself.


### Group cues

A group holds other cues. Choose how it plays them:

- Timeline (timeline): all start together; each cue's pre-wait is its place on the timeline. The group ends when they all have.
- Playlist (playlist): one after another, with an optional crossfade, loop or shuffle.
- Start first child and enter (start_first_and_enter): GO starts the first cue and the standby arrow moves into the group, so the next GO takes the next cue in it.
- Start first child (start_first): starts the first cue, which then follows its own continue mode.
- Start a random child (start_random): plays one at random, each once before any repeats.


### Armed, disarmed and broken cues

Untick Armed to disarm a cue. A disarmed cue does nothing, but it keeps its timing and continue mode so a chain still runs on time. Tick skip when disarmed (skipIfDisarmed) to jump straight past it instead.

A red cross in the Status column means the cue is broken – for example its sound file is missing or can't be read. A broken cue does not act either, but it also keeps its timing, so one broken cue never stops the show. The Warnings list explains each problem.


### Second trigger

If you trigger a cue that is already running, its Second trigger setting decides what happens: do nothing, panic (fade out), stop, hard stop, hard stop and restart, or devamp (let a looping sound finish its last loop).


### Pause, Panic, Hard stop and Reset

- Pause All (or P) freezes everything; Resume All (or P again) carries on.
- PANIC (or Esc) fades everything out over the panic time. Press it twice to stop at once.
- Hard stop stops everything at once but keeps your place.
- Reset stops everything and puts the standby arrows back at the top.


### Preview and Audition

Preview runs the selected cue on its own: no pre-wait, no chain, and the standby arrow stays where it is. Audition plays only a cue's sound, through the stage monitor output, without changing the stage or the lights – handy for checking a sound while the show runs.


### Load to time

Type a time next to Load to and press Load. The next GO on that cue starts part-way through, so you can rehearse from the middle of a long sound or fade.


### Edit Mode and Show Mode

Switch to Show Mode for the performance. It locks the cue list, the inspector, the settings, the connections and the set, so nothing can be changed by accident. GO, stop, panic and outside control still work. Switch back to Edit Mode to make changes. Live Add Sound (rehearsal) is the one exception: it allows adding new sound cues in Show Mode.


### Masters

The Sound master turns all sound up or down. The Lighting grand master dims every light together – in the 3D view, the Live Stage window and the DMX sent to real lights.


## More windows: Show Player and Live Stage


### Detach Show Player

![The Show Player popped out into its own window](manual/images/player.png)

Press Detach Show Player to pop the whole Show Player out into its own window. Drag it to another monitor – the main window goes back to the 3D set editor, so the designer can keep working while the operator runs cues. The popped-out player has its own small stage view (choose Director, 3/4 or Ground Plan at its top).

To put it back, press Dock Show Player, or close the Show Player window. The show never stops while the player moves.

Space, P, Esc, Ctrl+Shift+A and F1 work in whichever window you are using.


### Closing safely

If you close the main window while cues are running, or while the Show Player is popped out, Stagecraft asks first. You can keep the show running – the main window is hidden and the Show Player carries on – or stop everything and quit.


### The Live Stage window

![The Live Stage window, here showing the standby and running cues](manual/images/live.png)

Press Live Stage window to open a window that shows the stage exactly as the show has it: the live lighting, scene changes and flying. Drag it to a projector or second screen.

- F11 or F – fullscreen. Esc leaves fullscreen.
- B – borderless (no window frame).
- I – show or hide the cue information.
- Move the mouse to the top of the window for the camera buttons.


### Multi-monitor set-ups

A common layout uses three screens: the main window (set editor or stage view) on the laptop, the Show Player on the operator's monitor, and the Live Stage window fullscreen on a projector. All three follow the same show at the same moment.


## Venue connections: Show Control & Connections

Each venue (and project) remembers how its show connects to the outside world. Open the Venue tab and find Show Control & Connections.

![Show Control & Connections in the Venue tab, set to DMX](manual/images/connections.png)


### Connection modes

- Local: everything runs inside Stagecraft – built-in sound, 3D stage and lighting – with no network at all. Network and custom cues are held back (shown greyed with ⊘).
- External / Network: the OSC bridge is on, so QLab, ETC Eos, MultiPlay, SCS, Bitfocus Companion or a Stream Deck can control Stagecraft, and network cues and custom endpoints can control them.
- DMX: Art-Net or sACN from a lighting desk drives the 3D lights, and DMX out (Art-Net, sACN or a USB DMX interface) lets lighting cues drive real lights.
- Custom: tick each connection yourself – OSC bridge, DMX in, DMX out – and use custom endpoints.

MIDI / MSC in is a separate tick: MIDI travels by cable, so it works in every mode, Local included.


### Status and Test Connection

Under the modes, Status shows a coloured light for each connection: green working, yellow waiting (for example nothing received yet), red a problem (the message tells you what). Test Connection checks the sound output and every connection the mode uses, sends OSC and custom test messages and one DMX frame, and lists the results. The same colours appear as the connection badge in the Show Player's sidebar.


### External / Network (OSC)

The OSC bridge listens on port 53000 for OSC over both UDP and TCP (TCP uses SLIP framing, as OSC 1.1 does). Replies go back to port 53001 on the sender, or to the port a client chooses with /udpReplyPort. Plain-text commands – lines such as /go or /cue/5/start – are accepted on UDP port 53535, so even a simple network tool can fire cues. Listen on chooses the network: 0.0.0.0 for every network, 127.0.0.1 for this computer only.

Commands Stagecraft understands:

- /go – GO (or /go 5 to GO from cue 5). /stop, /hardStop, /pause, /resume, /panic, /reset.
- /cue/5/start, /cue/5/stop, /cue/5/hardStop, /cue/5/pause, /cue/5/resume, /cue/5/preview, /cue/5/audition, /cue/5/devamp, /cue/5/load 12.5.
- /cue/5/name, /cue/5/notes, /cue/5/armed, /cue/5/preWait, /cue/5/duration, /cue/5/postWait, /cue/5/continueMode – with no value they reply what it is; with a value they change it.
- /playhead/5 – stand by on cue 5. /playhead alone replies the standby cue.
- /cueLists and /runningCues – replies listing the cues and what is playing.
- /scene/2, /fly/LX_1/height 4.5, /revolve 90, /light/12/level 0.8 – move the stage and lights.
- /connect 1234 (passcode), /disconnect, /udpReplyPort 9000, /listen, /alwaysReply 1, /thump.

Any address may also start with /workspace/{id}/ (as QLab does) or /stagecraft/.


### Permissions: View, Edit and Control

With no passcodes, every client may do everything. Add passcodes in Show settings to decide who may only look (View), who may change cues (Edit) and who may run the show (Control). A client sends /connect with its passcode first. In Show Mode, edits from outside are refused too, but control and panic still work.


### /listen updates

A client that sends /listen is told whenever a cue starts, finishes or stops, and when the standby cue changes – useful for Companion buttons that light up.


### Network cues and destinations

Network cues send an OSC message to a destination. Add destinations (a name, an IP address and a port) under External / Network or in Show settings – for example QLab on 53000 or an Eos console on its OSC port. Network cues only send in Network or Custom mode, and when OSC out is ticked in Override Controls.


### DMX (Art-Net, sACN and USB DMX)

DMX in: tick Art-Net in or sACN in and choose the network interface (127.0.0.1 for lighting software on this computer). Patch the desk to the same universes and addresses as the Patch tab. The desk then drives the 3D lights live, including moving heads.

DMX out: tick Send DMX and choose Art-Net, sACN or USB DMX. For Art-Net leave Send to empty for broadcast, or type a node's IP address; for sACN leave it empty for multicast. For USB DMX type the interface's port (COM3 on Windows, /dev/ttyUSB0 on Linux) – Enttec DMX USB Pro and compatible interfaces work. Stagecraft then sends every patched light's level, colour and pan / tilt, as many times a second as you choose, including the lighting grand master.


### MIDI and MIDI Show Control

Tick MIDI / MSC in, choose the MIDI port and set the MSC device ID. Any cue can be fired by a MIDI note or controller – open the cue's Triggers tab, press Learn and play the note. MIDI Show Control GO (with or without a cue number), STOP, RESUME, ALL OFF and RESET work too.


### Custom endpoints

Custom endpoints send raw messages to relay boards, Arduino bridges, projectors or other software. Each has a name, a type (UDP, TCP or Serial / relay), an address (an IP address and port, or a serial port such as COM4) and a test message. Custom cues send a message to an endpoint. In messages, \\r, \\n and \\t mean return, new line and tab, and \\xNN sends one byte (for example \\xFF).


### Override Controls

The Override Controls in the sidebar switch whole kinds of input or output off at once – OSC in, OSC out and network cues, MIDI in, MIDI Show Control in, DMX in and sound out. Use them if something outside starts firing cues by mistake, or to silence the sound during a technical rehearsal.


## Saving and sharing

- File › Save project saves everything – the venue, the set, the scenes, the lights, the cue lists, the cue carts and the venue's connections – in one .stagecraft file.
- Sounds can be kept inside the project file (tick Keep the sound inside the project file), or kept next to it.
- File › Export PNG saves a picture of the 3D view.
- Projects from older versions open as normal; their cues become cue lists and their connections a matching connection mode.


## Keyboard shortcuts

- Space – GO.
- P – pause or resume everything.
- Esc – panic (twice: stop at once). Also deselects in the set editor.
- Ctrl+Shift+A (Cmd+Shift+A) – Add Sound Cue.
- F1 – the User & Operator Manual.
- Preview, Audition, Reset, Pause All and Resume All – buttons in the sidebar (and Preview / Audition in the Cue Inspector).
- Arrow keys – nudge the selected piece. Page Up / Page Down – raise or lower it.
- Q / E – turn the selected piece (hold Shift for 1 degree).
- Delete – remove the selected piece. Ctrl+D – duplicate it.
- O – open or shut doors, lids and drawers. F – focus the view on the selection.
- In the Live Stage window: F11 or F fullscreen, B borderless, I cue information.


## When something isn't right

- A cue shows a red cross: read the Warnings list in the sidebar. Usually a sound file has moved – choose it again in the cue's Audio tab, or put the file next to the project.
- No sound: check the Sound master, Override Controls › Sound out, and Show settings › Audio patch (the speaker button plays a test tone). Test Connection in the Venue tab also checks the sound output.
- Network or custom cues are greyed with ⊘: the venue is in Local mode (switch to External / Network or Custom), or OSC out is off in Override Controls.
- Another program doesn't respond to a Network cue: check its destination's address and port.
- Stagecraft doesn't respond to OSC: choose External / Network (or tick OSC bridge in Custom) and check the status light. Another program may already be using port 53000 – choose another port.
- DMX out shows red: check the Send to address, or the USB DMX port name; close other software that uses the same interface.
- The view is slow: choose Draft quality at the top right.


## For maintainers: versions, tests and releases

These steps are for whoever looks after Stagecraft's source code. They work offline except the final push to GitHub.


### The parts of the program

Stagecraft is a Rust workspace. The show-control engine (crates/showcontrol) is separate from the set, scenes and drawing: it holds the workspace, cue lists, carts, cues, group cues, venue connection profiles and the cue state machine, and answers with instructions that the app carries out with its own sound mixer, stage moves, lighting fades, DMX and network senders. docs/ARCHITECTURE.md describes it in detail.


### Bumping the version

- Windows: powershell -ExecutionPolicy Bypass -File scripts\\bump-version.ps1 minor (or patch, major, or an exact number such as 1.2.3; add -Pre beta.1 for a pre-release).
- macOS / Linux: scripts/bump-version.sh minor.

This changes the version everywhere at once (Cargo.toml for every crate, Cargo.lock, the Windows program details, any package.json or tauri.conf.json) and starts a new section in CHANGELOG.md from the commits since the last version. Then edit that section into plain sentences.


### Checking a release

- Windows: powershell -ExecutionPolicy Bypass -File scripts\\check.ps1
- macOS / Linux: scripts/check.sh

This runs every test – the cue state machine and sequencing, local sound playback through the mixer, the OSC bridge, DMX in and out, the windows' shared show state – then a release build and this manual (cargo run -p stagecraft-manual --release makes docs/Stagecraft-3D-Manual.pdf and docs/MANUAL.md from docs/manual/manual.txt).


### Publishing to GitHub

- Build every Windows and Linux download: powershell -ExecutionPolicy Bypass -File packaging\\build-all.ps1 (the files go into releases/v<version>).
- Commit and push: git add -A, then git commit -m "Stagecraft 3D v<version>", then git push origin main. GitHub publishes the release from the releases folder and adds the Mac version.
- Or tag it: git tag -a v<version> -m "Stagecraft 3D v<version>", then git push origin v<version>. The Release from tag workflow tests, builds Windows, Linux and Mac versions, adds the manual and publishes the release.
- Check on it: gh run list, gh run watch, gh release view v<version>.

RELEASING.md has the full step-by-step guide.


## Words used in this manual

- Cue – one thing that happens in the show, such as a sound or a lighting change.
- Cue list – cues that run in order, one GO at a time.
- Cue cart – a grid of pads you fire whenever you like.
- GO – the button (or Space bar) that starts the cue on standby.
- Standby / playhead – the next cue, marked with the arrow.
- Pre-wait / post-wait – waiting times before a cue acts, and before the next cue starts.
- Broken – a cue that can't run (for example a missing sound file). Disarmed – a cue switched off on purpose.
- Show Player – the four-zone screen for running the show.
- Live Stage – the window that shows the stage for a projector or second screen.
- Fly bar (batten) – a bar above the stage that scenery, curtains or lights hang from.
- DMX – the signal lighting desks use to control lights. Art-Net and sACN carry it over a network.
- OSC – a way for show programs to send each other commands over a network.
- MIDI / MSC – a way for music and show equipment to send notes and show commands by cable.
