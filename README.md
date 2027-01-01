# Titubo

<p align="center">
    <img src="assets/icon/icon.svg" alt="Titubo icon" width="25%">
</p>

Draw a 2D creature out of bones and watch a small neural network learn to walk it.

## Overview

A creature is a round head with 1 to 16 bones hanging from it, and a muscle at every joint. A hundred copies of it start on the same track, each driven by its own hand-written neural network. The network sees a rhythm clock, the tilt of the head, the angle of every joint, which limb ends touch the ground and the height of the ground ahead. It has one hidden layer and gives a target angle for every muscle.

An attempt ends when the head touches the ground, after 20 seconds, or when the creature stops making progress. It is scored by the distance covered, minus a small cost for muscle effort. The four best brains of a generation survive unchanged, and the rest are mutated mixes of two parents picked by tournament.

## Features

- Four screens: Training, Build, Tracks and Race.
- The whole population is drawn as faint ghosts and the leader solid, with a chart of the best distance of every generation.
- Simulation speed from 1× to 100×, pause, and a camera that zooms, pans and follows the leader.
- Four preset creatures (Biped, Dog, Caterpillar and Tripod), or your own, drawn bone by bone. The line you draw is how the bone looks.
- Two preset tracks, Flat and Mixed, and custom tracks built from flat, hill, steps up, steps down and rubble pieces.
- Switching tracks keeps the brain, so you can see how well it copes somewhere new.
- Races between 2 to 6 saved creatures on any track.
- Training is saved after every generation and resumed on the next launch.

## Technologies Used

- Rust
- `eframe` and `egui` for the window and drawing, `egui_plot` for the chart
- `rapier2d` for physics
- `serde` and `serde_json` for saves, `fastrand` for randomness
- No ML libraries: the network and the evolution are written by hand
- [Inter](https://github.com/rsms/inter) typeface, SIL Open Font License ([license](assets/Inter.LICENSE.txt))

## Getting Started

1. Install the stable toolchain with [Rust](https://rustup.rs) 1.96 or newer.
2. Clone the repository and enter its folder. If you plan to send changes back, fork it on GitHub first and clone your fork.

   ```sh
   git clone https://github.com/NikitaBerezhnyj/Titubo.git
   cd Titubo
   ```

3. Run `cargo run`. The dev profile is fully optimised, so training runs at a usable speed. On Linux the window needs the OpenGL, `libxkbcommon` and `libxkbcommon-x11` libraries.
4. Before opening a pull request, run the checks the release workflow runs:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

Where to look in `src/`:

| Files                                                            | What is in them                                                   |
| ---------------------------------------------------------------- | ----------------------------------------------------------------- |
| `creature.rs`, `physics.rs`, `track.rs`                          | skeletons and presets, the physics world, track pieces and ground |
| `brain.rs`, `walker.rs`, `attempt.rs`, `trainer.rs`              | the network, driving a body with it, scoring, evolution           |
| `editor.rs`, `race.rs`                                           | drawing a creature bone by bone, race rules                       |
| `saving.rs`, `storage.rs`                                        | saved creatures and tracks, reading and writing JSON              |
| `main.rs`, `training.rs`, `drawing.rs`, `tracks.rs`, `track_stage.rs`, `racing.rs` | app state and the four screens                                    |
| `view.rs`, `theme.rs`                                            | the track view, colors and fonts                                  |

`lib.rs` declares the library, which has no UI code; the tests in `tests/` run it headlessly. The product is described in [docs/SPEC.md](docs/SPEC.md), the terms in [docs/GLOSSARY.md](docs/GLOSSARY.md), and decisions in [docs/adr](docs/adr).

## Usage

Run the app from source with `cargo run`, or download a build for Windows or Linux from the [Releases](../../releases) page. Saved creatures and tracks go to a `save` folder in the directory the app is started from.

### Train your first creature

1. Start the app. It opens on the Training screen, already training the Biped on the Mixed track.
2. Under **Creature**, pick **Dog**. It learns more reliably than the Biped.
3. Drag the **Speed** slider to the right. How fast it really goes depends on your computer.
4. Watch **Best distance per generation**. The first dogs fall or stall early, and the line climbs over the following generations. Mixed starts flat and gets harder: hills, then steps and rubble. In test runs the dog got over the first hill, which ends 22 m along, within 100 generations.

Training only runs while the Training screen is open. **Pause** or Space stops it, and **Restart training** throws away what the creature has learned. Scroll to zoom and drag to pan; **Follow the leader** brings the camera back. Under **Saved creatures** you can load, rename and delete.

### Draw your own

1. Open **Build** and drag from the head or a joint to add a bone. A bone is 0.2 to 2 m long, and the grid squares are 1 m.
2. Draw the creature facing right, the way it will walk, with at least one bone reaching below the head.
3. Fix mistakes with **Undo** (Ctrl+Z), **Delete bone** (click a bone, then press Delete) or **Clear**.
4. Press **Train this creature**.

### Change the track

On the **Tracks** screen, pick a preset or press **New track**. Click or drag a piece in from the palette, drag its block to reorder it, its right edge to stretch it and the round handle to raise it. Changes are saved as you make them, Ctrl+Z undoes them, and changing a preset makes a copy. Press **Train on this track** to move the current creature there. It keeps its brain and starts a new chart.

### Race

Train at least two creatures for one generation or more. On the **Race** screen, tick 2 to 6 of them, pick a track and press **Start race**. The first to reach the end wins. If nobody gets there before the time limit, or all of them fall, they rank by distance.

## License & Community Guidelines

- [License](LICENSE): project license.
- [Code of Conduct](CODE_OF_CONDUCT.md): expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md): how to help the project.
- [Security Policy](SECURITY.md): reporting security issues.
