//! How voices move the sphere, and where it stays still.
//!
//! A sphere rings in patterns, numbered 1 to 48 here. Each voice sets off the patterns
//! whose own pitch is close to one of its overtones. Seen from the voice, pattern `l`
//! has the shape of the Legendre polynomial of degree `l`.

use alloc::vec;
use alloc::vec::Vec;

use crate::answer::{Singers, Voice};
use crate::choir::{BASE_HERTZ, Choir, OVERTONES, Overtone, PARTS, frequency};
use crate::globe::Globe;
use crate::vector::{Rotation, Vector, dot};

const PATTERNS: usize = 48;
const HALF: usize = PATTERNS / 2;

/// How sharply the sphere rings. Higher means that fewer patterns answer a note.
const SHARPNESS: f64 = 22.0;
/// Overtones closer than this, in hertz, move the sphere together.
const TOGETHER_HERTZ: f64 = 0.6;
/// Keeps the stillest places from standing out without limit.
const SOFTENING: f64 = 0.15;

/// Stillness is kept in whole steps of this size. Adding whole numbers gives the same
/// total in any order, and a note can be taken away again without a trace.
pub const STEPS_PER_UNIT: f64 = (1 << 20) as f64;

/// Places are worked through in blocks that fit the processor's nearest memory. The last
/// block is filled up with zeros, and what comes out for those is never used.
const BLOCK: usize = 256;
type Block = [f64; BLOCK];

/// The shapes of some patterns, already added up over everyone who sings together.
struct Shapes {
    /// The first pattern, and how many patterns lie from one row to the next.
    first: usize,
    step: usize,
    /// Every pattern's shape in the first block of places, then in the second, and so on.
    rows: Vec<Block>,
}

impl Shapes {
    fn patterns(&self) -> usize {
        (PATTERNS - self.first) / self.step + 1
    }
}

/// The shapes of all patterns, for a choir that faces one way. This is most of the work
/// and doesn't depend on pitch, so one stance serves every note from the same place.
pub struct Stance {
    overtones: [Overtone; OVERTONES],
    fineness: f64,
    places: usize,
    /// Opposite singers of a part cancel each other's odd patterns when they are equally
    /// loud, so a part has only the even ones.
    parts: [Shapes; PARTS],
    /// In the echo they aren't equally loud, so it has both. All parts echo the same
    /// notes, so they share their rows. Missing while the choir is alone.
    echo: Option<[Shapes; 2]>,
    lone: Option<Shapes>,
}

/// One overtone of one voice.
struct Sounding {
    hertz: f64,
    singers: Singers,
    /// How strongly it sets off each pattern: real and imaginary parts.
    response: [(f64, f64); PATTERNS],
}

impl Stance {
    /// The choir on its own, not turned.
    pub fn alone(globe: &Globe, choir: &Choir) -> Stance {
        Stance::new(globe, choir, None)
    }

    /// The choir turned to face a lone voice.
    pub fn facing(globe: &Globe, choir: &Choir, voice: Vector) -> Stance {
        Stance::new(globe, choir, Some(voice))
    }

