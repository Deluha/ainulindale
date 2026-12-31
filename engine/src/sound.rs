//! Makes the voices heard. Tell it who sings what, and it gives back sound, block by block.
//!
//! Every singer has a voice and a place of their own. You hear them from where the lone
//! voice stands. The choir always turns to face you, so that is always the same spot, and
//! where on the globe you sing from makes no difference to the ear.
//!
//! The choir swells and glides. The lone voice doesn't: it is heard at exactly the pitch it
//! sings.
//!
//! Nothing here shapes the land.

use alloc::vec;
use alloc::vec::Vec;
use core::f64::consts::PI;

use crate::answer::{Singers, Voice};
use crate::choir::{BASE_HERTZ, Choir, OVERTONES, Overtone, PARTS, frequency};
use crate::conductor::Line;
use crate::room::Room;
use crate::vector::{Vector, cross, dot, unit};

/// Sound comes in blocks of this many samples. What the voices do changes from block to
/// block, and moves evenly in between.
pub const BLOCK: usize = 128;

/// One block of sound, left and right.
pub type Heard = [[f32; BLOCK]; 2];

/// How a choir sings, as far as only the ear can tell.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// Makes all choirs equally loud.
    pub loudness: f64,
    /// How slowly a voice swells, in seconds. All of it takes about four times as long.
    pub swell: f64,
    /// The same for a glide.
    pub glide: f64,
    /// How far singers are from being exactly together, in cents.
    pub spread: f64,
    /// How far each singer's pitch swings, about five times a second, in cents.
    pub vibrato: f64,
    /// How much of the higher overtones stays after a voice has moved. They bloom each
    /// time it moves and then fade to this, as they do in a bell.
    pub ring: f64,
    /// Whether the voices have vowels.
    pub vowels: bool,
}

impl Manner {
    pub const BELLS: Manner = Manner {
        loudness: 1.12,
        swell: 0.16,
        glide: 0.07,
        spread: 3.0,
        vibrato: 0.0,
        ring: 0.4,
        vowels: false,
    };
    pub const GLASS: Manner = Manner {
        loudness: 1.13,
        swell: 0.32,
        glide: 0.12,
        spread: 4.0,
        vibrato: 2.5,
        ring: 1.0,
        vowels: false,
    };
    pub const VOICES: Manner = Manner {
        loudness: 0.84,
        swell: 0.26,
        glide: 0.09,
        spread: 7.0,
        vibrato: 11.0,
        ring: 1.0,
        vowels: true,
    };
}

/// Loud enough to hear well, with room for many voices at once.
const LOUDNESS: f64 = 0.06;
/// The land hears the echo as loudly as the document says. In the ear that much would
/// cover the voice it answers.
const ECHO: f64 = 0.5;
/// How much of the sound comes straight to you, and how much through the room.
const CHOIR_STRAIGHT: f32 = 0.7;
const CHOIR_ROOM: f32 = 0.75;
const LONE_STRAIGHT: f32 = 0.95;
const LONE_ROOM: f32 = 0.45;

/// A bloom of overtones fades in about this many seconds.
const BLOOM: f64 = 1.3;
/// Even the shortest tap of the lone voice is heard for this many seconds.
const SHORTEST: f64 = 0.25;
/// The echo reaches the farthest singer this many seconds after the nearest.
const ECHO_SPREADS: f64 = 0.5;
/// If this many singers are echoing already, only the nearest ones take up the next note.
/// Nobody can hear that many apart, and the device has to keep up when someone taps fast.
const MOST_ECHOING: usize = 544;
/// But at least this many always do.
const FEWEST_ECHOING: usize = 4;
/// Singers of a part don't move at quite the same time. In seconds.
const LATENESS: f64 = 0.12;
/// Quieter than this is silence.
const SILENCE: f64 = 1e-3;
/// How far singers of any choir are from being together besides their spread, in hertz.
const LOW_SPREAD: f64 = 0.6;

/// Someone who sings, as you hear them.
#[derive(Clone, Copy)]
struct Singer {
    /// From -1, on your left, to 1, on your right.
    side: f64,
    /// Seconds to wait before following a change.
    late: f64,
    /// How loud this singer is within the group.
    share: f64,
    /// How far off the group's pitch, in cents and on top of that in hertz.
    off: f64,
    off_hertz: f64,
    /// Numbers between 0 and 1 that make this singer different from the others.
    own: [f64; 3],
}

