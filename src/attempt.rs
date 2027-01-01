use crate::brain::{Brain, LOOKAHEAD};
use crate::creature::{Invalid, Skeleton};
use crate::physics::{DT, JOINT_LIMIT, Simulation};
use crate::track::Ground;
use std::f32::consts::TAU;

/// Beats of the rhythm clock per second.
const CLOCK_RATE: f32 = 1.5;
const TIME_LIMIT: usize = seconds(20.0);
const STALL_LIMIT: usize = seconds(4.0);
/// Gaining less than this within the stall limit is not progress.
const PROGRESS: f32 = 0.2;
/// Meters of score lost per radian turned by the average joint.
const EFFORT_COST: f32 = 0.03;

const fn seconds(time: f32) -> usize {
    (time / DT) as usize
}

/// One brain trying to get as far as it can.
pub struct Attempt {
    simulation: Simulation,
    ground: Ground,
    limb_ends: Vec<usize>,
    angles: Vec<f32>,
    start: f32,
    steps: usize,
    effort: f32,
    mark: f32,
    marked_at: usize,
    over: bool,
}

impl Attempt {
    pub fn new(skeleton: &Skeleton, ground: &Ground) -> Result<Self, Invalid> {
        let simulation = Simulation::new(skeleton, ground)?;
        let start = simulation.head()[0];
        Ok(Self {
            simulation,
            ground: ground.clone(),
            limb_ends: skeleton.limb_ends().collect(),
            angles: vec![0.0; skeleton.bones.len()],
            start,
            steps: 0,
            effort: 0.0,
            mark: 0.0,
            marked_at: 0,
            over: false,
        })
    }

    pub fn simulation(&self) -> &Simulation {
        &self.simulation
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    /// How far along the track the head is from where it started.
    pub fn distance(&self) -> f32 {
        self.simulation.head()[0] - self.start
    }

    /// What selection ranks by.
    pub fn score(&self) -> f32 {
        if self.simulation.exploded() {
            return f32::MIN;
        }
        self.distance() - EFFORT_COST * self.effort
    }

    /// Lets the brain drive the muscles for one step, unless the attempt is over.
    pub fn step(&mut self, brain: &Brain) {
        if self.over {
            return;
        }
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
        self.effort += turned / self.angles.len() as f32;

        if self.distance() > self.mark + PROGRESS {
            self.mark = self.distance();
            self.marked_at = self.steps;
        }
        self.over = self.simulation.head_touches_ground()
            || self.simulation.exploded()
            || self.steps >= TIME_LIMIT
            || self.steps - self.marked_at >= STALL_LIMIT;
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
