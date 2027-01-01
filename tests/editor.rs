use titubo::creature::{BONE_LENGTH, Creature, Invalid, MAX_BONES, Skeleton};
use titubo::editor::Editor;
use titubo::physics::Simulation;
use titubo::track::Track;
use titubo::trainer::Trainer;

/// A straight drag from one point to another.
fn line(from: [f32; 2], to: [f32; 2]) -> [[f32; 2]; 2] {
    [from, to]
}

/// A leg of two bones and a tail, both hanging from the head.
fn drawn() -> Editor {
    let mut editor = Editor::default();
    editor
        .add(None, &line([0.0, 0.0], [0.0, -0.6]))
        .expect("leg");
    editor
        .add(Some(0), &[[0.0, -0.6], [0.4, -0.8], [0.1, -1.2]])
        .expect("shin");
    editor
        .add(None, &[[0.0, 0.0], [-0.4, 0.3], [-0.8, -0.1]])
        .expect("tail");
    editor
}

/// Where the stroke of a bone is, relative to the head.
fn placed(creature: &Creature, bone: usize) -> Vec<[f32; 2]> {
    let [x, y] = creature.skeleton.start(bone);
    creature.strokes[bone]
        .iter()
        .map(|point| [point[0] + x, point[1] + y])
        .collect()
}

fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-5
}

#[test]
fn bones_grow_from_the_head_and_from_joints() {
    let editor = drawn();
    let creature = editor.creature();
    let parents: Vec<_> = creature.skeleton.bones.iter().map(|b| b.parent).collect();
    assert_eq!(parents, [None, Some(0), None]);
    assert_eq!(creature.skeleton.validate(), Ok(()));
    assert_eq!(creature.strokes.len(), 3);
    for (point, expected) in
        placed(creature, 1)
            .into_iter()
            .zip([[0.0, -0.6], [0.4, -0.8], [0.1, -1.2]])
    {
        assert!(close(point, expected), "{point:?}");
    }
}

#[test]
fn a_stroke_starts_at_the_joint_however_it_was_grabbed() {
    let mut editor = Editor::default();
    editor
        .add(None, &line([0.1, 0.05], [0.0, -0.6]))
        .expect("leg");
    assert_eq!(editor.creature().strokes[0][0], [0.0, 0.0]);
}

#[test]
fn joints_and_bones_are_found_near_the_pointer() {
    let editor = drawn();
    assert_eq!(editor.joint_near([0.1, 0.1], 0.1), Some(None));
    assert_eq!(editor.joint_near([0.05, -0.62], 0.1), Some(Some(0)));
    assert_eq!(editor.joint_near([1.0, 1.0], 0.1), None);
    // On the bend of the shin, far from the straight segment between its ends.
    assert_eq!(editor.bone_near([0.4, -0.8], 0.05), Some(1));
    assert_eq!(editor.bone_near([1.0, 1.0], 0.05), None);
}

