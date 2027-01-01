use fastrand::Rng;
use titubo::attempt::Attempt;
use titubo::brain::{Brain, LOOKAHEAD};
use titubo::creature::{Invalid, Skeleton};
use titubo::track::Track;
use titubo::trainer::{POPULATION, Trainer};

/// Runs whole generations, advancing by `batch` steps at a time.
fn train(
    skeleton: &Skeleton,
    track: &Track,
    seed: u64,
    generations: usize,
    batch: usize,
) -> Trainer {
    let mut trainer = Trainer::new(skeleton.clone(), track, seed).unwrap();
    while trainer.history().len() < generations {
        trainer.advance(batch);
    }
    trainer
}

fn replay(skeleton: &Skeleton, track: &Track, brain: &Brain) -> f32 {
    let mut attempt = Attempt::new(skeleton, &track.ground()).unwrap();
    while !attempt.is_over() {
        attempt.step(brain);
    }
    attempt.distance()
}

#[test]
fn the_brain_is_sized_by_the_body() {
    // Two feet; four paws; a tail; three feet.
    let limb_ends = [2, 4, 1, 3];
    for ((name, skeleton), ends) in Skeleton::presets().into_iter().zip(limb_ends) {
        let brain = Brain::random(&skeleton, &mut Rng::with_seed(1));
        let bones = skeleton.bones.len();
        assert_eq!(brain.inputs(), 3 + bones + ends + LOOKAHEAD.len(), "{name}");
        assert_eq!(brain.outputs(), bones, "{name}");
        let outputs = brain.think(&vec![0.5; brain.inputs()]);
        assert_eq!(outputs.len(), bones, "{name}");
        assert!(outputs.iter().all(|output| output.abs() <= 1.0), "{name}");
    }
}

#[test]
fn an_invalid_creature_cannot_be_trained() {
    let empty = Skeleton { bones: Vec::new() };
    let trainer = Trainer::new(empty, &Track::flat(), 1);
    assert_eq!(trainer.err(), Some(Invalid::NoBones));
}

#[test]
fn the_champion_replays_to_the_same_distance() {
    let skeleton = Skeleton::dog();
    let track = Track::mixed();
    let trainer = train(&skeleton, &track, 3, 3, usize::MAX);
    let champion = trainer.champion().unwrap();
    let best = trainer.history()[2];
    assert_eq!(replay(&skeleton, &track, champion), best);
    assert_eq!(replay(&skeleton, &track, champion), best);
}

#[test]
fn the_seed_decides_the_whole_training() {
    let skeleton = Skeleton::biped();
    let track = Track::flat();
    let whole = train(&skeleton, &track, 7, 3, usize::MAX);
    let batched = train(&skeleton, &track, 7, 3, 25);
    assert_eq!(whole.history(), batched.history());
    assert_eq!(whole.champion(), batched.champion());
    let other = train(&skeleton, &track, 8, 3, usize::MAX);
    assert_ne!(whole.champion(), other.champion());
}

#[test]
fn a_generation_is_one_attempt_by_every_brain() {
    let mut trainer = Trainer::new(Skeleton::dog(), &Track::flat(), 1).unwrap();
    assert!(trainer.champion().is_none());
    assert!(!trainer.advance(1));
    assert_eq!(trainer.attempts().len(), POPULATION);
    assert!(trainer.attempts().iter().all(|attempt| !attempt.is_over()));
    assert!(trainer.advance(usize::MAX));
    assert_eq!(trainer.history().len(), 1);
    assert!(trainer.attempts().iter().all(|attempt| !attempt.is_over()));
}

#[test]
fn the_best_distance_clearly_grows() {
    let trainer = train(&Skeleton::caterpillar(), &Track::flat(), 1, 40, usize::MAX);
    let history = trainer.history();
    let (first, last) = (history[0], history[history.len() - 1]);
    println!("best distance: {history:.1?}");
    assert!(
        last > 2.0 * first && last > first + 3.0,
        "{first} to {last}"
    );
}

#[test]
fn the_leader_is_the_furthest_attempt_still_running() {
    let mut trainer = Trainer::new(Skeleton::dog(), &Track::flat(), 1).unwrap();
    for _ in 0..10 {
        trainer.advance(30);
        let leader = &trainer.attempts()[trainer.leader()];
        assert!(!leader.is_over());
        let mut running = trainer.attempts().iter().filter(|a| !a.is_over());
        assert!(running.all(|a| a.distance() <= leader.distance()));
    }
}
