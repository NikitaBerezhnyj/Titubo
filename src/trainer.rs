use crate::attempt::Attempt;
use crate::brain::Brain;
use crate::creature::{Invalid, Skeleton};
use crate::track::{Ground, Track};
use fastrand::Rng;
use std::sync::Mutex;
use std::thread;

pub const POPULATION: usize = 100;
const ELITES: usize = 4;
const TOURNAMENT: usize = 5;

/// Evolves the brains of one creature on one track.
pub struct Trainer {
    skeleton: Skeleton,
    track: Track,
    ground: Ground,
    brains: Vec<Brain>,
    attempts: Vec<Attempt>,
    history: Vec<f32>,
    generations: usize,
    rng: Rng,
}

impl Trainer {
    pub fn new(skeleton: Skeleton, track: &Track, seed: u64) -> Result<Self, Invalid> {
        skeleton.validate()?;
        let mut rng = Rng::with_seed(seed);
        let ground = track.ground();
        let brains = (0..POPULATION)
            .map(|_| Brain::random(&skeleton, &mut rng))
            .collect();
        let attempts = attempts(&skeleton, &ground)?;
        Ok(Self {
            skeleton,
            track: track.clone(),
            ground,
            brains,
            attempts,
            history: Vec::new(),
            generations: 0,
            rng,
        })
    }

    /// Continues from what was learned earlier: the champion runs again unchanged,
    /// among mutations of itself. The champion must fit the skeleton.
    pub fn resume(&mut self, champion: Brain, generations: usize, history: Vec<f32>) {
        for brain in &mut self.brains[1..] {
            *brain = Brain::child(&champion, &champion, &mut self.rng);
        }
        self.brains[0] = champion;
        self.generations = generations;
        self.history = history;
    }

    /// How many generations have finished, over every track.
    pub fn generations(&self) -> usize {
        self.generations
    }

    /// The running generation, one attempt per brain.
    pub fn attempts(&self) -> &[Attempt] {
        &self.attempts
    }

    pub fn track(&self) -> &Track {
        &self.track
    }

    pub fn ground(&self) -> &Ground {
        &self.ground
    }

    /// The furthest attempt still running.
    pub fn leader(&self) -> usize {
        let mut leader = 0;
        let mut furthest = f32::NEG_INFINITY;
        for (index, attempt) in self.attempts.iter().enumerate() {
            if !attempt.is_over() && attempt.distance() > furthest {
                (leader, furthest) = (index, attempt.distance());
            }
        }
        leader
    }

    /// The distance of the best attempt of every finished generation.
    pub fn history(&self) -> &[f32] {
        &self.history
    }

    /// The best brain of the last finished generation.
    pub fn champion(&self) -> Option<&Brain> {
        // Selection keeps the winner first.
        (self.generations > 0).then(|| &self.brains[0])
    }

    /// Advances every attempt by up to `steps`, on all cores. Returns true when that
    /// finished the generation and the next one has started.
    pub fn advance(&mut self, steps: usize) -> bool {
        let queue = Mutex::new(self.attempts.iter_mut().zip(&self.brains));
        let threads = thread::available_parallelism().map_or(1, usize::from);
        thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        // A `while let` would hold the lock for the whole attempt.
                        let next = queue.lock().expect("no worker panicked").next();
                        let Some((attempt, brain)) = next else { break };
                        for _ in 0..steps {
                            if attempt.is_over() {
                                break;
                            }
                            attempt.step(brain);
                        }
                    }
                });
            }
        });
        let finished = self.attempts.iter().all(Attempt::is_over);
        if finished {
            self.evolve();
        }
        finished
    }

    fn evolve(&mut self) {
        let mut ranked: Vec<usize> = (0..POPULATION).collect();
        let score = |i: usize| self.attempts[i].score();
        ranked.sort_by(|&a, &b| score(b).total_cmp(&score(a)));
        self.history.push(self.attempts[ranked[0]].distance());
        self.generations += 1;

        let mut next: Vec<Brain> = ranked[..ELITES]
            .iter()
            .map(|&i| self.brains[i].clone())
            .collect();
        while next.len() < POPULATION {
            let mut pick = || {
                let rank = (0..TOURNAMENT).map(|_| self.rng.usize(..POPULATION)).min();
                ranked[rank.unwrap_or(0)]
            };
            let (a, b) = (pick(), pick());
            next.push(Brain::child(
                &self.brains[a],
                &self.brains[b],
                &mut self.rng,
            ));
        }
        self.brains = next;
        self.attempts = attempts(&self.skeleton, &self.ground).expect("validated skeleton");
    }
}

fn attempts(skeleton: &Skeleton, ground: &Ground) -> Result<Vec<Attempt>, Invalid> {
    (0..POPULATION)
        .map(|_| Attempt::new(skeleton, ground))
        .collect()
}