    fn new(globe: &Globe, choir: &Choir, voice: Option<Vector>) -> Stance {
        let turn = voice.map_or(Rotation::NONE, Choir::facing);
        let blocks: Vec<[Block; 3]> = globe.places.chunks(BLOCK).map(columns).collect();
        let empty = |first, step| {
            let mut shapes = Shapes {
                first,
                step,
                rows: Vec::new(),
            };
            shapes.rows = vec![[0.0; BLOCK]; shapes.patterns() * blocks.len()];
            shapes
        };
        let (from_odd, from_even) = (steps(1), steps(2));

        let mut parts: [Shapes; PARTS] = core::array::from_fn(|_| empty(2, 2));
        let mut echo = voice.map(|_| [empty(2, 2), empty(1, 2)]);
        for (part, own) in parts.iter_mut().enumerate() {
            let singers = choir.parts[part].iter().map(|&singer| turn.turn(singer));
            let share = 2.0 / libm::sqrt(2.0 * choir.parts[part].len() as f64);
            let own = blocks
                .iter()
                .zip(own.rows.as_chunks_mut::<HALF>().0.iter_mut());
            match &mut echo {
                // The lowest part doesn't echo.
                Some([even, odd]) if part > 0 => {
                    let shares = choir.echo_shares(part);
                    let singers: Vec<_> = singers.zip(shares).collect();
                    let echo = even.rows.as_chunks_mut::<HALF>().0.iter_mut();
                    let echo = echo.zip(odd.rows.as_chunks_mut::<HALF>().0.iter_mut());
                    for ((places, own), (even, odd)) in own.zip(echo) {
                        for &(singer, [near, far]) in &singers {
                            let t = cosines(places, singer);
                            let own = (&mut *own, share);
                            let even = (&mut *even, near + far);
                            add_every_other_pattern(&from_even, &t, &mut [own, even]);
                            let odd = (&mut *odd, near - far);
                            add_every_other_pattern(&from_odd, &t, &mut [odd]);
                        }
                    }
                }
                _ => {
                    let singers: Vec<_> = singers.collect();
                    for (places, own) in own {
                        for &singer in &singers {
                            let t = cosines(places, singer);
                            add_every_other_pattern(&from_even, &t, &mut [(&mut *own, share)]);
                        }
                    }
                }
            }
        }

        let lone = voice.map(|voice| {
            let mut lone = empty(1, 1);
            for (places, rows) in blocks
                .iter()
                .zip(lone.rows.as_chunks_mut::<PATTERNS>().0.iter_mut())
            {
                all_patterns(&cosines(places, voice), rows);
            }
            lone
        });
        Stance {
            overtones: choir.overtones,
            fineness: choir.sphere.fineness,
            places: globe.places.len(),
            parts,
            echo,
            lone,
        }
    }

    fn shapes(&self, singers: Singers) -> &[Shapes] {
        const TURNED: &str = "a lone voice needs a choir that faces it";
        match singers {
            Singers::Part(part) => core::slice::from_ref(&self.parts[part]),
            Singers::Echo => self.echo.as_ref().expect(TURNED),
            Singers::Lone => core::slice::from_ref(self.lone.as_ref().expect(TURNED)),
        }
    }

    /// The stillness of every place, in whole steps, while these voices sound.
    ///
    /// Panics if there is a lone voice or an echo, but the choir faces nobody.
    pub fn stillness(&self, voices: &[Voice]) -> Vec<i32> {
        let to_steps = |s: &f64| libm::round(s * STEPS_PER_UNIT) as i32;
        self.unrounded_stillness(voices)
            .iter()
            .map(to_steps)
            .collect()
    }

    /// The same before it is rounded. Rounding hides small differences between devices,
    /// so the tests that look for them compare this too.
    pub fn unrounded_stillness(&self, voices: &[Voice]) -> Vec<f64> {
        let mut soundings = Vec::new();
        for voice in voices {
            self.sound(&mut soundings, voice);
        }
        to_stillness(self.movement(&group(soundings)))
    }

    /// Adds the overtones of one voice, leaving out those too high to move the land. The
    /// lowest is always felt: if it is too high, it moves the finest pattern. So a sea
    /// opens where you sing, however high.
    fn sound(&self, soundings: &mut Vec<Sounding>, voice: &Voice) {
        let highest = natural_pitch(PATTERNS);
        for (k, overtone) in self.overtones.iter().enumerate() {
            let g = frequency(voice.pitch) * overtone.ratio;
            let felt = self.fineness * g;
            if k == 0 || felt < highest {
                soundings.push(Sounding {
                    hertz: BASE_HERTZ * g,
                    singers: voice.singers,
                    response: response(felt.min(highest), voice.loudness * overtone.loudness),
                });
            }
        }
    }

