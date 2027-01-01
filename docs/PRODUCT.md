# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

Read as "not a phone app": Titubo is a native desktop window (Rust, eframe/egui) for Windows and Linux. There is no web build.

## Users

People who want about ten minutes of fun watching evolution work, and people looking at the author's GitHub portfolio. Desktop, mouse and keyboard.

## Product Purpose

Draw a 2D creature from bones, watch a hundred copies flail, fall and eventually walk, then race it against other creatures. Success: a first-time user draws, trains, saves and races without instructions.

## Positioning

The creature is drawn by hand, keeps its drawn strokes, and learns to walk in front of the user.

## Operating Context

Four places: Creatures (presets and saved creatures, drawing a new one, choosing which to train), Training (the running population and what belongs to it), Tracks (build and pick the training track), Race (2 to 6 saved creatures). Training runs only while its tab is open.

## Capabilities and Constraints

See docs/SPEC.md. The interface is in English. Every colour and font is defined in `src/theme.rs`. Minimum window 1100×680.

## Brand Commitments

The name Titubo and its icon in `assets/icon/`.

## Product Principles

- The creatures are the show; controls stay out of their way.
- Training shows only training.
- Big enough to read at a glance.
