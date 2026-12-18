<!-- Made by tools/manual from docs/manual/manual.txt – edit that file, then run: cargo run -p stagecraft-manual --release -->

# Stagecraft 3D – User & Operator Manual

Version 0.16.0 · by Doug Rumble · also as a [PDF](Stagecraft-3D-Manual.pdf) and inside the app (F1).


## Welcome

Stagecraft 3D helps you plan a show and then run it. You pick a real theatre, put furniture and scenery on the stage, fly bars in and out, light the scene, and then run the whole show from a cue list – sound, lighting, scene changes and messages to other equipment – with one GO button.

Everything happens on your own computer. Sound files play straight from your disk through the computer's own sound output: no internet, no network and no other sound software are needed. You can use Stagecraft backstage, in a hall with no Wi-Fi, or on a laptop on the stage manager's desk.

This is the User & Operator Manual for version 0.16.0. It is written for directors, stage managers, operators and technicians. You don't need to know anything about computers, 3D design or show-control software. The same manual is built into the program: press F1, or File › User & Operator Manual.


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
- Build Custom Piece lets you make your own scenery. Type a plain name such as spiral staircase, chimney or arch, or look through the pictures, and click one to add it. Under What it's made of you can change the size, colour and turn of each part, and put it to the left, right, front, back or on top of the rest.
- In the description box you can also give orders: swap the left wall for a window, change the roof to a pagoda, open the door on Lx 27.5, fly out the gauze.
- The Timeline button at the top shows lights, sound, cloths and set pieces as bars along a clock. Click New timeline, then Add. Drag a bar to change when it starts and drag its right end to change how long it takes. Press Play to watch it.
- Chandeliers and wall sconces are patched into the lighting plot when you add them.
- To choose a gel, click a light and type its number, such as L201 or R80.
- The Cloths tab hangs curtains, gauzes and masking. The Audio & FX tab has hazers, foggers, speakers and microphones.
- In the Lights tab, Number the plot names the bars FOH1 and LX1 outwards from the proscenium and numbers every lantern from prompt side.
- Add a House on Wheels gives you a building with a porch, doors and walls that open, wheels with brakes and nine roofs to swap between. Its settings are on the right. Under Move it on a cue, put it where it should go and pick the cue that takes it there.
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

- Start with a thing: a wall, a curved wall, a backdrop, a curtain, an oak tree, a platform, spiral stairs, a sofa. There are more than 120 kinds, with several words for most; the Build Keywords reference lists them all.
- Then the size: 1m x 2m is width by depth, and 1m x 2m x 2.4m adds the height. For walls, arches, backdrops and curtains, two sizes are width by height. You can also say 2m wide, 3m tall and 10cm thick, and use metres, centimetres, millimetres, feet or inches.
- Then what it has: with a door in the front, two windows on the left, a triangular roof, handrails, wainscoting.
- Put colours and materials before the thing they describe: brick walls, a red door, a black velour curtain.
- Say where it goes if you like: upstage left, downstage, stage right, DSL. On its own, left means the audience's left.

If you leave a size out, Stagecraft uses a usual one and tells you. Words it doesn't know are listed in amber under the box; everything else is still built.

> Tip: to build several parts as one object, join them: an oak tree 3.5m tall with wide leafy canopy and a boxwood hedge 2m long.


### Straight pieces: walls, flats and buildings

- create a box 1m x 2m with a door in the front and a house style triangular roof
- a brick wall 4m wide and 3m tall with a door in the centre and two windows
- a room 5m x 4m x 3m with a door on the left and a window in the back – three walls, open to the audience
- a wall 4m x 3m with a window and shutters, wainscoting and a cornice

Stairs get handrails by themselves when they are more than 75 cm high. Steps next to a platform are made as high as the platform.

![A set built from six descriptions: a forest backdrop, a tree, a round tower, an arch with ivy, a hedge and a rock](manual/images/scenic.png)


### Curved pieces

Add the word curved, or name something round. Say how far round it goes in degrees: 90 is a quarter circle, 180 is half, and 360 goes all the way. The width is measured straight across from end to end. You can give a radius instead.

- curved wall 4m wide 3m tall with a 90 degree arc and arched doorway
- a curved wall radius 3m and 2.5m tall
- a round tower 1.5m diameter and 3m tall with a cone roof and a door
- spiral stairs 2m diameter 3m high
- a revolve 4m diameter

Curves bend away from the audience, as a cyclorama does. Say convex to bend one towards them.


### Backdrops and curtains

- curved cyclorama backdrop 8m wide 5m tall
- pleated red velour curtain 6m wide 4.5m tall
- forest backdrop 9m wide 5m tall (or a sky drop, a painted drop, a cityscape backdrop, a star drop)
- a sharkstooth scrim 8m x 5m – you can see through it
- a border 8m wide hung at 4m – borders, valances, swags and battens hang overhead

A backdrop or cyclorama goes across the back of the stage. The others go in a clear spot, or where you say.


### Trees, plants and rocks

Give one size and the rest follows: an oak tree 4m tall, a rock 1m wide.

- oak tree 3.5m tall with wide leafy canopy and a boxwood hedge 2m long
- a sparse birch tree, a willow, a pine tree, a palm tree, a dead tree
- a stone gothic arch 2m wide and 3m tall with ivy
- tall grass, reeds, a flower bed, a potted plant

The same words always grow the same tree. Press Another one in the recipe for a different one.


### The recipe: check it and change it

Press Recipe to open the Text to Object window. It shows a live picture (drag it to look round), the Build steps – every tool Stagecraft will use, in order – and the Recipe, where you can change anything. What you see depends on what it is:

- Everything: sizes, how many, finish and colour.
- Curved pieces: how far round it goes, its radius, and which way it bulges.
- Backdrops and curtains: the picture on it, how full the folds are, how see-through it is, and its height off the stage.
- Trees and plants: the kind of tree and how leafy it is.
- Walls and boxes: every door and window, shutters, wainscoting, a cornice, and the shape, steepness and colour of the roof.
- Stairs: the number of treads, and handrails.

+ Add a part adds stairs, columns, more walls, a tree and so on. Put it chooses between a clear spot and the place you last clicked on the stage floor.

Changing the words starts the recipe again from the new words.


### Find it and use it again

Generated objects are in the Pieces tab under Generated / Custom Scenic, with a picture, the size and a tag for each: Architecture, Curved Pieces, Backdrops & Soft Goods, Foliage & Nature, Platforms & Stairs, or Furniture. Click a tag to show only that sort. They are saved in the project, so they are there for every scene and every theatre.

- Click the picture or + Add to put another one on the stage.
- Edit opens its words and recipe. Change it in the library replaces the saved one; Build as a new object keeps both.
- Type in the name to rename it. The other buttons duplicate and delete it.
- From your other projects lists objects you made in any project on this computer.


### Change one that's on the stage

Click it. Its recipe is in the inspector on the right, under Built from words, and changes as you watch; only that one changes. Doors open and shut like any other (key O). Change the words opens it in the Text to Object window, and Change the one on stage rebuilds it where it stands.


### Handles, undo and redo

![The handles round a selected piece: arrows move it, white squares push and pull its sides and top, the yellow ring turns it](manual/images/handles.png)

Every selected piece has handles in the 3D view. The Handles button in the top bar hides them.

- Arrows move it: red across the stage, blue up and downstage, green up and down.
- White squares push and pull a side or the top. The opposite side stays still, and doors and windows keep their size.
- The yellow ring turns it.
- Snap to surface (in the inspector) stands it on the floor, or on top of whatever is under it.

