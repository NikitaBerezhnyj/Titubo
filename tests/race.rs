use std::fs;
use std::path::PathBuf;
use titubo::attempt::Attempt;
use titubo::brain::Brain;
use titubo::creature::{Bone, Creature, Skeleton};
use titubo::physics::DT;
use titubo::race::{Outcome, Race, Refused, ranking};
use titubo::saving::{Saved, Store};
use titubo::track::{Kind, Piece, Track};
use titubo::trainer::Trainer;

fn short() -> Track {
    Track {
        pieces: vec![Piece::new(Kind::Flat, 3.0, 0.0)],
    }
}

/// Seconds until a lone attempt brings the head to the end of the track.
fn time_to_finish(saved: &Saved, track: &Track) -> Option<f32> {
    let ground = track.ground();
    let mut attempt = Attempt::new(&saved.creature.skeleton, &ground).unwrap();
    let brain = saved.brain.as_ref().unwrap();
    let mut steps = 0;
    while !attempt.is_over() {
        attempt.step(brain);
        steps += 1;
        if attempt.simulation().head()[0] >= ground.finish() {
            return Some(steps as f32 * DT);
        }
    }
    None
}

/// Trains until the champion crosses the short track, trying several seeds
/// because results differ between platforms.
fn trained(name: &str, skeleton: Skeleton) -> Saved {
    let creature = Creature::straight(skeleton);
    for seed in 1..=4 {
        let mut trainer = Trainer::new(creature.skeleton.clone(), &short(), seed).unwrap();
        for _ in 0..40 {
            trainer.advance(usize::MAX);
            let saved = Saved::new(name.to_owned(), creature.clone(), &trainer);
            if time_to_finish(&saved, &short()).is_some() {
                return saved;
            }
        }
    }
    panic!("{name} never crosses the track");
}

/// A creature whose brain asks every joint to stay as it was drawn.
fn limp(name: &str, skeleton: Skeleton) -> Saved {
    let inputs = Brain::inputs_for(&skeleton);
    let outputs = skeleton.bones.len();
    let weights = vec![0.0; (inputs + 1) * 12 + 13 * outputs];
    let brain: Brain = serde_json::from_value(serde_json::json!({
        "inputs": inputs, "outputs": outputs, "weights": weights,
    }))
    .unwrap();
    assert!(brain.fits(&skeleton));
    Saved {
        name: name.to_owned(),
        creature: Creature::straight(skeleton),
        brain: Some(brain),
        generations: 1,
        history: Vec::new(),
        track: Track::flat(),
    }
}

/// A head on one leg that slants forward, so it topples backwards.
fn toppling() -> Skeleton {
    Skeleton {
        bones: vec![Bone {
            parent: None,
            end: [0.5, -0.5],
        }],
    }
}

fn run(race: &mut Race) {
    while !race.is_over() {
        race.step();
    }
}

#[test]
fn two_saved_creatures_finish_and_rank_by_time() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("race");
    let _ = fs::remove_dir_all(&folder);
    let store = Store::new(&folder);
    store.save(1, &trained("Rex", Skeleton::dog())).unwrap();
    store.save(2, &trained("Bo", Skeleton::tripod())).unwrap();
    let entrants = [store.load(1).unwrap(), store.load(2).unwrap()];
    let times = entrants
        .each_ref()
        .map(|saved| time_to_finish(saved, &short()).unwrap());

    let mut race = Race::new(&entrants, &short()).unwrap();
    run(&mut race);

    let outcomes: Vec<_> = race.racers().iter().map(|racer| racer.outcome()).collect();
    assert_eq!(outcomes, times.map(Outcome::Finished));
    let expected = if times[0] <= times[1] { [0, 1] } else { [1, 0] };
    assert_eq!(race.ranking(), expected);
    assert_eq!(race.leader(), expected[0]);
    assert_eq!(race.elapsed(), times[0].max(times[1]));
}

#[test]
fn finishers_come_first_then_the_furthest_then_the_broken() {
    use Outcome::*;
    let outcomes = [
        Reached(4.0),
        Broken,
        Finished(12.0),
        Reached(40.0),
        Finished(9.0),
        Reached(-0.5),
    ];
    assert_eq!(ranking(&outcomes), [4, 2, 3, 0, 5, 1]);
}

#[test]
fn a_race_nobody_finishes_ends_at_the_time_limit() {
    let entrants = [
        limp("Rex", Skeleton::dog()),
        limp("Bo", Skeleton::caterpillar()),
    ];
    let mut race = Race::new(&entrants, &short()).unwrap();
    assert!((race.time_limit() - 23.0).abs() < DT);
    run(&mut race);
    assert_eq!(race.elapsed(), race.time_limit());
    for racer in race.racers() {
        assert!(matches!(racer.outcome(), Outcome::Reached(_)));
    }
    let reached = |i: usize| race.racers()[i].simulation().head()[0];
    let ranking = race.ranking();
    assert!(reached(ranking[0]) >= reached(ranking[1]));
}

#[test]
fn a_race_ends_early_when_everyone_has_fallen_and_they_stay_down() {
    let entrants = [limp("A", toppling()), limp("B", toppling())];
    let mut race = Race::new(&entrants, &short()).unwrap();
    run(&mut race);
    assert!(race.elapsed() < race.time_limit());
    assert!(race.racers().iter().all(|racer| racer.fallen()));

    let (elapsed, head) = (race.elapsed(), race.racers()[0].simulation().head());
    race.step();
    assert_eq!(race.elapsed(), elapsed);
    assert_eq!(race.racers()[0].simulation().head(), head);
}

#[test]
fn a_race_takes_two_to_six_trained_creatures() {
    let dog = limp("Rex", Skeleton::dog());
    let refused = |entrants: &[Saved]| Race::new(entrants, &short()).err();
    assert_eq!(refused(&vec![dog.clone(); 1]), Some(Refused::Count));
    assert_eq!(refused(&vec![dog.clone(); 7]), Some(Refused::Count));
    assert_eq!(refused(&vec![dog.clone(); 2]), None);
    assert_eq!(refused(&vec![dog.clone(); 6]), None);

    let untrained = Saved {
        name: "Bo".to_owned(),
        brain: None,
        ..dog.clone()
    };
    let refusal = Some(Refused::Untrained("Bo".to_owned()));
    assert_eq!(refused(&[dog, untrained]), refusal);
}
