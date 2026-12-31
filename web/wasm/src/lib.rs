//! The engine's doors for the browser. JavaScript writes a song into memory it asked
//! for, calls [`land_of_song`], and reads the heights where [`numbers`] says they are.

use std::cell::RefCell;

use engine::globe::Globe;
use engine::land::{Land, unrounded_check};
use engine::song::Song;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static NUMBERS: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for a song of `length` bytes, and says where to write it.
#[unsafe(no_mangle)]
pub extern "C" fn room_for_song(length: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

/// Works out the land of the song in memory. Returns the number of places, or 0 if this
/// engine can't sing the song.
#[unsafe(no_mangle)]
pub extern "C" fn land_of_song() -> usize {
    work_out(|globe, song| Some(Land::of_song(globe, song)?.heights().above_sea))
}

/// The same for [`unrounded_check`], which tests use to compare devices.
#[unsafe(no_mangle)]
pub extern "C" fn check_of_song() -> usize {
    work_out(unrounded_check)
}

fn work_out(work: impl Fn(&Globe, &Song) -> Option<Vec<f64>>) -> usize {
    let numbers = INPUT.with_borrow(|input| {
        let song = Song::decode(input).ok()?;
        work(&Globe::new(Globe::LIVE_DIVISIONS), &song)
    });
    NUMBERS.replace(numbers.unwrap_or_default());
    NUMBERS.with_borrow(Vec::len)
}

/// Where the results are: one 64-bit number for each place. A land's are its heights
/// above sea level.
#[unsafe(no_mangle)]
pub extern "C" fn numbers() -> *const f64 {
    NUMBERS.with_borrow(|numbers| numbers.as_ptr())
}