Ctrl+Z undoes the last change to the set, and Ctrl+Y (or Ctrl+Shift+Z) puts it back. There are buttons next to the File menu. Undo covers pieces, scenes, rigging, lights, the theatre and your library. It never changes your cues, and it is off in Show Mode.


## Curved stairs, hinged flats and set dressing


### Curved stairs that turn left or right

Every turning stair has an explicit curve direction, stored with it and shown in the recipe (in the Text to Object window, and in the Inspector for stairs already on stage):

- Curve Left: climbing from the bottom step, the stairs bend to your left – anticlockwise seen from above. The inside of the curve (the inner radius) is on your left, the outside on your right.
- Curve Right: climbing from the bottom step, the stairs bend to your right – clockwise seen from above. The inside of the curve is on your right. This is the usual direction.

It works for curved stairs, spiral stairs and the named staircases that turn (L-shaped, switchback, winder, helical stairs and the spiral ramp). Switching between Left and Right rebuilds the stair where it stands and keeps its step height, step length, width, sweep and railings. Railings are named as you climb, so a right-hand railing on stairs curving right is on the inside of the curve.

In words: curving left, curve left, turn left, turning left, left-hand stairs, anticlockwise; curving right, curve right, turn right, right-hand stairs, clockwise.

- curved stairs curving right 3m tall with banisters on both sides
- left-hand stairs 2m tall step height 17cm tread depth 30cm
- l shaped stairs 2.6m tall turning left

![Curved stairs curving right, with turned banisters and newel posts on both sides](manual/images/curved-stairs.png)

In the recipe (in the Text to Object window, or in the Inspector for stairs already on stage):

- Turns: ⟲ left or ⟳ right.
- How far round: the sweep, from 30° to 360°. Past 300° the treads stand on posts instead of being solid down to the floor, so the stair can pass over its own start.
- Inner radius: the open middle. The outside radius is the inner radius plus the width.
- Step height (riser): the number of steps follows the total height. Tick keep the step height and then changing the number of steps changes the height instead, so every step stays the same.
- Step length (tread depth): measured along the middle of the flight. On curved stairs a longer tread makes the curve wider; on straight stairs it makes the flight deeper.
- Steps: how many. Usual sizes are 18 cm risers and 28 cm treads.


### Banisters and railings

Ask for banisters (or a balustrade) for turned timber balusters with newel posts, a railing or handrail for a timber rail on slim iron balusters, or pipe rails (stage pipe) for steel backstage stairs. Say on both sides, on the left or on the right; left and right are as you walk up. On stairs turning right, the right-hand railing is on the inside of the curve.

In the recipe, tick railings / banisters, then choose the side, the style (Traditional turned, Modern rail or Stage pipe), the railing height (usually 90 cm), the baluster spacing (usually 12 cm; pipe rails have posts about a metre apart) and newel posts at the bottom and top.


### Hinged flats that open and close

- A hinged flat swings on one edge like a door: a hinged flat 1.2m x 2.4m hinged on the left opening outward.
- A book flat is two flats hinged down the middle: hinged book flat 2.4m wide 3m tall. At 0° it stands flat in a line; opening it folds the two leaves towards each other, half each.
- Bi-parting flats (double flat doors, French flats) are two flats hinged on their outside edges that meet in the middle.

In the recipe, Hinged chooses the edge (left edge, right edge, centre fold, or both edges meeting in the middle), the open angle (0° shut to 180° all the way round) and whether they swing outward (towards the audience) or inward.


### Two flats on a box, meeting in the middle

Put a pair of hinged flats on any side of a box: box 3m x 2m with 2 hinged flats in the front meeting in the middle that open outward. They fill that side, hang on the box's corners (the jambs) and meet exactly in the middle, with nothing between them and no overlap; a batten down each inside edge makes the meeting stiles. In the recipe the opening is called Double flat doors, and you can add one to any side with + Double flat doors. Its settings:

- the left leaf's share of the width (50% = two equal leaves; anything from 10% to 90%),
- Open both / Close both, one angle for both leaves, or open each leaf on its own with its own angle,
- swings outward or inward,
- the flats' finish.

Double doors in a wall have the same leaf settings.

![A box with two flats meeting in the middle, swung open outward, floral wallpaper inside and a potted plant](manual/images/flat-doors.png)


### Opening and closing them on stage

Select a piece with doors or hinged flats and press 🚪 Open doors / flats (or Close) at the top right of the 3D view, or the same button in the Inspector, or press O. The leaves swing round smoothly rather than jumping. Under Doors & moving parts in the Inspector each leaf has its own Open / Shut button and an angle slider. Each scene keeps its own angles, so going from one scene to the next swings the flats to where that scene has them, which makes a scene change easy to preview.


### Set dressing: wallpaper and plants

Flats, boxes and stairs have a 🌿 Set dressing section in the recipe.

- Wallpaper: Victorian damask, Floral vintage, Striped parlour, Brick veneer, Wood wainscoting, Plaster, Peeling aged wallpaper or Solid scenic paint, each with a main and an accent colour and a pattern size. Choose which side it goes on: usual (inside a box, the front of a flat), inside, outside or both. The paper on a hinged flat swings with it.
- Plants: potted plants either side of the way in (or of the whole piece), ferns and shrubs along the foot, ivy draped along the top edge and climbing one end, and window boxes under each window.

In words: floral wallpaper inside, striped wallpaper, damask wallpaper, brick veneer, peeling wallpaper, wainscoting, with plants, potted plants, climbing ivy, hanging vines, window boxes, ferns, dressed (wallpaper and potted plants together). Plants named with a flat, box or stairs become its dressing; say where (with a potted plant on the left) to make one a separate part instead.

Any part's pattern can also be changed by hand in Build Custom Piece, where the new wallpapers are in the pattern list.

Everything made this way goes into your library under Generated with its hinges, open angles, railings and dressing, and is placed in the current scene ready to open and close.


## Turning and mirroring any piece


### Turning left or right with the mouse

Select a piece and a yellow ring appears round its foot. Drag anywhere on the ring (or the yellow dot on it) to turn the piece about its middle; a label by the mouse shows the angle and how far it has turned left or right. Hold Shift to turn in steps (the step in the toolbar, such as 15°), or switch Snap on.

You can also hold Alt and drag the piece itself left or right: dragging right turns it right (clockwise from above), dragging left turns it left. Shift snaps here too. Alt + drag never moves the camera, and an ordinary drag still moves the piece.


### Rotate left and right buttons

- At the top right of the 3D view, ⟲ and ⟳ turn the selected piece left (anticlockwise) or right (clockwise) by the step.
- In the Inspector, Turn & mirror has ⟲ Rotate left (CCW) and ⟳ Rotate right (CW), and a step of 1°, 5°, 15°, 45°, 90° or any number you type. Q and E on the keyboard turn it too.


### Mirroring

Turn & mirror in the Inspector mirrors any piece – flats, boxes, hinged flats and doors, stairs, furniture, plants, cloths, and pieces from the library or Build Custom Piece:

- ⇋ Mirror left / right (Mirror X) swaps its left and right. Doors and hinged flats change sides, openings move across, and stairs turn the other way.
- ⇵ Mirror front / back (Mirror Z) swaps its front and back.
- ⇅ Flip upside down (Mirror Y) turns it over, still standing on the stage floor.

The ⇋ button at the top right of the 3D view mirrors left to right in one click.

Right-click any set piece – in the 3D view or in the Scene outliner – for a menu with Mirror left / right, Flip upside down, Mirror front / back and Not mirrored (a tick shows what is on), Rotate left and Rotate right by the step, and Open / Close for pieces with doors or hinged flats. Right-click selects the piece too; dragging with the right button still moves the camera.