    /// How much every place moves.
    fn movement(&self, groups: &[Vec<Sounding>]) -> Vec<f64> {
        let mut movement = vec![0.0; self.places];
        for (block, movement) in movement.chunks_mut(BLOCK).enumerate() {
            for group in groups {
                let (mut real, mut imaginary) = ([0.0; BLOCK], [0.0; BLOCK]);
                for sounding in group {
                    for shapes in self.shapes(sounding.singers) {
                        let responses = sounding.response[shapes.first - 1..].iter();
                        let rows = &shapes.rows[block * shapes.patterns()..][..shapes.patterns()];
                        for (row, &(re, im)) in rows.iter().zip(responses.step_by(shapes.step)) {
                            for i in 0..BLOCK {
                                real[i] += re * row[i];
                                imaginary[i] += im * row[i];
                            }
                        }
                    }
                }
                for ((m, r), i) in movement.iter_mut().zip(&real).zip(&imaginary) {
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

/// Up to one block of places, as all their x, then all y, then all z.
fn columns(places: &[Vector]) -> [Block; 3] {
    let mut columns = [[0.0; BLOCK]; 3];
    for (i, place) in places.iter().enumerate() {
        for (column, &x) in columns.iter_mut().zip(place) {
            column[i] = x;
        }
    }
    columns
}

/// The cosines of the angles from `source` to a block of places.
fn cosines([x, y, z]: &[Block; 3], source: Vector) -> Block {
    core::array::from_fn(|i| dot(source, [x[i], y[i], z[i]]))
}

/// Writes one row for each pattern, seen from a source at these angles.
fn all_patterns(cosines: &Block, rows: &mut [Block; PATTERNS]) {
    let mut before = [1.0; BLOCK];
    let mut now = *cosines;
    for (n, row) in rows.iter_mut().enumerate() {
        *row = now;
        // l P(l) = (2l - 1) t P(l-1) - (l - 1) P(l-2)
        let l = (n + 2) as f64;
        let (a, b) = ((2.0 * l - 1.0) / l, (l - 1.0) / l);
        for i in 0..BLOCK {
            let next = a * cosines[i] * now[i] - b * before[i];
            before[i] = now[i];
            now[i] = next;
        }
    }
}

/// The usual step from one Legendre polynomial to the next, taken twice.
struct Step {
    /// The pattern the step starts from.
    from: usize,
    scale: f64,
    shift: f64,
    drop: f64,
}

/// The steps through every other pattern, starting with 1 or 2. Each one is
/// `P(l+2) = scale * ((t^2 - shift) P(l) - drop P(l-2))`.
fn steps(first: usize) -> [Step; HALF] {
    core::array::from_fn(|n| {
        let from = first + 2 * n;
        let l = from as f64;
        let above = (2.0 * l + 1.0) * (2.0 * l + 3.0);
        let below = (2.0 * l + 1.0) * (2.0 * l - 1.0);
        Step {
            from,
            scale: above / ((l + 1.0) * (l + 2.0)),
            shift: (l + 1.0) * (l + 1.0) / above + l * l / below,
            drop: l * (l - 1.0) / below,
        }
    })
}

/// Works out every other pattern, seen from a source at these angles, and adds it to the
/// rows of each target, times the target's share.
fn add_every_other_pattern(
    steps: &[Step; HALF],
    cosines: &Block,
    targets: &mut [(&mut [Block; HALF], f64)],
) {
    let squares = cosines.map(|t| t * t);
    // Pattern 0 is 1 everywhere. Before pattern 1 there is nothing to drop.
    let mut before = [1.0; BLOCK];
    let mut now = if steps[0].from == 1 {
        *cosines
    } else {
        squares.map(|square| 1.5 * square - 0.5)
    };
    for (n, step) in steps.iter().enumerate() {
        for (rows, share) in targets.iter_mut() {
            for (sum, shape) in rows[n].iter_mut().zip(&now) {
                *sum += *share * shape;
            }
        }
        for i in 0..BLOCK {
            let next = step.scale * ((squares[i] - step.shift) * now[i] - step.drop * before[i]);
            before[i] = now[i];
            now[i] = next;
        }
    }
}
