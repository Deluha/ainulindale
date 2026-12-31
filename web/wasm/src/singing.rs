//! Doors for the sound. Everything here is quick enough for the thread that plays it.

use std::cell::RefCell;
use std::ptr;

use engine::choir::Choir;
use engine::conductor::Question;
use engine::performance::{Performance, Score};
use engine::song::Song;
use engine::sound::{BLOCK, Heard};
use engine::theme::Theme;

use crate::{INPUT, give_bytes, give_numbers, numbers_in_room};

struct Singing {
    theme: u32,
    choir: u32,
    performance: Performance,
    questions: Vec<Question>,
}

thread_local! {
    static SINGING: RefCell<Option<Singing>> = const { RefCell::new(None) };
    static HEARD: RefCell<Heard> = const { RefCell::new([[0.0; BLOCK]; 2]) };
}

fn begin(theme: u32, choir: u32, score: Option<Score>, rate: f64) -> bool {
    let singing = score.map(|score| Singing {
        theme,
        choir,
        performance: Performance::new(score.with_help(), rate),
        questions: Vec::new(),
    });
    let known = singing.is_some();
    SINGING.set(singing);
    known
}

fn with_score<T>(what: impl FnOnce(&mut Score) -> T) -> Option<T> {
    SINGING.with_borrow_mut(|singing| Some(what(singing.as_mut()?.performance.score())))
}

/// Begins a live song with this choir and its theme, at this many samples in a second.
/// Says whether there is such a choir.
#[unsafe(no_mangle)]
pub extern "C" fn sing(choir: u32, rate: f64) -> bool {
    let theme = Theme::for_choir(choir).unwrap_or(u32::MAX);
    let score = || {
        Some(Score::live(
            Choir::by_number(choir)?,
            Theme::by_number(theme)?,
        ))
    };
    begin(theme, choir, score(), rate)
}

/// Begins the finished song in the room, and closes it after this many beats or later. Says
/// whether this engine can sing it.
#[unsafe(no_mangle)]
pub extern "C" fn sing_again(rate: f64, beats: u32) -> bool {
    match INPUT.with_borrow(|input| Song::decode(input)) {
        Ok(song) => {
            let score = Score::of_song(&song).map(|score| score.at_least(beats));
            begin(song.theme, song.choir, score, rate)
        }
        Err(_) => begin(0, 0, None, rate),
    }
}

/// The number of the choir that sings.
#[unsafe(no_mangle)]
pub extern "C" fn choir() -> u32 {
    SINGING.with_borrow(|singing| singing.as_ref().map_or(0, |singing| singing.choir))
}

/// Starts a note, and gives its number. Gives -1 if the song has closed.
#[unsafe(no_mangle)]
pub extern "C" fn press(pitch: i32, loudness: u8, latitude: i32, longitude: u32) -> i32 {
    let note = with_score(|score| score.press(pitch, loudness, latitude, longitude));
    note.flatten().map_or(-1, |note| note as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn bend(note: usize, pitch: i32) {
    with_score(|score| score.bend(note, pitch));
}

#[unsafe(no_mangle)]
pub extern "C" fn release(note: usize) {
    with_score(|score| score.release(note));
}

/// Lets the song end as soon as its voices rest.
#[unsafe(no_mangle)]
pub extern "C" fn finish() {
    with_score(Score::finish);
}

/// Goes on by one block. Says where the sound is, first all of the left and then all of the
/// right, or nowhere if the song is over.
#[unsafe(no_mangle)]
pub extern "C" fn block() -> *const f32 {
    let heard = SINGING.with_borrow_mut(|singing| singing.as_mut()?.performance.block());
    match heard {
        None => ptr::null(),
        Some(heard) => {
            HEARD.set(heard);
            HEARD.with_borrow(|heard| heard.as_flattened().as_ptr())
        }
    }
}

/// How far the song has come: 0 for the opening, 1 while the choir waits for lone voices, 2
/// if it only waits for them to rest, 3 for the close and 4 when that is over.
#[unsafe(no_mangle)]
pub extern "C" fn phase() -> u32 {
    with_score(|score| score.phase() as u32).unwrap_or(4)
}

#[unsafe(no_mangle)]
pub extern "C" fn tick() -> u32 {
    with_score(|score| score.now()).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn beats() -> u32 {
    with_score(|score| score.beats_begun()).unwrap_or(0)
}

/// Whether the choir has another question for [`think`](crate::think). If so, its numbers
/// are ready.
#[unsafe(no_mangle)]
pub extern "C" fn question() -> bool {
    let question = SINGING.with_borrow_mut(|singing| {
        let singing = singing.as_mut()?;
        let new = singing.performance.score().questions();
        singing.questions.extend(new);
        (!singing.questions.is_empty()).then(|| singing.questions.remove(0))
    });
    let Some(Question { chord, pitch }) = question else {
        return false;
    };
    give_numbers([&chord[..], &[pitch]].concat());
    true
}

/// Brings the answer: in the room are the five numbers of the question, then the four of
/// the chord.
#[unsafe(no_mangle)]
pub extern "C" fn answer() {
    if let Some([a, b, c, d, pitch, chord @ ..]) = numbers_in_room::<9>() {
        let question = Question {
            chord: [a, b, c, d],
            pitch,
        };
        with_score(|score| score.answer(&question, chord));
    }
}

/// Whether the land has changed since the last call. If so, the song so far is in the bytes.
#[unsafe(no_mangle)]
pub extern "C" fn news() -> bool {
    if with_score(Score::take_news) != Some(true) {
        return false;
    }
    song_so_far();
    true
}

/// Puts the song so far in the bytes, as if every note ended now.
#[unsafe(no_mangle)]
pub extern "C" fn song_so_far() {
    let song = SINGING.with_borrow_mut(|singing| {
        let singing = singing.as_mut()?;
        let notes = singing.performance.score().so_far();
        Song::new(singing.theme, singing.choir, notes).ok()
    });
    give_bytes(song.map_or(Vec::new(), |song| song.encode()));
}
