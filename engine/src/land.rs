//! The land: the stillness of every moment, added up.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use crate::choir::Choir;
use crate::globe::Globe;
use crate::harshness::harshness;
use crate::moments::moments;
use crate::song::{Note, Song, TICKS_PER_BEAT};
use crate::theme::Theme;
use crate::vibration::Stance;

/// The land while it grows. Sums are whole numbers, so notes can be added in any order
/// and give exactly the same land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Land {
    totals: Vec<i64>,
}

/// The finished shape of a land.
#[derive(Clone, Debug, PartialEq)]
pub struct Heights {
    /// Above sea level, for every place. The sea floor is negative.
    pub above_sea: Vec<f64>,
    /// How far sea level lies above the average height of the globe.
    pub sea_level: f64,
}

impl Heights {
    /// The land of a whole song. Returns nothing if this engine doesn't know the song's
    /// theme or choir.
    pub fn of_song(globe: &Globe, song: &Song) -> Option<Heights> {
        let sea = Choir::by_number(song.choir)?.sphere.sea;
        Some(Land::of_song(globe, song)?.heights(sea))
    }
}

impl Land {
    pub fn new(globe: &Globe) -> Land {
        Land {
            totals: vec![0; globe.places.len()],
        }
    }

    /// The sums behind the land of a whole song.
    pub fn of_song(globe: &Globe, song: &Song) -> Option<Land> {
        let theme = Theme::by_number(song.theme)?;
        let choir = Choir::by_number(song.choir)?;
        let mut land = Land::new(globe);
        land.add_theme(globe, &choir, &theme);
        for note in song.notes() {
            land.add_note(globe, &choir, &theme, note);
        }
        Some(land)
    }

    /// Adds the opening, in which the choir sings alone.
    pub fn add_theme(&mut self, globe: &Globe, choir: &Choir, theme: &Theme) {
        let stance = Stance::alone(globe, choir);
        for chord in &theme.alone {
            self.add(&stance.stillness(&choir.alone(chord)), 2 * TICKS_PER_BEAT);
        }
    }

    /// Adds everything one note does to the land.
    pub fn add_note(&mut self, globe: &Globe, choir: &Choir, theme: &Theme, note: &Note) {
        let stance = Stance::facing(globe, choir, note.place());
        // A long note meets the same chords again and again. Each is worked out once.
        let mut weights: BTreeMap<_, u32> = BTreeMap::new();
        for moment in moments(note, theme) {
            let key = (moment.pitch.to_bits(), moment.chord.map(f64::to_bits));
            *weights.entry(key).or_default() += moment.weight;
        }
        for ((pitch, chord), weight) in weights {
            let (pitch, chord) = (f64::from_bits(pitch), chord.map(f64::from_bits));
            // Half of a moment is how it lands, and half is the answer.
            self.add(&stance.stillness(&choir.landing(&chord, pitch)), weight);
            self.add(&stance.stillness(&choir.answer(&chord, pitch)), weight);
        }
    }

    /// Adds the stillness of every place, counted `weight` times.
    pub fn add(&mut self, stillness: &[i32], weight: u32) {
        assert_eq!(self.totals.len(), stillness.len());
        for (total, &s) in self.totals.iter_mut().zip(stillness) {
            *total += s as i64 * weight as i64;
        }
    }

    /// Scales the land so that its heights have an average of 0 and a standard deviation
    /// of 1, then measures them from sea level. The sea covers this share of the globe.
    pub fn heights(&self, sea: f64) -> Heights {
        let count = self.totals.len();
        let sum: i128 = self.totals.iter().map(|&t| t as i128).sum();
        let mut heights: Vec<f64> = self
            .totals
            .iter()
            .map(|&t| (t as i128 * count as i128 - sum) as f64)
            .collect();
        let variance = heights.iter().map(|h| h * h).sum::<f64>() / count as f64;
        if variance > 0.0 {
            let deviation = libm::sqrt(variance);
            for h in &mut heights {
                *h /= deviation;
            }
        }
        let sea_level = quantile(&heights, sea);
        for h in &mut heights {
            *h -= sea_level;
        }
        Heights {
            above_sea: heights,
            sea_level,
        }
    }
}

/// The stillness of every note's first moment, landing and answer, and its harshness, added up without rounding. It isn't a land.
/// It exists to be compared between devices: the smallest difference in their maths
/// shows here, where the land's rounding would hide it.
pub fn unrounded_check(globe: &Globe, song: &Song) -> Option<Vec<f64>> {
    let theme = Theme::by_number(song.theme)?;
    let choir = Choir::by_number(song.choir)?;
    let mut sums = vec![0.0; globe.places.len()];
    for note in song.notes() {
        let stance = Stance::facing(globe, &choir, note.place());
        let chord = theme.chord(note.start / TICKS_PER_BEAT);
        let pitch = note.pitch as f64;
        for voices in [choir.landing(&chord, pitch), choir.answer(&chord, pitch)] {
            // Harshness only picks the chord, which would hide small differences too.
            let pitches: Vec<f64> = voices.iter().map(|voice| voice.pitch).collect();
            let harshness = harshness(&choir.overtones, &pitches);
            for sum in &mut sums {
                *sum += harshness;
            }
            for (sum, s) in sums.iter_mut().zip(stance.unrounded_stillness(&voices)) {
                *sum += s;
            }
        }
    }
    Some(sums)
}

/// The value that a share of all values lie below, between two values if need be.
fn quantile(values: &[f64], share: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let position = share * (sorted.len() - 1) as f64;
    let below = position as usize;
    let above = (below + 1).min(sorted.len() - 1);
    sorted[below] + (position - below as f64) * (sorted[above] - sorted[below])
}
