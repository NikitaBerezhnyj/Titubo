//! Drawing a creature bone by bone. Points are in meters from the center of the head.

use crate::creature::{BONE_LENGTH, BONE_RADIUS, Bone, Creature, HEAD_RADIUS, Invalid, MAX_BONES};

#[derive(Default)]
pub struct Editor {
    creature: Creature,
    past: Vec<Creature>,
}

impl Editor {
    pub fn creature(&self) -> &Creature {
        &self.creature
    }

    /// The joint within `reach` of a point, nearest first: `None` for the head,
    /// otherwise the bone at whose far end it is.
    pub fn joint_near(&self, point: [f32; 2], reach: f32) -> Option<Option<usize>> {
        let head = (distance(point, [0.0, 0.0]), reach.max(HEAD_RADIUS), None);
        let ends = self
            .creature
            .skeleton
            .bones
            .iter()
            .enumerate()
            .map(|(index, bone)| (distance(point, bone.end), reach, Some(index)));
        std::iter::once(head)
            .chain(ends)
            .filter(|(away, reach, _)| away <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, _, joint)| joint)
    }

    /// The bone whose stroke passes nearest to a point, within `reach`.
    pub fn bone_near(&self, point: [f32; 2], reach: f32) -> Option<usize> {
        let skeleton = &self.creature.skeleton;
        let away = |bone: usize| {
            let [x, y] = skeleton.start(bone);
            let local = [point[0] - x, point[1] - y];
            self.creature.strokes[bone]
                .windows(2)
                .map(|pair| distance_to_segment(local, pair[0], pair[1]))
                .fold(f32::INFINITY, f32::min)
        };
        (0..skeleton.bones.len())
            .map(|bone| (away(bone), bone))
            .filter(|&(away, _)| away <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, bone)| bone)
    }

    /// Adds a bone from the joint of `parent` to where the drawn line stops.
    /// A refused bone changes nothing.
    pub fn add(&mut self, parent: Option<usize>, drawn: &[[f32; 2]]) -> Result<(), Invalid> {
        let skeleton = &self.creature.skeleton;
        let index = skeleton.bones.len();
        if index >= MAX_BONES {
            return Err(Invalid::TooManyBones);
        }
        let joint = parent.map_or([0.0, 0.0], |parent| skeleton.bones[parent].end);
        let end = drawn.last().copied().unwrap_or(joint);
        let length = distance(joint, end);
        if length.is_nan() || length < *BONE_LENGTH.start() {
            return Err(Invalid::TooShort(index));
        }
        if length > *BONE_LENGTH.end() {
            return Err(Invalid::TooLong(index));
        }

        let relative = |[x, y]: [f32; 2]| [x - joint[0], y - joint[1]];
        let last = relative(end);
        let mut stroke = vec![[0.0, 0.0]];
        // The first drawn point is replaced by the joint it was aimed at.
        for &point in drawn.iter().take(drawn.len() - 1).skip(1) {
            let point = relative(point);
            let previous = stroke[stroke.len() - 1];
            // Thinned, because every creature of a population draws its strokes each frame.
            if distance(point, previous) >= BONE_RADIUS && distance(point, last) >= BONE_RADIUS {
                stroke.push(point);
            }
        }
        stroke.push(last);

        self.remember();
        self.creature.skeleton.bones.push(Bone { parent, end });
        self.creature.strokes.push(stroke);
        Ok(())
    }

    /// Removes a bone and everything hanging from it.
    pub fn delete(&mut self, bone: usize) {
        if bone >= self.creature.skeleton.bones.len() {
            return;
        }
        self.remember();
        let old = std::mem::take(&mut self.creature);
        // Where each old bone ended up; parents come before their children.
        let mut moved: Vec<Option<usize>> = Vec::new();
        for (index, (mut kept, stroke)) in
            old.skeleton.bones.into_iter().zip(old.strokes).enumerate()
        {
            let orphaned = kept.parent.is_some_and(|parent| moved[parent].is_none());
            if index == bone || orphaned {
                moved.push(None);
                continue;
            }
            kept.parent = kept.parent.and_then(|parent| moved[parent]);
            moved.push(Some(self.creature.strokes.len()));
            self.creature.skeleton.bones.push(kept);
            self.creature.strokes.push(stroke);
        }
    }

    pub fn clear(&mut self) {
        if !self.creature.strokes.is_empty() {
            self.remember();
            self.creature = Creature::default();
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn undo(&mut self) {
        if let Some(creature) = self.past.pop() {
            self.creature = creature;
        }
    }

    fn remember(&mut self) {
        self.past.push(self.creature.clone());
    }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn distance_to_segment(point: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let squared = along[0] * along[0] + along[1] * along[1];
    let t = if squared > 0.0 {
        ((point[0] - a[0]) * along[0] + (point[1] - a[1]) * along[1]) / squared
    } else {
        0.0
    }
    .clamp(0.0, 1.0);
    distance(point, [a[0] + along[0] * t, a[1] + along[1] * t])
}