Pieces made from words are rebuilt mirrored, part by part, so every hinge, spiral rail and curve is a real mirror image. Stairs on their own simply change direction: mirroring curved stairs curving right makes them curve left, with the railings swapped so they stay on the same side of the curve. Other pieces are drawn mirrored; when an odd number of mirrors is on, Stagecraft turns every face the other way round and works out its shading again, so nothing looks inside out or goes missing. Mirroring never moves a piece off the floor.

The mirror settings are saved with the piece in the scene and in the project, kept when you save a piece to your library, and undone and redone like any other change. In the Text to Object recipe they are under ⇋ Mirror; in words say mirrored (or mirror left, mirror right, flipped, mirror image), mirrored front to back, or upside down.


## Grand pianos, the lighting library, effects and pyrotechnics


### Grand pianos

Two grand pianos are in the Pieces library (Furniture), drawn to scale and standing on the stage floor in gloss black: the Baby grand piano (5 ft, 1.52 m long) and the Concert grand piano (9 ft, 2.74 m long). Each has its lid hinged along the straight side so it opens to the audience, a music desk, three pedals on a lyre, three legs and a matching bench at the keys. In Text to Object say baby grand piano, baby grand, concert grand piano, concert grand or grand piano (6 ft), and add with the lid open, with the lid at half stick, with the lid closed, or no bench.

Select a piano and the Inspector has Lid: Closed, Half stick and Full stick buttons (and a slider); in the recipe there is also bench at the keys. Change the finish with the Finish buttons (Ebony, Mahogany, Walnut, Oak, White, Ivory).


### The lighting library

The Lights tab has a Lighting library in seven groups. Click a fixture, then where it goes (a bar, a boom, the floor, FOH…):

- Follow Spots: 1.2kW and 2kW follow spots and a short-throw LED follow spot.
- Profiles: 19°, 26°, 36° and 50° profiles (ellipsoidal spots), and 15–30° and 25–50° zooms.
- Spotlights: Fresnels – 650W / 150W LED, 1.2kW / 250W LED and 2kW / 400W LED; PCs – 650W / 150W LED, 1.2kW / 250W LED and 2kW / 400W LED; PAR 16, PAR 38, PAR 56, PAR 64 and a Pinspot.
- Floodlights: Cyclorama 4 x 500W / 100W LED, 4 x 1kW / 200W LED and 4 x 2kW / 400W LED; Ground Row in the same three sizes; Single Flood 1 x 500W / 100W LED, 1 x 1kW / 200W LED and 1 x 2kW / 400W LED; Batten Flood 4 x 500W / 100W LED, 4 x 1kW / 200W LED and 4 x 2kW / 400W LED. Each cell of a four-cell flood has its own level and colour (Cells in the Inspector) and lights the stage from its own place.
- Practicals and Effects: a table lamp, standard lamp, chandelier and wall sconce (the lamp goes on the set and is patched into the plot), a neon sign, a strobe, a UV blacklight bar, a mirror ball with pinspot, an LED wash and moving head spots and beams.
- Theatrical Effects: Silk Flames, Laser, Haze and Fog.
- Pyrotechnics: every pyro device and non-pyro stage effect (below).

Every fixture keeps its intensity, colour (gel or colour mixing), beam and DMX patch like any other light.


### Barn doors on Fresnels and PCs

Every Fresnel and PC comes with barn doors. In the Inspector, under Fixture › Barn doors:

- Barn doors attached takes them off or puts them back (as they were).
- turn all four rotates the whole set of doors together round the beam, 0° to 360°.
- Top, Bottom, Left and Right door in hinge each door on its own, from 0° (open flat) to 90° (straight across the beam).
- Open all, Reset (open and straight) and Shutter to a slot (top and bottom in).

The doors are drawn on the front of the lantern, and both the beam and the light on stage are cut cleanly to them as you turn and trim. A lighting cue remembers each fixture's barn doors (with its focus) and glides to the cue's doors in the fade.


### Theatrical effects

- Silk Flames: silk flames on a fan, lit from inside, flickering. Choose the colour (Yellow/Orange, Red, Green, Blue, White) and the flame height.
- Laser: a fan of sweeping beams towards its aim point in Red, Green, Blue, or RGB colour mixing. Beams show up best with haze.
- Haze and Fog: the hazer and fogger; their level sets how thick it is, and haze brings out every beam.


### Pyrotechnics and non-pyro stage effects

Pyrotechnic devices, with their colours or effects:

- Gerb: Silver, Gold.
- Mine and Comet: Red, Green, Blue, Gold, Silver, Orange, Pink, Purple, Glitter.
- Airburst (hung overhead): Silver, White, Glitter, Confetti, Smoke.
- Flash Pot: White, Red, Green, Yellow.
- Smoke Puff: White, Red, Green, Yellow, Blue, Purple, Black.
- Coloured Cookies: Red, Yellow, Green, White, Grey.
- Flame Projector and Fireball: Yellow/Orange, Red, Green, Blue, White.
- Line Rocket (along a line to its aim point): White, Silver, Red, Green, Blue, Yellow, Orange, Purple, Pink.
- Maroon, by size: Micro, Small, Medium, Large, Giant.
- Squib, with or without Include Blood Pack.
- Microdet.

Non-pyro effects:

- Cold Spark (non-pyro): White, Silver, Gold.
- CO2 Jet (non-pyro): set its height and duration.
- Confetti Cannon (non-pyro): Paper – Black, White, Red, Blue, Green, Yellow, Orange, Pink, Purple, Rainbow; or Metallic – Gold, Silver, Rose Gold, White, Black, Light Blue, Dark Blue, Teal, Green, Purple, Magenta, Red, Pink, Orange, Rainbow.

Each device has a height and a duration in the Inspector. It plays whenever its level is up – put it in a lighting cue and press GO (Space) in the Show Player, or set its level in a scene – and ▶ Preview in the Inspector plays it once without changing anything. It plays in the 3D view and in the Live Stage window.

Show safety zones round pyrotechnics (in the Lighting library and the Inspector) draws a dashed circle on the floor round each device, with its height envelope: red for pyrotechnics, amber for non-pyro effects. The sizes are a guide for planning only: pyrotechnics must be designed and fired by a licensed operator to local rules.


## Build Keywords reference

Every word Text to Object understands, in groups. The same list is in the program: press Build Keywords in the Pieces tab, click a word to add it, or press the arrow beside it to try an example. Words in the same row mean the same thing. You can make most words plural, and join any of them with the sizes, directions and materials at the end.

![The Build Keywords guide next to the Text to Object window](manual/images/build-keywords.png)


### Walls & Flats

Straight walls, scenic flats and whole buildings.

