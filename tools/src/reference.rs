//! The test songs of the reference test in `docs/DESIGN.md`.

use std::f64::consts::PI;

use engine::choir::{Choir, Chord};
use engine::globe::Globe;
use engine::harshness::harshness;
use engine::land::{Heights, Land};
use engine::song::{Note, Song, TICKS_PER_BEAT};
use engine::theme::Theme;
use engine::vector::{Vector, unit};
use engine::vibration::Stance;

use crate::in_parallel;
use crate::measures::{Measures, quantile};

/// The beats before the lone voice joins.
pub const ALONE: usize = 5;
pub const SUNG: usize = 40;

/// What the random chords of the test songs are made of, in cents.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub steps: [f64; 9],
    /// From one group of notes to the next.
    pub octave: f64,
}

/// For voices with the overtones of a sphere.
pub const SPHERE: Scale = Scale {
    steps: [
        0.0, 249.0, 351.0, 442.0, 600.0, 793.0, 951.0, 1084.0, 1393.0,
    ],
    octave: 1551.0,
};

/// For ordinary voices.
pub const ORDINARY: Scale = Scale {
    steps: [0.0, 204.0, 316.0, 386.0, 498.0, 702.0, 814.0, 884.0, 1018.0],
    octave: 1200.0,
};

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

    fn step(&mut self, scale: &Scale) -> f64 {
        scale.steps[(9.0 * self.draw()) as usize]
    }

    fn chord(&mut self, scale: &Scale) -> Chord {
        let root = self.step(scale) / 2.0;
        let mut chord = [0.0, 1.0, 1.0, 2.0].map(|o| root + scale.octave * o + self.step(scale));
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

/// Which notes the lone voice sings. All of them share their chords and places, except that
/// `OneSpot` stays close to its first place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sings {
    Random,
    Low,
    High,
    OneSpot,
}

/// The first songs of the stream, with random notes.
pub fn songs(count: usize) -> Vec<TestSong> {
    songs_with(count, Sings::Random)
}

pub fn songs_with(count: usize, sings: Sings) -> Vec<TestSong> {
    songs_in(&SPHERE, count, sings)
}

/// The same songs in another scale. Only the chords differ.
pub fn songs_in(scale: &Scale, count: usize, sings: Sings) -> Vec<TestSong> {
    let mut draws = Draws::default();
    (0..count).map(|_| song(&mut draws, scale, sings)).collect()
}

/// The song in `songs/`, whose land must have the same bytes on every device.
pub fn stored_song() -> Song {
    Song::new(0, 0, songs(1)[0].whole_notes()).expect("the notes are valid")
}

