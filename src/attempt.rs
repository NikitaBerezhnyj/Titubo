use crate::brain::Brain;
use crate::creature::{Invalid, Skeleton};
use crate::physics::{DT, Simulation};
use crate::track::Ground;
use crate::walker::Walker;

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
    walker: Walker,
    start: f32,
    effort: f32,
    mark: f32,
    marked_at: usize,
    over: bool,
}

impl Attempt {
    pub fn new(skeleton: &Skeleton, ground: &Ground) -> Result<Self, Invalid> {
        let walker = Walker::new(skeleton, ground)?;
        let start = walker.simulation().head()[0];
        Ok(Self {
            walker,
            start,
            effort: 0.0,
            mark: 0.0,
            marked_at: 0,
            over: false,
        })
    }

    pub fn simulation(&self) -> &Simulation {
        self.walker.simulation()
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    /// How far along the track the head is from where it started.
    pub fn distance(&self) -> f32 {
        self.simulation().head()[0] - self.start
    }

    /// What selection ranks by.
    pub fn score(&self) -> f32 {
        if self.simulation().exploded() {
            return f32::MIN;
        }
        self.distance() - EFFORT_COST * self.effort
    }

    /// Lets the brain drive the muscles for one step, unless the attempt is over.
    pub fn step(&mut self, brain: &Brain) {
        if self.over {
            return;
        }
        self.effort += self.walker.step(brain);
        let steps = self.walker.steps();

        if self.distance() > self.mark + PROGRESS {
            self.mark = self.distance();
            self.marked_at = steps;
        }
        self.over = self.simulation().head_touches_ground()
            || self.simulation().exploded()
            || steps >= TIME_LIMIT
            || steps - self.marked_at >= STALL_LIMIT;
    }
}
