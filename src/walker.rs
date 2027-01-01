//! A brain driving one body over the ground, as training and races both do.

use crate::brain::{Brain, LOOKAHEAD};
use crate::creature::{Invalid, Skeleton};
use crate::physics::{DT, JOINT_LIMIT, Simulation};
use crate::track::Ground;
use std::f32::consts::TAU;

/// Beats of the rhythm clock per second.
const CLOCK_RATE: f32 = 1.5;

pub(crate) struct Walker {
    simulation: Simulation,
    ground: Ground,
    limb_ends: Vec<usize>,
    angles: Vec<f32>,
    steps: usize,
}

impl Walker {
    pub fn new(skeleton: &Skeleton, ground: &Ground) -> Result<Self, Invalid> {
        Ok(Self {
            simulation: Simulation::new(skeleton, ground)?,
            ground: ground.clone(),
            limb_ends: skeleton.limb_ends().collect(),
            angles: vec![0.0; skeleton.bones.len()],
            steps: 0,
        })
    }

    pub fn simulation(&self) -> &Simulation {
        &self.simulation
    }

    pub fn steps(&self) -> usize {
        self.steps
    }

    /// Lets the brain drive the muscles for one step. Returns the radians turned
    /// by the average joint.
    pub fn step(&mut self, brain: &Brain) -> f32 {
        let targets: Vec<f32> = brain
            .think(&self.senses())
            .iter()
            .map(|output| output * JOINT_LIMIT)
            .collect();
        self.simulation.step(&targets);
        self.steps += 1;

        let mut turned = 0.0;
        for (bone, last) in self.angles.iter_mut().enumerate() {
            let angle = self.simulation.angle(bone);
            turned += (angle - *last).abs();
            *last = angle;
        }
        turned / self.angles.len() as f32
    }

    fn senses(&self) -> Vec<f32> {
        let phase = TAU * CLOCK_RATE * self.steps as f32 * DT;
        let [x, _] = self.simulation.head();
        let under = self.ground.height_at(x);
        let mut senses = vec![phase.sin(), phase.cos(), self.simulation.tilt()];
        senses.extend(self.angles.iter().map(|angle| angle / JOINT_LIMIT));
        senses.extend(
            self.limb_ends
                .iter()
                .map(|&bone| f32::from(self.simulation.touches_ground(bone))),
        );
        senses.extend(LOOKAHEAD.map(|ahead| self.ground.height_at(x + ahead) - under));
        senses
    }
}
