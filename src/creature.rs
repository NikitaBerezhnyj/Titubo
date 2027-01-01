use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::RangeInclusive;

pub const HEAD_RADIUS: f32 = 0.18;
pub const BONE_RADIUS: f32 = 0.05;
pub const BONE_LENGTH: RangeInclusive<f32> = 0.2..=2.0;
pub const MAX_BONES: usize = 16;
/// How far below the head a bone must reach for the head to start off the ground.
const HEAD_CLEARANCE: f32 = 0.02;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bone {
    /// An earlier bone, or `None` for the head.
    pub parent: Option<usize>,
    /// The far end, relative to the center of the head.
    pub end: [f32; 2],
}

/// A head at the origin and the bones hanging from it, drawn facing right.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Skeleton {
    pub bones: Vec<Bone>,
}

/// A skeleton and how each of its bones was drawn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    pub skeleton: Skeleton,
    /// One line per bone, from its joint to its far end, relative to the joint.
    pub strokes: Vec<Vec<[f32; 2]>>,
}

impl Creature {
    /// A creature whose bones are drawn as the straight segments they are.
    pub fn straight(skeleton: Skeleton) -> Self {
        let strokes = (0..skeleton.bones.len())
            .map(|bone| {
                let [x, y] = skeleton.start(bone);
                let [end_x, end_y] = skeleton.bones[bone].end;
                vec![[0.0, 0.0], [end_x - x, end_y - y]]
            })
            .collect();
        Self { skeleton, strokes }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Invalid {
    NoBones,
    TooManyBones,
    /// A bone does not hang from the head or an earlier bone.
    Detached(usize),
    TooShort(usize),
    TooLong(usize),
    /// Nothing holds the head up, so every attempt would end as it starts.
    HeadOnGround,
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Invalid::NoBones => write!(f, "A creature needs at least one bone."),
            Invalid::TooManyBones => write!(f, "A creature can have at most {MAX_BONES} bones."),
            Invalid::Detached(bone) => write!(f, "Bone {} is not connected.", bone + 1),
            Invalid::TooShort(bone) => write!(
                f,
                "Bone {} is shorter than {} m.",
                bone + 1,
                BONE_LENGTH.start()
            ),
            Invalid::TooLong(bone) => write!(
                f,
                "Bone {} is longer than {} m.",
                bone + 1,
                BONE_LENGTH.end()
            ),
            Invalid::HeadOnGround => {
                write!(
                    f,
                    "The head is on the ground: add a bone reaching below it."
                )
            }
        }
    }
}

impl Skeleton {
    /// Where the joint of a bone is: the end of its parent, or the center of the head.
    pub fn start(&self, bone: usize) -> [f32; 2] {
        self.bones[bone]
            .parent
            .map_or([0.0, 0.0], |parent| self.bones[parent].end)
    }

    /// The bones nothing hangs from.
    pub fn limb_ends(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.bones.len())
            .filter(|&bone| self.bones.iter().all(|other| other.parent != Some(bone)))
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        if self.bones.is_empty() {
            return Err(Invalid::NoBones);
        }
        if self.bones.len() > MAX_BONES {
            return Err(Invalid::TooManyBones);
        }
        for (index, bone) in self.bones.iter().enumerate() {
            if bone.parent.is_some_and(|parent| parent >= index) {
                return Err(Invalid::Detached(index));
            }
            let [x0, y0] = self.start(index);
            let length = (bone.end[0] - x0).hypot(bone.end[1] - y0);
            // The slack forgives rounding; a NaN length fails the first test.
            if length.is_nan() || length < BONE_LENGTH.start() - 1e-4 {
                return Err(Invalid::TooShort(index));
            }
            if length > BONE_LENGTH.end() + 1e-4 {
                return Err(Invalid::TooLong(index));
            }
        }
        let holds_head = |bone: &Bone| bone.end[1] - BONE_RADIUS < -HEAD_RADIUS - HEAD_CLEARANCE;
        if !self.bones.iter().any(holds_head) {
            return Err(Invalid::HeadOnGround);
        }
        Ok(())
    }

    pub fn presets() -> [(&'static str, Skeleton); 4] {
        [
            ("Biped", Self::biped()),
            ("Dog", Self::dog()),
            ("Caterpillar", Self::caterpillar()),
            ("Tripod", Self::tripod()),
        ]
    }

    pub fn biped() -> Self {
        Self::from_parts(&[
            (None, [0.0, -0.6]),
            (Some(0), [0.15, -1.05]),
            (Some(1), [0.1, -1.55]),
            (Some(0), [-0.15, -1.05]),
            (Some(3), [-0.2, -1.55]),
        ])
    }

    pub fn dog() -> Self {
        Self::from_parts(&[
            (None, [-0.3, -0.2]),
            (Some(0), [-1.2, -0.2]),
            (Some(0), [-0.15, -0.55]),
            (Some(2), [-0.2, -0.9]),
            (Some(0), [-0.45, -0.55]),
            (Some(4), [-0.5, -0.9]),
            (Some(1), [-1.05, -0.55]),
            (Some(6), [-1.15, -0.9]),
            (Some(1), [-1.35, -0.55]),
            (Some(8), [-1.45, -0.9]),
        ])
    }

    pub fn caterpillar() -> Self {
        Self::from_parts(&[
            (None, [-0.35, -0.3]),
            (Some(0), [-0.75, -0.3]),
            (Some(1), [-1.15, -0.3]),
            (Some(2), [-1.55, -0.3]),
            (Some(3), [-1.95, -0.3]),
        ])
    }

    pub fn tripod() -> Self {
        Self::from_parts(&[
            (None, [0.0, -0.4]),
            (Some(0), [-0.45, -0.65]),
            (Some(1), [-0.55, -1.15]),
            (Some(0), [0.05, -0.75]),
            (Some(3), [-0.05, -1.15]),
            (Some(0), [0.45, -0.6]),
            (Some(5), [0.55, -1.15]),
        ])
    }

    fn from_parts(parts: &[(Option<usize>, [f32; 2])]) -> Self {
        Self {
            bones: parts
                .iter()
                .map(|&(parent, end)| Bone { parent, end })
                .collect(),
        }
    }
}
