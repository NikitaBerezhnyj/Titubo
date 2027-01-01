# Progress notes

Facts for later sessions that the code does not show.

- The crate versions are newer than you may remember (eframe 0.38, rapier2d 0.36). Check their sources in `~/.cargo/registry/src` instead of relying on memory.
- In egui 0.38, dropping a `FullOutput` in a test panics in debug builds: call `.textures_delta.clear()` on it.
- Rapier joint limits give way under a strong motor: a muscle slammed from one extreme to the other overshoots by up to 0.2 rad, and more with fewer than 12 solver iterations.
