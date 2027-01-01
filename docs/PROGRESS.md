# Progress notes

Facts for later sessions that the code does not show.

- The crate versions are newer than you may remember (eframe 0.38, rapier2d 0.36). Check their sources in `~/.cargo/registry/src` instead of relying on memory.
- In egui 0.38, dropping a `FullOutput` in a test panics in debug builds: call `.textures_delta.clear()` on it.
- Physics settings to keep an eye on when tuning: with 4 internal PGS iterations or fewer, creatures at rest creep along (free distance for evolution); joint limits are soft and overshoot by about 0.1 rad when a muscle is slammed across. A step of the dog costs about 40 us.
- Learning on Flat before tuning (population 100, 60 generations, 2 seeds, one 20 s attempt each): champions cover biped 17-25 m, dog 28-49 m, caterpillar 10 m, tripod 26-30 m. Already the first generation reaches 8-21 m (caterpillar 2 m), and up to 2.4 m/s looks faster than real walking, so expect physics exploits; the gaits have not been watched. A generation takes about 0.2 s on 16 threads.
