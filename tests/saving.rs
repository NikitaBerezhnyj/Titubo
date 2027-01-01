use std::fs;
use std::path::PathBuf;
use titubo::attempt::Attempt;
use titubo::brain::Brain;
use titubo::creature::{Creature, Skeleton};
use titubo::saving::{Saved, SavedTrack, Store};
use titubo::track::{Kind, Piece, Track};
use titubo::trainer::Trainer;

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    folder
}

fn untrained(name: &str) -> Saved {
    Saved {
        name: name.to_owned(),
        creature: Creature::straight(Skeleton::dog()),
        brain: None,
        generations: 0,
        history: Vec::new(),
        track: Track::mixed(),
    }
}

fn walk(brain: &Brain, skeleton: &Skeleton, track: &Track) -> f32 {
    let mut attempt = Attempt::new(skeleton, &track.ground()).unwrap();
    while !attempt.is_over() {
        attempt.step(brain);
    }
    attempt.distance()
}

#[test]
fn a_trained_creature_survives_a_restart_and_walks_as_far() {
    let folder = folder("restart");
    let track = Track::mixed();
    let creature = Creature::straight(Skeleton::dog());
    let mut trainer = Trainer::new(creature.skeleton.clone(), &track, 1).unwrap();
    for _ in 0..3 {
        trainer.advance(usize::MAX);
    }
    let saved = Saved::new("Rex".to_owned(), creature, &trainer);
    let store = Store::new(&folder);
    store.save(1, &saved).unwrap();
    store.set_current(1).unwrap();

    let (id, loaded) = Store::new(&folder).current().unwrap().unwrap();
    assert_eq!(id, 1);
    assert_eq!(loaded, saved);
    assert_eq!(loaded.generations, 3);

    let before = *saved.history.last().unwrap();
    let brain = loaded.brain.as_ref().unwrap();
    assert_eq!(walk(brain, &loaded.creature.skeleton, &track), before);

    let mut resumed = loaded.trainer(&track, 99).unwrap();
    assert_eq!(resumed.champion(), Some(brain));
    assert_eq!(resumed.history(), saved.history);
    resumed.advance(usize::MAX);
    assert_eq!(resumed.generations(), 4);
    assert_eq!(resumed.history().len(), 4);
}

#[test]
fn an_untrained_creature_starts_from_the_beginning() {
    let store = Store::new(folder("untrained"));
    store.save(1, &untrained("Rex")).unwrap();
    let loaded = store.load(1).unwrap();
    assert_eq!(loaded, untrained("Rex"));
    let trainer = loaded.trainer(&Track::flat(), 1).unwrap();
    assert_eq!(trainer.generations(), 0);
    assert!(trainer.champion().is_none());
}

#[test]
fn creatures_are_listed_renamed_and_deleted() {
    let store = Store::new(folder("list"));
    assert_eq!(store.list(), (Vec::new(), Vec::new()));
    assert_eq!(store.current(), Ok(None));
    for name in ["Rex", "Bo"] {
        store.save(store.free_id(), &untrained(name)).unwrap();
    }
    store.save(1, &untrained("a/b: v1.2")).unwrap();
    let names = vec![(1, "a/b: v1.2".to_owned()), (2, "Bo".to_owned())];
    assert_eq!(store.list(), (names, Vec::new()));

    store.set_current(2).unwrap();
    store.delete(2).unwrap();
    assert_eq!(store.list().0.len(), 1);
    assert_eq!(store.current(), Ok(None));
}

#[test]
fn an_unreadable_file_is_moved_aside_and_never_overwritten() {
    let folder = folder("unreadable");
    let store = Store::new(&folder);
    store.save(1, &untrained("Rex")).unwrap();
    let broken = folder.join("creatures/2.json");
    fs::write(&broken, "not a creature").unwrap();

    let (found, problems) = store.list();
    assert_eq!(found, vec![(1, "Rex".to_owned())]);
    assert_eq!(problems.len(), 1);
    assert!(!broken.exists());
    assert_eq!(store.free_id(), 3);
    let kept = fs::read_to_string(broken.with_extension("bak")).unwrap();
    assert_eq!(kept, "not a creature");
}

