//! Sings a song: the choir, the lone voices and the close. The song can be finished, or
//! still in the making while someone sings it.

use alloc::vec::Vec;

use crate::answer::{Singers, VOICE_LOUDNESS, Voice};
use crate::choir::{Choir, Chord};
use crate::conductor::{Conductor, Line, Question};
use crate::moments::landing_at;
use crate::song::{Bend, HALF_BEAT, MAX_CENTS, MAX_NOTES, MAX_TICKS, Note, Song, TICKS_PER_BEAT};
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

/// A live voice that slides goes to where it is wanted in steps of this many ticks, a
/// twentieth of a second. The song keeps these steps, so it holds what was heard.
const SLIDE: u32 = 6;
/// A live song ends here, more than nine hours in, because no song can be longer.
const LATEST: u32 = MAX_TICKS - TICKS_PER_BEAT;

/// How far a song has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// The choir sings alone.
    Opening,
    /// The choir waits for lone voices.
    Voice,
    /// The song has had its length. It closes on the first beat after a rest that is long
    /// enough for the choir to answer.
    Late,
    /// The choir settles on its last chord.
    Close,
    Over,
}

/// Works out who sings what, tick by tick.
pub struct Score {
    choir: Choir,
    theme: Theme,
    /// In order of their start.
    notes: Vec<Note>,
    /// The choir sings for at least this many beats before the close.
    beats: u32,
    /// Lone voices that are singing live. Missing in a finished song.
    live: Option<Vec<Live>>,
    /// Whether someone else answers the choir's questions.
    helped: bool,
    /// When the last note ends that isn't live.
    last_end: u32,
    /// When the last chord began.
    close: Option<u32>,
    conductor: Conductor,
    questions: Vec<Question>,
    /// The question that the close will ask if nobody sings again, asked early.
    closing: Option<Question>,
    closing_answer: Option<Chord>,
    has_news: bool,
    /// The tick that `sings` is about, once there is one.
    now: Option<u32>,
    next_note: usize,
    /// Notes in the air, in order.
    held: Vec<usize>,
}

