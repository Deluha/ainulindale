//! The test songs of the reference test in `docs/DESIGN.md`.

use std::f64::consts::PI;

use engine::choir::{Choir, Chord};
use engine::globe::Globe;
use engine::land::{Heights, Land};
use engine::song::{Note, Song, TICKS_PER_BEAT};
use engine::theme::Theme;
use engine::vector::{Vector, unit};
use engine::vibration::Stance;

/// The beats before the lone voice joins.
pub const ALONE: usize = 5;
pub const SUNG: usize = 40;

const STEPS: [f64; 9] = [
    0.0, 249.0, 351.0, 442.0, 600.0, 793.0, 951.0, 1084.0, 1393.0,
];

/// The generator that everyone gets the same songs from.
pub struct Draws(u64);

impl Default for Draws {
    fn default() -> Self {
        Draws(12345)
    }
}

impl Draws {
    /// A number between 0 and 1.
    pub fn draw(&mut self) -> f64 {
        const MODULUS: u64 = 2_147_483_647;
        self.0 = 48271 * self.0 % MODULUS;
        self.0 as f64 / MODULUS as f64
    }

    fn step(&mut self) -> f64 {
        STEPS[(9.0 * self.draw()) as usize]
    }

    fn chord(&mut self) -> Chord {
        let root = self.step() / 2.0;
        let mut chord = [0.0, 1.0, 1.0, 2.0].map(|o| root + 1551.0 * o + self.step());
        chord.sort_by(f64::total_cmp);
        chord
    }
}

/// One lone note that fills a beat.
#[derive(Clone, Copy, Debug)]
pub struct Lone {
    pub pitch: f64,
    pub place: Vector,
}

pub struct TestSong {
    /// One chord for every beat, the opening included.
    pub chords: Vec<Chord>,
    pub notes: Vec<Lone>,
}

/// The first songs of the stream.
pub fn songs(count: usize) -> Vec<TestSong> {
    let mut draws = Draws::default();
    (0..count).map(|_| song(&mut draws)).collect()
}

/// The song in `songs/`, whose land must have the same bytes on every device.
pub fn stored_song() -> Song {
    Song::new(0, 0, songs(1)[0].whole_notes()).expect("the notes are valid")
}

fn song(draws: &mut Draws) -> TestSong {
    let mut chords: Vec<Chord> = (0..ALONE).map(|_| draws.chord()).collect();
    let mut notes: Vec<Lone> = Vec::new();
    for _ in 0..SUNG {
        chords.push(draws.chord());
        let [u, a, b, c] = std::array::from_fn(|_| draws.draw());
        let place = match notes.last() {
            None => {
                let z = 2.0 * a - 1.0;
                let across = (1.0 - z * z).sqrt();
                let longitude = 2.0 * PI * b;
                [across * longitude.cos(), across * longitude.sin(), z]
            }
            Some(last) => {
                let [x, y, z] = last.place;
                unit([
                    x + 2.6 * (a - 0.5),
                    y + 2.6 * (b - 0.5),
                    z + 2.6 * (c - 0.5),
                ])
            }
        };
        notes.push(Lone {
            pitch: 1300.0 + 2900.0 * u,
            place,
        });
    }
    TestSong { chords, notes }
}

impl TestSong {
    /// The theme this song is sung over.
    pub fn theme(&self) -> Theme {
        Theme {
            alone: self.chords[..ALONE].to_vec(),
            accompanying: self.chords[ALONE..].to_vec(),
        }
    }

    /// The notes as a song file would keep them, in whole numbers.
    pub fn whole_notes(&self) -> Vec<Note> {
        let whole = |(beat, lone): (usize, &Lone)| {
            let [x, y, z] = lone.place;
            let hundredths = |radians: f64| (radians.to_degrees() * 100.0).round() as i32;
            Note {
                start: (ALONE + beat) as u32 * TICKS_PER_BEAT,
                singer: 0,
                length: TICKS_PER_BEAT,
                pitch: lone.pitch.round() as i32,
                loudness: 100,
                latitude: hundredths(z.asin()),
                longitude: hundredths(y.atan2(x)).rem_euclid(36000) as u32,
                bends: Vec::new(),
            }
        };
        self.notes.iter().enumerate().map(whole).collect()
    }

    /// The land when the choir sings every chord alone.
    pub fn choir_alone(&self, globe: &Globe, choir: &Choir) -> Heights {
        let mut land = Land::new(globe);
        let theme = Theme {
            alone: self.chords.clone(),
            accompanying: Vec::new(),
        };
        land.add_theme(globe, choir, &theme);
        land.heights()
    }

    /// The land when the choir never answers, without rounding the notes.
    pub fn unanswered(&self, globe: &Globe, choir: &Choir) -> Heights {
        let mut land = Land::new(globe);
        land.add_theme(globe, choir, &self.theme());
        for (lone, chord) in self.notes.iter().zip(&self.chords[ALONE..]) {
            let stance = Stance::facing(globe, choir, lone.place);
            let landed = stance.stillness(chord, Some(lone.pitch));
            land.add(&landed, 2 * TICKS_PER_BEAT);
        }
        land.heights()
    }

    /// The land of the song as a file would keep it.
    pub fn from_whole_notes(&self, globe: &Globe, choir: &Choir) -> Heights {
        let mut land = Land::new(globe);
        let theme = self.theme();
        land.add_theme(globe, choir, &theme);
        for note in self.whole_notes() {
            land.add_note(globe, choir, &theme, &note);
        }
        land.heights()
    }

    pub fn places(&self) -> Vec<Vector> {
        self.notes.iter().map(|lone| lone.place).collect()
    }
}
