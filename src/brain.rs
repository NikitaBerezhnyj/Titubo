use crate::creature::Skeleton;
use fastrand::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// How far ahead of the head the ground is felt, in meters.
pub const LOOKAHEAD: [f32; 4] = [0.5, 1.0, 1.5, 2.0];
const HIDDEN: usize = 12;
/// Keeps first brains from slamming every muscle to its limit.
const FIRST_OUTPUT_SCALE: f32 = 0.05;
const MUTATION_RATE: f32 = 0.1;
const MUTATION_SIZE: f32 = 0.4;

/// A network with one hidden layer, sized by the body it drives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Brain {
    inputs: usize,
    outputs: usize,
    weights: Vec<f32>,
}

impl Brain {
    /// The clock (sine and cosine), the head's tilt, every joint angle,
    /// the contact of every limb end and the ground ahead.
    pub fn inputs_for(skeleton: &Skeleton) -> usize {
        3 + skeleton.bones.len() + skeleton.limb_ends().count() + LOOKAHEAD.len()
    }

    pub fn random(skeleton: &Skeleton, rng: &mut Rng) -> Self {
        let inputs = Self::inputs_for(skeleton);
        let outputs = skeleton.bones.len();
        let hidden = (inputs + 1) * HIDDEN;
        let weights = (0..weight_count(inputs, outputs))
            .map(|i| {
                let scale = if i < hidden { 1.0 } else { FIRST_OUTPUT_SCALE };
                gaussian(rng) * scale
            })
            .collect();
        Self {
            inputs,
            outputs,
            weights,
        }
    }

    /// Whether this brain can drive that body; a loaded one might not.
    pub fn fits(&self, skeleton: &Skeleton) -> bool {
        self.inputs == Self::inputs_for(skeleton)
            && self.outputs == skeleton.bones.len()
            && self.weights.len() == weight_count(self.inputs, self.outputs)
    }

    pub fn inputs(&self) -> usize {
        self.inputs
    }

    pub fn outputs(&self) -> usize {
        self.outputs
    }

    /// One value between -1 and 1 per muscle.
    pub fn think(&self, inputs: &[f32]) -> Vec<f32> {
        debug_assert_eq!(inputs.len(), self.inputs);
        let (first, second) = self.weights.split_at((self.inputs + 1) * HIDDEN);
        layer(second, &layer(first, inputs))
    }

    /// A mutated mix of two brains of the same body.
    pub fn child(a: &Self, b: &Self, rng: &mut Rng) -> Self {
        let genes = a.weights.iter().zip(&b.weights).map(|(&x, &y)| {
            let gene = if rng.bool() { x } else { y };
            if rng.f32() < MUTATION_RATE {
                gene + gaussian(rng) * MUTATION_SIZE
            } else {
                gene
            }
        });
        Self {
            inputs: a.inputs,
            outputs: a.outputs,
            weights: genes.collect(),
        }
    }
}

fn weight_count(inputs: usize, outputs: usize) -> usize {
    (inputs + 1) * HIDDEN + (HIDDEN + 1) * outputs
}

fn layer(weights: &[f32], inputs: &[f32]) -> Vec<f32> {
    weights
        .chunks_exact(inputs.len() + 1)
        .map(|row| {
            let sum: f32 = row.iter().zip(inputs).map(|(w, x)| w * x).sum();
            (sum + row[inputs.len()]).tanh()
        })
        .collect()
}

fn gaussian(rng: &mut Rng) -> f32 {
    let radius = (-2.0 * (1.0 - rng.f32()).ln()).sqrt();
    radius * (TAU * rng.f32()).cos()
}
