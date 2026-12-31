//! The land: the stillness of every moment, added up.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use crate::choir::{Choir, PARTS};
use crate::globe::Globe;
use crate::harshness::harshness;
use crate::moments::{Moment, moments};
use crate::song::{Note, Song, TICKS_PER_BEAT};
use crate::theme::Theme;
use crate::vector::from_degrees;
use crate::vibration::Stance;

/// The land while it grows. Sums are whole numbers, so notes can be added in any order
/// and give exactly the same land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Land {
    totals: Vec<i64>,
}

/// A pitch against a chord. The numbers are kept as bits, so that they can be compared
/// exactly.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Meeting {
    pitch: u64,
    chord: [u64; PARTS],
}

impl Meeting {
    fn of(moment: &Moment) -> Meeting {
        Meeting {
            pitch: moment.pitch.to_bits(),
            chord: moment.chord.map(f64::to_bits),
        }
    }

    /// What it does to the land. Half is how the note lands, and half is the answer.
    fn mark(&self, stance: &Stance, choir: &Choir) -> Vec<i32> {
        let (pitch, chord) = (f64::from_bits(self.pitch), self.chord.map(f64::from_bits));
        let landing = stance.stillness(&choir.landing(&chord, pitch));
        let answer = stance.stillness(&choir.answer(&chord, pitch));
        landing.iter().zip(answer).map(|(l, a)| l + a).collect()
    }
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
        let mut weights = BTreeMap::new();
        for moment in moments(note, theme) {
            *weights.entry(Meeting::of(&moment)).or_default() += moment.weight;
        }
        for (meeting, weight) in weights {
            self.add(&meeting.mark(&stance, choir), weight);
        }
    }

    /// Adds the stillness of every place, counted `weight` times.
    pub fn add(&mut self, stillness: &[i32], weight: u32) {
        assert_eq!(self.totals.len(), stillness.len());
        self.add_signed(stillness, weight as i64);
    }

    fn add_signed(&mut self, stillness: &[i32], weight: i64) {
        for (total, &s) in self.totals.iter_mut().zip(stillness) {
            *total += s as i64 * weight;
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

/// Latitude and longitude, as in a note.
type Place = (i32, u32);

/// The land of a song that is still being sung. However it got there, it always equals the
/// land of the song so far.
pub struct GrowingLand {
    choir: Choir,
    theme: Theme,
    land: Land,
    /// The choir on its own, and how many beats of the opening are in the land.
    alone: Stance,
    beats: usize,
    /// How much each meeting counts in the land.
    counted: BTreeMap<(Place, Meeting), i64>,
    /// Work that will probably be needed again, because notes go on.
    stances: Vec<(Place, Stance)>,
    marks: BTreeMap<(Place, Meeting), Vec<i32>>,
}

impl GrowingLand {
    /// A stance takes many megabytes, so only this many are kept.
    const STANCES: usize = 3;

    pub fn new(globe: &Globe, choir: Choir, theme: Theme) -> GrowingLand {
        GrowingLand {
            land: Land::new(globe),
            alone: Stance::alone(globe, &choir),
            beats: 0,
            counted: BTreeMap::new(),
            stances: Vec::new(),
            marks: BTreeMap::new(),
            choir,
            theme,
        }
    }

    /// Makes this the land of these notes, with this many beats of the opening. Only what
    /// has changed since the last time is worked out.
    pub fn follow(&mut self, globe: &Globe, notes: &[Note], beats: u32) {
        let beats = (beats as usize).min(self.theme.alone.len());
        for beat in self.beats.min(beats)..self.beats.max(beats) {
            let weight = 2 * TICKS_PER_BEAT as i64;
            let voices = self.choir.alone(&self.theme.alone[beat]);
            let sign = if beat < beats { 1 } else { -1 };
            self.land
                .add_signed(&self.alone.stillness(&voices), sign * weight);
        }
        self.beats = beats;

        let mut wanted: BTreeMap<_, i64> = BTreeMap::new();
        for note in notes {
            let place = (note.latitude, note.longitude);
            for moment in moments(note, &self.theme) {
                *wanted.entry((place, Meeting::of(&moment))).or_default() += moment.weight as i64;
            }
        }
        let mut before = core::mem::take(&mut self.counted);
        let mut changes: Vec<((Place, Meeting), i64)> = Vec::new();
        for (&key, &weight) in &wanted {
            changes.push((key, weight - before.remove(&key).unwrap_or(0)));
        }
        changes.extend(before.into_iter().map(|(key, weight)| (key, -weight)));
        changes.retain(|&(_, change)| change != 0);
        self.counted = wanted;

        let mut marks = BTreeMap::new();
        for (key, change) in changes {
            let mark = match self.marks.remove(&key) {
                Some(mark) => mark,
                None => {
                    let stance = self.face(globe, key.0);
                    key.1.mark(&self.stances[stance].1, &self.choir)
                }
            };
            self.land.add_signed(&mark, change);
            marks.insert(key, mark);
        }
        if !marks.is_empty() {
            self.marks = marks;
        }
    }

    pub fn land(&self) -> &Land {
        &self.land
    }

    pub fn heights(&self) -> Heights {
        self.land.heights(self.choir.sphere.sea)
    }

    /// Turns the choir to a place, unless it was turned there not long ago. Says which of
    /// the stances that is.
    fn face(&mut self, globe: &Globe, place: Place) -> usize {
        if let Some(i) = self.stances.iter().position(|(p, _)| *p == place) {
            return i;
        }
        if self.stances.len() == Self::STANCES {
            self.stances.remove(0);
        }
        let voice = from_degrees(place.0 as f64 / 100.0, place.1 as f64 / 100.0);
        let stance = Stance::facing(globe, &self.choir, voice);
        self.stances.push((place, stance));
        self.stances.len() - 1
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
