//! What the choir sings: a chord for every beat.

use alloc::vec::Vec;

use crate::choir::{Chord, PARTS};

/// A chord as a musician would write it, from the lowest part up: a letter and an octave.
///
/// The letters stand for pure intervals above C, and `d` is a slightly lower D, which is
/// pure together with F and A.
type Written = [&'static str; PARTS];

/// For voices with the overtones of a sphere. It is written in ordinary pure intervals,
/// and every interval is halved when it is sung.
///
/// The smoothest chords for these voices are stacks of √3 and √2, which are written as
/// twelfths and octaves. The theme starts from one and comes back to it, and the richer
/// chords in between pull away from it.
#[rustfmt::skip]
const OPENING: &[Written] = &[
    ["C2", "G4", "D6", "D7"], ["A2", "C5", "C6", "G6"], ["F2", "C5", "A5", "A6"],
    ["d2", "F4", "C6", "C7"], ["G2", "E4", "B5", "B6"],
];
#[rustfmt::skip]
const SUNG: &[Written] = &[
    ["C2", "G4", "D6", "D7"], ["E2", "B4", "D6", "A6"], ["F2", "C5", "C6", "G6"], ["C3", "A4", "A5", "E6"],
    ["A2", "C5", "C6", "G6"], ["F2", "G4", "D6", "D7"], ["d2", "F4", "C6", "C7"], ["G2", "E4", "B5", "G6"],
    ["C2", "G4", "D6", "D7"], ["E2", "A4", "D6", "E7"], ["A2", "C5", "C6", "G7"], ["F2", "C5", "E6", "A7"],
    ["d2", "A4", "E6", "E7"], ["A2", "G4", "D6", "D7"], ["F2", "D4", "A5", "A6"], ["G2", "E4", "B5", "B6"],
    ["A2", "E4", "C6", "C7"], ["E2", "G4", "D6", "B6"], ["F2", "C5", "C6", "G6"], ["G2", "E4", "B5", "B6"],
];

/// For voices with ordinary overtones.
#[rustfmt::skip]
const ORDINARY_OPENING: &[Written] = &[
    ["C2", "G3", "E4", "C5"], ["A2", "E3", "C4", "A4"], ["F2", "C4", "A4", "C5"],
    ["d3", "A3", "F4", "d5"], ["G2", "B3", "G4", "D5"],
];
#[rustfmt::skip]
const ORDINARY_SUNG: &[Written] = &[
    ["C3", "G3", "E4", "C5"], ["E2", "B3", "G4", "B4"], ["F2", "C4", "F4", "A4"], ["C3", "G3", "E4", "G4"],
    ["A2", "E3", "C4", "A4"], ["F2", "F3", "C4", "A4"], ["d3", "A3", "d4", "F4"], ["G2", "G3", "D4", "B4"],
    ["C3", "G3", "E4", "C5"], ["E3", "G3", "B4", "E5"], ["A2", "C4", "A4", "E5"], ["F2", "C4", "A4", "F5"],
    ["d3", "A3", "F4", "d5"], ["A2", "C4", "E4", "C5"], ["F2", "C4", "F4", "A4"], ["G2", "G3", "D4", "B4"],
    ["A2", "E3", "C4", "C5"], ["E2", "G3", "E4", "B4"], ["F2", "C4", "F4", "A4"], ["G2", "G3", "D4", "B4"],
];

/// Where both themes put C2, in cents above 55 Hz. It is an ordinary C.
const LOWEST_C: f64 = 300.0;

fn ordinary_pitch(note: &str) -> f64 {
    LOWEST_C + cents_above_c2(note)
}

fn sphere_pitch(note: &str) -> f64 {
    LOWEST_C + cents_above_c2(note) / 2.0
}

fn cents_above_c2(note: &str) -> f64 {
    let bytes = note.as_bytes();
    let ratio = match bytes[0] {
        b'C' => 1.0,
        b'd' => 10.0 / 9.0,
        b'D' => 9.0 / 8.0,
        b'E' => 5.0 / 4.0,
        b'F' => 4.0 / 3.0,
        b'G' => 3.0 / 2.0,
        b'A' => 5.0 / 3.0,
        b'B' => 15.0 / 8.0,
        _ => panic!("a note starts with a letter from A to G, or d"),
    };
    let octave = bytes[1] as f64 - b'2' as f64;
    1200.0 * (octave + libm::log2(ratio))
}

pub struct Theme {
    /// The first beats, in which the choir sings alone and shapes the land.
    pub alone: Vec<Chord>,
    /// The beats after that, which wait for the lone voice.
    pub accompanying: Vec<Chord>,
}

impl Theme {
    /// Finds a theme by the number stored in a song.
    pub fn by_number(number: u32) -> Option<Theme> {
        match number {
            0 => Some(Theme::first_test_song()),
            1 => Some(Theme::written(OPENING, SUNG, sphere_pitch)),
            2 => Some(Theme::written(
                ORDINARY_OPENING,
                ORDINARY_SUNG,
                ordinary_pitch,
            )),
            _ => None,
        }
    }

    /// The number of the theme that is written for the voices of a choir.
    pub fn for_choir(choir: u32) -> Option<u32> {
        match choir {
            0 | 1 => Some(1),
            2 => Some(2),
            _ => None,
        }
    }

    /// The chord on a beat. When the theme runs out, the part after the opening starts again.
    pub fn chord(&self, beat: u32) -> Chord {
        let beat = beat as usize;
        match beat.checked_sub(self.alone.len()) {
            None => self.alone[beat],
            Some(_) if self.accompanying.is_empty() => self.alone[beat % self.alone.len()],
            Some(later) => self.accompanying[later % self.accompanying.len()],
        }
    }

    /// The chord the theme starts from, and comes home to when the song ends.
    pub fn home(&self) -> Chord {
        self.alone[0]
    }

    /// How many beats it takes to sing all of it once.
    pub fn beats(&self) -> u32 {
        (self.alone.len() + self.accompanying.len()) as u32
    }

    fn written(opening: &[Written], sung: &[Written], pitch: fn(&str) -> f64) -> Theme {
        let chord = |notes: &Written| notes.map(pitch);
        Theme {
            alone: opening.iter().map(chord).collect(),
            // Once you have a voice, each chord stays for two beats. When the choir moves in
            // between, it moves because of you.
            accompanying: sung.iter().flat_map(|c| [chord(c); 2]).collect(),
        }
    }

    /// The chords of the first song in the reference test, for tests.
    fn first_test_song() -> Theme {
        Theme {
            alone: Vec::from([
                [1126.5, 2677.5, 3119.5, 3719.5],
                [917.5, 2468.5, 2819.5, 4370.5],
                [300.0, 1851.0, 2644.0, 3753.0],
                [0.0, 1551.0, 1902.0, 4186.0],
                [1268.5, 2377.5, 2377.5, 4019.5],
            ]),
            accompanying: Vec::from([
                [566.5, 2759.5, 3068.5, 4177.5],
                [1789.5, 1947.5, 2547.5, 3849.5],
                [996.5, 2740.5, 3031.5, 4098.5],
                [724.5, 2759.5, 3068.5, 3826.5],
                [747.5, 2740.5, 2898.5, 4891.5],
                [1047.5, 3640.5, 3640.5, 4047.5],
                [893.0, 2693.0, 3486.0, 3644.0],
                [945.5, 2496.5, 3640.5, 4047.5],
                [968.5, 1975.5, 3119.5, 3877.5],
                [1172.0, 2565.0, 2723.0, 4116.0],
                [663.0, 2565.0, 2856.0, 3923.0],
                [968.5, 1975.5, 3119.5, 3277.5],
                [1789.5, 3031.5, 3340.5, 3747.5],
                [1268.5, 2026.5, 2275.5, 4970.5],
                [724.5, 2468.5, 3068.5, 3475.5],
                [1935.0, 2886.0, 3044.0, 4595.0],
                [1014.0, 2372.0, 2372.0, 3323.0],
                [351.0, 1993.0, 2344.0, 4053.0],
                [826.5, 2275.5, 3419.5, 3826.5],
                [1384.0, 2202.0, 2644.0, 3651.0],
                [893.0, 2693.0, 2693.0, 4244.0],
                [1935.0, 2342.0, 2535.0, 3995.0],
                [1384.0, 2644.0, 2935.0, 3753.0],
                [396.5, 2740.5, 2740.5, 4582.5],
                [945.5, 2598.5, 3040.5, 4047.5],
                [968.5, 2168.5, 2519.5, 3628.5],
                [1426.5, 2377.5, 2977.5, 4661.5],
                [124.5, 2026.5, 2759.5, 3577.5],
                [1189.5, 2196.5, 2389.5, 4582.5],
                [696.5, 2496.5, 3198.5, 4591.5],
                [475.5, 2468.5, 3419.5, 4661.5],
                [1614.0, 2214.0, 3165.0, 4716.0],
                [1347.5, 2196.5, 2740.5, 4449.5],
                [470.0, 2565.0, 2856.0, 4716.0],
                [951.0, 2944.0, 2944.0, 3102.0],
                [1335.0, 2693.0, 2886.0, 4595.0],
                [1868.5, 2626.5, 2626.5, 3928.5],
                [724.5, 2275.5, 2626.5, 4019.5],
                [1384.0, 2100.0, 2202.0, 4795.0],
                [1935.0, 2693.0, 3177.0, 4595.0],
            ]),
        }
    }
}