| Words | What it does | Example |
| --- | --- | --- |
| box, cuboid | A box, solid or hollow | a box 1m x 2m x 1m |
| cube | A box the same size every way | a cube 1m |
| block, rehearsal block | A plain block | a block |
| wall, partition | A straight wall | a wall 4m x 3m |
| flat, hard flat, hollywood flat, broadway flat, panel | A scenic flat | a flat 1.2m x 2.4m |
| bi parting flats, biparting flats, bi parting flat, double flat doors, double flats, french flats, swinging flats, flat doors, reveal shutters | Two flats hinged at the sides that meet in the middle like doors | bi-parting flats 2.4m wide 2.4m tall opening outward |
| soft flat, french flat | A canvas-covered flat | a soft flat |
| book flat, hinged book flat, two fold, twofold | Two flats hinged down the middle that fold open and shut | hinged book flat 2.4m wide 3m tall with wainscoting and climbing ivy |
| hinged flat, opening flat, swinging flat, swing flat | A flat hinged on one edge that opens like a door | a hinged flat 1.2m x 2.4m hinged on the left opening outward |
| facade, house front, building front | The front of a building, with a door and windows | a facade |
| room, box set, enclosure | Three walls, open to the audience | a room 5m x 4m x 3m |
| house | A building with a door and a roof | a house |
| cabin, cottage, barn | A wooden building with a door and a roof | a cabin |
| shed, hut | A small building | a shed |
| booth, kiosk | A little building for one | a booth |
| tower | A tall square tower | a tower |
| door flat | A flat with a door in it | a door flat |
| window flat | A flat with a window in it | a window flat |
| arch flat, archway flat | A flat with a round-topped opening | an arch flat |
| corner wall, return flat, l shaped wall | Two walls meeting at a corner | a corner wall |
| jogged wall, zigzag wall, jog | A wall that steps in and out | a jogged wall |
| folding screen, dressing screen, room divider, triptych | A hinged screen that stands in a zigzag | a folding screen |
| periaktos, periaktoi | A turning piece with a picture on each side | a periaktos |
| ground row, cut out hills, profile flat | A low cut-out of hills along the back | a ground row |
| half wall, knee wall, pony wall | A low wall with a ledge | a half wall |
| library wall, stately wall, wood panels | A wall of wooden panels | a library wall |
| tudor wall, half timbered wall, timber framed wall | White plaster with dark beams | a tudor wall |
| drystone wall, rubble wall, field wall | A wall of rough stones | a drystone wall |
| ruined wall, broken wall, crumbling wall | A wall falling down at one end | a ruined wall |
| castle wall, battlements, rampart, crenellations | A stone wall with battlements | a castle wall |
| log cabin wall, stacked logs | Stacked logs | a log cabin wall |
| stud wall, bare frame wall | The bare wooden bones of a wall | a stud wall |
| shoji screen, paper screen, shoji | A Japanese paper screen | a shoji screen |
| beamed ceiling, ceiling piece | A ceiling with beams, on posts | a beamed ceiling |


### Curved Pieces

Anything round. Say how far round with an arc in degrees.

| Words | What it does | Example |
| --- | --- | --- |
| curved wall, arc wall, round wall | A wall bent round (90 degrees unless you say) | a curved wall 4m wide 3m tall with a 90 degree arc |
| curved flat | A flat bent round | a curved flat |
| serpentine wall, s curve, serpentine, s curve wall, wavy wall | A wall that curves one way then the other | a serpentine wall 5m wide 2.5m tall |
| bay, bay wall | A wall bulging towards the audience | a bay 2.6m wide with a window |
| alcove, niche | A round recess | an alcove |
| apse | A round recess with half a dome over it | an apse |
| cylinder, drum | A round block | a cylinder 60cm x 1m |
| turret, round tower | A round tower | a turret 1.5m diameter 3m tall with a cone roof |
| rotunda | A ring of columns under a dome | a rotunda |
| curved platform, curved riser, curved rostrum, curved dais | A platform bent round | a curved platform 4m wide 1.2m deep 30cm high |
| revolve, turntable, revolving stage | A round turntable | a revolve 4m diameter |
| disc, disk, round platform | A low round platform | a disc 3m diameter 20cm high |
| ring | A round platform with a hole in it | a ring |
| curved stairs, winding stairs, curved staircase, curved steps, winding staircase | Stairs that turn as they climb | curved stairs 1m wide 1.2m high |
| spiral stairs, spiral staircase | Stairs round a centre pole | spiral stairs 2m diameter 3m high |
| barrel vault, vault | A tunnel with a round top | a barrel vault |
| vaulted ceiling | A round ceiling, hung overhead | a vaulted ceiling |
| dome | Half a ball | a dome 3m diameter |
| cupola | A small dome on little columns | a cupola |
| rounded arch, round arch | An arch with a round top | a rounded arch |
| elliptical arch, flattened arch | A wide arch with a low curve | an elliptical arch |
| curved truss, arched truss | Lighting truss bent round | a curved truss |
| cone | A cone | a cone 80cm x 1.2m |
| ball, sphere, globe | A ball | a ball 60cm |


### Backdrops & Curtains

Cloths and curtains. Backdrops go upstage; borders hang overhead.

| Words | What it does | Example |
| --- | --- | --- |
| backdrop, drop, backcloth | A hung cloth | a backdrop 8m x 5m |
| painted drop, painted backdrop, landscape backdrop | A painted cloth of hills under a sky | a painted drop |
| sky drop, sky backdrop | A painted sky | a sky drop |
| forest backdrop, forest drop, woodland backdrop | A painted wood | a forest backdrop |
| cityscape backdrop, city backdrop, city drop, cityscape, cityscape drop | A city at dusk with lit windows | a cityscape backdrop |
| star drop, led star drop, star cloth, starcloth | A black cloth of tiny lights | a star drop |
| scrim, sharkstooth scrim, gauze, sharks tooth scrim | A see-through cloth | a scrim |
| cyclorama, cyc, cyclorama backdrop | A seamless pale cloth for lighting | a cyclorama 9m x 5m |
| curved cyc, wrap around cyc, curved cyclorama, wrap around cyclorama, curved cyclorama backdrop, curved backdrop | A cyclorama that wraps round the stage | a curved cyclorama 8m wide 5m tall |
| curtain, drape, pleated curtain, house curtain, drapes | A pleated curtain | a pleated red velour curtain 6m wide 4.5m tall |
| traveler, traveller, tab, traveler curtain | A curtain in two halves that draw apart | a traveler |
| leg, masking leg, leg drop | A tall narrow masking curtain | a leg |
| tormentor | A hard black masking flat just behind the arch | a tormentor |
| border, masking border | A short curtain hung overhead to hide the lights | a border |
| teaser | The border nearest the audience | a teaser |
| valance, pelmet | A short gathered curtain across the top | a valance |
| swag | Cloth looped up in scallops | a swag |
| batten, pipe | A pipe hung overhead | a batten |


### Foliage & Nature

Trees, plants and rocks. Give one size and the rest follows.

| Words | What it does | Example |
| --- | --- | --- |
| tree, oak tree, maple tree, apple tree | A spreading tree | an oak tree 3.5m tall with a wide leafy canopy |
| pine tree, fir tree, conifer, christmas tree | A pointed evergreen | a pine tree |
| willow, willow tree, weeping willow | A tree with trailing branches | a willow |
| birch, birch tree, silver birch | A slim tree with a pale trunk | a birch |
| palm tree, palm | A tall trunk with a crown of fronds | a palm tree |
| dead tree, bare tree, winter tree | Bare branches | a dead tree |
| stump, tree stump | A cut tree stump | a stump |
| log, fallen log | A fallen log | a log 1.6m long |
| bush, shrub | A leafy bush | a bush |
| foliage, greenery, shrubbery | A bank of greenery | foliage |
| hedge, boxwood hedge, privet hedge | A clipped hedge | a hedge 2m long |
| topiary, boxwood | A clipped ball on a stem, in a pot | a topiary |
| potted plant, plant, house plant, pot plant | A plant in a pot | a potted plant |
| fern | Arching fronds | a fern |
| grass, lawn, turf | A patch of grass | grass |
| tall grass, long grass | Knee-high grass | tall grass |
| reeds, rushes | Tall reeds with brown heads | reeds |
| flowers, flower bed | Flowers in a wooden border | flowers |
| vine, ivy, creepers, creeper | Trailing stems and leaves, for a wall or an arch | a brick wall 3m x 2.4m with ivy |
| hanging foliage, hanging plant, garland | Greenery trailing from overhead | hanging foliage |
| rock, boulder | A rough boulder | a rock 1m wide |
| cliff, stone outcrop, outcrop, rock face | A stack of rough rock | a cliff |


