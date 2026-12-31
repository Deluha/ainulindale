//! The engine's doors for the browser. JavaScript writes a song into memory it asked
//! for, calls [`land_of_song`], and reads the heights where [`heights`] says they are.

use std::cell::RefCell;

use engine::globe::Globe;
use engine::land::Land;
use engine::song::Song;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static HEIGHTS: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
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
    let heights = INPUT.with_borrow(|input| {
        let song = Song::decode(input).ok()?;
        let globe = Globe::new(Globe::LIVE_DIVISIONS);
        Some(Land::of_song(&globe, &song)?.heights().above_sea)
    });
    HEIGHTS.replace(heights.unwrap_or_default());
    HEIGHTS.with_borrow(Vec::len)
}

/// Where the heights above sea level are: one 64-bit number for each place.
#[unsafe(no_mangle)]
pub extern "C" fn heights() -> *const f64 {
    HEIGHTS.with_borrow(|heights| heights.as_ptr())
}