fn song(draws: &mut Draws, scale: &Scale, sings: Sings) -> TestSong {
    let mut chords: Vec<Chord> = (0..ALONE).map(|_| draws.chord(scale)).collect();
    let mut notes: Vec<Lone> = Vec::new();
    for _ in 0..SUNG {
        chords.push(draws.chord(scale));
        let [u, a, b, c] = std::array::from_fn(|_| draws.draw());
        let place = match notes.last() {
            None => {
                let z = 2.0 * a - 1.0;
                let across = (1.0 - z * z).sqrt();
                let longitude = 2.0 * PI * b;
                [across * longitude.cos(), across * longitude.sin(), z]
            }
            Some(last) => {
                let (from, step) = match sings {
                    Sings::OneSpot => (&notes[0], 0.35),
                    _ => (last, 2.6),
                };
                let [x, y, z] = from.place;
                unit([
                    x + step * (a - 0.5),
                    y + step * (b - 0.5),
                    z + step * (c - 0.5),
                ])
            }
        };
        notes.push(Lone {
            pitch: match sings {
                Sings::Random | Sings::OneSpot => 1300.0 + 2900.0 * u,
                Sings::Low => 1300.0 + 1000.0 * u,
                Sings::High => 3200.0 + 1000.0 * u,
            },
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

    /// Every lone note, with the chord it meets.
    pub fn sung(&self) -> impl Iterator<Item = (&Lone, &Chord)> {
        self.notes.iter().zip(&self.chords[ALONE..])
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

/// Whether the choir answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Unanswered,
    Answered,
}

/// The lands of songs that are sung over the same chords and from the same places, without
/// rounding their notes. One stance serves all of them, which saves much of the work.
pub fn lands<const N: usize>(
    globe: &Globe,
    choir: &Choir,
    songs: [(&TestSong, Reply); N],
) -> [Heights; N] {
    let mut theme = Land::new(globe);
    theme.add_theme(globe, choir, &songs[0].0.theme());
    let mut lands = songs.map(|_| theme.clone());
    for (beat, (first, chord)) in songs[0].0.sung().enumerate() {
        let stance = Stance::facing(globe, choir, first.place);
        for (land, (song, reply)) in lands.iter_mut().zip(songs) {
            let lone = song.notes[beat];
            assert_eq!(
                (lone.place, song.chords[ALONE + beat]),
                (first.place, *chord)
            );
            let landed = stance.stillness(&choir.landing(chord, lone.pitch));
            land.add(&landed, TICKS_PER_BEAT);
            match reply {
                Reply::Unanswered => land.add(&landed, TICKS_PER_BEAT),
                Reply::Answered => {
                    let answered = stance.stillness(&choir.answer(chord, lone.pitch));
                    land.add(&answered, TICKS_PER_BEAT);
                }
            }
        }
    }
    lands.map(|land| land.heights())
}

/// How far the choir can take the wrongness out of a note: 0 if it stays as harsh as it
/// landed, and 1 if it becomes as smooth as the best note there was to sing. Each number
/// in `reaches` is how far the parts may move, in quarter semitones.
#[derive(Clone, Copy, Debug)]
pub struct Removed<const N: usize> {
    /// Missing if the note was hardly wrong to begin with.
    pub random: Option<[f64; N]>,
    /// The same for the harshest note anyone could have sung against that chord.
    pub harshest: Option<[f64; N]>,
}

pub fn wrongness_removed<const N: usize>(
    choir: &Choir,
    chord: &Chord,
    note: f64,
    reaches: [usize; N],
) -> Removed<N> {
    let harsh = |[a, b, c, d]: Chord, note| harshness(&choir.overtones, &[a, b, c, d, note]);
    let pitches = || (1300..=4200).step_by(20).map(f64::from);
    let all: Vec<(f64, f64)> = pitches().map(|note| (harsh(*chord, note), note)).collect();
    let first = all[0];
    let best = all
        .iter()
        .fold(first, |a, &b| if b.0 < a.0 { b } else { a });
    let worst = all
        .iter()
        .fold(first, |a, &b| if b.0 > a.0 { b } else { a });
    let removed = |note| {
        let landed = harsh(*chord, note);
        (landed > 1.05 * best.0).then(|| {
            reaches.map(|reach| {
                let answered = harsh(choir.answering_chord_within(chord, note, reach), note);
                (landed - answered) / (landed - best.0)
            })
        })
    };
    Removed {
        random: removed(note),
        harshest: removed(worst.1),
    }
}

/// The wrongness removed from every note of the first songs, for random notes and for the
/// harshest ones. There is one list for each reach.
pub fn wrongness<const N: usize>(count: usize, reaches: [usize; N]) -> [[Vec<f64>; N]; 2] {
    wrongness_in(&Choir::reference(), &songs(count), reaches)
}

/// The same for any choir and songs.
pub fn wrongness_in<const N: usize>(
    choir: &Choir,
    songs: &[TestSong],
    reaches: [usize; N],
) -> [[Vec<f64>; N]; 2] {
    let notes: Vec<(&Lone, &Chord)> = songs.iter().flat_map(TestSong::sung).collect();
    let removed = in_parallel(&notes, |(lone, chord)| {
        wrongness_removed(choir, chord, lone.pitch, reaches)
    });
    let list = |of: fn(&Removed<N>) -> Option<[f64; N]>| {
        std::array::from_fn(|i| removed.iter().filter_map(of).map(|r| r[i]).collect())
    };
    [list(|r| r.random), list(|r| r.harshest)]
}

/// The rows of the results table, in its order. The last one isn't in the table: it is the
/// third with the notes in whole numbers, sung the way the engine sings any song.
pub const ROWS: [&str; 7] = [
    "choir alone",
    "random, unanswered",
    "random, answered",
    "low, answered",
    "high, answered",
    "one spot, answered",
    "answered, whole numbers",
];

/// Every song's measures for each of [`ROWS`].
pub fn results(count: usize) -> Vec<[Measures; 7]> {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let choir = Choir::reference();
    let random = songs_with(count, Sings::Random);
    let low = songs_with(count, Sings::Low);
    let high = songs_with(count, Sings::High);
    let one_spot = songs_with(count, Sings::OneSpot);
    let numbers: Vec<usize> = (0..count).collect();
    in_parallel(&numbers, |&i| {
        let song = &random[i];
        let places = song.places();
        let [unanswered, answered, low, high] = lands(
            &globe,
            &choir,
            [
                (song, Reply::Unanswered),
                (song, Reply::Answered),
                (&low[i], Reply::Answered),
                (&high[i], Reply::Answered),
            ],
        );
        let [one] = lands(&globe, &choir, [(&one_spot[i], Reply::Answered)]);
        [
            Measures::of(&globe, &song.choir_alone(&globe, &choir), &[]),
            Measures::of(&globe, &unanswered, &places),
            Measures::of(&globe, &answered, &places),
            Measures::of(&globe, &low, &places),
            Measures::of(&globe, &high, &places),
            Measures::of(&globe, &one, &one_spot[i].places()),
            Measures::of(&globe, &song.from_whole_notes(&globe, &choir), &places),
        ]
    })
}

/// The chords under the notes of the test songs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// Random ones, from the scale that suits the choir. The document's targets use these.
    RandomChords,
    /// The theme written for the choir.
    ItsTheme,
}

/// How a choir does on the document's targets.
#[derive(Clone, Debug)]
pub struct Findings {
    pub songs: usize,
    /// Median symmetry of the choir alone, and of answered songs.
    pub symmetry: [f64; 2],
    /// Songs with a larger river system than the choir's alone, and how much larger it is in
    /// the median song.
    pub larger_rivers: usize,
    pub river_ratio: f64,
    /// Songs in which the ground where you sing is below average.
    pub low_ground: usize,
    /// Songs with less coast when the notes are low than when they are high.
    pub smoother_when_low: usize,
    /// Median and worst tenth of the wrongness removed, for random and for harshest notes.
    pub removed: [[f64; 2]; 2],
}

impl Findings {
    /// `rows` has each song's measures for the choir alone, then for random, low and high
    /// notes, all answered.
    pub fn new(rows: &[[Measures; 4]], removed: [Vec<f64>; 2]) -> Findings {
        let median =
            |value: fn(&[Measures; 4]) -> f64| quantile(rows.iter().map(value).collect(), 0.5);
        let songs = |holds: fn(&[Measures; 4]) -> bool| rows.iter().filter(|r| holds(r)).count();
        Findings {
            songs: rows.len(),
            symmetry: [median(|r| r[0].symmetry), median(|r| r[1].symmetry)],
            larger_rivers: songs(|r| r[1].largest_river > r[0].largest_river),
            river_ratio: median(|r| r[1].largest_river / r[0].largest_river),
            low_ground: songs(|r| r[1].ground_where_you_sing.is_some_and(|g| g < 0.0)),
            smoother_when_low: songs(|r| r[2].coast < r[3].coast),
            removed: removed.map(|r| [0.5, 0.1].map(|share| quantile(r.clone(), share))),
        }
    }

    /// Whether each of the document's six targets is met. It counts in 48 songs.
    pub fn targets(&self) -> [bool; 6] {
        let at_least = |found: usize, of_48: usize| found * 48 >= of_48 * self.songs;
        let [random, harshest] = self.removed;
        [
            self.symmetry[0] >= 0.98,
            self.symmetry[1] <= 0.6,
            at_least(self.larger_rivers, 45) && self.river_ratio >= 3.0,
            at_least(self.low_ground, 45),
            at_least(self.smoother_when_low, 40),
            random[0] >= 0.75 && harshest[0] >= 0.75 && harshest[1] >= 0.4,
        ]
    }
}

/// Tries one of [`crate::recording::CHOIRS`] on the first songs.
pub fn try_choir((_, choir, theme): (&str, u32, u32), over: Over, count: usize) -> Findings {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let choir = Choir::by_number(choir).expect("the choir exists");
    let theme = Theme::by_number(theme).expect("the theme exists");
    // Ordinary voices are the ones whose overtones are whole numbers.
    let ordinary = choir.overtones[1].ratio == 2.0;
    let scale = if ordinary { &ORDINARY } else { &SPHERE };
    let songs = [Sings::Random, Sings::Low, Sings::High].map(|sings| {
        let mut songs = songs_in(scale, count, sings);
        if over == Over::ItsTheme {
            for song in &mut songs {
                song.chords = (0..song.chords.len() as u32)
                    .map(|b| theme.chord(b))
                    .collect();
            }
        }
        songs
    });
    let numbers: Vec<usize> = (0..count).collect();
    let rows = in_parallel(&numbers, |&i| {
        let [random, low, high] = [0, 1, 2].map(|kind: usize| &songs[kind][i]);
        let sung = lands(
            &globe,
            &choir,
            [random, low, high].map(|song| (song, Reply::Answered)),
        );
        let places = random.places();
        let [random_land, low, high] = sung.map(|land| Measures::of(&globe, &land, &places));
        let alone = Measures::of(&globe, &random.choir_alone(&globe, &choir), &[]);
        [alone, random_land, low, high]
    });
    let [[random], [harshest]] = wrongness_in(&choir, &songs[0], [16]);
    Findings::new(&rows, [random, harshest])
}
