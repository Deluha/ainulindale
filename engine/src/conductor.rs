//! Tells the choir what to sing on every half-beat of a song.
//!
//! The land takes every note on its own. The ear can't: notes follow and overlap each
//! other, and there is only one choir. These are the rules for that:
//!
//! - The choir answers on the first half-beat after a note lands, even if the note has
//!   already ended. If a new chord of the theme is due just then, it waits half a beat.
//! - The answer lasts until the theme's next chord, or the next answer.
//! - If several notes landed since the last half-beat, the choir moves for the last one,
//!   and echoes all of them.
//! - A note's echo lasts as long as the note or its answer, whichever is longer.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::answer::{Singers, Voice};
use crate::choir::{Choir, Chord};
use crate::moments::Moment;

/// Someone's line in the music. It keeps its identity from one half-beat to the next, so
/// the sound can glide where a line goes on and swell where one begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Line {
    /// A part of the choir.
    Part(usize),
    /// The echo of a note, by the note's number.
    Echo(usize),
    /// The echo below that note.
    LowerEcho(usize),
    /// The note itself.
    Lone(usize),
}

pub struct Conductor {
    /// The theme's chord that the choir sings or is answering from.
    chord: Option<Chord>,
    parts: Vec<Voice>,
    /// The echo and the lower echo of each note, by the note's number.
    echoes: BTreeMap<usize, [Voice; 2]>,
    /// Notes that landed since the last half-beat, in order.
    landed: Vec<(usize, Moment)>,
    held: BTreeSet<usize>,
}

impl Default for Conductor {
    fn default() -> Self {
        Conductor::new()
    }
}

impl Conductor {
    pub fn new() -> Conductor {
        Conductor {
            chord: None,
            parts: Vec::new(),
            echoes: BTreeMap::new(),
            landed: Vec::new(),
            held: BTreeSet::new(),
        }
    }

    /// A note landed. A long note lands again with each of its moments.
    pub fn land(&mut self, note: usize, moment: Moment) {
        self.held.insert(note);
        self.landed.push((note, moment));
    }

    /// A note ended.
    pub fn end(&mut self, note: usize) {
        self.held.remove(&note);
    }

    /// Goes on to the next half-beat, in which the theme has this chord. Notes that start
    /// together with the half-beat land after this, and are answered on the next one.
    pub fn half_beat(&mut self, choir: &Choir, theme: &Chord) {
        let landed = core::mem::take(&mut self.landed);
        if let Some((_, last)) = landed.last() {
            self.chord = Some(last.chord);
            self.keep_held_echoes();
        } else if self.chord != Some(*theme) {
            self.chord = Some(*theme);
            self.parts = choir.alone(theme);
            self.keep_held_echoes();
        }
        for (note, moment) in landed {
            self.answer(choir, &moment.chord, note, moment.pitch);
        }
    }

    /// Settles on a last chord. If anyone has sung, it is built around their last note.
    pub fn close(&mut self, choir: &Choir, home: &Chord, last: Option<(usize, f64)>) {
        self.landed.clear();
        self.held.clear();
        self.echoes.clear();
        self.chord = Some(*home);
        self.parts = choir.alone(home);
        if let Some((note, pitch)) = last {
            self.answer(choir, home, note, pitch);
        }
    }

    pub fn stop(&mut self) {
        *self = Conductor::new();
    }

    /// Everything the choir sings now. The lone voices aren't its business.
    pub fn sings(&self) -> impl Iterator<Item = (Line, Voice)> {
        let parts = self.parts.iter().enumerate();
        let echoes = self.echoes.iter().flat_map(|(&note, &[echo, lower])| {
            [(Line::Echo(note), echo), (Line::LowerEcho(note), lower)]
        });
        parts
            .map(|(part, &voice)| (Line::Part(part), voice))
            .chain(echoes)
    }

    fn answer(&mut self, choir: &Choir, chord: &Chord, note: usize, pitch: f64) {
        let answer = choir.answer(chord, pitch);
        let of = |echo: bool| {
            let mut voices = answer.clone();
            voices.retain(|v| v.singers != Singers::Lone && (v.singers == Singers::Echo) == echo);
            voices
        };
        self.parts = of(false);
        let echoes = of(true).try_into();
        self.echoes
            .insert(note, echoes.expect("an echo has two notes"));
    }

    fn keep_held_echoes(&mut self) {
        let held = &self.held;
        self.echoes.retain(|note, _| held.contains(note));
    }
}
