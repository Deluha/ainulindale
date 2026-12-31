//! What we keep of a song: whole numbers only, in a compact form that links and
//! files can carry. The land is never stored.
//!
//! Numbers are written seven bits to a byte, lowest first, with the top bit set on
//! every byte but the last. Signed numbers are folded first, so 0, -1, 1, -2 become
//! 0, 1, 2, 3. A song is:
//!
//! 1. the engine version, the theme, the choir and the number of notes
//! 2. for each note, in order:
//!    - four bytes, lowest first: `(latitude + 9000) * 36000 + longitude`, with bit 30
//!      set if the singer differs from the last note's and bit 31 if the note slides
//!    - the singer, if bit 30 is set (the first note is compared with singer 0)
//!    - the start, less the last note's start
//!    - the length
//!    - the pitch, less the last note's pitch, signed (the first one less 0)
//!    - one byte of loudness
//!    - if bit 31 is set, the number of bends, and for each its time after the last
//!      bend (or the start) and its pitch less the pitch before it, signed
//!
//! There is only one way to write a song, so its bytes give it an identity.

use alloc::vec::Vec;
use core::fmt;

use sha2::{Digest, Sha256};

use crate::ENGINE_VERSION;
use crate::vector::{Vector, from_degrees};

/// Time is counted in ticks, so that a change of tempo doesn't change the land.
pub const TICKS_PER_BEAT: u32 = 240;
pub const HALF_BEAT: u32 = TICKS_PER_BEAT / 2;

/// No note may end later than this. It is more than nine hours at two seconds a beat.
/// With [`MAX_NOTES`], it keeps the sums behind the land within 64 bits.
pub const MAX_TICKS: u32 = 1 << 22;
pub const MAX_NOTES: usize = 1 << 14;
/// Pitches stay within this many cents of 55 Hz, far beyond what anyone can sing.
pub const MAX_CENTS: i32 = 12_000;
pub const MAX_LOUDNESS: u8 = 127;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    pub theme: u32,
    pub choir: u32,
    notes: Vec<Note>,
}

/// Notes are ordered by start, then singer, then everything else.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Note {
    /// In ticks from the start of the song.
    pub start: u32,
    /// Which lone voice sang it. The first is 0.
    pub singer: u32,
    /// In ticks, at least 1.
    pub length: u32,
    /// In cents above 55 Hz.
    pub pitch: i32,
    /// From 1 to 127. It is heard, but doesn't shape the land.
    pub loudness: u8,
    /// In hundredths of a degree, from -9000 to 9000.
    pub latitude: i32,
    /// In hundredths of a degree, from 0 to 35999, eastwards.
    pub longitude: u32,
    /// Where a sliding note changes direction. Between bends the pitch moves evenly,
    /// and after the last one it stays.
    pub bends: Vec<Bend>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bend {
    /// In ticks from the start of the note, rising from bend to bend.
    pub after: u32,
    /// In cents above 55 Hz.
    pub pitch: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongError {
    /// The song needs another version of the engine.
    OtherEngine(u32),
    /// The bytes end in the middle of the song.
    TooShort,
    /// There are bytes left after the end of the song.
    TooLong,
    /// This isn't how a song is written.
    NotASong,
    TooManyNotes,
    /// A note, counted from 0, has a value outside the limits.
    BadNote(usize),
}

impl fmt::Display for SongError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SongError::OtherEngine(version) => {
                write!(f, "this song needs version {version} of the engine")
            }
            SongError::TooShort => write!(f, "the song is cut off"),
            SongError::TooLong => write!(f, "there is something after the end of the song"),
            SongError::NotASong => write!(f, "this isn't a song"),
            SongError::TooManyNotes => write!(f, "a song can hold at most {MAX_NOTES} notes"),
            SongError::BadNote(i) => write!(f, "note {} has a value outside the limits", i + 1),
        }
    }
}

impl core::error::Error for SongError {}

impl Note {
    pub fn place(&self) -> Vector {
        from_degrees(self.latitude as f64 / 100.0, self.longitude as f64 / 100.0)
    }

    pub fn end(&self) -> u32 {
        self.start + self.length
    }

    /// The pitch in cents, some ticks after the note starts.
    pub fn pitch_after(&self, ticks: u32) -> f64 {
        let next = self.bends.partition_point(|bend| bend.after <= ticks);
        let last = match next {
            0 => Bend {
                after: 0,
                pitch: self.pitch,
            },
            _ => self.bends[next - 1],
        };
        let start = last.pitch as f64;
        match self.bends.get(next) {
            None => start,
            Some(bend) => {
                let way = (ticks - last.after) as f64 / (bend.after - last.after) as f64;
                start + way * (bend.pitch - last.pitch) as f64
            }
        }
    }

    /// The same note, ended after this many ticks. What was sung until then stays as it was,
    /// to the nearest cent.
    pub fn cut(&self, length: u32) -> Note {
        let kept = self.bends.partition_point(|bend| bend.after <= length);
        let mut bends = self.bends[..kept].to_vec();
        let arrived = bends.last().is_some_and(|bend| bend.after == length);
        if kept < self.bends.len() && !arrived {
            bends.push(Bend {
                after: length,
                pitch: libm::round(self.pitch_after(length)) as i32,
            });
        }
        Note {
            length,
            bends,
            ..*self
        }
    }

    pub fn is_valid(&self) -> bool {
        let pitch_ok = |pitch: i32| (-MAX_CENTS..=MAX_CENTS).contains(&pitch);
        let mut last = 0;
        self.length >= 1
            && self
                .start
                .checked_add(self.length)
                .is_some_and(|end| end <= MAX_TICKS)
            && pitch_ok(self.pitch)
            && (1..=MAX_LOUDNESS).contains(&self.loudness)
            && (-9000..=9000).contains(&self.latitude)
            && self.longitude < 36000
            && self.bends.iter().all(|bend| {
                let rising = bend.after > last && bend.after <= self.length;
                last = bend.after;
                rising && pitch_ok(bend.pitch)
            })
    }
}

