# Progress notes

Facts for later sessions that the code does not show.

- The crate versions are newer than you may remember (eframe 0.38, rapier2d 0.36). Check their sources in `~/.cargo/registry/src` instead of relying on memory.
- In egui 0.38, dropping a `FullOutput` in a test panics in debug builds: call `.textures_delta.clear()` on it.
- Physics settings to keep an eye on when tuning: with 4 internal PGS iterations or fewer, creatures at rest creep along (free distance for evolution); joint limits are soft and overshoot by about 0.1 rad when a muscle is slammed across. A step of the dog costs about 40 us.
- Learning on Flat before tuning (population 100, 60 generations, 2 seeds, one 20 s attempt each): champions cover biped 17-25 m, dog 28-49 m, caterpillar 10 m, tripod 26-30 m. Already the first generation reaches 8-21 m (caterpillar 2 m), and up to 2.4 m/s looks faster than real walking, so expect physics exploits; the gaits have not been watched. A generation takes about 0.2 s on 16 threads.
- After tuning (effort cost 0.03, gentler first brains; replaces the numbers above). Flat, 40 generations, 3 seeds: biped 23-26 m, dog 28-35 m, caterpillar 5-10 m, tripod 29-36 m, against first generations of 5-13 m (caterpillar 0.1 m). Sliding (all bone ends on the ground, per meter covered, 6 seeds): median 0.3-0.6, worst 1.0. Stick figures of each preset's worst of those show stepping or inching, no vibration or gliding; the biped shuffles. The old constants also passed `tests/walking.rs`, and friction 2.0 did not clearly reduce sliding, so the physics was left alone.
- Mixed, 100 generations, 3 seeds (first hill spans 12-22 m): biped 17-26 m (one seed of three clears it), dog 27-39 m and tripod 26-32 m (clear it), caterpillar 12-13 m (reaches its foot).
- Lowering `MUSCLE_SPEED` to 4.5 fails `muscles_respect_joint_limits_and_speed`, whose bound scales with it.
- To check the window without touching the mouse: temporarily implement `App::raw_input_hook` to inject events read from a file, and save `Context::request_screenshot` images. Repaint only while events are queued, or the driver hides missing repaints.
- Training screen, dog at 100× on 16 threads: worst frame about 22 ms, generation changes included. The 10 ms simulation budget caps the real speed below 100×.
- In that window check, screenshots show the state a frame or two later: put a few idle frames around each one.
- A file of injected events for that check must be moved into place when complete, or the app reads it half-written.
- For that check, run the exe from an empty directory (`save/` follows the working directory). `request_repaint()` in the hook drains a queue, but `request_repaint_after` there did not wake an idle window to look for a new events file: poll for the file from a thread that calls `request_repaint()`.
- The training track has no setting of its own: it is the track stored in the creature being trained.
- Race time limit (20 s plus 1 s per meter): a tripod trained 40 generations on Mixed finished it at 103 s of 111, so much lower limits would leave slow walkers unfinished.
- Release: deb and rpm were built locally with nfpm 2.49.2 from a stand-in binary; the Windows installer, the AppImage and the workflow itself have never been run.
- In egui 0.38 a screenshot is `ViewportCommand::Screenshot(ScreenshotCallback::new(..))`; `IconData::to_png_bytes` writes the PNG.
