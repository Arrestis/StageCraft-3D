<!-- Made by tools/manual from docs/manual/manual.txt – edit that file, then run: cargo run -p stagecraft-manual --release -->

# Stagecraft 3D – User & Operator Manual

Version 0.11.0 · by Doug Rumble · also as a [PDF](Stagecraft-3D-Manual.pdf) and inside the app (F1).


## Welcome

Stagecraft 3D helps you plan a show and then run it. You pick a real theatre, put furniture and scenery on the stage, fly bars in and out, light the scene, and then run the whole show from a cue list – sound, lighting, scene changes and messages to other equipment – with one GO button.

Everything happens on your own computer. Sound files play straight from your disk through the computer's own sound output: no internet, no network and no other sound software are needed. You can use Stagecraft backstage, in a hall with no Wi-Fi, or on a laptop on the stage manager's desk.

This is the User & Operator Manual for version 0.11.0. It is written for directors, stage managers, operators and technicians. You don't need to know anything about computers, 3D design or show-control software. The same manual is built into the program: press F1, or File › User & Operator Manual.


### What you can do

- Choose one of the built-in theatres, or add your own.
- Build the set from ready-made furniture and scenery, or make your own pieces.
- Describe a piece of scenery in plain English and have Stagecraft build it.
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
- Text to Object builds scenery from a description (see the next chapter).
- Build Custom Piece lets you make your own scenery from boxes, columns, ramps, stairs and doors.
- Hinged flats can be joined edge to edge and folded like a book flat.
- Red outlines warn you when a piece is off the stage, in the audience's sightlines, on a curtain line or too tall.


### Flying, curtains and machinery

Click a fly bar or curtain in the 3D view, or in the outliner, to fly it in or out. The height is shown as you go. If the theatre has a revolve, pit lift or stage lift, you can turn or raise it the same way.


### Scenes

The Scenes tab keeps different layouts of the stage, for example the parlour and the garden. Each scene remembers where every piece is, the fly heights, the curtains, the revolve and the lighting. Click a scene to watch the stage change.


## Text to Object: say it, build it

Describe a piece of scenery in plain English and Stagecraft builds it – from its own tools, on your own computer, with no internet. The finished object goes into your Object Library and onto the stage, ready to move.

![The Text to Object window: the description, a live picture, the build steps and the Build it button](manual/images/text-object.png)


### Build your first object

- Open the Pieces tab. The Text to Object box is at the top.
- Type: create a box 1m x 2m with a door in the front and a house style triangular roof
- A green line says what Stagecraft understood. Press Build it, or the Enter key.

Three things happen. A little house, 1 metre wide and 2 metres deep, appears on the stage in a clear spot, standing on the floor and facing the audience. It is kept in your library under Generated / Custom Scenic. And it is selected, so you can move it straight away. If it isn't what you wanted, Ctrl+Z takes it back.


### Writing a description

Say what it is, how big it is, and what it has. Join the parts with the words “with” and “and”, or with commas.

- Start with a shape: a box, a wall, a platform, stairs, an arch, a column, a house, a room.
- Then the size: 1m x 2m is width by depth, and 1m x 2m x 2.4m adds the height. For walls, flats, arches and frames, two sizes are width by height. You can also say 2m wide, 3m tall and 10cm thick, and use metres, centimetres, millimetres, feet or inches.
- Then what to cut into it: with a door in the front, two windows on the left, an open back.
- Then the top: with a triangular roof, a hip roof, a flat roof.
- Put colours and materials before the thing they describe: brick walls, a red door, a steep grey roof.

Left and right are as the audience sees them, and the front faces the audience. If you leave a size out, Stagecraft uses a usual one and tells you.

> Tip: more examples – a brick wall 4m wide and 3m tall with a door in the centre and two windows. A platform 3m x 2m x 0.6m with stairs on the left and a ramp on the right. A red wooden shed 2m x 1.5m with a steep grey roof and a green door.

Words Stagecraft doesn't know are listed in amber under the box; everything else is still built.


### The recipe: check it and change it

Press Recipe to open the Text to Object window. It shows a live picture (drag it to look round), the Build steps – every tool Stagecraft will use, in order – and the Recipe, where you can change anything: sizes, wall thickness, where each door and window goes, the steepness and colour of the roof, and materials. + Add a part adds stairs, columns, more walls and so on. Put it chooses between a clear spot and the place you last clicked on the stage floor.

Changing the words starts the recipe again from the new words.


