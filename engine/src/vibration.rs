//! How voices move the sphere, and where it stays still.
//!
//! A sphere rings in patterns, numbered 1 to 48 here. Each voice sets off the patterns
//! whose own pitch is close to one of its overtones. Seen from the voice, pattern `l`
//! has the shape of the Legendre polynomial of degree `l`.

use alloc::vec;
use alloc::vec::Vec;

use crate::choir::{BASE_HERTZ, Choir, Chord, PARTS, frequency};
use crate::globe::Globe;
use crate::vector::{Rotation, Vector, dot};

const PATTERNS: usize = 48;
/// Opposite singers cancel each other's odd patterns, so a part has only the even ones.
const EVEN_PATTERNS: usize = PATTERNS / 2;

/// How sharply the sphere rings. Higher means that fewer patterns answer a note.
const SHARPNESS: f64 = 22.0;
/// Overtones closer than this, in hertz, move the sphere together.
const TOGETHER_HERTZ: f64 = 0.6;
/// Keeps the stillest places from standing out without limit.
const SOFTENING: f64 = 0.15;
/// The loudness of the lone voice, where every part of the choir has 1.
pub const VOICE_LOUDNESS: f64 = 2.0;

/// Stillness is kept in whole steps of this size. Adding whole numbers gives the same
/// total in any order, and a note can be taken away again without a trace.
pub const STEPS_PER_UNIT: f64 = (1 << 20) as f64;

/// Places are worked through in blocks that fit the processor's nearest memory.
const BLOCK: usize = 256;

/// The shapes of all patterns, for a choir that faces one way. This is most of the work
/// and doesn't depend on pitch, so one stance serves every note from the same place.
pub struct Stance {
    overtones: [crate::choir::Overtone; crate::choir::OVERTONES],
    places: usize,
    /// For each part, one row over all places for each even pattern.
    parts: [Vec<f64>; PARTS],
    /// The same for the lone voice, for every pattern. Empty while the choir is alone.
    voice: Vec<f64>,
}

#[derive(Clone, Copy)]
enum Source {
    Part(usize),
    Voice,
}

/// One overtone of one voice.
struct Sounding {
    hertz: f64,
    source: Source,
    /// How strongly it sets off each pattern: real and imaginary parts.
    response: [(f64, f64); PATTERNS],
}

impl Stance {
    /// The choir on its own, not turned.
    pub fn alone(globe: &Globe, choir: &Choir) -> Stance {
        Stance::new(globe, choir, Rotation::NONE, None)
    }

    /// The choir turned to face a lone voice.
    pub fn facing(globe: &Globe, choir: &Choir, voice: Vector) -> Stance {
        Stance::new(globe, choir, Choir::facing(voice), Some(voice))
    }

    fn new(globe: &Globe, choir: &Choir, turn: Rotation, voice: Option<Vector>) -> Stance {
        let parts = core::array::from_fn(|part| {
            let pairs = &choir.parts[part];
            let singers = 2.0 * pairs.len() as f64;
            let share = 2.0 / libm::sqrt(singers);
            let mut rows = vec![0.0; EVEN_PATTERNS * globe.places.len()];
            for &singer in pairs {
                add_even_patterns(&mut rows, &globe.places, turn.turn(singer), share);
            }
            rows
        });
        let voice = voice.map_or(Vec::new(), |voice| all_patterns(&globe.places, voice));
        Stance {
            overtones: choir.overtones,
            places: globe.places.len(),
            parts,
            voice,
        }
    }

    /// The stillness of every place, in whole steps, while the choir sings a chord.
    /// `voice` is the pitch of the lone voice, and is ignored if the choir is alone.
    pub fn stillness(&self, chord: &Chord, voice: Option<f64>) -> Vec<i32> {
        let to_steps = |s: &f64| libm::round(s * STEPS_PER_UNIT) as i32;
        let stillness = self.unrounded_stillness(chord, voice);
        stillness.iter().map(to_steps).collect()
    }

    /// The same before it is rounded. Rounding hides small differences between devices,
    /// so the tests that look for them compare this too.
    pub fn unrounded_stillness(&self, chord: &Chord, voice: Option<f64>) -> Vec<f64> {
        let mut soundings = Vec::new();
        for (part, &pitch) in chord.iter().enumerate() {
            self.sound(&mut soundings, Source::Part(part), pitch, 1.0);
        }
        if let Some(pitch) = voice.filter(|_| !self.voice.is_empty()) {
            self.sound(&mut soundings, Source::Voice, pitch, VOICE_LOUDNESS);
        }
        to_stillness(self.movement(&group(soundings)))
    }

    /// Adds the overtones of one voice, leaving out those too high to move the land.
    fn sound(&self, soundings: &mut Vec<Sounding>, source: Source, pitch: f64, loudness: f64) {
        for overtone in &self.overtones {
            let g = frequency(pitch) * overtone.ratio;
            if g < natural_pitch(PATTERNS) {
                soundings.push(Sounding {
                    hertz: BASE_HERTZ * g,
                    source,
                    response: response(g, loudness * overtone.loudness),
                });
            }
        }
    }