#[test]
fn bones_outside_the_limits_are_refused_and_change_nothing() {
    let mut editor = drawn();
    let before = editor.creature().clone();
    let short = [0.0, BONE_LENGTH.start() - 0.05];
    let long = [0.0, BONE_LENGTH.end() + 0.05];
    let loop_back = [[0.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [0.0, 0.05]];
    assert_eq!(
        editor.add(None, &line([0.0, 0.0], short)),
        Err(Invalid::TooShort(3))
    );
    assert_eq!(
        editor.add(None, &line([0.0, 0.0], long)),
        Err(Invalid::TooLong(3))
    );
    assert_eq!(editor.add(None, &loop_back), Err(Invalid::TooShort(3)));
    assert_eq!(editor.add(None, &[]), Err(Invalid::TooShort(3)));
    assert_eq!(editor.creature(), &before);

    // One step back is still the tail, not a refused bone.
    editor.undo();
    assert_eq!(editor.creature().strokes.len(), 2);
}

#[test]
fn a_creature_cannot_have_too_many_bones() {
    let mut editor = Editor::default();
    for _ in 0..MAX_BONES {
        editor
            .add(None, &line([0.0, 0.0], [0.0, -0.5]))
            .expect("fits");
    }
    assert_eq!(
        editor.add(None, &line([0.0, 0.0], [0.0, -0.5])),
        Err(Invalid::TooManyBones)
    );
    assert_eq!(editor.creature().skeleton.validate(), Ok(()));
}

#[test]
fn deleting_a_bone_takes_what_hangs_from_it_and_keeps_the_rest() {
    let mut editor = drawn();
    let tail = placed(editor.creature(), 2);
    editor
        .add(Some(2), &line([-0.8, -0.1], [-1.2, -0.1]))
        .expect("tip");
    let tip = placed(editor.creature(), 3);

    editor.delete(0);
    let creature = editor.creature();
    let parents: Vec<_> = creature.skeleton.bones.iter().map(|b| b.parent).collect();
    assert_eq!(parents, [None, Some(0)]);
    assert_eq!(placed(creature, 0), tail);
    assert_eq!(placed(creature, 1), tip);

    editor.undo();
    assert_eq!(editor.creature().strokes.len(), 4);
}

#[test]
fn clear_and_each_step_can_be_undone() {
    let mut editor = drawn();
    let full = editor.creature().clone();
    editor.clear();
    assert_eq!(editor.creature(), &Creature::default());
    assert_eq!(editor.creature().skeleton.validate(), Err(Invalid::NoBones));
    editor.clear();
    editor.undo();
    assert_eq!(editor.creature(), &full);

    for _ in 0..3 {
        editor.undo();
    }
    assert_eq!(editor.creature(), &Creature::default());
    assert!(!editor.can_undo());
}

#[test]
fn a_head_with_nothing_under_it_cannot_be_trained() {
    let mut editor = Editor::default();
    editor
        .add(None, &line([0.0, 0.0], [0.0, 0.6]))
        .expect("antenna");
    let skeleton = &editor.creature().skeleton;
    assert_eq!(skeleton.validate(), Err(Invalid::HeadOnGround));
    assert!(!Invalid::HeadOnGround.to_string().is_empty());
}

#[test]
fn a_head_held_barely_up_starts_off_the_ground() {
    let mut editor = Editor::default();
    editor
        .add(None, &line([0.0, 0.0], [0.5, -0.17]))
        .expect("prop");
    let skeleton = &editor.creature().skeleton;
    let simulation = Simulation::new(skeleton, &Track::flat().ground()).expect("valid");
    assert!(!simulation.head_touches_ground());
}

#[test]
fn strokes_move_with_their_bones() {
    let editor = drawn();
    let creature = editor.creature();
    let mut simulation =
        Simulation::new(&creature.skeleton, &Track::flat().ground()).expect("valid");
    for _ in 0..60 {
        simulation.step(&[0.8, -0.8, 0.5]);
    }
    for (bone, stroke) in creature.strokes.iter().enumerate() {
        let points: Vec<[f32; 2]> = simulation.place(bone, stroke).collect();
        let [joint, end] = simulation.bone(bone);
        assert!(close(points[0], joint));
        assert!(close(points[points.len() - 1], end));
    }
}

#[test]
fn straight_creatures_end_where_their_bones_do() {
    for (name, skeleton) in Skeleton::presets() {
        let creature = Creature::straight(skeleton);
        for (bone, part) in creature.skeleton.bones.iter().enumerate() {
            let points = placed(&creature, bone);
            assert!(close(points[points.len() - 1], part.end), "{name}");
        }
    }
}

#[test]
fn a_drawn_creature_can_be_trained() {
    let skeleton = drawn().creature().skeleton.clone();
    let mut trainer = Trainer::new(skeleton, &Track::mixed(), 1).expect("valid");
    // Longer than the longest attempt.
    assert!(trainer.advance(2000));
    assert_eq!(trainer.history().len(), 1);
}