### Find it and use it again

Generated objects are in the Pieces tab under Generated / Custom Scenic, with a picture of each. They are saved in the project, so they are there for every scene and every theatre.

- Click the picture or + Add to put another one on the stage.
- Edit opens its words and recipe. Change it in the library replaces the saved one; Build as a new object keeps both.
- Type in the name to rename it. The other buttons duplicate and delete it.
- From your other projects lists objects you made in any project on this computer.


### Change one that's on the stage

Click it. Its recipe is in the inspector on the right, under Built from words, and changes as you watch; only that one changes. Doors open and shut like any other (key O). Change the words opens it in the Text to Object window.


### Handles, undo and redo

![The handles round a selected piece: arrows move it, white squares push and pull its sides and top, the yellow ring turns it](manual/images/handles.png)

Every selected piece has handles in the 3D view. The Handles button in the top bar hides them.

- Arrows move it: red across the stage, blue up and downstage, green up and down.
- White squares push and pull a side or the top. The opposite side stays still, and doors and windows keep their size.
- The yellow ring turns it.
- Snap to surface (in the inspector) stands it on the floor, or on top of whatever is under it.

Ctrl+Z undoes the last change to the set, and Ctrl+Y (or Ctrl+Shift+Z) puts it back. There are buttons next to the File menu. Undo covers pieces, scenes, rigging, lights, the theatre and your library. It never changes your cues, and it is off in Show Mode.


## Build Keywords reference

Every word Text to Object understands. The same list is in the program: press Build Keywords in the Pieces tab, click a word to add it, or press the arrow beside it to try an example.

![The Build Keywords guide next to the Text to Object window](manual/images/build-keywords.png)


### Base shapes & scenic pieces

Start with one of these.

| Keyword | What it does | Example |
| --- | --- | --- |
| box | A box, solid or hollow | a box 1m x 2m x 1m |
| cube | A box the same size every way | a cube 1m |
| wall | A straight wall | a wall 4m x 3m |
| flat | A scenic flat | a flat 1.2m x 2.4m |
| platform | A raised platform (rostrum) | a platform 2.4m x 1.2m x 0.4m |
| riser | A low platform | a riser 2m x 1m x 20cm |
| stage | A large platform | a stage 4m x 3m x 0.6m |
| cylinder | A round block | a cylinder 60cm x 1m |
| column | A column with a base and a top | a column 3m tall |
| pillar | The same as a column | a pillar 40cm x 3m |
| arch | An arch to walk through | an arch 2m wide and 3m tall |
| stairs | A flight of stairs | stairs 1m wide and 0.9m high |
| steps | The same as stairs; a number sets how many | 5 steps 1m wide |
| ramp | A sloping ramp | a ramp 1.2m wide 2.4m long 0.4m high |
| table | A table with four legs | a table 1.4m x 80cm x 75cm |
| crate | A wooden crate | a crate 60cm |
| frame | An empty frame or portal | a frame 1.2m x 2.2m |
| house | A box with a door and a roof | a house 2.4m x 2.4m |
| shed | A small house (also hut, booth, cottage) | a shed 2m x 1.5m |
| room | Three walls, open to the audience (a box set) | a room 5m x 4m x 3m |
| tower | A tall box | a tower 1.5m x 1.5m x 4m |
| bench | A low table to sit on | a bench 1.5m wide |
| cone | A cone | a cone 80cm x 1.2m |
| ball | A ball | a ball 60cm |


### Dimensions & units

Give sizes in any of these. With no unit, sizes are in metres (or feet, if you work in feet).