### Platforms & Wagons

Things to stand on.

| Words | What it does | Example |
| --- | --- | --- |
| platform, rostrum, rostra, deck, staging, level | A raised platform | a platform 2.4m x 1.2m x 0.4m |
| riser | A low platform | a riser 2m x 1m x 20cm |
| stage | A large platform | a stage 4m x 3m x 0.6m |
| dais | A low platform for a throne | a dais |
| plinth | A block to stand something on | a plinth |
| steeldeck, metrodeck | A deck on steel legs | a steeldeck |
| orchestra pit filler, pit filler | A deck to cover the orchestra pit | an orchestra pit filler |
| balcony | A raised gallery on posts, with a rail | a balcony 3m x 1.2m x 2.4m |
| wagon, truck, bandwagon | A platform on wheels | a wagon 2.4m x 1.2m |
| bleachers, tiered seating, choir risers, grandstand | Rows of steps to sit or stand on | a bleachers |
| amphitheatre steps, amphitheater steps | Half-round steps spreading to the audience | an amphitheatre steps |
| ziggurat, stepped pyramid, step pyramid | A pyramid of steps | a ziggurat |
| landing, stair landing | A small deck on legs with a back rail | a landing |
| catwalk, walkway | A high walkway with rails both sides | a catwalk |
| mezzanine, gallery, loft | An upper floor on posts, with stairs | a mezzanine |
| footbridge, bridge, arched bridge | A humped bridge with rails | a footbridge |
| drawbridge | A plank bridge on chains under a stone gate | a drawbridge |
| jetty, pier deck, dock, boardwalk | A wooden landing place on posts | a jetty |


### Stairs & Arches

Ways up, ways through and what holds them up.

| Words | What it does | Example |
| --- | --- | --- |
| stairs, stair, staircase, stairway | A flight of stairs (with handrails over 75 cm high) | stairs 1m wide and 0.9m high |
| steps, step, step unit, stair unit | The same; a number sets how many | 5 steps 1m wide |
| ramp, incline | A slope | a ramp 1.2m wide 2.4m long 0.4m high |
| rake, raked stage, raked platform | A wide, gentle slope | a rake |
| cheek wall | The solid sloping side of a flight of steps | a cheek wall |
| balustrade, banister, baluster | A rail on turned posts | a balustrade 2m long |
| handrail, railing, rail | A plain rail on posts | a handrail |
| parapet | A low wall along an edge | a parapet |
| arch | An arch to walk through | an arch 2m wide and 3m tall |
| archway | An arch; in a wall, a doorway with a round top | a wall 3m x 2.8m with an archway |
| gothic arch, pointed arch | An arch with a pointed top | a gothic arch |
| proscenium, proscenium arch | A grand frame round the stage | a proscenium |
| frame | An empty frame | a frame 1.2m x 2.2m |
| portal | A tall frame to walk through | a portal |
| picture frame | A frame for a picture | a picture frame |
| column, pillar | A column with a base and a top | a column 3m tall |
| pilaster | A flat column against a wall | a pilaster |
| pedestal | A stand for a statue or vase | a pedestal |
| post | A square post | a post |
| beam | A timber beam overhead | a beam |
| lintel, header | A piece across the top of an opening | a lintel |
| truss | A lighting truss | a truss |
| l shaped stairs, quarter turn stairs, corner stairs | Stairs that turn a corner at a landing | a l shaped stairs |
| switchback stairs, u shaped stairs, half turn stairs, dogleg stairs | Up, a landing, then back the other way | a switchback stairs |
| t shaped stairs, split stairs, bifurcated stairs, imperial stairs | One flight that splits left and right | a t shaped stairs |
| double stairs, double staircase | A flight from each side up to a middle landing | a double stairs |
| horseshoe stairs, horseshoe staircase | Two curved flights meeting at the top | a horseshoe stairs |
| grand staircase, sweeping staircase, ballroom stairs | Wide stairs that flare out, with carpet and banisters | a grand staircase |
| winder stairs, winders, kite stairs | Stairs that turn a corner on wedge-shaped treads | a winder stairs |
| helical stairs, helical staircase, open spiral staircase | A spiral with no pole in the middle | a helical stairs |
| floating stairs, open stairs, cantilever stairs | Treads with nothing between them, on one beam | a floating stairs |
| paddle stairs, space saver stairs, alternating tread stairs | Very steep stairs, a half tread for each foot | a paddle stairs |
| stoop, front steps, porch steps | Steps up to a front door, with iron rails | a stoop |
| escape stairs, backstage stairs, get off stairs | Off-stage steps with rails and a top landing | an escape stairs |
| fire escape, fire stairs | Iron balconies and ladders up a building | a fire escape |
| ladder, leaning ladder | A ladder leaning back | a ladder |
| stepladder, step ladder | A folding ladder that stands on its own | a stepladder |
| ships ladder, ship ladder, companionway | A steep ladder-stair with rails | a ships ladder |
| newel post | The post at the foot of a banister | a newel post |
| spiral ramp, helical ramp | A slope winding round a drum | a spiral ramp |
| gangway, gangplank | A sloping walkway with rope rails | a gangway |


### Arches & Columns

Famous arches, columns and ruins.

| Words | What it does | Example |
| --- | --- | --- |
| horseshoe arch, moorish arch, keyhole arch | A round arch that pinches in at the bottom | a horseshoe arch |
| ogee arch, onion arch, arabian arch | An S-curved arch with a pointed tip | an ogee arch |
| trefoil arch, clover arch | A church arch with three lobes | a trefoil arch |
| tudor arch | A low, wide pointed arch | a tudor arch |
| segmental arch, shallow arch, bridge arch | A wide arch with a gentle curve | a segmental arch |
| parabolic arch, catenary arch | A tall smooth modern arch | a parabolic arch |
| moon gate, moon door, circle doorway | A round hole to walk through | a moon gate |
| torii gate, torii, japanese gate | A red Japanese gate | a torii gate |
| triumphal arch, roman arch, victory arch | A monument with one big arch and two small | a triumphal arch |
| palladian arch, venetian arch, serliana | A round arch with a square opening each side | a palladian arch |
| arcade, row of arches, cloister | A row of arches | an arcade |
| loggia, covered gallery | A row of arches with a wall and roof behind | a loggia |
| ruined arch, broken arch, ruins | A crumbling arch and fallen stones | a ruined arch |
| trilithon, standing stones, stonehenge | Two great stones with one across the top | a trilithon |
| colonnade, row of columns | A row of columns under a beam | a colonnade |
| doric column, greek column, fluted column | A plain fluted column | a doric column |
| ionic column, scroll column | A column with scrolls at the top | an ionic column |
| corinthian column, leafy column | A column with leaves at the top | a corinthian column |
| twisted column, barley twist column, solomonic column | A column like a corkscrew | a twisted column |
| half column, engaged column | Half a round column, against a wall | a half column |
| broken column, ruined column | A snapped column and fallen stones | a broken column |
| obelisk | A tall tapering stone with a gold tip | an obelisk |
| pier, square column, gatepost | A square stone post with a cap | a pier |
| buttress | A stepped stone support against a wall | a buttress |
| flying buttress | A stone prop arching up to a wall | a flying buttress |


### Doors & Windows

Doors and windows ready to stand in a set.

