//! Sings a whole song: the choir, the lone voices and the close.

use alloc::vec::Vec;

use crate::answer::{Singers, VOICE_LOUDNESS, Voice};
use crate::choir::Choir;
use crate::conductor::{Conductor, Line};
use crate::moments::{Moment, moments};
use crate::song::{HALF_BEAT, Note, Song, TICKS_PER_BEAT};
use crate::sound::{BLOCK, Heard, Sound};
use crate::theme::Theme;

pub const SECONDS_PER_BEAT: f64 = 2.0;
const TICKS_PER_SECOND: f64 = TICKS_PER_BEAT as f64 / SECONDS_PER_BEAT;

/// The choir holds its last chord for this many ticks.
const CLOSE: u32 = 3 * TICKS_PER_BEAT;
/// Then the room rings on for this many seconds after the last voice.
const RINGING: f64 = 3.0;

/// A note this loud, from 1 to 127, is as loud as the land takes every note to be.
const USUAL_LOUDNESS: f64 = 100.0;

/// Works out who sings what, tick by tick.
pub struct Score {
    choir: Choir,
    theme: Theme,
    notes: Vec<Note>,
    /// Every moment of every note, in the order they land.
    landings: Vec<(usize, Moment)>,
    /// When the last chord begins.
    close: u32,
    conductor: Conductor,
    /// The tick that `sings` is about, once there is one.
    now: Option<u32>,
    /// The next note to start and the next moment to land.
    next_note: usize,
    next_landing: usize,
    /// Notes in the air.
    held: Vec<usize>,
}

impl Score {
    /// Returns nothing if this engine doesn't know the song's theme or choir.
    pub fn of_song(song: &Song) -> Option<Score> {
        let theme = Theme::by_number(song.theme)?;
        let choir = Choir::by_number(song.choir)?;
        let opening = theme.alone.len() as u32;
        Some(Score::new(choir, theme, song.notes(), opening))
    }

    /// The choir sings for at least this many beats before the close, even if nobody joins.
    /// The notes must be in order of their start, as they are in a song.
    pub fn new(choir: Choir, theme: Theme, notes: &[Note], beats: u32) -> Score {
        let mut landings: Vec<(usize, Moment)> = Vec::new();
        for (i, note) in notes.iter().enumerate() {
            landings.extend(moments(note, &theme).into_iter().map(|moment| (i, moment)));
        }
        landings.sort_by_key(|&(note, moment)| (moment.start, note));
        // The last note gets its answer first, and the answer gets at least half a beat.
        let answered = match notes.iter().map(Note::end).max() {
            None => 0,
            Some(end) => end.next_multiple_of(HALF_BEAT) + HALF_BEAT,
        };
        Score {
            choir,
            theme,
            notes: notes.to_vec(),
            landings,
            close: answered
                .next_multiple_of(TICKS_PER_BEAT)
                .max(beats * TICKS_PER_BEAT),
            conductor: Conductor::new(),
            now: None,
            next_note: 0,
            next_landing: 0,
            held: Vec::new(),
        }
    }

    /// Goes on to the next tick. The first call goes to tick 0.
    pub fn step(&mut self) {
        let tick = self.now.map_or(0, |now| now + 1);
        self.now = Some(tick);
        let (notes, conductor) = (&self.notes, &mut self.conductor);
        self.held.retain(|&i| {
            let goes_on = notes[i].end() > tick;
            if !goes_on {
                conductor.end(i);
            }
            goes_on
        });

        if tick == self.close {
            let last = (0..notes.len()).max_by_key(|&i| notes[i].end());
            let last = last.map(|i| (i, notes[i].pitch_after(notes[i].length)));
            conductor.close(&self.choir, &self.theme.home(), last);
        } else if tick == self.close + CLOSE {
            conductor.stop();
        } else if tick < self.close && tick.is_multiple_of(HALF_BEAT) {
            conductor.half_beat(&self.choir, &self.theme.chord(tick / TICKS_PER_BEAT));
        }

        while notes.get(self.next_note).is_some_and(|n| n.start <= tick) {
            self.held.push(self.next_note);
            self.next_note += 1;
        }
        while let Some(&(note, moment)) = self.landings.get(self.next_landing) {
            if moment.start > tick {
                break;
            }
            conductor.land(note, moment);
            self.next_landing += 1;
        }
    }

    /// Everyone who sings at this tick.
    pub fn sings(&self) -> Vec<(Line, Voice)> {
        let now = self.now.unwrap_or(0);
        let lone = |&i: &usize| {
            let note = &self.notes[i];
            let voice = Voice {
                singers: Singers::Lone,
                pitch: note.pitch_after(now - note.start),
                loudness: VOICE_LOUDNESS * note.loudness as f64 / USUAL_LOUDNESS,
            };
            (Line::Lone(i), voice)
        };
        let choir = self.conductor.sings();
        choir.chain(self.held.iter().map(lone)).collect()
    }

    /// Whether the last chord is over.
    pub fn is_over(&self) -> bool {
        self.now.is_some_and(|now| now >= self.close + CLOSE)
    }
}

/// Turns a score into sound.
pub struct Performance {
    score: Score,
    sound: Sound,
    rate: f64,
    /// Samples and ticks so far.
    samples: u64,
    ticks: u64,
    /// Samples since the last voice faded.
    ringing: u64,
}

impl Performance {
    /// `rate` is the number of samples in a second.
    pub fn new(score: Score, rate: f64) -> Performance {
        Performance {
            sound: Sound::new(&score.choir, rate),
            score,
            rate,
            samples: 0,
            ticks: 0,
            ringing: 0,
        }
    }

    /// The next block of sound, or nothing when the song is over.
    pub fn block(&mut self) -> Option<Heard> {
        // Every tick that begins before the middle of this block.
        let middle = (self.samples + BLOCK as u64 / 2) as f64 / self.rate;
        let ticks = (middle * TICKS_PER_SECOND) as u64 + 1;
        while self.ticks < ticks && !self.score.is_over() {
            self.score.step();
            self.sound.sing(&self.score.sings());
            self.ticks += 1;
        }
        self.samples += BLOCK as u64;

        let mut heard = self.sound.block();
        if self.score.is_over() && self.sound.is_silent() {
            let left = 1.0 - self.ringing as f64 / (RINGING * self.rate);
            if left <= 0.0 {
                return None;
            }
            // The last of the room fades evenly, so that nothing is cut off.
            for sample in heard.iter_mut().flatten() {
                *sample *= left as f32;
            }
            self.ringing += BLOCK as u64;
        }
        Some(heard)
    }
}