/// The singers of one part, for its own notes and for the echo.
struct Part {
    sing: Vec<Singer>,
    echo: Vec<Singer>,
}

pub struct Sound {
    rate: f64,
    overtones: [Overtone; OVERTONES],
    manner: Manner,
    parts: [Part; PARTS],
    /// All singers who echo, from the loudest to the softest.
    echoing: Vec<Singer>,
    strands: Vec<Strand>,
    room: Room,
    /// Seconds since the start.
    time: f64,
    /// Numbers voices, so that no two start in step.
    count: usize,
    paces: Paces,
}

/// How far each kind of change gets in one block, from 0 to 1.
struct Paces {
    glide: f64,
    lone_glide: f64,
    swell: f64,
    fade: f64,
    lone_swell: f64,
    lone_fade: f64,
    hush: f64,
    bloom: f64,
    colour: f64,
    mouth: f64,
}

impl Paces {
    fn new(manner: &Manner, seconds: f64) -> Paces {
        let pace = |slowness: f64| 1.0 - libm::exp(-seconds / slowness);
        Paces {
            glide: pace(manner.glide),
            // The lone voice is only smoothed enough to avoid clicks.
            lone_glide: pace(0.003),
            swell: pace(manner.swell),
            fade: pace(1.4 * manner.swell),
            lone_swell: pace(0.025),
            lone_fade: pace(0.12),
            hush: pace(0.03),
            bloom: pace(BLOOM),
            colour: pace(0.06),
            mouth: pace(0.5),
        }
    }
}

/// One singer on one line.
struct Strand {
    line: Line,
    singer: Singer,
    /// Where the line is, and whether it goes on. The singer follows after a while.
    pitch: f64,
    loudness: f64,
    goes_on: bool,
    wait: f64,
    /// What the singer is going to, and the two smoothing steps on the way there. The
    /// second of each is what is heard.
    to_pitch: f64,
    pitches: [f64; 2],
    to_level: f64,
    levels: [f64; 2],
    /// Below 1 while the singer moves to another note.
    hush: f64,
    /// Seconds since the singer began, and since the singer last moved.
    age: f64,
    still: f64,
    /// How strong the higher overtones are, and how far the mouth is open.
    bloom: f64,
    bright: f64,
    open: f64,
    waves: [Wave; OVERTONES],
}

/// One overtone: a point going around a circle, and how it reaches the two ears.
#[derive(Clone, Copy)]
struct Wave {
    point: [f32; 2],
    gains: [f32; 4],
}

impl Sound {
    /// `rate` is the number of samples in a second.
    pub fn new(choir: &Choir, rate: f64) -> Sound {
        let parts = core::array::from_fn(|part| Part::new(choir, part));
        let echoing = parts
            .iter()
            .flat_map(|part: &Part| part.echo.iter().copied());
        let mut echoing: Vec<Singer> = echoing.collect();
        echoing.sort_by(|a, b| b.share.total_cmp(&a.share));
        Sound {
            rate,
            overtones: choir.overtones,
            manner: choir.manner,
            parts,
            echoing,
            strands: Vec::new(),
            room: Room::new(rate),
            time: 0.0,
            count: 0,
            paces: Paces::new(&choir.manner, BLOCK as f64 / rate),
        }
    }

    /// From now on, these lines are heard. A line that was there before goes on, a new one
    /// swells in, and one that is missing fades out.
    pub fn sing(&mut self, lines: &[(Line, Voice)]) {
        for strand in &mut self.strands {
            strand.goes_on = false;
        }
        for &(line, voice) in lines {
            let mut found = false;
            for strand in self.strands.iter_mut().filter(|s| s.line == line) {
                found = true;
                strand.follow(voice);
            }
            if !found {
                self.join(line, voice);
            }
        }
    }

    /// Whether every voice has faded. The room may still ring for a few seconds.
    pub fn is_silent(&self) -> bool {
        self.strands.is_empty()
    }

