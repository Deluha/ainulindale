//! The choir: who sings, where they stand, and the overtones of their voices.

use alloc::vec::Vec;

use crate::vector::{Rotation, Vector, unit};

pub const PARTS: usize = 4;
pub const OVERTONES: usize = 5;

/// Pitch 0 sounds at this many hertz.
pub const BASE_HERTZ: f64 = 55.0;

/// One pitch for each part, in cents above 55 Hz, from the lowest part up.
pub type Chord = [f64; PARTS];

#[derive(Clone, Copy, Debug)]
pub struct Overtone {
    /// Relative to the pitch of the voice.
    pub ratio: f64,
    /// Relative to the loudness of the voice.
    pub loudness: f64,
}

pub struct Choir {
    /// Every part stands at all the places you get by reordering three numbers and
    /// changing their signs. A singer therefore always stands opposite another of the
    /// same part, and we keep only one of each such pair.
    pub parts: [Vec<Vector>; PARTS],
    pub overtones: [Overtone; OVERTONES],
}

impl Choir {
    /// Finds a choir by the number stored in a song.
    pub fn by_number(number: u32) -> Option<Choir> {
        match number {
            0 => Some(Choir::reference()),
            _ => None,
        }
    }

    /// The choir of the reference test in `docs/DESIGN.md`, with 6, 8, 12 and 48 singers.
    pub fn reference() -> Choir {
        let mut loudness = 1.0;
        Choir {
            parts: [
                one_of_each_pair([1.0, 0.0, 0.0]),
                one_of_each_pair([1.0, 1.0, 1.0]),
                one_of_each_pair([1.0, 1.0, 0.0]),
                one_of_each_pair([1.0, 2.0, 0.35]),
            ],
            overtones: core::array::from_fn(|i| {
                let k = (i + 1) as f64;
                let overtone = Overtone {
                    ratio: libm::sqrt(k * (k + 1.0) / 2.0),
                    loudness,
                };
                loudness *= 0.72;
                overtone
            }),
        }
    }

    /// Where the lone voice stands, seen from inside the choir. It lies off every line
    /// of the choir's symmetry.
    pub fn place_of_voice() -> Vector {
        unit([1.0, 2.0, 3.0])
    }

    /// How the whole choir turns to face a voice.
    pub fn facing(voice: Vector) -> Rotation {
        Rotation::shortest(Choir::place_of_voice(), voice)
    }
}

/// The frequency of a pitch in cents, in units of 55 Hz.
pub fn frequency(cents: f64) -> f64 {
    libm::exp2(cents / 1200.0)
}

/// All reorderings and sign changes of `v`, keeping one of each opposite pair.
fn one_of_each_pair(v: Vector) -> Vec<Vector> {
    let v = unit(v);
    let mut singers: Vec<Vector> = Vec::new();
    for [i, j, k] in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for signs in 0..8 {
            let sign = |bit: u32| if signs >> bit & 1 == 0 { 1.0 } else { -1.0 };
            let place = [v[i] * sign(0), v[j] * sign(1), v[k] * sign(2)];
            let opposite = place.map(|x| -x);
            // 0.0 and -0.0 are equal here, which is what we want.
            if !singers.iter().any(|&s| s == place || s == opposite) {
                singers.push(place);
            }
        }
    }
    singers
}
