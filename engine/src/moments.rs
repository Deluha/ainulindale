//! Cuts sung notes into the moments that shape the land.

use alloc::vec::Vec;

use crate::choir::Chord;
use crate::song::{HALF_BEAT, Note, TICKS_PER_BEAT};
use crate::theme::Theme;

/// Part of a note, with one pitch against one chord.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// In ticks from the start of the song.
    pub start: u32,
    /// How much it counts, in ticks. This is its length, unless the note is very short.
    pub weight: u32,
    /// In cents above 55 Hz.
    pub pitch: f64,
    /// What the choir was singing.
    pub chord: Chord,
}

/// The moments of one note.
///
/// The note is cut at every half-beat of the song, and each piece takes the pitch it
/// starts with. Pieces that share their pitch and chord become one moment. So a held
/// note lands again when the chord changes, and a sliding note at every half-beat.
///
/// A note counts by its length, but never as less than half a beat.
pub fn moments(note: &Note, theme: &Theme) -> Vec<Moment> {
    let mut moments: Vec<Moment> = Vec::new();
    let counted = note.length.max(HALF_BEAT);
    let mut given = 0;
    let mut start = note.start;
    while start < note.end() {
        let end = ((start / HALF_BEAT + 1) * HALF_BEAT).min(note.end());
        // Share the weight out by length, in whole ticks that add up exactly.
        let so_far = (end - note.start) as u64 * counted as u64 / note.length as u64;
        let weight = so_far as u32 - given;
        given += weight;

        let (pitch, chord) = piece(note, theme, start);
        match moments.last_mut() {
            Some(last) if last.pitch == pitch && last.chord == chord => last.weight += weight,
            _ => moments.push(Moment {
                start,
                weight,
                pitch,
                chord,
            }),
        }
        start = end;
    }
    moments
}

/// The pitch and the chord of a note at one tick.
fn piece(note: &Note, theme: &Theme, tick: u32) -> (f64, Chord) {
    let chord = theme.chord(tick / TICKS_PER_BEAT);
    (note.pitch_after(tick - note.start), chord)
}

/// The pitch and the chord of the moment that starts at this tick, if one does. The note
/// must be sounding.
pub fn landing_at(note: &Note, theme: &Theme, tick: u32) -> Option<(f64, Chord)> {
    let now = piece(note, theme, tick);
    if tick == note.start {
        return Some(now);
    }
    let before = tick.saturating_sub(HALF_BEAT).max(note.start);
    let lands = tick.is_multiple_of(HALF_BEAT) && now != piece(note, theme, before);
    lands.then_some(now)
}