| Words | What it does | Example |
| --- | --- | --- |
| stable door, dutch door, split door | A door whose top and bottom open separately | a stable door |
| saloon doors, swing doors, batwing doors | Western bar doors | a saloon doors |
| revolving door | A hotel door that turns | a revolving door |
| sliding doors, patio doors | Two big panes that slide | a sliding doors |
| barn door, sliding barn door | A plank door hung from a rail | a barn door |
| garage door, roller door | A wide panelled door | a garage door |
| castle door, dungeon door, church door | Heavy planks in a stone arch | a castle door |
| cell door, prison bars, jail door | Iron bars that swing open | a cell door |
| trap door, trapdoor, hatch | A hatch with a lid that lifts | a trap door |
| bay window | A window that juts out on three sides | a bay window |
| bow window | A window that curves out | a bow window |
| sash window, sliding sash | A window in two halves that slide | a sash window |
| leaded window, lattice window, diamond window | Little diamond panes | a leaded window |
| stained glass window, church window | Coloured glass under a pointed arch | a stained glass window |
| lancet window | A narrow pointed window | a lancet window |
| arrow slit, arrow loop, castle window | A narrow slit in a stone wall | an arrow slit |
| fanlight, sunburst window, transom window | A half-round window for over a door | a fanlight |
| picture window | One wide window | a picture window |
| shop front, shop window, storefront | A shop with a door and two windows | a shop front |
| window seat, window nook | A cushioned seat under a window | a window seat |
| skylight, roof window | A glass pyramid for a roof | a skylight |


### Roofs & Buildings

Roofs to put on top, and towers, tents and shelters.

| Words | What it does | Example |
| --- | --- | --- |
| gambrel roof, barn roof | A barn roof: two slopes each side | a gambrel roof |
| mansard roof, french roof, parisian roof | A steep Paris roof with little windows | a mansard roof |
| butterfly roof, v roof | A roof that dips in the middle | a butterfly roof |
| saltbox roof, catslide roof | One short slope and one long | a saltbox roof |
| sawtooth roof, factory roof | A row of factory slopes with glass | a sawtooth roof |
| thatched roof, thatch roof, cottage roof | A thick straw roof | a thatched roof |
| spire, steeple, church spire | A tall point for a tower | a spire |
| onion dome, russian dome | A bulging pointed dome | an onion dome |
| chimney, chimney stack, chimney pots | A brick stack with pots | a chimney |
| dormer, dormer window, attic window | A little window that sticks out of a roof | a dormer |
| pediment, temple top | A triangle for over columns or a door | a pediment |
| awning, shop awning | A striped cloth over a door or window | an awning |
| portico, temple front, temple, greek temple | Columns, steps and a triangle on top | a portico |
| porch, veranda, verandah | A roofed deck for the front of a house | a porch |
| gazebo, bandstand, summerhouse | An eight-sided garden shelter | a gazebo |
| pavilion, kiosk roof, shelter | A roof on four posts | a pavilion |
| pergola, arbour, arbor | Beams overhead with climbing leaves | a pergola |
| greenhouse, conservatory, glasshouse | A glass house | a greenhouse |
| market stall, stall, street stall | A counter under a striped cover | a market stall |
| marquee, tent | A cloth tent with an open front | a marquee |
| tepee, tipi, wigwam | A cone tent on poles | a tepee |
| thatched hut, round hut, mud hut | A round hut with a straw roof | a thatched hut |
| bell tower, belfry, campanile | A tower with a bell in the top | a bell tower |
| clock tower | A tower with a clock | a clock tower |
| castle tower, fort tower | A round stone tower with battlements | a castle tower |
| watchtower, lookout tower, guard tower | A lookout on legs, with a ladder | a watchtower |
| lighthouse | A red and white lighthouse with a lamp | a lighthouse |
| windmill | A mill with four sails | a windmill |
| minaret | A slim tower with a balcony | a minaret |
| pagoda | A tower of curling roofs | a pagoda |


### Fences & Features

Fences, gates, fireplaces, fountains and trim.

| Words | What it does | Example |
| --- | --- | --- |
| fireplace, hearth | A fire in a stone surround | a fireplace |
| mantelpiece, mantel, fire surround | The shelf and sides of a fireplace | a mantelpiece |
| throne, kings chair | A king's chair | a throne |
| altar | A church altar with candles | an altar |
| pulpit | A raised place to preach from | a pulpit |
| wishing well, stone well, village well | A stone well with a little roof | a wishing well |
| fountain | A tiered fountain with water | a fountain |
| statue, monument | A robed figure on a block | a statue |
| gravestone, headstone, tombstone | A rounded gravestone | a gravestone |
| tomb, sarcophagus, crypt | A stone coffin | a tomb |
| juliet balcony, balconet | A shallow balcony with iron rails | a juliet balcony |
| signpost, finger post | A post with pointing signs | a signpost |
| finial | A turned ornament for the top of a post | a finial |
| urn, garden urn | A stone vase | a urn |
| crown moulding, crown molding, ceiling moulding | Fancy trim for the top of a wall | a crown moulding |
| skirting board, baseboard | Trim for the foot of a wall | a skirting board |
| ceiling beams, rafters, exposed beams | A row of beams to hang overhead | a ceiling beams |
| scaffolding, scaffold | Steel poles and planks | a scaffolding |
| ships mast, mast, sail | A mast with a square sail | a ships mast |
| picket fence | A white garden fence | a picket fence |
| farm fence, post and rail fence, ranch fence | Posts and three rails | a farm fence |
| iron fence, spiked fence, park railings | Black iron railings with spikes | an iron fence |
| chain link fence, wire fence, mesh fence | See-through wire mesh | a chain link fence |
| palisade, stockade, stake fence | Pointed logs side by side | a palisade |
| trellis, lattice, garden lattice | A wooden grid for climbing plants | a trellis |
| garden gate, picket gate | A small gate that swings | a garden gate |
| iron gates, manor gates, park gates | Grand iron gates between stone posts | an iron gates |


### Openings & Roofs

Cut openings into a box or a wall, and put a roof on it.

| Words | What it does | Example |
| --- | --- | --- |
| door, entrance door | A doorway with a frame and a door that opens | a wall 3m x 2.6m with a door |
| double door, double doors, french doors | Two doors side by side | a wall 4m x 2.8m with double doors |
| doorway, entrance, exit | A doorway with no door | a wall 3m x 2.6m with a doorway |
| arched doorway | A doorway with a round top | a wall 3m x 2.8m with an arched doorway |
| window, casement | A window with glass | a wall 3m x 2.6m with two windows |
| arched window, gothic window | A window with a round top | a wall 3m x 2.8m with an arched window |
| rose window, round window, porthole | A round window | a stone wall 4m x 4m with a rose window |
| shutter, shutters | Shutters either side of a window | a wall 3m x 2.6m with a window and shutters |
| opening, cutout, hole | A plain hole | a wall 3m x 2.6m with an opening 1m x 1m |
| reveal | A deep lining, so the wall looks thick | a wall 3m x 2.6m with a doorway and reveal 30cm |
| jamb, casing, molding, framed | A frame round an opening | a wall 3m x 2.6m with a doorway and casing |
| sill | How high a window's bottom edge is | a wall 3m x 2.6m with a window, sill 90cm |
| wainscoting, panelling, dado | Panels along the bottom of the walls | a wall 4m x 3m with wainscoting |
| hollow | Walls with a space inside | a hollow box 2m x 2m x 2m |
| open front, open back, open top | Leave a side out | a box 2m x 1m x 2.2m with an open front |
| triangular roof, gable roof, pitched roof, peaked roof, house style roof | Two slopes and a triangle at the front | a box 2m x 2m with a triangular roof |
| hip roof, hipped roof | Four slopes | a box 3m x 2m with a hip roof |
| pyramid roof | Four slopes to a point | a box 2m x 2m with a pyramid roof |
| cone roof, conical roof | Round and pointed | a cylinder 1.5m diameter and 3m tall with a cone roof |
| sloped roof, shed roof, lean-to roof | One slope, high at the back | a box 2m x 2m with a sloped roof |
| flat roof | A flat slab | a box 2m x 2m with a flat roof |
| steep / low | A steeper or flatter roof | a box 2m x 2m with a steep roof |
| overhang | How far the roof sticks out | a box 2m x 2m with a gable roof overhang 20cm |
| cornice | A moulding along the top | a wall 4m x 3m with a cornice |
| bevel | A sloping edge round the top | a box 1m x 1m x 1m with a 10cm bevel |