#[test]
fn a_file_that_contradicts_itself_is_refused() {
    let store = Store::new(folder("inconsistent"));
    let dog = Trainer::new(Skeleton::dog(), &Track::flat(), 1);
    let mut trainer = dog.unwrap();
    trainer.advance(usize::MAX);
    let trained = Saved::new(
        "Rex".to_owned(),
        Creature::straight(Skeleton::dog()),
        &trainer,
    );

    let wrong_body = Saved {
        creature: Creature::straight(Skeleton::biped()),
        ..trained.clone()
    };
    let mut missing_stroke = trained.clone();
    missing_stroke.creature.strokes.pop();
    for (id, saved) in [(1, wrong_body), (2, missing_stroke)] {
        store.save(id, &saved).unwrap();
        assert!(store.load(id).is_err());
    }
}

fn custom() -> SavedTrack {
    SavedTrack {
        name: "Bumps".to_owned(),
        track: Track {
            pieces: vec![
                Piece::new(Kind::Flat, 4.0, 0.0),
                Piece::new(Kind::Hill, 8.0, 0.5),
                Piece::new(Kind::Rubble, 5.0, 0.1),
            ],
        },
    }
}

#[test]
fn a_custom_track_and_the_training_on_it_survive_a_restart() {
    let folder = folder("custom_track");
    let tracks = Store::tracks(&folder);
    tracks.save(tracks.free_id(), &custom()).unwrap();
    let listed = Store::tracks(&folder).list();
    assert_eq!(listed, (vec![(1, "Bumps".to_owned())], Vec::new()));
    let track = Store::tracks(&folder).load(1).unwrap();
    assert_eq!(track, custom());

    let creature = Creature::straight(Skeleton::dog());
    let mut trainer = Trainer::new(creature.skeleton.clone(), &track.track, 1).unwrap();
    trainer.advance(usize::MAX);
    let store = Store::new(&folder);
    let saved = Saved::new("Rex".to_owned(), creature, &trainer);
    store.save(1, &saved).unwrap();

    let loaded = Store::new(&folder).load(1).unwrap();
    assert_eq!(loaded.track, custom().track);
    let resumed = loaded.trainer(&loaded.track, 2).unwrap();
    assert_eq!(resumed.history(), trainer.history());

    tracks.delete(1).unwrap();
    assert_eq!(Store::tracks(&folder).list().0, Vec::new());
    assert_eq!(store.load(1).unwrap().track, custom().track);
}

#[test]
fn another_track_keeps_the_brain_and_starts_a_new_chart() {
    let mut trainer = Trainer::new(Skeleton::dog(), &Track::mixed(), 1).unwrap();
    trainer.advance(usize::MAX);
    let creature = Creature::straight(Skeleton::dog());
    let saved = Saved::new("Rex".to_owned(), creature, &trainer);

    let moved = saved.trainer(&custom().track, 2).unwrap();
    assert_eq!(moved.track(), &custom().track);
    assert_eq!(moved.champion(), trainer.champion());
    assert_eq!(moved.generations(), 1);
    assert!(moved.history().is_empty());
}

#[test]
fn a_creature_saved_without_a_track_was_trained_on_mixed() {
    let folder = folder("no_track");
    let store = Store::new(&folder);
    let flat = Saved {
        track: Track::flat(),
        ..untrained("Rex")
    };
    store.save(1, &flat).unwrap();
    let path = folder.join("creatures/1.json");
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    file.as_object_mut().unwrap().remove("track").unwrap();
    fs::write(&path, file.to_string()).unwrap();

    assert_eq!(store.load(1).unwrap(), untrained("Rex"));
}

#[test]
fn a_broken_or_empty_track_file_is_moved_aside() {
    let folder = folder("broken_track");
    let store = Store::tracks(&folder);
    let mut empty = custom();
    empty.track.pieces.clear();
    store.save(1, &empty).unwrap();
    fs::write(folder.join("tracks/2.json"), "not a track").unwrap();

    let (found, problems) = store.list();
    assert_eq!(found, Vec::new());
    assert_eq!(problems.len(), 2);
    assert!(folder.join("tracks/1.bak").exists());
    assert!(folder.join("tracks/2.bak").exists());
}
