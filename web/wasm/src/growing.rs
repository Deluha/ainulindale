//! Doors for the land.

use std::cell::RefCell;

use engine::choir::Choir;
use engine::globe::Globe;
use engine::land::{GrowingLand, Heights, unrounded_check};
use engine::song::Song;
use engine::theme::Theme;

use crate::{INPUT, give_bytes, give_numbers};

thread_local! {
    static GLOBE: Globe = Globe::new(Globe::LIVE_DIVISIONS);
    static GROWING: RefCell<Option<Growing>> = const { RefCell::new(None) };
}

struct Growing {
    theme: u32,
    choir: u32,
    beats: u32,
    land: GrowingLand,
}

/// The globe: three numbers for each place, and in the bytes three places for each
/// triangle, four bytes each.
#[unsafe(no_mangle)]
pub extern "C" fn globe() {
    GLOBE.with(|globe| {
        give_numbers(globe.places.as_flattened().to_vec());
        let corners = globe.triangles.as_flattened().iter();
        give_bytes(corners.flat_map(|corner| corner.to_le_bytes()).collect());
    });
}

/// Works out the land of the song in the room, which is still being sung: this many beats
/// have begun. Gives the height above sea level of every place, or nothing if this engine
/// can't sing the song. It is fast if little has changed since the last call.
#[unsafe(no_mangle)]
pub extern "C" fn grow(beats: u32) {
    let heights = GLOBE.with(|globe| {
        let song = song_in_room()?;
        GROWING.with_borrow_mut(|growing| {
            let goes_on = growing.as_ref().is_some_and(|before| {
                (before.theme, before.choir) == (song.theme, song.choir) && before.beats <= beats
            });
            if !goes_on {
                let choir = Choir::by_number(song.choir)?;
                let theme = Theme::by_number(song.theme)?;
                *growing = Some(Growing {
                    theme: song.theme,
                    choir: song.choir,
                    beats,
                    land: GrowingLand::new(globe, choir, theme),
                });
            }
            let growing = growing.as_mut()?;
            growing.beats = beats;
            growing.land.follow(globe, song.notes(), beats);
            Some(growing.land.heights().above_sea)
        })
    });
    give_numbers(heights.unwrap_or_default());
}

/// The same for a finished song, all at once.
#[unsafe(no_mangle)]
pub extern "C" fn land_of_song() {
    let heights = GLOBE.with(|globe| Heights::of_song(globe, &song_in_room()?));
    give_numbers(heights.map_or(Vec::new(), |heights| heights.above_sea));
}

/// The sums of [`unrounded_check`], which tests use to compare devices.
#[unsafe(no_mangle)]
pub extern "C" fn check_of_song() {
    let sums = GLOBE.with(|globe| unrounded_check(globe, &song_in_room()?));
    give_numbers(sums.unwrap_or_default());
}

fn song_in_room() -> Option<Song> {
    INPUT.with_borrow(|input| Song::decode(input).ok())
}
