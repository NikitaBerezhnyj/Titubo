//! Saved creatures on one track at once. Each has a world of its own, so they
//! do not collide, and nothing learns.

use crate::brain::Brain;
use crate::creature::{Creature, Invalid};
use crate::physics::{DT, Simulation};
use crate::saving::Saved;
use crate::track::{Ground, Track};
use crate::walker::Walker;
use std::cmp::Ordering;
use std::fmt;
use std::ops::RangeInclusive;

pub const RACERS: RangeInclusive<usize> = 2..=6;
/// The time limit is this many seconds and one more for every meter of the track.
const BASE_TIME: f32 = 20.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Refused {
    Count,
    Untrained(String),
    Invalid(Invalid),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Refused::Count => write!(
                f,
                "A race needs {} to {} creatures.",
                RACERS.start(),
                RACERS.end()
            ),
            Refused::Untrained(name) => write!(f, "{name} has not been trained yet."),
            Refused::Invalid(invalid) => invalid.fmt(f),
        }
    }
}

/// How a racer is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Reached the end after this many seconds.
    Finished(f32),
    /// Got this far along the track, in meters.
    Reached(f32),
    /// The physics broke down.
    Broken,
}

impl Outcome {
    fn compare(self, other: Self) -> Ordering {
        use Outcome::*;
        match (self, other) {
            (Finished(a), Finished(b)) => a.total_cmp(&b),
            (Reached(a), Reached(b)) => b.total_cmp(&a),
            (Broken, Broken) => Ordering::Equal,
            (Finished(_), _) | (_, Broken) => Ordering::Less,
            (_, Finished(_)) | (Broken, _) => Ordering::Greater,
        }
    }
}

/// The indices of the outcomes from first place to last. Ties keep their order.
pub fn ranking(outcomes: &[Outcome]) -> Vec<usize> {
    let mut places: Vec<usize> = (0..outcomes.len()).collect();
    places.sort_by(|&a, &b| outcomes[a].compare(outcomes[b]));
    places
}

pub struct Racer {
    name: String,
    creature: Creature,
    brain: Brain,
    walker: Walker,
    finished: bool,
    fallen: bool,
}

impl Racer {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn creature(&self) -> &Creature {
        &self.creature
    }

    pub fn simulation(&self) -> &Simulation {
        self.walker.simulation()
    }

    pub fn fallen(&self) -> bool {
        self.fallen
    }

    pub fn is_running(&self) -> bool {
        !self.finished && !self.fallen
    }

    pub fn outcome(&self) -> Outcome {
        if self.simulation().exploded() {
            Outcome::Broken
        } else if self.finished {
            Outcome::Finished(self.walker.steps() as f32 * DT)
        } else {
            Outcome::Reached(self.simulation().head()[0])
        }
    }

    /// One step. A racer that finished or fell stays where it was.
    fn step(&mut self, finish: f32) {
        if !self.is_running() {
            return;
        }
        self.walker.step(&self.brain);
        let simulation = self.walker.simulation();
        if simulation.exploded() {
            self.fallen = true;
        } else if simulation.head()[0] >= finish {
            self.finished = true;
        } else {
            self.fallen = simulation.head_touches_ground();
        }
    }
}

pub struct Race {
    ground: Ground,
    racers: Vec<Racer>,
    steps: usize,
    limit: usize,
}

impl Race {
    pub fn new(entrants: &[Saved], track: &Track) -> Result<Self, Refused> {
        if !RACERS.contains(&entrants.len()) {
            return Err(Refused::Count);
        }
        let ground = track.ground();
        let racers = entrants
            .iter()
            .map(|saved| {
                let brain = saved
                    .brain
                    .clone()
                    .ok_or_else(|| Refused::Untrained(saved.name.clone()))?;
                let walker = Walker::new(&saved.creature.skeleton, &ground);
                Ok(Racer {
                    name: saved.name.clone(),
                    creature: saved.creature.clone(),
                    brain,
                    walker: walker.map_err(Refused::Invalid)?,
                    finished: false,
                    fallen: false,
                })
            })
            .collect::<Result<_, _>>()?;
        let limit = ((BASE_TIME + ground.finish()) / DT).round() as usize;
        Ok(Self {
            ground,
            racers,
            steps: 0,
            limit,
        })
    }

    pub fn step(&mut self) {
        if self.is_over() {
            return;
        }
        let finish = self.ground.finish();
        for racer in &mut self.racers {
            racer.step(finish);
        }
        self.steps += 1;
    }

    /// Nobody is left running, or the time is up.
    pub fn is_over(&self) -> bool {
        self.steps >= self.limit || !self.racers.iter().any(Racer::is_running)
    }

    pub fn ground(&self) -> &Ground {
        &self.ground
    }

    /// In the order they entered.
    pub fn racers(&self) -> &[Racer] {
        &self.racers
    }

    /// Seconds since the start.
    pub fn elapsed(&self) -> f32 {
        self.steps as f32 * DT
    }

    pub fn time_limit(&self) -> f32 {
        self.limit as f32 * DT
    }

    /// Racer indices from first place to last, as things stand.
    pub fn ranking(&self) -> Vec<usize> {
        let outcomes: Vec<_> = self.racers.iter().map(Racer::outcome).collect();
        ranking(&outcomes)
    }

    /// The one to watch: the furthest still running, or the winner once the race is over.
    pub fn leader(&self) -> usize {
        let ranking = self.ranking();
        let running = ranking
            .iter()
            .find(|&&i| !self.is_over() && self.racers[i].is_running());
        *running.unwrap_or(&ranking[0])
    }
}