### Stairs, Hinged Flats & Set Dressing

Turn curved stairs left or right, size the steps, add banisters; hinge flats so they open and shut; dress them with wallpaper and plants; mirror anything. On stage, turn any piece left or right with the yellow ring, Alt + drag or the ⟲ / ⟳ buttons, and mirror it from the Inspector.

| Words | What it does | Example |
| --- | --- | --- |
| curving left, curve left, turn left, turning left, left-hand stairs, anticlockwise | Curve Left: climbing from the bottom step, the stairs bend to your left (anticlockwise from above). Curved, spiral, L-shaped, winder, switchback and helical stairs | curved stairs curving left 2m tall |
| curving right, curve right, turn right, turning right, right-hand stairs, clockwise | Curve Right: climbing, the stairs bend to your right (clockwise from above). The usual way | l shaped stairs 2.6m tall turning right |
| mirrored, mirror left, mirror right, flipped, mirror image | Mirror it left to right: doors and hinges change sides, stairs turn the other way | a wall 3m x 2.4m with a door on the left mirrored |
| mirrored front to back, flipped front to back | Mirror it front to back | a box 2m x 2m x 2m with a door in the front mirrored front to back |
| upside down, flipped vertically | Turn it upside down, still standing on the floor | an arch 2m wide and 3m tall upside down |
| step height, riser height | How high each step is; the number of steps follows the height | stairs 1m wide 1.08m high step height 18cm |
| step length, tread depth | How deep each step is (curved stairs: along the middle of the flight) | curved stairs 2m high tread depth 30cm |
| banister, banisters, balustrade, turned balusters | Turned timber balusters with newel posts | stairs 1m wide 1.2m high with banisters |
| railing, handrail, modern rail | A timber handrail on slim iron balusters | stairs 1m wide 1.2m high with a modern rail |
| pipe rail, stage pipe, pipe railings | Steel pipe rails, for backstage and escape stairs | stairs 1m wide 1.8m high with pipe rails |
| on both sides, on the left, on the right, both railings | Which side the railings go on, as you climb | curved stairs curving right 3m tall with banisters on both sides |
| hinged on the left, hinged on the right | The edge a hinged flat swings on | a hinged flat 1.2m x 2.4m hinged on the left |
| two flats meeting in the middle, 2 hinged flats, double flat doors, french flats | On a box: two flats hinged on the corners that meet in the middle like doors | box 3m x 2m with 2 hinged flats in the front meeting in the middle |
| open outward, outward opening, open inward | Which way doors and flats swing | bi-parting flats 2.4m wide 2.4m tall opening outward |
| wallpaper, damask, floral, striped, brick veneer, peeling, scenic paint | Wallpaper or a wall treatment on a flat or a box | a wall 3m x 2.4m with striped wallpaper |
| inside, outside | Which side the wallpaper goes on (boxes: inside; flats: front) | a room 4m x 3m x 2.6m with damask wallpaper inside |
| with plants, potted plants | Potted plants either side of the way in | a wall 3m x 2.4m with a door and potted plants |
| climbing ivy, hanging vines, ivy | Ivy draped along the top and climbing up one end | a flat 2.4m x 3m with climbing ivy |
| window box, window boxes | Flowers in a box under each window | a wall 3m x 2.6m with two windows and window boxes |
| ferns, shrubs | Ferns along the foot | a wall 3m x 2.4m with ferns |
| dressed, set dressed | Wallpaper and potted plants in one word | a dressed box 2m x 2m x 2.4m with a door |


### Furniture & Props

Things to sit on, eat at and hide in.

| Words | What it does | Example |
| --- | --- | --- |
| table | A table with four legs | a table 1.4m x 80cm x 75cm |
| round table | A round table | a round table |
| desk, writing desk | A desk with drawers | a desk |
| workbench | A heavy bench to work at | a workbench |
| counter, shop counter | A shop counter | a counter |
| bar | A bar with a foot rail | a bar |
| curved bar, curved counter | A bar bent round | a curved bar |
| chair, dining chair | A chair | a chair |
| armchair | An upholstered armchair | an armchair |
| stool, bar stool | A stool | a stool |
| bench | A bench to sit on | a bench |
| curved bench | A bench bent round | a curved bench |
| pew | A church pew | a pew |
| sofa, couch, settee | A sofa | a sofa |
| baby grand piano, baby grand | A 5 ft (1.52 m) grand piano with its bench; lid open, at half stick or closed | a baby grand piano with the lid at half stick |
| concert grand piano, concert grand | A 9 ft (2.74 m) grand piano with its bench | a concert grand piano with the lid open |
| grand piano, piano | A 6 ft (1.8 m) grand piano with its bench | a white grand piano with the lid closed and no bench |
| bed | A bed with a headboard | a bed |
| bookshelf, bookcase, shelving, shelves | Shelves of books | a bookshelf |
| cabinet, cupboard, dresser | A cupboard with doors that open | a cabinet |
| wardrobe | A tall cupboard | a wardrobe |
| crate | A wooden crate | a crate 60cm |
| barrel, cask, keg | A barrel with iron hoops | a barrel |
| chest, treasure chest | A chest with a lid that opens | a chest |


### Dimensions, Curves & Stage Directions

Sizes in any unit, how far round, and where. With no unit, sizes are in metres (or feet, if you work in feet).