/// A note that hasn't ended yet, and the pitch its singer wants.
struct Live {
    note: usize,
    wants: i32,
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
        Score {
            choir,
            theme,
            notes: notes.to_vec(),
            beats,
            live: None,
            helped: false,
            last_end: notes.iter().map(Note::end).max().unwrap_or(0),
            close: None,
            conductor: Conductor::default(),
            questions: Vec::new(),
            closing: None,
            closing_answer: None,
            has_news: false,
            now: None,
            next_note: 0,
            held: Vec::new(),
        }
    }

    /// The choir sings for at least this many beats before the close.
    pub fn at_least(self, beats: u32) -> Score {
        Score {
            beats: self.beats.max(beats),
            ..self
        }
    }

    /// A song that is sung now, with [`press`](Self::press), [`bend`](Self::bend) and
    /// [`release`](Self::release). The choir sings its whole theme, and more if needed.
    pub fn live(choir: Choir, theme: Theme) -> Score {
        let beats = theme.beats();
        Score {
            live: Some(Vec::new()),
            ..Score::new(choir, theme, &[], beats)
        }
    }

    /// Leaves the choir's questions to someone else, who takes them from
    /// [`questions`](Self::questions) and brings each to [`answer`](Self::answer).
    pub fn with_help(self) -> Score {
        Score {
            helped: true,
            ..self
        }
    }

    /// A lone voice starts a note on the next tick. Returns the note's number, or nothing if
    /// the song has closed, isn't live or can't hold such a note.
    pub fn press(
        &mut self,
        pitch: i32,
        loudness: u8,
        latitude: i32,
        longitude: u32,
    ) -> Option<usize> {
        let start = self.now.map_or(0, |now| now + 1);
        let live = self.live.as_mut()?;
        let note = Note {
            start,
            singer: 0,
            length: 1,
            pitch,
            loudness,
            latitude,
            longitude,
            bends: Vec::new(),
        };
        let full = self.notes.len() == MAX_NOTES || start >= LATEST;
        if self.close.is_some() || full || !note.is_valid() {
            return None;
        }
        self.notes.push(note);
        let note = self.notes.len() - 1;
        live.push(Live { note, wants: pitch });
        Some(note)
    }

    /// The singer of a live note wants another pitch, and slides there.
    pub fn bend(&mut self, note: usize, pitch: i32) {
        let live = self
            .live
            .iter_mut()
            .flatten()
            .find(|live| live.note == note);
        if let Some(live) = live {
            live.wants = pitch.clamp(-MAX_CENTS, MAX_CENTS);
        }
    }

    /// A live note ends after the tick that is sounding.
    pub fn release(&mut self, note: usize) {
        let Some(live) = &mut self.live else { return };
        let before = live.len();
        live.retain(|live| live.note != note);
        if live.len() < before {
            let note = &mut self.notes[note];
            *note = note.cut(note.length);
            self.last_end = self.last_end.max(note.end());
        }
    }

    /// Ends a live song early. It closes as soon as its voices have rested, as it would at
    /// the end of the theme.
    pub fn finish(&mut self) {
        let begun = self.beats_begun();
        self.beats = self.beats.min(begun.max(self.theme.alone.len() as u32));
    }

    /// Goes on to the next tick. The first call goes to tick 0.
    pub fn step(&mut self) {
        let tick = self.now.map_or(0, |now| now + 1);
        self.now = Some(tick);
        if tick >= LATEST {
            let live = self.live.iter().flatten().map(|live| live.note);
            for note in live.collect::<Vec<_>>() {
                self.release(note);
            }
            self.finish();
        }
        for live in self.live.iter().flatten() {
            go_on(&mut self.notes[live.note], tick, live.wants);
        }
        let (notes, conductor) = (&self.notes, &mut self.conductor);
        let before = self.held.len();
        self.held.retain(|&i| {
            let goes_on = notes[i].end() > tick;
            if !goes_on {
                conductor.end(i);
            }
            goes_on
        });
        self.has_news |= self.held.len() < before;

        if self.closes_at(tick) {
            self.close = Some(tick);
            let last = self.last_sung();
            let question = self.conductor.close(&self.choir, &self.theme.home(), last);
            match (question, self.closing_answer) {
                (Some(question), Some(chord)) if self.closing == Some(question) => {
                    self.conductor.answer(&question, chord);
                }
                _ => self.questions.extend(question),
            }
        } else if self.close.is_some_and(|close| tick == close + CLOSE) {
            self.conductor.stop();
        } else if self.close.is_none() && tick.is_multiple_of(HALF_BEAT) {
            let chord = self.theme.chord(tick / TICKS_PER_BEAT);
            self.conductor.half_beat(&self.choir, &chord);
            // Held notes count for more, and the opening goes on.
            self.has_news |= !self.held.is_empty() || self.phase() == Phase::Opening;
            if self.helped && self.held.is_empty() {
                self.ask_early();
            }
        }

        while self
            .notes
            .get(self.next_note)
            .is_some_and(|n| n.start <= tick)
        {
            self.held.push(self.next_note);
            self.next_note += 1;
            self.has_news = true;
        }
        // A long note can have very many moments, so they are found on the way.
        let landing = |&i: &usize| Some((i, landing_at(&self.notes[i], &self.theme, tick)?));
        let mut landings: Vec<_> = self.held.iter().filter_map(landing).collect();
        // The choir moves for the last one. Among notes that start together, a live song and
        // the finished one must agree on which that is, whenever the notes end.
        landings.sort_by(|&(a, (pitch_a, _)), &(b, (pitch_b, _))| {
            let (a, b) = (&self.notes[a], &self.notes[b]);
            order_of(a)
                .cmp(&order_of(b))
                .then(pitch_a.total_cmp(&pitch_b))
        });
        for (i, (pitch, chord)) in landings {
            let question = self.conductor.land(i, pitch, chord);
            self.questions.push(question);
        }

        if !self.helped {
            self.questions.clear();
            if let Some(question) = self.conductor.waiting() {
                let chord = question.answer(&self.choir);
                self.conductor.answer(&question, chord);
            }
        }
    }

    /// The note that ended last, and the pitch it ended on.
    fn last_sung(&self) -> Option<(usize, f64)> {
        let end = |&i: &usize| (self.notes[i].end(), order_of(&self.notes[i]));
        let last = (0..self.next_note).max_by_key(end)?;
        let note = &self.notes[last];
        Some((last, note.pitch_after(note.length)))
    }

    /// The close can't wait for its answer, so it is asked for as soon as the voices rest.
    fn ask_early(&mut self) {
        let closing = self.last_sung().map(|(_, pitch)| Question {
            chord: self.theme.home(),
            pitch,
        });
        if closing != self.closing {
            self.closing = closing;
            self.closing_answer = None;
            self.questions.extend(closing);
        }
    }

    /// The last note gets its answer first, and the answer gets at least half a beat.
    fn closes_at(&self, tick: u32) -> bool {
        let answered = match self.last_end {
            0 => 0,
            end => end.next_multiple_of(HALF_BEAT) + HALF_BEAT,
        };
        self.close.is_none()
            && tick.is_multiple_of(TICKS_PER_BEAT)
            && tick >= answered.max(self.beats * TICKS_PER_BEAT)
            && self.next_note == self.notes.len()
            && self.live.iter().flatten().next().is_none()
    }

    /// New questions for whoever helps. The sooner they are answered the better, but nothing
    /// waits for them except the choir's next move.
    pub fn questions(&mut self) -> Vec<Question> {
        core::mem::take(&mut self.questions)
    }

    pub fn answer(&mut self, question: &Question, chord: Chord) {
        self.conductor.answer(question, chord);
        if self.closing == Some(*question) {
            self.closing_answer = Some(chord);
        }
    }

    /// Whether the land has changed since this was last asked: a note began, went on or
    /// ended, or the choir went on alone.
    pub fn take_news(&mut self) -> bool {
        core::mem::take(&mut self.has_news)
    }

    /// Everything sung until now, as if every note ended after this tick.
    pub fn so_far(&self) -> Vec<Note> {
        let now = self.now.unwrap_or(0);
        self.notes[..self.next_note]
            .iter()
            .map(|note| note.cut(note.length.min(now - note.start + 1)))
            .collect()
    }

    pub fn beats_begun(&self) -> u32 {
        self.now.map_or(0, |now| now / TICKS_PER_BEAT + 1)
    }

    pub fn now(&self) -> u32 {
        self.now.unwrap_or(0)
    }

    pub fn phase(&self) -> Phase {
        let now = self.now();
        match self.close {
            Some(close) if now >= close + CLOSE => Phase::Over,
            Some(_) => Phase::Close,
            None if now < self.theme.alone.len() as u32 * TICKS_PER_BEAT => Phase::Opening,
            None if now < self.beats * TICKS_PER_BEAT => Phase::Voice,
            None => Phase::Late,
        }
    }

    /// Everyone who sings at this tick.
    pub fn sings(&self) -> Vec<(Line, Voice)> {
        let now = self.now();
        let lone = |&i: &usize| {
            let note = &self.notes[i];
            let voice = Voice {
                singers: Singers::Lone,
                pitch: note.pitch_after(now - note.start),
                loudness: VOICE_LOUDNESS * note.loudness as f64 / USUAL_LOUDNESS,
            };
            (Line::Lone(i), voice)
        };
        let choir = self.conductor.sings(&self.choir);
        choir.chain(self.held.iter().map(lone)).collect()
    }

    /// Whether the last chord is over.
    pub fn is_over(&self) -> bool {
        self.now.is_some() && self.phase() == Phase::Over
    }
}

/// Orders notes by what is known of them when they start.
fn order_of(note: &Note) -> (u32, u32, i32, i32, u32) {
    let Note {
        start,
        singer,
        pitch,
        latitude,
        longitude,
        ..
    } = *note;
    (start, singer, pitch, latitude, longitude)
}

/// Lets a live note sound at this tick too, on its way to the pitch its singer wants.
fn go_on(note: &mut Note, tick: u32, wants: i32) {
    let now = tick - note.start;
    note.length = now + 1;
    let (after, pitch) = match note.bends.last() {
        None => (0, note.pitch),
        Some(bend) => (bend.after, bend.pitch),
    };
    if now < after || wants == pitch {
        return;
    }
    if now > after {
        // It stayed on its pitch until now.
        note.bends.push(Bend { after: now, pitch });
    }
    note.bends.push(Bend {
        after: now + SLIDE,
        pitch: wants,
    });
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

    pub fn score(&mut self) -> &mut Score {
        &mut self.score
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
