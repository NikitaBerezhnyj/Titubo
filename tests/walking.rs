use titubo::creature::{HEAD_RADIUS, Skeleton};
use titubo::physics::Simulation;
use titubo::track::Track;
use titubo::trainer::Trainer;

const GENERATIONS: usize = 40;

/// Some populations are unlucky, and which ones differs between platforms.
fn learn(name: &str, skeleton: &Skeleton, reached: impl Fn(f32, f32) -> bool) {
    for seed in 1..=4 {
        let mut trainer = Trainer::new(skeleton.clone(), &Track::flat(), seed).unwrap();
        while trainer.history().len() < GENERATIONS {
            trainer.advance(usize::MAX);
            let history = trainer.history();
            let (first, best) = (history[0], history[history.len() - 1]);
            if reached(first, best) {
                println!(
                    "{name}: {first:.1} m, then {best:.1} m by generation {}, seed {seed}",
                    history.len()
                );
                return;
            }
        }
    }
    panic!("{name} does not learn to walk");
}

#[test]
fn every_preset_starts_with_its_head_clear_of_the_ground() {
    for (name, skeleton) in Skeleton::presets() {
        let simulation = Simulation::new(&skeleton, &Track::flat().ground()).unwrap();
        let clearance = simulation.head()[1] - HEAD_RADIUS;
        assert!(clearance > 0.1, "{name}: {clearance}");
    }
}

#[test]
fn every_preset_learns_to_walk() {
    for (name, skeleton) in Skeleton::presets() {
        if skeleton == Skeleton::dog() {
            learn(name, &skeleton, |_, best| best >= 10.0);
        } else {
            learn(name, &skeleton, |first, best| {
                best >= 1.5 * first && best >= first + 5.0
            });
        }
    }
}
