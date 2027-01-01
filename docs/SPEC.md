# Titubo

## Goal
A toy for watching evolution work: draw a creature, watch a hundred copies flail, fall and eventually walk, then race it against other creatures. A portfolio project on GitHub; ten minutes of fun is enough. Version 1.0 is finished when a user can draw a creature, train it, save it and race it, on built-in or self-made tracks, from a Windows or Linux download.

## Features

### Creatures
- A creature is one round head and 1 to 16 straight bones forming a tree rooted at the head: everything connected, no closed loops.
- Each bone has one muscle at the joint with its parent (the head is the parent of the bones attached to it). Joint angles are limited.
- Bone length is limited (0.2 m to 2 m) so physics stays stable.
- Four presets: biped, dog, caterpillar, and an odd three-legged one.

### Brain and evolution
- One small neural network per creature, hand-written (no ML library). Its size follows the body.
- Inputs: a rhythm clock (sine and cosine), the head's tilt, every joint angle, ground contact of every limb end, ground height at a few points ahead.
- Outputs: a target for every muscle. Muscle strength and speed are capped.
- A population of about 100 evolves. Each generation every member makes one attempt in its own world.
- An attempt ends when the head touches the ground, when time runs out, or when the creature has stopped making progress.
- Score is the distance covered along the track, minus a small cost for muscle effort, so that vibrating does not pay.

### Creatures screen
- The app opens here. Saved creatures and the presets are cards with a portrait; each can be sent to training, saved ones renamed or deleted.
- Drawing a new creature opens from here.

### Training screen
- Shows the training creature and nothing else; it trains only while this screen is open.
- The whole population is drawn as faint ghosts and the leader solid; the camera follows the leader, with pan and zoom.
- Speed slider, pause, restart training (with confirmation).
- A simple chart of the best distance per generation.

### Drawing
- Start from the head; drag from the head or a joint to add a bone, freehand or as a straight line (a toggle, or Shift). The stroke as drawn is kept and used to draw the bone, while physics uses the straight segment between its ends.
- Delete a bone (with everything hanging from it), undo, clear.
- An invalid creature cannot be saved or trained, and the screen says why.

### Saving
- A saved creature is one file: name, skeleton, strokes, best brain, generation count and chart.
- Training the current creature is saved after every generation and resumed on the next launch.
- Loading resumes evolution from the saved brain. Changing the skeleton discards the brain.
- Files live in a `save` folder in the directory the app is started from. An unreadable file is moved aside, not overwritten.

### Tracks
- The whole track is on screen, with a block under each piece; scroll zooms, dragging the empty stage pans. Heights are drawn taller than they are, and the screen says how much.
- A block is clicked to pick its piece, dragged to reorder it, and stretched by its right edge. A handle on the ground sets the height. Exact values have sliders.
- New pieces are clicked in from a palette (after the picked one) or dragged to their place.
- A track is a sequence of pieces: flat, hill, steps up, steps down, rubble. Each has an adjustable length and height within limits that keep it passable.
- Two presets: Flat, and Mixed (the default: flat first, then hills, then steps and rubble, so it gets harder with distance).
- The Tracks screen builds and deletes custom tracks and picks the training track. Changes are saved as they are made and can be undone; changing a preset makes a copy. Changing the track keeps the brain and starts a new chart.

### Races
- Pick 2 to 6 saved creatures and any track. No training happens and creatures do not collide.
- Each is driven by its saved brain. The first to reach the end wins; after a time limit, or if all have fallen, the rest rank by distance.

## Out of scope
- Replaying champions of past generations.
- Web build, Android, sound.
- Closed loops in skeletons, user-placed muscles, joint types.
- Free-hand drawing of the ground.
- A dark theme.

## Technical decisions
- Rust, `eframe`/`egui`, `egui_plot`, `rapier2d`, `serde`/`serde_json`, `fastrand`.
- A library crate with no UI code plus the app binary, so learning can be tested headlessly.
- Units are meters and seconds; the physics step is fixed, so a saved brain walks the same way every time on the same build.
- Populations are simulated in parallel with the standard library's scoped threads.
- Desktop builds and a release workflow like Motio's: Windows installer and zip, AppImage, deb, rpm.
- MIT license.