| Words | What it does | Example |
| --- | --- | --- |
| m, cm, mm | Metres, centimetres, millimetres | a box 100cm x 2m x 900mm |
| ft, in | Feet and inches (also 6'6") | a flat 4ft x 8ft |
| W x D | Width x depth (walls, arches and cloths: width x height) | a box 1m x 2m |
| W x D x H | Width x depth x height | a box 1m x 2m x 2.4m |
| wide, width | Width, across the stage | a box 2m wide 1m deep 1m high |
| deep, depth | Depth, front to back | a box 2m wide 1m deep 1m high |
| long, length | Length | a wall 3m long and 2.4m tall |
| tall, high, height | Height | a wall 3m wide and 2.4m tall |
| thick, wall thickness | Thickness of a wall | a wall 3m x 2.4m and 10cm thick |
| diameter, across | Distance across something round | a cylinder 1m diameter and 2m tall |
| radius | Distance from the middle of a curve to the outside | a curved wall radius 3m and 2.5m tall |
| arc, deg, degrees, degree arc | How far round it curves: 90 is a quarter circle, 360 all the way | a curved wall 4m wide 3m tall with a 120 degree arc |
| curve, curved | Bends a wall, platform, cyc or stairs | a curved wall 4m x 3m |
| semicircle, quarter circle, full circle | 180, 90 or 360 degrees | a semicircle platform 3m wide 30cm high |
| convex, concave | Curves towards the audience (or away, as usual) | a convex curved wall 3m x 2.5m |
| chord | Straight across the ends of a curve | a curved wall chord 4m and 3m tall |
| hung at, trim | Height of its bottom edge off the stage | a border 8m wide hung at 4m |
| small / big, tall, wide | Smaller or bigger than usual, with no size | a big rock and a small bush |
| front, downstage, DS | The audience's side | a box 2m x 2m with a door in the front |
| back, upstage, US | The side furthest from the audience | a box 2m x 2m with a door in the back |
| stage left, SL, right | The audience's right | an oak tree stage left |
| stage right, SR, left | The audience's left | an oak tree stage right |
| center, CS, center stage, middle | In the middle | a wall 4m x 3m with a door in the center |
| both sides, all sides | Left and right, or all round | a box 2m x 2m with a window on both sides |
| top, bottom | The top or the underside | a box 1m x 1m x 1m with an opening in the top |
| on top | Put one part on another | a platform 2m x 2m x 0.5m with a column on top |
| corners | One at each corner | a platform 3m x 3m x 0.4m with columns at the corners |
| on deck, on floor, grounded | Stands on the stage | a box 1m x 1m x 1m on deck |


### Materials

What it's made of. Put these before what they describe: a red door, brick walls.

| Words | What it does | Example |
| --- | --- | --- |
| wood, wooden, luan, plywood | Wood or ply | a wooden box 1m x 1m x 1m |
| timber, pine, oak | Natural timber | a timber wall 3m x 2.4m |
| bark | Tree bark | a bark column 3m tall |
| foliage, leaves, moss, grass | Green and leafy | a moss wall 3m x 2.4m |
| leafy, dense, lush | More leaves (or more stars) | a leafy bush 1.2m wide |
| sparse, thin | Fewer leaves | a sparse birch tree |
| wide canopy | A spreading tree | an oak tree 4m tall with a wide canopy |
| muslin, canvas | Plain stage cloth | a muslin backdrop 8m x 5m |
| velour, velvet | Heavy curtain cloth | a black velour curtain 4m x 4m |
| pleated | Fuller folds | a pleated blue curtain 5m x 4m |
| sheer, see-through, translucent | See-through, like gauze | a sheer white curtain 4m x 4m |
| sky / hills / forest / city / stars | What's painted on a backdrop | a backdrop 8m x 5m with a sky |
| brick | Brick red | a brick wall 3m x 2.4m |
| stone, concrete, marble | Stone grey | a stone column 3m tall |
| plaster, stucco | Pale plaster | a plaster wall 3m x 2.4m |
| metal, iron | Metal | a metal platform 2m x 1m x 1m |
| steel | Dark steel | a steel frame 2m x 2.4m |
| glass | Glass | a glass wall 2m x 2.4m |
| fabric, cloth, upholstered | Upholstery or cloth | a red fabric sofa |
| painted | Painted wood | a painted flat 1.2m x 2.4m |
| colours, red, orange, yellow, green, blue, purple, pink, brown, black, white, grey, cream, beige, gold, silver, teal, navy, maroon | Before what they describe | a red box 1m x 1m x 1m with a blue door |
| dark / light | A darker or lighter colour | a dark green wall 3m x 2.4m |


### Ready-to-run descriptions

- create a box 1m x 2m with a door in the front and a house style triangular roof
- curved wall 4m wide 3m tall with a 90 degree arc and arched doorway
- curved cyclorama backdrop 8m wide 5m tall
- pleated red velour curtain 6m wide 4.5m tall
- oak tree 3.5m tall with wide leafy canopy and a boxwood hedge 2m long
- a brick wall 4m wide and 3m tall with a door in the centre and two windows
- a platform 3m x 2m x 0.6m with stairs on the left and a ramp on the right
- a room 5m x 4m x 3m with a door on the left and a window in the back
- a round tower 1.5m diameter and 3m tall with a cone roof and a door
- forest backdrop 9m wide 5m tall
- spiral stairs 2m diameter 3m high
- a stone gothic arch 2m wide and 3m tall with ivy
- curved stairs curving right 3m tall with banisters on both sides
- box 3m x 2m with 2 hinged flats in the front meeting in the middle that open outward, floral wallpaper inside and potted plants
- hinged book flat 2.4m wide 3m tall with wainscoting and climbing ivy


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
- File › Export building plans for set pieces saves a printable A3 PDF for the set in this scene: a contents sheet, then one sheet per set piece with its plan, front elevation and side elevation drawn to a standard scale (third-angle projection), the overall sizes, a 3D view and a parts / cut list. Identical pieces share one sheet with the quantity to make. Walls, flats and decks also get suggested framing (70×35 timber stiles, rails and toggles at 900 mm or less, drawn dashed on the front elevation) and the plywood sheets to skin them. Sizes are in millimetres, or feet and inches when ft is switched on.
- To draw just one piece, select it and press Building plan (PDF) in the Inspector.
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
- Right-click a piece – its menu: mirror, rotate left / right, open / close.
- Alt + drag on a piece – turn it left or right (Shift snaps to the step). Dragging the yellow ring does the same.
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

Stagecraft is a Rust workspace. The text-to-object generator (crates/objectgen) has no screen code: it turns words into a recipe and a recipe into building blocks, and is tested on its own. Everything it can build is in one list (lexicon.rs), which the parser, the in-program guide, this manual's tables and the tests all share; curves.rs, cloth.rs, nature.rs and furniture.rs build the scenic pieces. Nothing is downloaded and no other program is used. cargo run -p stagecraft-objectgen --example keywords prints the tables in this manual. The show-control engine (crates/showcontrol) is separate from the set, scenes and drawing: it holds the workspace, cue lists, carts, cues, group cues, venue connection profiles and the cue state machine, and answers with instructions that the app carries out with its own sound mixer, stage moves, lighting fades, DMX and network senders. docs/ARCHITECTURE.md describes it in detail.


### Bumping the version

- Windows: powershell -ExecutionPolicy Bypass -File scripts\\bump-version.ps1 minor (or patch, major, or an exact number such as 1.2.3; add -Pre beta.1 for a pre-release).
- macOS / Linux: scripts/bump-version.sh minor.

This changes the version everywhere at once (Cargo.toml for every crate, Cargo.lock, the Windows program details, any package.json or tauri.conf.json) and starts a new section in CHANGELOG.md from the commits since the last version. Then edit that section into plain sentences.


### Checking a release

- Windows: powershell -ExecutionPolicy Bypass -File scripts\\check.ps1
- macOS / Linux: scripts/check.sh

This runs every test – the text-to-object generator (every word in the lexicon, metric and imperial sizes, angles and radii, door cut-outs, roofs, curved walls and arches, backdrops, curtains and scrims, trees and hedges), the library, placing and undo, the cue state machine and sequencing, local sound playback through the mixer, the OSC bridge, DMX in and out, the windows' shared show state – then a release build and this manual (cargo run -p stagecraft-manual --release makes docs/Stagecraft-3D-Manual.pdf and docs/MANUAL.md from docs/manual/manual.txt).


### Publishing to GitHub

- Build every Windows and Linux download: powershell -ExecutionPolicy Bypass -File packaging\\build-all.ps1 (the files go into releases/v<version>).
- Commit and push: git add -A, then git commit -m "Stagecraft 3D v<version>", then git push origin main. GitHub publishes the release from the releases folder and adds the Mac version.
- Or tag it: git tag -a v<version> -m "Stagecraft 3D v<version>", then git push origin v<version>. The Release from tag workflow tests, builds Windows, Linux and Mac versions, adds the manual and publishes the release.
- Check on it: gh run list, gh run watch, gh release view v<version>.
- Earlier releases are never overwritten: a version that already has a release is left alone, and the build scripts refuse to write over an existing releases/v<version> folder.
- If the Mac build couldn't get a machine: gh workflow run macos.yml -f tag=v<version>.

RELEASING.md has the full step-by-step guide.


### Every earlier version

No version is ever deleted. Each has a git tag (v0.4.0 … v0.16.0), its Windows and Linux files in releases/v<version>, and its GitHub release with every download. To see them, or rebuild one in a separate folder without touching your copy:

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