impl Song {
    /// Puts the notes in order. A note outside the limits is an error, never dropped.
    pub fn new(theme: u32, choir: u32, mut notes: Vec<Note>) -> Result<Song, SongError> {
        if notes.len() > MAX_NOTES {
            return Err(SongError::TooManyNotes);
        }
        if let Some(i) = notes.iter().position(|note| !note.is_valid()) {
            return Err(SongError::BadNote(i));
        }
        notes.sort();
        Ok(Song {
            theme,
            choir,
            notes,
        })
    }

    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// Two songs are the same song if, and only if, this is the same.
    pub fn identity(&self) -> [u8; 32] {
        Sha256::digest(self.encode()).into()
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for number in [
            ENGINE_VERSION,
            self.theme,
            self.choir,
            self.notes.len() as u32,
        ] {
            write_number(&mut out, number);
        }
        let (mut singer, mut start, mut pitch) = (0, 0, 0);
        for note in &self.notes {
            let place = (note.latitude + 9000) as u32 * 36000 + note.longitude;
            let new_singer = note.singer != singer;
            let slides = !note.bends.is_empty();
            let word = place | (new_singer as u32) << 30 | (slides as u32) << 31;
            out.extend(word.to_le_bytes());
            if new_singer {
                write_number(&mut out, note.singer);
            }
            write_number(&mut out, note.start - start);
            write_number(&mut out, note.length);
            write_signed(&mut out, note.pitch - pitch);
            out.push(note.loudness);
            if slides {
                write_number(&mut out, note.bends.len() as u32);
                let (mut after, mut pitch) = (0, note.pitch);
                for bend in &note.bends {
                    write_number(&mut out, bend.after - after);
                    write_signed(&mut out, bend.pitch - pitch);
                    (after, pitch) = (bend.after, bend.pitch);
                }
            }
            (singer, start, pitch) = (note.singer, note.start, note.pitch);
        }
        out
    }

    /// Reads a song. The bytes may come from anywhere, so every value is checked.
    pub fn decode(bytes: &[u8]) -> Result<Song, SongError> {
        let mut input = Reader(bytes);
        let version = input.number()?;
        if version != ENGINE_VERSION {
            return Err(SongError::OtherEngine(version));
        }
        let (theme, choir, count) = (input.number()?, input.number()?, input.number()?);
        if count as usize > MAX_NOTES {
            return Err(SongError::TooManyNotes);
        }
        let mut notes: Vec<Note> = Vec::new();
        let (mut singer, mut start, mut pitch) = (0, 0, 0);
        for i in 0..count as usize {
            let bad = SongError::BadNote(i);
            let word =
                u32::from_le_bytes([input.byte()?, input.byte()?, input.byte()?, input.byte()?]);
            let place = word & ((1 << 30) - 1);
            if word >> 30 & 1 == 1 {
                let new = input.number()?;
                if new == singer {
                    return Err(SongError::NotASong);
                }
                singer = new;
            }
            start = input.number()?.checked_add(start).ok_or(bad)?;
            let length = input.number()?;
            pitch = input.signed()?.checked_add(pitch).ok_or(bad)?;
            let loudness = input.byte()?;
            let mut bends = Vec::new();
            if word >> 31 == 1 {
                let count = input.number()?;
                if count == 0 {
                    return Err(SongError::NotASong);
                }
                let mut last = Bend { after: 0, pitch };
                for _ in 0..count {
                    last = Bend {
                        after: input.number()?.checked_add(last.after).ok_or(bad)?,
                        pitch: input.signed()?.checked_add(last.pitch).ok_or(bad)?,
                    };
                    bends.push(last);
                }
            }
            let note = Note {
                start,
                singer,
                length,
                pitch,
                loudness,
                latitude: (place / 36000) as i32 - 9000,
                longitude: place % 36000,
                bends,
            };
            if !note.is_valid() {
                return Err(bad);
            }
            if notes.last().is_some_and(|last| *last > note) {
                return Err(SongError::NotASong);
            }
            notes.push(note);
        }
        if !input.0.is_empty() {
            return Err(SongError::TooLong);
        }
        Ok(Song {
            theme,
            choir,
            notes,
        })
    }
}

fn write_number(out: &mut Vec<u8>, mut number: u32) {
    while number >= 0x80 {
        out.push(number as u8 | 0x80);
        number >>= 7;
    }
    out.push(number as u8);
}

fn write_signed(out: &mut Vec<u8>, number: i32) {
    write_number(out, ((number << 1) ^ (number >> 31)) as u32);
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, SongError> {
        let (&first, rest) = self.0.split_first().ok_or(SongError::TooShort)?;
        self.0 = rest;
        Ok(first)
    }

    fn number(&mut self) -> Result<u32, SongError> {
        let mut number = 0u32;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            let bits = (byte & 0x7f) as u32;
            if bits << shift >> shift != bits {
                return Err(SongError::NotASong);
            }
            number |= bits << shift;
            if byte & 0x80 == 0 {
                // A last byte of zero could have been left out, and there must be
                // only one way to write a number.
                let shortest = byte != 0 || shift == 0;
                return shortest.then_some(number).ok_or(SongError::NotASong);
            }
        }
        Err(SongError::NotASong)
    }

    fn signed(&mut self) -> Result<i32, SongError> {
        let folded = self.number()?;
        Ok((folded >> 1) as i32 ^ -((folded & 1) as i32))
    }
}