    fn join(&mut self, line: Line, voice: Voice) {
        let echoes = |line| matches!(line, Line::Echo(_) | Line::LowerEcho(_));
        let busy = self.strands.iter().filter(|s| echoes(s.line)).count();
        let free = MOST_ECHOING.saturating_sub(busy).max(FEWEST_ECHOING);
        let mut join = |singer: Singer| {
            self.count += 1;
            self.strands
                .push(Strand::new(line, singer, voice, self.count));
        };
        match voice.singers {
            Singers::Part(part) => self.parts[part].sing.iter().for_each(|&s| join(s)),
            Singers::Echo if free < self.echoing.len() => {
                // Together they are as loud as all of them would be.
                let power =
                    |singers: &[Singer]| singers.iter().map(|s| s.share * s.share).sum::<f64>();
                let few = &self.echoing[..free];
                let louder = libm::sqrt(power(&self.echoing) / power(few));
                few.iter().for_each(|&singer| {
                    join(Singer {
                        share: louder * singer.share,
                        ..singer
                    })
                });
            }
            Singers::Echo => {
                let echoing = self.parts.iter().flat_map(|part| &part.echo);
                echoing.for_each(|&s| join(s));
            }
            Singers::Lone => join(LONE),
        }
    }

    /// The next block of sound.
    pub fn block(&mut self) -> Heard {
        let seconds = BLOCK as f64 / self.rate;
        let [mut choir, mut lone] = [Waves::new(), Waves::new()];
        for strand in &mut self.strands {
            strand.move_on(&self.manner, &self.paces, seconds);
            let bus = match strand.line {
                Line::Lone(_) => &mut lone,
                _ => &mut choir,
            };
            let cents = strand.wavering_pitch(&self.manner, self.time);
            // A few cents mean little at the bottom, where voices would drift in and out of
            // step for seconds on end.
            let hertz = BASE_HERTZ * frequency(cents) + strand.singer.off_hertz;
            let (bright, open) = (strand.bright, strand.open);
            let hush = match strand.line {
                Line::Lone(_) => 1.0,
                _ => strand.hush,
            };
            let level = strand.levels[1] * hush;
            for (k, (wave, overtone)) in strand.waves.iter_mut().zip(self.overtones).enumerate() {
                let hertz = hertz * overtone.ratio;
                let gains = if hertz < 0.45 * self.rate {
                    let bloom = if k == 0 { 1.0 } else { bright };
                    let loudness = LOUDNESS * self.manner.loudness * level;
                    ears(
                        loudness * overtone.loudness * bloom * tone(&self.manner, hertz, open),
                        hertz,
                        strand.singer.side,
                    )
                } else {
                    // Too high for the device, and for anyone's ears.
                    [0.0; 4]
                };
                let angle = 2.0 * PI * hertz.min(0.45 * self.rate) / self.rate;
                bus.add(wave, angle, gains);
            }
        }
        self.strands.retain(|strand| {
            let sounds = strand.levels.iter().any(|&level| level > SILENCE);
            strand.goes_on || strand.to_level > 0.0 || sounds
        });
        self.time += seconds;

        let (choir, lone) = (choir.finish(), lone.finish());
        let mut heard = [[0.0; BLOCK]; 2];
        for i in 0..BLOCK {
            let sum = |of_choir: f32, of_lone: f32| {
                [0, 1].map(|ear: usize| of_choir * choir[ear][i] + of_lone * lone[ear][i])
            };
            let room = self.room.answer(sum(CHOIR_ROOM, LONE_ROOM));
            let straight = sum(CHOIR_STRAIGHT, LONE_STRAIGHT);
            for ear in 0..2 {
                heard[ear][i] = soft_limit(straight[ear] + room[ear]);
            }
        }
        heard
    }
}

/// The lone voice is right in front of you.
const LONE: Singer = Singer {
    side: 0.0,
    late: 0.0,
    share: 1.0,
    off: 0.0,
    off_hertz: 0.0,
    own: [0.0; 3],
};

