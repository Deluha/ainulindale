//! The choir: who sings, where they stand, and the overtones of their voices.

use alloc::vec::Vec;

use crate::sound::Manner;
use crate::vector::{Rotation, Vector, dot, unit};

pub const PARTS: usize = 4;
pub const OVERTONES: usize = 5;

/// Pitch 0 sounds at this many hertz.
pub const BASE_HERTZ: f64 = 55.0;

/// The echo fades with distance from the lone voice. Higher means faster.
const ECHO_FOCUS: f64 = 2.2;

/// One pitch for each part, in cents above 55 Hz, from the lowest part up.
pub type Chord = [f64; PARTS];

#[derive(Clone, Copy, Debug)]
pub struct Overtone {
    /// Relative to the pitch of the voice.
    pub ratio: f64,
    /// Relative to the loudness of the voice.
    pub loudness: f64,
}

/// The sphere a choir sings to. It shapes the land and isn't heard.
#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    /// How fine its patterns are. At 2, a note draws what a note twice as high would
    /// draw at 1.
    pub fineness: f64,
    /// The sea covers this share of it.
    pub sea: f64,
}

pub struct Choir {
    /// Every part stands at all the places you get by reordering three numbers and
    /// changing their signs. A singer therefore always stands opposite another of the
    /// same part, and we keep only one of each such pair.
    pub parts: [Vec<Vector>; PARTS],
    pub overtones: [Overtone; OVERTONES],
    /// How far below the lone note the choir sings its second echo, in cents.
    pub echo_below: f64,
    pub sphere: Sphere,
    /// How it sings, as far as only the ear can tell.
    pub manner: Manner,
}

impl Choir {
    /// Finds a choir by the number stored in a song.
    pub fn by_number(number: u32) -> Option<Choir> {
        match number {
            0 => Some(Choir::reference()),
            1 => Some(Choir::glass()),
            2 => Some(Choir::ordinary()),
            _ => None,
        }
    }

    /// The choir of the reference test in `docs/DESIGN.md`, with 6, 8, 12 and 48 singers.
    /// Its voices ring like bells, with the overtones of a sphere.
    pub fn reference() -> Choir {
        let sphere = Sphere {
            fineness: 1.0,
            sea: 0.65,
        };
        Choir::new(sphere_overtone, 0.72, 951.0, sphere, Manner::BELLS)
    }

    /// The same overtones, but the higher ones are much softer. Its world is one of islands.
    pub fn glass() -> Choir {
        let sphere = Sphere {
            fineness: 1.6,
            sea: 0.75,
        };
        Choir::new(sphere_overtone, 0.5, 951.0, sphere, Manner::GLASS)
    }

    /// The overtones of human voices, for ordinary scales. Its world is one of broad
    /// continents.
    pub fn ordinary() -> Choir {
        let sphere = Sphere {
            fineness: 0.6,
            sea: 0.55,
        };
        Choir::new(|k| k, 0.72, 1200.0, sphere, Manner::VOICES)
    }

    /// Each overtone has `fade` times the loudness of the one below.
    fn new(
        ratio: fn(f64) -> f64,
        fade: f64,
        echo_below: f64,
        sphere: Sphere,
        manner: Manner,
    ) -> Choir {
        let mut loudness = 1.0;
        Choir {
            parts: [
                one_of_each_pair([1.0, 0.0, 0.0]),
                one_of_each_pair([1.0, 1.0, 1.0]),
                one_of_each_pair([1.0, 1.0, 0.0]),
                one_of_each_pair([1.0, 2.0, 0.35]),
            ],
            overtones: core::array::from_fn(|i| {
                let overtone = Overtone {
                    ratio: ratio((i + 1) as f64),
                    loudness,
                };
                loudness *= fade;
                overtone
            }),
            echo_below,
            sphere,
            manner,
        }
    }

    /// Where the lone voice stands, seen from inside the choir. It lies off every line
    /// of the choir's symmetry.
    pub fn place_of_voice() -> Vector {
        unit([1.0, 2.0, 3.0])
    }

    /// How loudly the singers of a part echo the lone voice. The first of each pair is for
    /// the singer in `parts`, and the second for the one standing opposite. The squares of
    /// all of a part's shares add up to 1, as they do for its own notes.
    pub fn echo_shares(&self, part: usize) -> Vec<[f64; 2]> {
        // The choir turns as a whole, so the angles to the voice are always the same.
        let voice = Choir::place_of_voice();
        let loudness = |cosine: f64| libm::exp(ECHO_FOCUS * (cosine - 1.0));
        let mut shares: Vec<[f64; 2]> = self.parts[part]
            .iter()
            .map(|&singer| dot(singer, voice))
            .map(|cosine| [loudness(cosine), loudness(-cosine)])
            .collect();
        let squares: f64 = shares.iter().flatten().map(|share| share * share).sum();
        let length = libm::sqrt(squares);
        for share in shares.iter_mut().flatten() {
            *share /= length;
        }
        shares
    }

    /// How the whole choir turns to face a voice.
    pub fn facing(voice: Vector) -> Rotation {
        Rotation::shortest(Choir::place_of_voice(), voice)
    }
}

/// The natural pitches of a sphere, relative to the lowest.
fn sphere_overtone(k: f64) -> f64 {
    libm::sqrt(k * (k + 1.0) / 2.0)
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
