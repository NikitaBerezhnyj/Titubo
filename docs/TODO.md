# TODO

## chore: project setup

- [x] chore: add the dependencies, the library and an empty app window
  - Do: add the crates from docs/SPEC.md; `src/lib.rs` declaring `storage`; an eframe window with four tabs (Training, Build, Tracks, Race) and `src/theme.rs` with a plain light style and the Rubik font from `assets/`; `opt-level = 3` in the dev profile for the crate and its dependencies, as in Motio's `Cargo.toml`.
  - Done when: `cargo run` opens the window and fmt, clippy and tests pass.

## feat: simulation

- [x] feat: add tracks made of pieces
  - Do: pieces, their limits, the Flat and Mixed presets, ground geometry and height at any distance. Tests in `tests/track.rs`.
  - Done when: both presets build and the ground is continuous with no gaps between pieces.
  - Check: `cargo test --test track`
- [x] feat: add creatures and their physics
  - Do: skeleton type with validation, the four presets, a rapier2d world per creature with limited, strength-capped joint motors, ground from a track, ground contact and head contact. Tests in `tests/simulation.rs`.
  - Done when: every preset placed on a track settles without exploding, and driving its muscles moves it.
  - Check: `cargo test --test simulation`

## feat: learning

- [x] feat: evolve a neural network for a creature
  - Do: the network sized by the body, the inputs and outputs in docs/SPEC.md, attempts, scoring, selection and mutation, parallel evaluation, seeded randomness. Motio's `brain.rs` and `trainer.rs` are a starting point; choose another evolution strategy if it learns better. Tests in `tests/evolution.rs`.
  - Done when: the same brain replays to the same distance, and the best distance clearly grows over training.
  - Check: `cargo test --test evolution`
- [x] feat: tune learning until creatures walk
  - Do: tune physics, scoring and evolution until creatures really walk instead of exploiting physics. Every preset must start with its head clear of the ground, the caterpillar included. Tests in `tests/walking.rs`: try several seeds as Motio's `learn_a_lap` does (results differ between Windows and Linux), stop as soon as the target is reached, and finish within 2 minutes.
  - Done when: the dog covers 10 m on Flat and every other preset clearly beats its first generation. Getting past the first hill of Mixed is a goal: record in docs/PROGRESS.md how far each preset gets.
  - Check: `cargo test --test walking`

## feat: training screen

- [x] feat: show the population learning live
  - Do: draw the track, ghosts and leader, following camera with pan and zoom, speed, pause, restart with confirmation, distance chart, preset picker. Simulation must not freeze the interface at high speed.
  - Done when: picking a preset and waiting shows it go from falling to walking.

## feat: creature editor

- [x] feat: draw creatures from bones
  - Do: the Build screen as in docs/SPEC.md, with limits enforced and the reason shown; bones are rendered from their strokes everywhere. Editing logic lives in the library, tested in `tests/editor.rs`.
  - Done when: a drawn creature can be sent to training.
  - Check: `cargo test --test editor`
- [x] feat: save and load creatures
  - Do: saved creature files, autosave after each generation, resume on launch, list with load, rename and delete (confirmed). Tests in `tests/saving.rs`.
  - Done when: a trained creature survives a restart and walks as far as before.
  - Check: `cargo test --test saving`

## feat: track editor

- [x] feat: build custom tracks from pieces
  - Do: the Tracks screen: add, reorder, resize and remove pieces with a preview; save, delete, choose the training track.
  - Done when: a custom track can be trained on and is still there after a restart.

## feat: races

- [ ] feat: race saved creatures
  - Do: the Race screen as in docs/SPEC.md, with a camera on the leader and a results list. Race rules live in the library, tested in `tests/race.rs`.
  - Done when: two saved creatures finish a race and the ranking matches the rules.
  - Check: `cargo test --test race`

## chore: release

- [ ] chore: add the release workflow and packaging
  - Do: adapt `.github/workflows/release.yml`, `nfpm.yaml` and `packaging/` from Motio, version 1.0.0. If `assets/icon/` does not exist, generate a plain placeholder icon (svg, png, ico). Do not push.
  - Done when: `cargo build --release` works and the workflow, `nfpm.yaml`, `packaging/` and `build.rs` do not mention Motio.
- [ ] docs: write the README
  - Do: what it is, features, getting started, source layout, usage, license, following Motio's README. Do not invent screenshots.
  - Done when: a newcomer can run the app and train a creature by following it.
