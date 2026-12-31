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

use crate::answer::Voice;
use crate::choir::{Choir, Chord};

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

#[derive(Default)]
pub struct Conductor {
    /// The theme's chord that the choir sings or is answering from.
    chord: Option<Chord>,
    parts: Vec<Voice>,
    /// The echo and the lower echo of each note, by the note's number.
    echoes: BTreeMap<usize, [Voice; 2]>,
    /// Notes that landed since the last half-beat, in order.
    landed: Vec<Landing>,
    held: BTreeSet<usize>,
    /// The notes that the choir is answering.
    answering: BTreeSet<usize>,
}

struct Landing {
    note: usize,
    pitch: f64,
    chord: Chord,
}

impl Conductor {
    /// A note landed against a chord of the theme. A long note lands again when the chord
    /// changes, and a sliding note at every half-beat.
    pub fn land(&mut self, note: usize, pitch: f64, chord: Chord) {
        self.held.insert(note);
        self.landed.push(Landing { note, pitch, chord });
    }

    /// A note ended. Its echo ends too, unless the choir is still answering it or about to.
    pub fn end(&mut self, note: usize) {
        self.held.remove(&note);
        if !self.answering.contains(&note) && self.landed.iter().all(|l| l.note != note) {
            self.echoes.remove(&note);
        }
    }

    /// Goes on to the next half-beat, in which the theme has this chord. Notes that start
    /// together with the half-beat land after this, and are answered on the next one.
    pub fn half_beat(&mut self, choir: &Choir, theme: &Chord) {
        let landed = core::mem::take(&mut self.landed);
        if let Some(last) = landed.last() {
            self.chord = Some(last.chord);
            self.parts = choir.alone(&choir.answering_chord(&last.chord, last.pitch));
        } else if self.chord != Some(*theme) {
            self.chord = Some(*theme);
            self.parts = choir.alone(theme);
        } else {
            return;
        }
        let held = &self.held;
        self.echoes.retain(|note, _| held.contains(note));
        self.answering.clear();
        for Landing { note, pitch, .. } in landed {
            self.echoes.insert(note, choir.echo(pitch));
            self.answering.insert(note);
        }
    }

    /// Settles on a last chord. If anyone has sung, it is moved to fit their last note.
    pub fn close(&mut self, choir: &Choir, home: &Chord, last: Option<(usize, f64)>) {
        self.stop();
        self.chord = Some(*home);
        self.parts = choir.alone(home);
        if let Some((note, pitch)) = last {
            self.land(note, pitch, *home);
            self.half_beat(choir, home);
        }
    }

    pub fn stop(&mut self) {
        *self = Conductor::default();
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
}
