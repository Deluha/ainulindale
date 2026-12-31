//! The engine's doors for the browser.
//!
//! Every thread of the page has an engine of its own. JavaScript asks for [`room`], writes
//! there, calls a door, and reads what comes back from [`numbers`] or [`bytes`]. Both stay
//! valid until the next call.
//!
//! - `singing` is for the thread that makes the sound.
//! - `growing` is for the thread that makes the land.
//! - [`think`] is for the thread that works out the choir's answers.

use std::cell::RefCell;

use engine::choir::Choir;
use engine::conductor::Question;

mod growing;
mod singing;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static NUMBERS: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static BYTES: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for this many bytes, and says where to write them.
#[unsafe(no_mangle)]
pub extern "C" fn room(length: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn numbers() -> *const f64 {
    NUMBERS.with_borrow(|numbers| numbers.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn numbers_length() -> usize {
    NUMBERS.with_borrow(Vec::len)
}

#[unsafe(no_mangle)]
pub extern "C" fn bytes() -> *const u8 {
    BYTES.with_borrow(|bytes| bytes.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn bytes_length() -> usize {
    BYTES.with_borrow(Vec::len)
}

/// Works out the choir's answer to the question in the room: the four pitches of a chord,
/// and the pitch of a note. Gives four numbers, or none if there is no such choir.
#[unsafe(no_mangle)]
pub extern "C" fn think(choir: u32) {
    let chord = || {
        let [a, b, c, d, pitch] = numbers_in_room()?;
        let chord = [a, b, c, d];
        Some(Question { chord, pitch }.answer(&Choir::by_number(choir)?))
    };
    give_numbers(chord().map_or(Vec::new(), Vec::from));
}

/// The numbers in the room, if there are exactly this many.
fn numbers_in_room<const COUNT: usize>() -> Option<[f64; COUNT]> {
    INPUT.with_borrow(|input| {
        let (numbers, rest) = input.as_chunks::<8>();
        let numbers: Vec<f64> = numbers.iter().map(|&n| f64::from_le_bytes(n)).collect();
        rest.is_empty().then_some(numbers)?.try_into().ok()
    })
}

fn give_numbers(numbers: Vec<f64>) {
    NUMBERS.set(numbers);
}

fn give_bytes(bytes: Vec<u8>) {
    BYTES.set(bytes);
}