impl Part {
    fn new(choir: &Choir, part: usize) -> Part {
        let you = Choir::place_of_voice();
        // You look towards the middle of the sphere, with the z axis up.
        let ahead = you.map(|x| -x);
        let right = unit(cross(ahead, [0.0, 0.0, 1.0]));

        let mut singers: Vec<(Vector, f64)> = Vec::new();
        for (&place, [near, far]) in choir.parts[part].iter().zip(choir.echo_shares(part)) {
            singers.extend([(place, near), (place.map(|x| -x), far)]);
        }
        let mut sing = Vec::new();
        let mut echo = Vec::new();
        for (i, (place, echo_share)) in singers.into_iter().enumerate() {
            let to = [0, 1, 2].map(|axis| place[axis] - you[axis]);
            let distance = libm::sqrt(dot(to, to));
            let own = [0, 1, 2].map(|which| scattered(which, 100 * part + i));
            let singer = Singer {
                side: dot(to, right) / distance,
                late: LATENESS * own[0],
                share: 1.0 / (0.6 + distance),
                off: choir.manner.spread * (2.0 * own[1] - 1.0),
                off_hertz: LOW_SPREAD * (2.0 * own[1] - 1.0),
                own,
            };
            sing.push(singer);
            echo.push(Singer {
                share: ECHO * echo_share,
                late: 0.5 * ECHO_SPREADS * distance,
                ..singer
            });
        }
        // Near singers are louder than far ones, but the part as a whole stays as loud on
        // average.
        let squares: f64 = sing.iter().map(|singer| singer.share * singer.share).sum();
        for singer in &mut sing {
            singer.share /= libm::sqrt(squares);
        }
        if part == 0 {
            // The lowest part doesn't echo.
            echo.clear();
        }
        Part { sing, echo }
    }
}

/// Spreads numbers evenly between 0 and 1, far from their neighbours. Nothing is random:
/// the choir's voices are always the same.
fn scattered(which: usize, i: usize) -> f64 {
    let step = [
        0.618_033_988_749_894_9,
        0.754_877_666_246_692_7,
        0.569_840_290_998_053_2,
    ][which];
    let x = 0.5 + step * i as f64;
    x - libm::floor(x)
}

impl Strand {
    fn new(line: Line, singer: Singer, voice: Voice, number: usize) -> Strand {
        Strand {
            line,
            singer,
            pitch: voice.pitch,
            loudness: voice.loudness,
            goes_on: true,
            wait: singer.late,
            to_pitch: voice.pitch,
            pitches: [voice.pitch; 2],
            to_level: 0.0,
            levels: [0.0; 2],
            hush: 1.0,
            age: 0.0,
            still: 0.0,
            bloom: 1.0,
            bright: 1.0,
            open: 0.0,
            waves: core::array::from_fn(|k| {
                // The lone voice starts from silence, so its waves can start anywhere too.
                let angle = 2.0 * PI * scattered(k % 3, number + 7 * k);
                Wave {
                    point: [libm::cos(angle) as f32, libm::sin(angle) as f32],
                    gains: [0.0; 4],
                }
            }),
        }
    }

    fn follow(&mut self, voice: Voice) {
        self.goes_on = true;
        self.loudness = voice.loudness;
        if self.pitch != voice.pitch {
            self.pitch = voice.pitch;
            if self.wait <= 0.0 {
                self.wait = self.singer.late;
            }
        }
    }

    fn move_on(&mut self, manner: &Manner, paces: &Paces, seconds: f64) {
        let lone = matches!(self.line, Line::Lone(_));
        self.age += seconds;
        self.still += seconds;
        self.wait -= seconds;
        if self.wait <= 0.0 && self.to_pitch != self.pitch {
            self.to_pitch = self.pitch;
            self.still = 0.0;
            self.bloom = 1.0;
        }
        if self.goes_on {
            if self.wait <= 0.0 {
                self.to_level = self.loudness * self.singer.share;
            }
        } else if !lone || self.age >= SHORTEST {
            self.to_level = 0.0;
        }

        let glide = if lone { paces.lone_glide } else { paces.glide };
        approach(&mut self.pitches, self.to_pitch, glide);

        // The choir sings more softly on its way to another note.
        let way = (self.to_pitch - self.pitches[1]).abs();
        let hush = 1.0 - 0.55 * (way / 250.0).min(1.0);
        self.hush += paces.hush * (hush - self.hush);
        let swell = match (lone, self.to_level > 0.0) {
            (true, true) => paces.lone_swell,
            (true, false) => paces.lone_fade,
            (false, true) => paces.swell,
            (false, false) => paces.fade,
        };
        approach(&mut self.levels, self.to_level, swell);

        self.bloom -= paces.bloom * self.bloom;
        let bright = if lone {
            1.0
        } else {
            manner.ring + (1.0 - manner.ring) * self.bloom
        };
        self.bright += paces.colour * (bright - self.bright);
        let open = (self.still / 1.2).min(1.0);
        self.open += paces.mouth * (open - self.open);
    }