    /// How much every place moves.
    fn movement(&self, groups: &[Vec<Sounding>]) -> Vec<f64> {
        let mut movement = vec![0.0; self.places];
        for (block, movement) in movement.chunks_mut(BLOCK).enumerate() {
            let first = block * BLOCK;
            let size = movement.len();
            for group in groups {
                let (mut real, mut imaginary) = ([0.0; BLOCK], [0.0; BLOCK]);
                let (real, imaginary) = (&mut real[..size], &mut imaginary[..size]);
                for sounding in group {
                    let mut add = |row: &[f64], (re, im): (f64, f64)| {
                        for ((r, i), &shape) in real.iter_mut().zip(imaginary.iter_mut()).zip(row) {
                            *r += re * shape;
                            *i += im * shape;
                        }
                    };
                    let row = |rows: &'_ [f64], n: usize| -> core::ops::Range<usize> {
                        debug_assert!(rows.len() >= (n + 1) * self.places);
                        n * self.places + first..n * self.places + first + size
                    };
                    match sounding.source {
                        Source::Part(part) => {
                            let rows = &self.parts[part];
                            for n in 0..EVEN_PATTERNS {
                                add(&rows[row(rows, n)], sounding.response[2 * n + 1]);
                            }
                        }
                        Source::Voice => {
                            let rows = &self.voice;
                            for n in 0..PATTERNS {
                                add(&rows[row(rows, n)], sounding.response[n]);
                            }
                        }
                    }
                }
                for ((m, r), i) in movement.iter_mut().zip(real.iter()).zip(imaginary.iter()) {
                    *m += r * r + i * i;
                }
            }
        }
        movement
    }
}

/// The natural pitch of a pattern, in units of 55 Hz.
fn natural_pitch(pattern: usize) -> f64 {
    let l = pattern as f64;
    libm::sqrt(l * (l + 1.0) / 2.0)
}

/// How strongly an overtone of frequency `g` sets off each pattern.
fn response(g: f64, loudness: f64) -> [(f64, f64); PATTERNS] {
    let raw: [(f64, f64); PATTERNS] = core::array::from_fn(|i| {
        let l = (i + 1) as f64;
        let r = natural_pitch(i + 1);
        // sqrt(2l + 1) / (a + ib), written out.
        let (a, b) = (r * r - g * g, g * r / SHARPNESS);
        let scale = libm::sqrt(2.0 * l + 1.0) / (a * a + b * b);
        (scale * a, -scale * b)
    });
    let power: f64 = raw.iter().map(|(re, im)| re * re + im * im).sum();
    let scale = loudness / libm::sqrt(power);
    raw.map(|(re, im)| (re * scale, im * scale))
}

/// Gathers overtones that move the sphere together. From the lowest up, each one not
/// yet taken takes all the later ones close to it.
fn group(mut soundings: Vec<Sounding>) -> Vec<Vec<Sounding>> {
    soundings.sort_by(|a, b| a.hertz.total_cmp(&b.hertz));
    let mut groups: Vec<Vec<Sounding>> = Vec::new();
    for sounding in soundings {
        match groups.last_mut() {
            Some(group) if sounding.hertz - group[0].hertz <= TOGETHER_HERTZ => {
                group.push(sounding);
            }
            _ => groups.push(vec![sounding]),
        }
    }
    groups
}

fn to_stillness(mut movement: Vec<f64>) -> Vec<f64> {
    let average = movement.iter().sum::<f64>() / movement.len() as f64;
    for m in &mut movement {
        *m = if average == 0.0 {
            0.0
        } else {
            -libm::log(*m / average + SOFTENING)
        };
    }
    movement
}

/// One row over all places for each pattern, seen from `source`.
fn all_patterns(places: &[Vector], source: Vector) -> Vec<f64> {
    let count = places.len();
    let cosines: Vec<f64> = places.iter().map(|&place| dot(source, place)).collect();
    let mut rows = vec![0.0; PATTERNS * count];
    rows[..count].copy_from_slice(&cosines);
    let mut before = vec![1.0; count];
    for n in 1..PATTERNS {
        // l P(l) = (2l - 1) t P(l-1) - (l - 1) P(l-2)
        let l = (n + 1) as f64;
        let (a, b) = ((2.0 * l - 1.0) / l, (l - 1.0) / l);
        let (done, rest) = rows.split_at_mut(n * count);
        let last = &done[(n - 1) * count..];
        for i in 0..count {
            rest[i] = a * cosines[i] * last[i] - b * before[i];
        }
        before.copy_from_slice(last);
    }
    rows
}

/// Adds `share` times each even pattern, seen from `source`, to the rows of a part.
fn add_even_patterns(rows: &mut [f64], places: &[Vector], source: Vector, share: f64) {
    // The usual step from one Legendre polynomial to the next, taken twice:
    // P(l+2) = scale * ((t^2 - shift) P(l) - drop P(l-2))
    let steps: [(f64, f64, f64); EVEN_PATTERNS] = core::array::from_fn(|n| {
        let l = 2.0 * n as f64;
        let above = (2.0 * l + 1.0) * (2.0 * l + 3.0);
        let below = (2.0 * l + 1.0) * (2.0 * l - 1.0);
        (
            above / ((l + 1.0) * (l + 2.0)),
            (l + 1.0) * (l + 1.0) / above + l * l / below,
            l * (l - 1.0) / below,
        )
    });
    let count = places.len();
    for (block, places) in places.chunks(BLOCK).enumerate() {
        let first = block * BLOCK;
        let mut squares = [0.0; BLOCK];
        for (square, &place) in squares.iter_mut().zip(places) {
            let cosine = dot(source, place);
            *square = cosine * cosine;
        }
        let (mut before, mut now) = ([0.0; BLOCK], [1.0; BLOCK]);
        for (n, (scale, shift, drop)) in steps.into_iter().enumerate() {
            let row = &mut rows[n * count + first..][..places.len()];
            for i in 0..places.len() {
                let next = scale * ((squares[i] - shift) * now[i] - drop * before[i]);
                before[i] = now[i];
                now[i] = next;
                row[i] += share * next;
            }
        }
    }
}
