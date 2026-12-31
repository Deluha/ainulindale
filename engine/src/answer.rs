//! What is heard when a lone voice sings: how its note lands, and how the choir answers.
//!
//! The choir may move and echo the note, but the note itself goes through unchanged.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::choir::{Choir, Chord, PARTS};
use crate::harshness::{between, harshness, hertz, within};

/// The loudness of the lone voice, where every part of the choir has 1.
pub const VOICE_LOUDNESS: f64 = 2.0;
/// How loudly the choir echoes the lone note itself.
pub const ECHO_LOUDNESS: f64 = 1.4;
/// How loudly it sings the note below the lone one.
pub const LOWER_ECHO_LOUDNESS: f64 = 1.0;

/// The choir tries pitches this far apart, in cents.
const STEP: f64 = 25.0;
/// It tries this many steps down, and as many up.
const REACH: usize = 16;
const CHOICES: usize = 2 * REACH + 1;
/// The parts of an answer are at least this many cents apart.
const APART: f64 = 120.0;
/// And at least this many cents from the lone note.
const APART_FROM_VOICE: f64 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Singers {
    /// All singers of one part of the choir.
    Part(usize),
    /// Singers of all parts but the lowest. The nearer they stand to the lone voice, the
    /// louder they are.
    Echo,
    /// The lone voice.
    Lone,
}

/// One note in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub singers: Singers,
    /// In cents above 55 Hz.
    pub pitch: f64,
    pub loudness: f64,
}

impl Choir {
    /// The choir on its own.
    pub fn alone(&self, chord: &Chord) -> Vec<Voice> {
        let part = |(part, &pitch)| Voice {
            singers: Singers::Part(part),
            pitch,
            loudness: 1.0,
        };
        chord.iter().enumerate().map(part).collect()
    }

    /// The lone note against the choir, before it answers.
    pub fn landing(&self, chord: &Chord, note: f64) -> Vec<Voice> {
        let mut voices = self.alone(chord);
        voices.push(Voice {
            singers: Singers::Lone,
            pitch: note,
            loudness: VOICE_LOUDNESS,
        });
        voices
    }

    /// The lone note once the choir has moved, with its echo.
    pub fn answer(&self, chord: &Chord, note: f64) -> Vec<Voice> {
        let mut voices = self.landing(&self.answering_chord(chord, note), note);
        voices.extend(self.echo(note));
        voices
    }

    /// The lone note as the choir takes it up, and the note below it.
    pub fn echo(&self, note: f64) -> [Voice; 2] {
        [
            (note, ECHO_LOUDNESS),
            (note - self.echo_below, LOWER_ECHO_LOUDNESS),
        ]
        .map(|(pitch, loudness)| Voice {
            singers: Singers::Echo,
            pitch,
            loudness,
        })
    }

    /// The least harsh chord within reach for a lone note. If none is less harsh than
    /// the chord the choir is singing, it stays there.
    pub fn answering_chord(&self, chord: &Chord, note: f64) -> Chord {
        self.answering_chord_within(chord, note, REACH)
    }

    /// The same if each part may only move by `reach` steps of a quarter semitone, up to
    /// 16. The engine always uses 16. Smaller numbers are for comparison.
    pub fn answering_chord_within(&self, chord: &Chord, note: f64, reach: usize) -> Chord {
        assert!(reach <= REACH);
        let choices = 2 * reach + 1;
        let pitch = |part: usize, i: usize| chord[part] + STEP * (i as f64 - reach as f64);

        // Harshness is a sum over voices and pairs of voices, so a few small tables hold
        // everything there is to know. Choices that break the spacing are infinitely harsh.
        let mut voices = [[[0.0; crate::choir::OVERTONES]; CHOICES]; PARTS];
        let mut alone = [[f64::INFINITY; CHOICES]; PARTS];
        let voice = hertz(&self.overtones, note);
        for part in 0..PARTS {
            for i in 0..choices {
                let here = hertz(&self.overtones, pitch(part, i));
                if (pitch(part, i) - note).abs() >= APART_FROM_VOICE {
                    alone[part][i] =
                        within(&self.overtones, &here) + between(&self.overtones, &here, &voice);
                }
                voices[part][i] = here;
            }
        }
        // Rows belong to the lower part and columns to the higher one.
        let mut pairs = Box::new([[[[f64::INFINITY; CHOICES]; CHOICES]; PARTS]; PARTS]);
        for low in 0..PARTS {
            for high in low + 1..PARTS {
                for i in 0..choices {
                    for j in 0..choices {
                        // All pairs are checked, because parts that aren't next to each
                        // other then have to keep the order too.
                        if pitch(high, j) - pitch(low, i) >= APART {
                            pairs[low][high][i][j] =
                                between(&self.overtones, &voices[low][i], &voices[high][j]);
                        }
                    }
                }
            }
        }

        // Harshness only grows as parts join, so a combination that is already too harsh
        // needs no further look. Among equals, the first one found wins.
        let own = within(&self.overtones, &voice);
        let mut best = harshness(
            &self.overtones,
            &[chord[0], chord[1], chord[2], chord[3], note],
        ) - own;
        let mut answer = *chord;
        for a in 0..choices {
            let first = alone[0][a];
            if first >= best {
                continue;
            }
            for b in 0..choices {
                let second = first + alone[1][b] + pairs[0][1][a][b];
                if second >= best {
                    continue;
                }
                for c in 0..choices {
                    let third = second + alone[2][c] + pairs[0][2][a][c] + pairs[1][2][b][c];
                    if third >= best {
                        continue;
                    }
                    for d in 0..choices {
                        let all = third
                            + alone[3][d]
                            + pairs[0][3][a][d]
                            + pairs[1][3][b][d]
                            + pairs[2][3][c][d];
                        if all < best {
                            best = all;
                            answer = [pitch(0, a), pitch(1, b), pitch(2, c), pitch(3, d)];
                        }
                    }
                }
            }
        }
        answer
    }
}