    /// The pitch with everything that makes a singer human. The lone voice has none of it.
    fn wavering_pitch(&self, manner: &Manner, time: f64) -> f64 {
        let pitch = self.pitches[1] + self.singer.off;
        if let Line::Lone(_) = self.line {
            return pitch;
        }
        let [a, b, c] = self.singer.own;
        let swing = |per_second: f64, start: f64| {
            let turns = per_second * time + start;
            libm::sin(2.0 * PI * (turns - libm::floor(turns)))
        };
        let settled = (self.still / 1.2).min(1.0);
        pitch
            + 0.4 * manner.spread * swing(0.13 + 0.17 * a, c)
            + manner.vibrato * settled * (0.6 + 0.4 * b) * swing(4.6 + 0.9 * b, a)
    }
}

/// Moves the second value smoothly towards a goal, starting and arriving slowly.
fn approach(values: &mut [f64; 2], goal: f64, pace: f64) {
    values[0] += pace * (goal - values[0]);
    values[1] += pace * (values[0] - values[1]);
}

/// How the colour of a voice depends on pitch, and for voices with vowels on the mouth.
fn tone(manner: &Manner, hertz: f64, open: f64) -> f64 {
    // Ears are dull at the bottom, and nobody hears what lies below about 20 Hz.
    let low = (hertz / 20.0) * (hertz / 20.0);
    let warm = low / (1.0 + low) * (1.0 + 0.4 / (1.0 + (hertz / 110.0) * (hertz / 110.0)));
    let high = hertz / 2600.0;
    let soft = warm / (1.0 + high * high);
    if !manner.vowels {
        return soft;
    }
    // From near "oo" to near "ah". The mouth opens as the voice settles.
    let open = 0.25 + 0.6 * open;
    let peak = |centre: f64, width: f64| {
        let away = (hertz - centre) / width;
        1.0 / (1.0 + away * away)
    };
    let vowel = 0.45
        + 1.1 * peak(330.0 + 330.0 * open, 190.0)
        + 0.8 * peak(780.0 + 330.0 * open, 200.0)
        + 0.7 * peak(2700.0, 450.0);
    soft * vowel
}

/// How a wave reaches the left and the right ear, each as a share of the two sides of the
/// point on the circle. The far ear hears it later, and more softly if it is high.
fn ears(loudness: f64, hertz: f64, side: f64) -> [f64; 4] {
    let high = (hertz / 700.0) * (hertz / 700.0);
    let shade = side * (0.3 + 0.5 * high / (1.0 + high));
    // Sound takes about 0.66 milliseconds from ear to ear.
    let angle = PI * hertz * 0.000_66 * side;
    let (sin, cos) = libm::sincos(angle);
    // Close to the square root of `(1 + x) / 2`, so the two ears together stay as loud.
    let ear = |x: f64| {
        loudness * core::f64::consts::FRAC_1_SQRT_2 * (1.0 + x * (0.5 - x * (0.125 - 0.0625 * x)))
    };
    let (left, right) = (ear(-shade), ear(shade));
    [left * cos, -left * sin, right * cos, right * sin]
}

/// Leaves quiet sound as it is, and never goes beyond 1.
fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let over = x.abs() - KNEE;
    if over <= 0.0 {
        return x;
    }
    let bent = KNEE + (1.0 - KNEE) * over / (over + 1.0 - KNEE);
    if x < 0.0 { -bent } else { bent }
}

/// Waves are worked out this many at a time, which lets processors do them together.
const LANES: usize = 8;
type Lanes = [f32; LANES];

/// Adds up many waves over one block.
struct Waves {
    /// Left and right for every sample, still in lanes.
    sums: Vec<[Lanes; 2]>,
    used: usize,
    point: [Lanes; 2],
    turn: [Lanes; 2],
    gains: [Lanes; 4],
    steps: [Lanes; 4],
}

impl Waves {
    fn new() -> Waves {
        Waves {
            sums: vec![[[0.0; LANES]; 2]; BLOCK],
            used: 0,
            point: [[0.0; LANES]; 2],
            turn: [[0.0; LANES]; 2],
            gains: [[0.0; LANES]; 4],
            steps: [[0.0; LANES]; 4],
        }
    }

