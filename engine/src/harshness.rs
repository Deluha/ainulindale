//! How much notes grate on each other when heard together. This is the model William
//! Sethares describes in "Tuning, Timbre, Spectrum, Scale". It doesn't measure beauty.

use crate::choir::{BASE_HERTZ, OVERTONES, Overtone, frequency};

type Overtones = [Overtone; OVERTONES];

/// The overtones of one voice in hertz.
pub(crate) fn hertz(overtones: &Overtones, pitch: f64) -> [f64; OVERTONES] {
    let lowest = BASE_HERTZ * frequency(pitch);
    overtones.map(|overtone| lowest * overtone.ratio)
}

/// The harshness of a group of voices, all equally loud, given their pitches in cents.
pub fn harshness(overtones: &Overtones, pitches: &[f64]) -> f64 {
    let mut sum = 0.0;
    for (i, &pitch) in pitches.iter().enumerate() {
        let voice = hertz(overtones, pitch);
        sum += within(overtones, &voice);
        for &other in &pitches[i + 1..] {
            sum += between(overtones, &voice, &hertz(overtones, other));
        }
    }
    sum
}

/// What the overtones of a single voice add.
pub(crate) fn within(overtones: &Overtones, voice: &[f64; OVERTONES]) -> f64 {
    let mut sum = 0.0;
    for i in 0..OVERTONES {
        for j in i + 1..OVERTONES {
            let loudness = overtones[i].loudness.min(overtones[j].loudness);
            sum += loudness * roughness(voice[i], voice[j]);
        }
    }
    sum
}

/// What two voices add by sounding together.
pub(crate) fn between(overtones: &Overtones, a: &[f64; OVERTONES], b: &[f64; OVERTONES]) -> f64 {
    let mut sum = 0.0;
    for (x, &one) in overtones.iter().zip(a) {
        for (y, &other) in overtones.iter().zip(b) {
            sum += x.loudness.min(y.loudness) * roughness(one, other);
        }
    }
    sum
}

/// How much two pure tones of loudness 1 grate. It is never negative.
fn roughness(a: f64, b: f64) -> f64 {
    let lower = a.min(b);
    let apart = 0.24 / (0.0207 * lower + 18.96) * (a.max(b) - lower);
    libm::exp(-3.51 * apart) - libm::exp(-5.75 * apart)
}