| Keyword | What it does | Example |
| --- | --- | --- |
| m | Metres | a box 1m x 2m x 1m |
| cm | Centimetres | a box 100cm x 200cm x 100cm |
| mm | Millimetres | a box 1000mm x 2000mm x 900mm |
| ft | Feet (also 6'6") | a flat 4ft x 8ft |
| in | Inches | a crate 24in |
| W x D | Width x depth (walls and flats: width x height) | a box 1m x 2m |
| W x D x H | Width x depth x height | a box 1m x 2m x 2.4m |
| wide | Width, across the stage | a box 2m wide 1m deep 1m high |
| deep | Depth, front to back | a box 2m wide 1m deep 1m high |
| long | Length | a wall 3m long and 2.4m tall |
| tall | Height | a wall 3m wide and 2.4m tall |
| high | Height | a box 1m x 2m and 2.4m high |
| thick | Thickness of a wall | a wall 3m x 2.4m and 10cm thick |
| wall thickness | Thickness of a hollow box's walls | a hollow box 2m x 2m x 2m with wall thickness 5cm |
| diameter | Distance across something round | a cylinder 1m diameter and 2m tall |
| degrees | How steep a roof is | a box 2m x 2m with a gable roof 45 degrees |


### Openings & cut-outs

Cut these into a box or a wall. Say which side they're on.

| Keyword | What it does | Example |
| --- | --- | --- |
| door | A doorway with a frame and a door that opens | a wall 3m x 2.6m with a door |
| double doors | Two doors side by side | a wall 4m x 2.8m with double doors |
| doorway | A doorway with no door | a wall 3m x 2.6m with a doorway |
| archway | A doorway with a rounded top | a wall 3m x 2.8m with an archway |
| window | A window with glass | a wall 3m x 2.6m with two windows |
| opening | A plain hole | a wall 3m x 2.6m with an opening 1m x 1m |
| cutout | The same as an opening | a flat 2m x 2.4m with a cutout 60cm x 60cm |
| curtain | A doorway with a drape in it | a wall 3m x 2.6m with a doorway and a curtain |
| hollow | Walls with a space inside | a hollow box 2m x 2m x 2m |
| open front | Leave out the front | a box 2m x 1m x 2.2m with an open front |
| open back | Leave out the back | a box 2m x 1m x 2.2m with an open back |
| open top | Leave out the top | a box 1m x 1m x 1m with an open top |


### Roofs & tops

Put a roof on a box, a wall or a round tower.

| Keyword | What it does | Example |
| --- | --- | --- |
| triangular roof | Two slopes and a triangle at the front | a box 2m x 2m with a triangular roof |
| gable roof | The same as a triangular roof | a box 2m x 2m with a gable roof |
| house style roof | The same as a triangular roof | a box 2m x 2m with a house style roof |
| pitched roof | The same as a triangular roof | a box 2m x 2m with a pitched roof |
| hip roof | Four slopes | a box 3m x 2m with a hip roof |
| pyramid roof | Four slopes to a point | a box 2m x 2m with a pyramid roof |
| cone roof | Round and pointed | a cylinder 1.5m diameter and 3m tall with a cone roof |
| flat roof | A flat slab | a box 2m x 2m with a flat roof |
| sloped roof | One slope, high at the back | a box 2m x 2m with a sloped roof |
| steep / low | A steeper or flatter roof | a box 2m x 2m with a steep roof |
| overhang | How far the roof sticks out | a box 2m x 2m with a gable roof overhang 20cm |
| bevel | A sloping edge round the top | a box 1m x 1m x 1m with a 10cm bevel |


### Placement & faces

Left and right are as the audience sees it. The front faces the audience.

| Keyword | What it does | Example |
| --- | --- | --- |
| front | The audience's side | a box 2m x 2m with a door in the front |
| back | The upstage side | a box 2m x 2m with a door in the back |
| left | The audience's left | a box 2m x 2m with a window on the left |
| right | The audience's right | a box 2m x 2m with a window on the right |
| both sides | Left and right | a box 2m x 2m with a window on both sides |
| center | In the middle (or centre, middle) | a wall 4m x 3m with a door in the center |
| top | The top | a box 1m x 1m x 1m with an opening in the top |
| bottom | The underside | a box 1m x 1m x 1m with an opening in the bottom |
| on top | Put one part on another | a platform 2m x 2m x 0.5m with a column on top |
| corners | One at each corner | a platform 3m x 3m x 0.4m with columns at the corners |
| on floor | Stands on the stage (everything does) | a box 1m x 1m x 1m on the floor |
| grounded | The same as on floor | a grounded box 1m x 1m x 1m |


### Materials & colours

Put these before what they describe: a red door, brick walls, a grey roof.

| Keyword | What it does | Example |
| --- | --- | --- |
| wood | Wood or ply | a wooden box 1m x 1m x 1m |
| timber | Natural timber | a timber wall 3m x 2.4m |
| brick | Brick red | a brick wall 3m x 2.4m |
| stone | Stone grey | a stone column 3m tall |
| plaster | Pale plaster | a plaster wall 3m x 2.4m |
| painted | Painted wood | a painted flat 1.2m x 2.4m |
| metal | Metal | a metal platform 2m x 1m x 1m |
| steel | Dark steel | a steel frame 2m x 2.4m |
| fabric | Upholstery or cloth | a fabric box 1m x 1m x 50cm |
| curtain | Curtain velvet | a curtain 3m x 3m |
| glass | Glass | a glass wall 2m x 2.4m |
| colours | red, orange, yellow, green, blue, purple, pink, brown, black, white, grey, cream, beige, gold, silver, teal, navy, maroon | a red box 1m x 1m x 1m with a blue door |
| dark / light | A darker or lighter colour | a dark green wall 3m x 2.4m |


### Ready-to-run descriptions

- create a box 1m x 2m with a door in the front and a house style triangular roof
- a brick wall 4m wide and 3m tall with a door in the centre and two windows
- a platform 3m x 2m x 0.6m with stairs on the left and a ramp on the right
- a stone arch 2m wide and 3m tall
- a room 5m x 4m x 3m with a door on the left and a window in the back
- a red wooden shed 2m x 1.5m with a steep grey roof and a green door
- two stone columns 3m tall
- a round tower 1.5m diameter and 3m tall with a cone roof
- a booth 2m x 1m with an open front and a sloped blue roof
- stairs 1.2m wide and 0.9m high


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

- Masthead (top): the big green GO button, Lighting Back, the clocks (time of day, show time and the running cue's countdown), the cue on standby with its notes, search, Load to time, Add Sound Cue, Detach Show Player, Live Stage window, Edit Mode / Show Mode, 🔗 Link / ✂ Separate, Show settings and the Manual. Above it, a slim bar holds the View menu (Time / Masthead and Show States) and the connection badge.
- Cue List / Cart table (middle): the cue list with its standby arrow, status lights, times and continue modes – or a cue cart's pads. The stage is shown underneath.
- Cue Inspector (right): the selected cue's Basics, Triggers and its own tab (for example Audio). Under it, Active Cues shows everything playing, with elapsed and remaining times.
- Sidebar (left): Reset, Lighting Back, Pause All, Resume All, PANIC and Hard stop, Preview and Audition, the sound and lighting masters, Edit Mode / Show Mode, Live Add Sound, the venue's connection badge, Override Controls and any warnings.


### GO

The cue with the arrow is on standby. Press GO, or the Space bar, to start it. The arrow then moves to the next cue. Click any cue to stand by on it instead.

Press Space again to fire the next cue, and so on. What happens to sound that is still playing depends on each sound's setting – see Space, sound and the next cue.


### Cue lists and cue carts

A cue list runs in order, one GO at a time. You can have several cue lists – for example one per act – and each has its own standby arrow. Use List / cart › New cue list.

![The cue cart: a grid of pads for spot effects](manual/images/cart.png)

A cue cart is a grid of pads for spot effects such as a doorbell or thunder. Click a pad to fire it and click it again to stop it. Carts have no standby arrow and never chain one cue into the next.


### Kinds of cue

- Audio plays a sound file from your computer (WAV, MP3, OGG, FLAC or AIFF), with volume, pan, output, start and end points, loops and fades.
- Fade changes the volume – and if you like the speed and pitch – of a sound that is playing.
- Stage changes to a saved scene and glides fly bars, curtains, the revolve, lifts and winches.
- Lighting crossfades to a look you recorded.
- Sound + Lights (linked) plays a sound and fades the lights with one GO – see Linking sound and lighting.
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


## Linking sound and lighting

A sound and a lighting change often belong together – a thunder clap with a lightning flash, a doorbell with the hall light coming on. You can run them as one cue or as two.


### Link: one GO for both

A linked Sound + Lights cue plays a sound file and crossfades the lights to a recorded look when you press GO once. In its Sound + Lights tab:

- Sound starts after – seconds after the cue starts before the sound plays.
- Lights start after – seconds after the cue starts before the lights begin to change.
- Lights fade time – how long the crossfade takes (0 = snap).
- The Sound part has every sound setting (file, volume, pan, output, start and end, fades, loop). The Lights part records the look showing now, or takes a quick look, and you can set each fixture's level.

![A linked cue 3.1 on standby (LINKED, STOP ON GO), the Show States panel on the left and the New sound cue window with Link: fade to the look showing now](manual/images/linked.png)

There are three ways to make one:

- Select a sound cue that has a lighting cue right after it (or before it) and press 🔗 Link in the masthead or the Cue Inspector. The two become one cue that keeps the sound cue's number, name and timing; the lighting cue's pre-wait becomes Lights start after and its duration the Lights fade time.
- Add cue › Sound + Lights: choose a sound file; the look showing now is recorded.
- In the New sound cue window (Add Sound Cue), tick Link: fade to the look showing now.

The cue list marks linked cues LINKED. The cue is finished when the sound has ended and the lights have finished their fade.


### Separate: a GO for each

Select a linked cue and press ✂ Separate. It becomes a sound cue and, right after it, a lighting cue numbered in between (4 and 4.5, for example) with its own GO, so sound and lighting can be run independently. Both are marked SEPARATE and remember each other, so 🔗 Link joins them again. Linking and separating are edits, so they work in Edit Mode.


## Space, sound and the next cue

Each sound (in a sound cue or a linked cue) has a setting in its Basics tab, On the next GO:

- Keep audio playing across next cues (the normal setting): later GOs leave the sound alone. Use it for underscore, ambience and beds under a scene change. It plays until a Stop or Fade cue, Panic or Hard stop – or until it ends.
- Stop audio on Space / next cue: the next GO fades the sound out over its own fade-out time (0 = stop at once).

The cue list marks every sound KEEP PLAYING or STOP ON GO, and Show States lists the sounds playing now the same way.

Show settings › Spacebar (GO) and sound decides what one press does when a Stop on next GO sound is playing:

- Stop sound and GO (one press): the sound fades out and the standby cue fires at the same time.
- Stop sound, then GO (two presses): the first press only fades the sound out and the standby cue waits; the next press fires it. The masthead shows a message after the first press.

In a linked cue only the sound is stopped this way: its lights finish their fade.


## Lighting Back

Lighting Back steps the lights back to the state before the last lighting change – for example after a cue was fired too early in rehearsal. It never stops or touches sound.

- Press Backspace or Shift+Left (Show settings › Lighting Back › Key chooses Backspace, Shift+Left or both), or the ↶ Lighting Back button in the masthead or the sidebar. Outside control can send OSC /lightingBack.
- Press it again to go further back, one state at a time. The button shows how many steps are left.
- Show settings › Lighting Back › Crossfade sets how long the change takes (0 = snap).
- Show States lists the earlier states, newest first; click one to go straight back to it.

Every lighting cue and linked cue adds to the history. Changing to another scene starts a new history, because the earlier looks belong to the old scene's lights. In the set design screen Shift+Left still nudges the selected piece, so there use Backspace.


## View options: Time / Masthead and Show States

The slim bar above the masthead has a View menu and two switches. Stagecraft remembers your choice.

- Time / Masthead shows or hides the masthead. With it hidden the cue list gets more room, and the slim bar keeps a small GO, Lighting Back and the standby cue. Space, Backspace, P and Esc work as always.
- Show States opens a panel next to the sidebar with: the lighting now (which cue made it, how many fixtures are lit, and whether it is fading), Lighting Back and the earlier lighting states, the sounds playing (KEEP PLAYING, STOPS ON NEXT GO or fading out) and what the next GO will do to them, the stage scene, and every running cue's state (pre-wait, running, paused, tailing out) and every broken, disarmed or overridden cue.

The masthead's clocks: the time of day, Show – the time since the first GO (Reset sets it back to 0:00) – and the running cue's countdown.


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

- Space – GO (and stop any sound set to Stop on next GO).
- Backspace or Shift+Left – Lighting Back (Shift+Left only in the Show Player; choose the key in Show settings).
- P – pause or resume everything.
- Esc – panic (twice: stop at once). Also deselects in the set editor.
- Ctrl+Shift+A (Cmd+Shift+A) – Add Sound Cue.
- F1 – the User & Operator Manual.
- Preview, Audition, Reset, Pause All and Resume All – buttons in the sidebar (and Preview / Audition in the Cue Inspector).
- Ctrl+Z – undo a change to the set. Ctrl+Y or Ctrl+Shift+Z – redo.
- Enter in the Text to Object box – build it. Shift+Enter – a new line.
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

Stagecraft is a Rust workspace. The text-to-object generator (crates/objectgen) has no screen code: it turns words into a recipe and a recipe into building blocks, and is tested on its own. Its list of keywords (keywords.rs) makes the in-program guide, and cargo run -p stagecraft-objectgen --example keywords prints the tables in this manual. The show-control engine (crates/showcontrol) is separate from the set, scenes and drawing: it holds the workspace, cue lists, carts, cues, group cues, venue connection profiles and the cue state machine, and answers with instructions that the app carries out with its own sound mixer, stage moves, lighting fades, DMX and network senders. docs/ARCHITECTURE.md describes it in detail.


### Bumping the version

- Windows: powershell -ExecutionPolicy Bypass -File scripts\\bump-version.ps1 minor (or patch, major, or an exact number such as 1.2.3; add -Pre beta.1 for a pre-release).
- macOS / Linux: scripts/bump-version.sh minor.

This changes the version everywhere at once (Cargo.toml for every crate, Cargo.lock, the Windows program details, any package.json or tauri.conf.json) and starts a new section in CHANGELOG.md from the commits since the last version. Then edit that section into plain sentences.


### Checking a release

- Windows: powershell -ExecutionPolicy Bypass -File scripts\\check.ps1
- macOS / Linux: scripts/check.sh

This runs every test – the text-to-object generator (reading descriptions, sizes, door cut-outs, roofs, every keyword), the library, placing and undo, the cue state machine and sequencing, local sound playback through the mixer, the OSC bridge, DMX in and out, the windows' shared show state – then a release build and this manual (cargo run -p stagecraft-manual --release makes docs/Stagecraft-3D-Manual.pdf and docs/MANUAL.md from docs/manual/manual.txt).


### Publishing to GitHub

- Build every Windows and Linux download: powershell -ExecutionPolicy Bypass -File packaging\\build-all.ps1 (the files go into releases/v<version>).
- Commit and push: git add -A, then git commit -m "Stagecraft 3D v<version>", then git push origin main. GitHub publishes the release from the releases folder and adds the Mac version.
- Or tag it: git tag -a v<version> -m "Stagecraft 3D v<version>", then git push origin v<version>. The Release from tag workflow tests, builds Windows, Linux and Mac versions, adds the manual and publishes the release.
- Check on it: gh run list, gh run watch, gh release view v<version>.
- Earlier releases are never overwritten: a version that already has a release is left alone, and the build scripts refuse to write over an existing releases/v<version> folder.
- If the Mac build couldn't get a machine: gh workflow run macos.yml -f tag=v<version>.

RELEASING.md has the full step-by-step guide.


### Every earlier version

No version is ever deleted. Each has a git tag (v0.4.0 … v0.11.0), its Windows and Linux files in releases/v<version>, and its GitHub release with every download. To see them, or rebuild one in a separate folder without touching your copy:

- powershell -ExecutionPolicy Bypass -File scripts\\previous-builds.ps1 list (or inspect v0.9.0, or rebuild v0.9.0)
- scripts/previous-builds.sh list | inspect <tag> | rebuild <tag> on macOS / Linux

packaging\\stage-release.ps1 refuses to write into a releases/v<version> folder that already has files. docs/BUILDS.md lists every build target and where each version is kept.


### Which computers

- Windows 10 and 11 (64-bit, 32-bit and ARM), and Windows 7, 8 and 8.1 (64-bit and 32-bit).
- macOS 10.15.7 Catalina and later on Intel Macs, and every Apple Silicon Mac (macOS 11 and later). The Mac build sets MACOSX_DEPLOYMENT_TARGET=10.15 and LSMinimumSystemVersion 10.15, and checks the result with otool.
- Linux on PCs (x86_64) and ARM (aarch64).


## Words used in this manual

- Recipe – the list of sizes, openings and colours a generated object is built from.
- Cue – one thing that happens in the show, such as a sound or a lighting change.
- Cue list – cues that run in order, one GO at a time.
- Cue cart – a grid of pads you fire whenever you like.
- GO – the button (or Space bar) that starts the cue on standby.
- Standby / playhead – the next cue, marked with the arrow.
- Linked cue – one cue that plays a sound and changes the lighting with one GO. Separate – the sound and the lighting as two cues.
- Lighting Back – stepping the lights back to their previous state.
- Pre-wait / post-wait – waiting times before a cue acts, and before the next cue starts.
- Broken – a cue that can't run (for example a missing sound file). Disarmed – a cue switched off on purpose.
- Show Player – the four-zone screen for running the show.
- Live Stage – the window that shows the stage for a projector or second screen.
- Fly bar (batten) – a bar above the stage that scenery, curtains or lights hang from.
- DMX – the signal lighting desks use to control lights. Art-Net and sACN carry it over a network.
- OSC – a way for show programs to send each other commands over a network.
- MIDI / MSC – a way for music and show equipment to send notes and show commands by cable.
