# Titubo

A desktop app where the user draws a 2D creature from bones and a small neural network learns to walk it. Product details are in docs/SPEC.md, the plan in docs/TODO.md, discoveries in docs/PROGRESS.md, terms in docs/GLOSSARY.md, decisions in docs/adr/.

## Commands
- Run: `cargo run`
- Test: `cargo test`
- Lint: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`

## Layout
- `src/lib.rs` and its modules — creatures, physics, tracks, brain, evolution, saving. No UI code.
- `src/main.rs` and its modules — the eframe app.
- `tests/` — headless tests of the library.
- `assets/` — embedded files.

## Conventions
- `main` is merged only by the user, or when the user asks. Work happens on `type/description` branches cut from `dev` and merged back into `dev`.
- Commit messages are a Conventional Commits subject only: no body, no trailers, no AI attribution.
- Everything in the repository is written in English, including the interface.
- Least code for the task; comments only for a "why" the code cannot show.
- Every color and font is defined in `src/theme.rs`, so the app can be restyled there.
- The sibling project at `../Motio` (same author, same stack) is a reference for app structure, evolution, camera and packaging. Read it, do not edit it.