    /// Adds a wave that turns by this angle for each sample, while its gains move evenly to
    /// new ones. Leaves the wave as it is after the block.
    fn add(&mut self, wave: &mut Wave, angle: f64, gains: [f64; 4]) {
        let gains = gains.map(|gain| gain as f32);
        let lane = self.used;
        for (row, x) in self.point.iter_mut().zip(wave.point) {
            row[lane] = x;
        }
        let (mut sin, mut cos) = libm::sincos(angle);
        for (row, x) in self.turn.iter_mut().zip([cos, sin]) {
            row[lane] = x as f32;
        }
        for i in 0..4 {
            self.gains[i][lane] = wave.gains[i];
            self.steps[i][lane] = (gains[i] - wave.gains[i]) / BLOCK as f32;
        }
        self.used += 1;
        if self.used == LANES {
            self.work_out();
        }

        // Doubling the angle again and again gives the turn of the whole block.
        for _ in 0..BLOCK.ilog2() {
            (cos, sin) = (cos * cos - sin * sin, 2.0 * cos * sin);
        }
        let [x, y] = wave.point.map(f64::from);
        let (x, y) = (cos * x - sin * y, sin * x + cos * y);
        let pull = 1.5 - 0.5 * (x * x + y * y);
        *wave = Wave {
            point: [(x * pull) as f32, (y * pull) as f32],
            gains,
        };
    }

    fn work_out(&mut self) {
        let [mut x, mut y] = self.point;
        let [cos, sin] = self.turn;
        let mut gains = self.gains;
        for [left, right] in &mut self.sums {
            for i in 0..LANES {
                left[i] += gains[0][i] * y[i] + gains[1][i] * x[i];
                right[i] += gains[2][i] * y[i] + gains[3][i] * x[i];
                let next = cos[i] * x[i] - sin[i] * y[i];
                y[i] = sin[i] * x[i] + cos[i] * y[i];
                x[i] = next;
            }
            for (gains, steps) in gains.iter_mut().zip(&self.steps) {
                for (gain, step) in gains.iter_mut().zip(steps) {
                    *gain += step;
                }
            }
        }
        self.used = 0;
    }

    fn finish(mut self) -> Heard {
        // Lanes that nobody used this time still hold old waves.
        for lane in self.used..LANES {
            for row in self.gains.iter_mut().chain(&mut self.steps) {
                row[lane] = 0.0;
            }
        }
        if self.used > 0 {
            self.work_out();
        }
        [0, 1].map(|ear| core::array::from_fn(|i| self.sums[i][ear].iter().sum()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wave from the right is louder in the right ear, and gets there first.
    #[test]
    fn the_near_ear_hears_more_and_sooner() {
        let hertz = 300.0;
        let mut waves = Waves::new();
        let gains = ears(1.0, hertz, 0.8);
        let mut wave = Wave {
            point: [1.0, 0.0],
            gains: gains.map(|gain| gain as f32),
        };
        waves.add(&mut wave, 2.0 * PI * hertz / 48_000.0, gains);
        let [left, right] = waves.finish();
        let peak = |ear: &[f32]| {
            let highest = |a: usize, b: usize| if ear[b] > ear[a] { b } else { a };
            let at = (0..BLOCK).reduce(highest).unwrap();
            (at, ear[at])
        };
        let ((left_at, left), (right_at, right)) = (peak(&left), peak(&right));
        assert!(right > left);
        // 0.8 of the way round the head, about half a millisecond.
        assert!(
            (20..=30).contains(&(left_at - right_at)),
            "{left_at} {right_at}"
        );
    }

    /// Someone who drums on the globe mustn't bring in more voices than a device can sing.
    #[test]
    fn many_echoes_share_a_bounded_number_of_singers() {
        let choir = Choir::reference();
        let mut sound = Sound::new(&choir, 48_000.0);
        let lines: Vec<(Line, Voice)> = (0..20)
            .flat_map(|note| {
                let [echo, lower] = choir.echo(2000.0 + 50.0 * note as f64);
                [(Line::Echo(note), echo), (Line::LowerEcho(note), lower)]
            })
            .collect();
        sound.sing(&lines);
        assert!(sound.strands.len() <= MOST_ECHOING + lines.len() * FEWEST_ECHOING);
        let power = |line: Line| -> f64 {
            let strands = sound.strands.iter().filter(|s| s.line == line);
            strands.map(|s| s.singer.share * s.singer.share).sum()
        };
        // Every note is echoed, and as loudly as the first.
        let first = power(lines[0].0);
        for (line, _) in lines {
            assert!((power(line) / first - 1.0).abs() < 1e-9);
        }
    }
}
