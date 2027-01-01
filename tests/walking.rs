use titubo::attempt::Attempt;
use titubo::brain::Brain;
use titubo::creature::{BONE_RADIUS, HEAD_RADIUS, Skeleton};
use titubo::physics::Simulation;
use titubo::track::Track;
use titubo::trainer::Trainer;

const GENERATIONS: usize = 40;
/// Meters all bone ends together may slide on the ground per meter covered.
const SLIP_LIMIT: f32 = 1.5;

fn slip(skeleton: &Skeleton, brain: &Brain) -> f32 {
    let mut attempt = Attempt::new(skeleton, &Track::flat().ground()).unwrap();
    // Where each end was, if it was on the ground.
    let mut planted = vec![None; skeleton.bones.len()];
    let mut slid = 0.0;
    while !attempt.is_over() {
        attempt.step(brain);
        for (bone, last) in planted.iter_mut().enumerate() {
            let [x, y] = attempt.simulation().bone(bone)[1];
            // Tighter than `touches_ground`, which also counts an end swung just above it.
            let now = (y < BONE_RADIUS + 0.005).then_some(x);
            if let (Some(from), Some(to)) = (*last, now) {
                slid += f32::abs(to - from);
            }
            *last = now;
        }
    }
    slid / attempt.distance()
}

/// Some populations are unlucky, and which ones differs between platforms.
fn learn(name: &str, skeleton: &Skeleton, reached: impl Fn(f32, f32) -> bool) {
    for seed in 1..=4 {
        let mut trainer = Trainer::new(skeleton.clone(), &Track::flat(), seed).unwrap();
        while trainer.history().len() < GENERATIONS {
            trainer.advance(usize::MAX);
            let history = trainer.history();
            let (first, best) = (history[0], history[history.len() - 1]);
            if !reached(first, best) {
                continue;
            }
            let slip = slip(skeleton, trainer.champion().unwrap());
            if slip < SLIP_LIMIT {
                println!(
                    "{name}: {first:.1} m, then {best:.1} m by generation {}, seed {seed}, slip {slip:.2}",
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
