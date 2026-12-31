//! The space around the choir: a large, soft reverberation.
//!
//! Sixteen echoes of different lengths feed each other, and lose their high notes first.

use alloc::vec;
use alloc::vec::Vec;

const ECHOES: usize = 16;
/// Seconds until the room is a thousand times quieter.
const FADE_SECONDS: f64 = 3.6;
/// The shortest and the longest echo.
const SECONDS: [f64; 2] = [0.043, 0.117];
/// Above this the room swallows sound faster, in hertz.
const SOFT_ABOVE: f64 = 3200.0;
/// Below this it hardly answers, or the lowest notes would turn to mud.
const THIN_BELOW: f64 = 130.0;
/// The echoes drift by this many seconds, so that no pitch rings out on its own.
const DRIFT: f64 = 0.000_25;

pub struct Room {
    echoes: Vec<Echo>,
    /// Past inputs, to take the lowest notes out of.
    low: [f32; 2],
    thin: f32,
    soften: f32,
}

struct Echo {
    past: Vec<f32>,
    at: usize,
    softened: f32,
    keep: f32,
    /// How far back it listens, and how that drifts: a point going around a circle.
    back: f32,
    drift: f32,
    circle: [f32; 2],
    turn: [f32; 2],
}

impl Room {
    pub fn new(rate: f64) -> Room {
        let through = |hertz: f64| {
            (1.0 - libm::exp(-2.0 * core::f64::consts::PI * hertz / rate)).min(1.0) as f32
        };
        let echo = |i: usize| {
            // Lengths spread evenly by ratio, then nudged so that no two have a common beat.
            let way = (i as f64 + 0.37 * libm::sin(5.0 * i as f64)) / (ECHOES - 1) as f64;
            let seconds = SECONDS[0] * libm::pow(SECONDS[1] / SECONDS[0], way.clamp(0.0, 1.0));
            let angle = 2.0 * core::f64::consts::PI * (0.11 + 0.023 * i as f64) / rate;
            let start = 2.4 * i as f64;
            Echo {
                past: vec![0.0; ((seconds + 2.0 * DRIFT) * rate) as usize + 4],
                at: 0,
                softened: 0.0,
                keep: libm::pow(10.0, -3.0 * seconds / FADE_SECONDS) as f32,
                back: (seconds * rate) as f32,
                drift: (DRIFT * rate) as f32,
                circle: [libm::cos(start) as f32, libm::sin(start) as f32],
                turn: [libm::cos(angle) as f32, libm::sin(angle) as f32],
            }
        };
        Room {
            echoes: (0..ECHOES).map(echo).collect(),
            low: [0.0; 2],
            thin: through(THIN_BELOW),
            soften: through(SOFT_ABOVE),
        }
    }

    /// What the room gives back for one moment of sound, left and right.
    pub fn answer(&mut self, sound: [f32; 2]) -> [f32; 2] {
        // The tiny constant keeps the last of a fading sound from becoming numbers so
        // small that processors slow down.
        let mut input = [0.0; 2];
        for ((input, low), sound) in input.iter_mut().zip(&mut self.low).zip(sound) {
            *low += self.thin * (sound - *low);
            *input = sound - *low + 1e-15;
        }

        let mut heard = [0.0; ECHOES];
        for (heard, echo) in heard.iter_mut().zip(&mut self.echoes) {
            *heard = echo.listen(self.soften);
        }
        let mut out = [0.0; 2];
        for (i, heard) in heard.iter().enumerate() {
            let sign = if i / 2 % 2 == 0 { 0.25 } else { -0.25 };
            out[i % 2] += sign * heard;
        }
        mix(&mut heard);
        for (i, (heard, echo)) in heard.iter().zip(&mut self.echoes).enumerate() {
            let sign = if i / 4 % 2 == 0 { 0.4 } else { -0.4 };
            echo.remember(heard + sign * input[i % 2]);
        }
        out
    }
}

impl Echo {
    fn listen(&mut self, soften: f32) -> f32 {
        let [x, y] = self.circle;
        let [c, s] = self.turn;
        // Pulls the point back to the circle, or rounding would slowly carry it off.
        let pull = 1.5 - 0.5 * (x * x + y * y);
        self.circle = [(c * x - s * y) * pull, (s * x + c * y) * pull];

        let back = self.back + self.drift * x;
        let whole = back as usize;
        let part = back - whole as f32;
        let sample = |back: usize| {
            let i = self.at + self.past.len() - back;
            self.past[if i >= self.past.len() {
                i - self.past.len()
            } else {
                i
            }]
        };
        let sound = sample(whole) + part * (sample(whole + 1) - sample(whole));
        self.softened += soften * (sound - self.softened);
        self.keep * self.softened
    }

    fn remember(&mut self, sound: f32) {
        self.past[self.at] = sound;
        self.at += 1;
        if self.at == self.past.len() {
            self.at = 0;
        }
    }
}

/// Spreads every echo evenly over all of them, without making them louder.
fn mix(echoes: &mut [f32; ECHOES]) {
    let mut half = 1;
    while half < ECHOES {
        for start in (0..ECHOES).step_by(2 * half) {
            for i in start..start + half {
                let (a, b) = (echoes[i], echoes[i + half]);
                (echoes[i], echoes[i + half]) = (a + b, a - b);
            }
        }
        half *= 2;
    }
    for echo in echoes {
        *echo *= 0.25;
    }
}
