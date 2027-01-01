use titubo::creature::{BONE_RADIUS, Bone, HEAD_RADIUS, Invalid, MAX_BONES, Skeleton};
use titubo::physics::{DT, JOINT_LIMIT, MUSCLE_SPEED, Simulation};
use titubo::track::{Ground, Track};

const SECOND: usize = 60;

fn rest(skeleton: &Skeleton) -> Vec<f32> {
    vec![0.0; skeleton.bones.len()]
}

fn wave(skeleton: &Skeleton, step: usize) -> Vec<f32> {
    (0..skeleton.bones.len())
        .map(|bone| (step as f32 * DT * 6.0 + bone as f32 * 1.7).sin())
        .collect()
}

/// Every joint position, head first.
fn pose(simulation: &Simulation, skeleton: &Skeleton) -> Vec<[f32; 2]> {
    let ends = (0..skeleton.bones.len()).map(|bone| simulation.bone(bone)[1]);
    std::iter::once(simulation.head()).chain(ends).collect()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn assert_intact(simulation: &Simulation, skeleton: &Skeleton, ground: &Ground, name: &str) {
    assert!(!simulation.exploded(), "{name} exploded");
    let head = simulation.head();
    assert!(
        head[1] > ground.height_at(head[0]) + HEAD_RADIUS - 0.05,
        "{name}: head in the ground at {head:?}"
    );
    for (index, bone) in skeleton.bones.iter().enumerate() {
        let [start, end] = simulation.bone(index);
        assert!(
            end[1] > ground.height_at(end[0]) - BONE_RADIUS,
            "{name}: bone {index} in the ground at {end:?}"
        );
        let anchor = match bone.parent {
            Some(parent) => simulation.bone(parent)[1],
            None => head,
        };
        assert!(
            distance(start, anchor) < 0.1,
            "{name}: joint {index} came apart by {}",
            distance(start, anchor)
        );
    }
}

#[test]
fn presets_are_valid_and_start_clear_of_the_ground() {
    let ground = Track::mixed().ground();
    for (name, skeleton) in Skeleton::presets() {
        assert_eq!(skeleton.validate(), Ok(()), "{name}");
        let simulation = Simulation::new(&skeleton, &ground).unwrap();
        assert!(!simulation.head_touches_ground(), "{name}");
        for point in pose(&simulation, &skeleton) {
            assert!(point[0] < 0.0 && point[1] > 0.0, "{name} at {point:?}");
        }
    }
}

#[test]
fn presets_settle_standing_without_exploding() {
    for track in [Track::flat(), Track::mixed()] {
        let ground = track.ground();
        for (name, skeleton) in Skeleton::presets() {
            let mut simulation = Simulation::new(&skeleton, &ground).unwrap();
            let mut last = pose(&simulation, &skeleton);
            for step in 0..30 * SECOND {
                simulation.step(&rest(&skeleton));
                let now = pose(&simulation, &skeleton);
                let limit = if step < 7 * SECOND { 10.0 } else { 0.2 };
                for (&a, &b) in last.iter().zip(&now) {
                    let speed = distance(a, b) / DT;
                    assert!(speed < limit, "{name} moves at {speed} at step {step}");
                }
                assert_intact(&simulation, &skeleton, &ground, name);
                assert!(!simulation.head_touches_ground(), "{name} fell");
                last = now;
            }
            let on_ground = (0..skeleton.bones.len()).any(|bone| simulation.touches_ground(bone));
            assert!(on_ground, "{name} has no end on the ground");
        }
    }
}

#[test]
fn driving_the_muscles_moves_every_preset() {
    let ground = Track::flat().ground();
    for (name, skeleton) in Skeleton::presets() {
        let mut driven = Simulation::new(&skeleton, &ground).unwrap();
        let mut idle = Simulation::new(&skeleton, &ground).unwrap();
        for _ in 0..3 * SECOND {
            driven.step(&rest(&skeleton));
            idle.step(&rest(&skeleton));
        }
        let mut travel = 0.0_f32;
        for step in 0..10 * SECOND {
            driven.step(&wave(&skeleton, step));
            idle.step(&rest(&skeleton));
            travel = travel.max((driven.head()[0] - idle.head()[0]).abs());
            assert_intact(&driven, &skeleton, &ground, name);
        }
        assert!(travel > 0.3, "{name} only moved {travel}");
    }
}

#[test]
fn muscles_respect_joint_limits_and_speed() {
    let ground = Track::flat().ground();
    for (name, skeleton) in Skeleton::presets() {
        let mut simulation = Simulation::new(&skeleton, &ground).unwrap();
        for step in 0..6 * SECOND {
            let target = if (step / SECOND).is_multiple_of(2) {
                100.0
            } else {
                -100.0
            };
            let before: Vec<f32> = (0..skeleton.bones.len())
                .map(|bone| simulation.angle(bone))
                .collect();
            simulation.step(&vec![target; skeleton.bones.len()]);
            for (bone, before) in before.into_iter().enumerate() {
                let angle = simulation.angle(bone);
                assert!(angle.abs() < JOINT_LIMIT + 0.2, "{name}: angle {angle}");
                let speed = (angle - before).abs() / DT;
                assert!(speed < 3.0 * MUSCLE_SPEED, "{name}: joint speed {speed}");
            }
            assert_intact(&simulation, &skeleton, &ground, name);
        }
    }
}

#[test]
fn a_muscle_reaches_its_target() {
    let skeleton = Skeleton::dog();
    let mut simulation = Simulation::new(&skeleton, &Track::flat().ground()).unwrap();
    let mut targets = rest(&skeleton);
    targets[3] = 0.5;
    for _ in 0..2 * SECOND {
        simulation.step(&targets);
    }
    let angle = simulation.angle(3);
    assert!((angle - 0.5).abs() < 0.15, "{angle}");
}

#[test]
fn the_same_targets_give_the_same_motion() {
    let ground = Track::mixed().ground();
    let skeleton = Skeleton::dog();
    let run = || {
        let mut simulation = Simulation::new(&skeleton, &ground).unwrap();
        for step in 0..5 * SECOND {
            simulation.step(&wave(&skeleton, step));
        }
        pose(&simulation, &skeleton)
    };
    assert_eq!(run(), run());
}

#[test]
fn a_head_that_lands_is_noticed() {
    let stilt = Skeleton {
        bones: vec![Bone {
            parent: None,
            end: [-0.1, -0.5],
        }],
    };
    let mut simulation = Simulation::new(&stilt, &Track::flat().ground()).unwrap();
    assert!(!simulation.head_touches_ground());
    assert!(simulation.touches_ground(0));
    for _ in 0..2 * SECOND {
        simulation.step(&[0.0]);
    }
    assert!(simulation.head_touches_ground());
}

#[test]
fn invalid_skeletons_are_rejected_with_the_reason() {
    let bone = |parent, x| Bone {
        parent,
        end: [x, 0.0],
    };
    let cases = [
        (vec![], Invalid::NoBones),
        (vec![bone(None, 1.0); MAX_BONES + 1], Invalid::TooManyBones),
        (vec![bone(Some(0), 1.0)], Invalid::Detached(0)),
        (
            vec![bone(None, 1.0), bone(Some(7), 2.0)],
            Invalid::Detached(1),
        ),
        (vec![bone(None, 0.1)], Invalid::TooShort(0)),
        (vec![bone(None, f32::NAN)], Invalid::TooShort(0)),
        (vec![bone(None, 2.5)], Invalid::TooLong(0)),
    ];
    let ground = Track::flat().ground();
    for (bones, reason) in cases {
        let skeleton = Skeleton { bones };
        assert_eq!(skeleton.validate(), Err(reason));
        assert_eq!(Simulation::new(&skeleton, &ground).err(), Some(reason));
        assert!(!reason.to_string().is_empty());
    }
}
