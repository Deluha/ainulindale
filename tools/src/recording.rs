//! Turns performances into sound files, and holds the ones for the listening test.

use std::io::{self, Write};

use engine::choir::Choir;
use engine::performance::{Performance, Score};
use engine::song::{Bend, Note, TICKS_PER_BEAT};
use engine::theme::Theme;

/// Samples in a second.
pub const RATE: u32 = 48_000;
/// Two ears, 16 bits each.
const BYTES_PER_MOMENT: u32 = 4;

/// The choirs to choose from in step 1.3 of the roadmap: a name, then the numbers of the
/// choir and of a theme written for its voices.
pub const CHOIRS: [(&str, u32, u32); 3] = [("bells", 0, 1), ("glass", 1, 1), ("voices", 2, 2)];

/// A performance as a WAV file, in stereo.
pub fn wav(mut performance: Performance) -> io::Result<Vec<u8>> {
    let mut sound = Vec::new();
    while let Some([left, right]) = performance.block() {
        for sample in left.into_iter().zip(right).flat_map(|(l, r)| [l, r]) {
            sound.extend(((sample * 32767.0).round() as i16).to_le_bytes());
        }
        if sound.len() > (u32::MAX - 100) as usize {
            return Err(io::Error::other("the song is too long for a WAV file"));
        }
    }
    let length = sound.len() as u32;
    let mut file = Vec::with_capacity(sound.len() + 44);
    file.write_all(b"RIFF")?;
    file.write_all(&(length + 36).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&RATE.to_le_bytes())?;
    file.write_all(&(RATE * BYTES_PER_MOMENT).to_le_bytes())?;
    file.write_all(&(BYTES_PER_MOMENT as u16).to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&length.to_le_bytes())?;
    file.write_all(&sound)?;
    Ok(file)
}

/// A choir singing its whole theme, with the lone voice or without.
pub fn for_listening(choir: u32, theme: u32, with_voice: bool) -> Performance {
    let choir = Choir::by_number(choir).expect("the choir exists");
    let theme = Theme::by_number(theme).expect("the theme exists");
    let notes = if with_voice { lone_voice() } else { Vec::new() };
    let beats = theme.beats();
    Performance::new(Score::new(choir, theme, &notes, beats), RATE as f64)
}

/// What the lone voice sings in the listening test. It is the same with every choir and
/// wasn't written to fit any of them: some notes belong, some clash, and one part slides.
pub fn lone_voice() -> Vec<Note> {
    // Start and length in beats, pitch in cents, place in degrees, then the bends.
    type Sung = (f64, f64, i32, [i32; 2], &'static [(f64, i32)]);
    const PHRASES: &[Sung] = &[
        // One long note, then an answer to it.
        (5.5, 3.0, 2700, [10, 20], &[]),
        (9.0, 1.0, 2950, [15, 40], &[]),
        (10.0, 2.5, 3400, [25, 60], &[]),
        // A falling line.
        (13.5, 0.5, 3600, [0, 100], &[]),
        (14.0, 0.5, 3400, [-5, 105], &[]),
        (14.5, 0.5, 3200, [-10, 110], &[]),
        (15.0, 2.5, 2900, [-15, 115], &[]),
        // A note that clashes, held as if it were right.
        (18.5, 2.5, 3050, [-40, 170], &[]),
        // A slide up and halfway back.
        (22.0, 4.0, 2500, [30, 220], &[(1.5, 3700), (3.0, 3150)]),
        // Quick taps, then the lowest note.
        (27.0, 0.1, 3300, [50, 260], &[]),
        (27.5, 0.1, 3420, [48, 262], &[]),
        (28.0, 0.1, 3540, [46, 264], &[]),
        (29.0, 3.0, 1750, [-60, 300], &[]),
        // The highest note, right on top of the choir, and a way down to the end.
        (33.0, 1.5, 3900, [20, 340], &[]),
        (34.5, 1.5, 4050, [22, 345], &[]),
        (36.5, 1.0, 3500, [10, 10], &[]),
        (37.5, 1.0, 3150, [8, 15], &[]),
        (39.0, 4.5, 2880, [5, 20], &[(3.0, 2880), (3.5, 2700)]),
    ];
    let ticks = |beats: f64| (beats * TICKS_PER_BEAT as f64).round() as u32;
    let note = |&(start, length, pitch, [latitude, longitude], bends): &Sung| Note {
        start: ticks(start),
        singer: 0,
        length: ticks(length),
        pitch,
        loudness: 100,
        latitude: 100 * latitude,
        longitude: 100 * longitude as u32,
        bends: bends
            .iter()
            .map(|&(after, pitch)| Bend {
                after: ticks(after),
                pitch,
            })
            .collect(),
    };
    PHRASES.iter().map(note).collect()
}
