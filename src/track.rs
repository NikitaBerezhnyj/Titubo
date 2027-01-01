use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::ops::RangeInclusive;

/// Flat ground before the start and after the finish.
pub const APRON: f32 = 10.0;
const HILL_SPACING: f32 = 0.5;
const STEP_TREAD: f32 = 0.8;
const RUBBLE_SPACING: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Flat,
    Hill,
    StepsUp,
    StepsDown,
    Rubble,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Flat,
        Kind::Hill,
        Kind::StepsUp,
        Kind::StepsDown,
        Kind::Rubble,
    ];

    pub fn length_range(self) -> RangeInclusive<f32> {
        match self {
            Kind::Flat => 2.0..=100.0,
            Kind::Hill => 6.0..=20.0,
            Kind::StepsUp | Kind::StepsDown | Kind::Rubble => 2.0..=20.0,
        }
    }

    /// The crest of a hill, the rise of one step or the tallest bump of rubble.
    pub fn height_range(self) -> RangeInclusive<f32> {
        match self {
            Kind::Flat => 0.0..=0.0,
            Kind::Hill => 0.2..=1.2,
            Kind::StepsUp | Kind::StepsDown => 0.05..=0.2,
            Kind::Rubble => 0.02..=0.2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub kind: Kind,
    pub length: f32,
    pub height: f32,
}

impl Piece {
    pub fn new(kind: Kind, length: f32, height: f32) -> Self {
        Self {
            kind,
            length,
            height,
        }
        .clamped()
    }

    pub fn clamped(self) -> Self {
        let clamp =
            |value: f32, range: RangeInclusive<f32>| value.max(*range.start()).min(*range.end());
        Self {
            kind: self.kind,
            length: clamp(self.length, self.kind.length_range()),
            height: clamp(self.height, self.kind.height_range()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub pieces: Vec<Piece>,
}

impl Track {
    pub fn flat() -> Self {
        Self {
            pieces: vec![Piece::new(Kind::Flat, 100.0, 0.0)],
        }
    }

    pub fn mixed() -> Self {
        use Kind::*;
        let pieces = [
            (Flat, 12.0, 0.0),
            (Hill, 10.0, 0.4),
            (Flat, 3.0, 0.0),
            (Hill, 10.0, 0.8),
            (Flat, 3.0, 0.0),
            (Hill, 8.0, 1.0),
            (Flat, 3.0, 0.0),
            (StepsUp, 4.0, 0.08),
            (Flat, 3.0, 0.0),
            (StepsDown, 4.0, 0.08),
            (Flat, 3.0, 0.0),
            (Rubble, 8.0, 0.08),
            (StepsUp, 5.0, 0.15),
            (StepsDown, 5.0, 0.15),
            (Rubble, 10.0, 0.15),
        ];
        Self {
            pieces: pieces
                .map(|(kind, length, height)| Piece::new(kind, length, height))
                .to_vec(),
        }
    }

    pub fn ground(&self) -> Ground {
        let mut points = vec![[-APRON, 0.0], [0.0, 0.0]];
        for (index, piece) in self.pieces.iter().enumerate() {
            lay(&mut points, piece.clamped(), index as u64);
        }
        let [finish, height] = points[points.len() - 1];
        points.push([finish + APRON, height]);
        Ground { points, finish }
    }
}

fn lay(points: &mut Vec<[f32; 2]>, piece: Piece, seed: u64) {
    let [x, y] = points[points.len() - 1];
    let Piece {
        kind,
        length,
        height,
    } = piece;
    let parts = |spacing: f32| (length / spacing).ceil() as usize;
    match kind {
        Kind::Flat => points.push([x + length, y]),
        Kind::Hill => {
            let count = parts(HILL_SPACING);
            points.extend((1..=count).map(|i| {
                let t = i as f32 / count as f32;
                [x + length * t, y + height * 0.5 * (1.0 - (TAU * t).cos())]
            }));
        }
        Kind::StepsUp | Kind::StepsDown => {
            let rise = if kind == Kind::StepsUp {
                height
            } else {
                -height
            };
            let count = parts(STEP_TREAD);
            for i in 1..=count {
                let [left, _] = points[points.len() - 1];
                let level = y + rise * i as f32;
                points.push([left, level]);
                points.push([x + length * i as f32 / count as f32, level]);
            }
        }
        Kind::Rubble => {
            // A fixed seed keeps the ground identical between attempts and launches.
            let mut rng = fastrand::Rng::with_seed(seed);
            let count = parts(RUBBLE_SPACING);
            points.extend((1..count).map(|i| {
                let t = i as f32 / count as f32;
                [x + length * t, y + height * rng.f32()]
            }));
            points.push([x + length, y]);
        }
    }
}

/// The built surface of a track: a polyline from left to right whose step risers are vertical.
#[derive(Clone, Debug, PartialEq)]
pub struct Ground {
    points: Vec<[f32; 2]>,
    finish: f32,
}

impl Ground {
    pub fn points(&self) -> &[[f32; 2]] {
        &self.points
    }

    pub fn finish(&self) -> f32 {
        self.finish
    }

    /// On a riser, the height of the side further along the track.
    pub fn height_at(&self, x: f32) -> f32 {
        let next = self.points.partition_point(|point| point[0] <= x);
        if next == 0 {
            return self.points[0][1];
        }
        let [x0, y0] = self.points[next - 1];
        match self.points.get(next) {
            Some(&[x1, y1]) => y0 + (y1 - y0) * (x - x0) / (x1 - x0),
            None => y0,
        }
    }
}
