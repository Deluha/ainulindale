use engine::answer::{Singers, Voice};
use engine::choir::{Choir, Chord};
use engine::conductor::Line;
use engine::harshness::harshness;
use engine::performance::{Performance, Score};
use engine::song::{Bend, Note};
use engine::sound::{BLOCK, Sound};
use engine::theme::Theme;

const RATE: f64 = 48_000.0;
/// The choirs, each with a theme written for its voices.
const PAIRS: [(u32, u32); 3] = [(0, 1), (1, 1), (2, 2)];

fn lone(pitch: f64) -> (Line, Voice) {
    let voice = Voice {
        singers: Singers::Lone,
        pitch,
        loudness: 2.0,
    };
    (Line::Lone(0), voice)
}

fn note(start: u32, length: u32, pitch: i32) -> Note {
    Note {
        start,
        singer: 0,
        length,
        pitch,
        loudness: 100,
        latitude: 1000,
        longitude: 2000,
        bends: vec![],
    }
}

/// Both ears added up.
fn hear(sound: &mut Sound, blocks: usize) -> Vec<f64> {
    (0..blocks)
        .flat_map(|_| {
            let [left, right] = sound.block();
            left.into_iter().zip(right).map(|(l, r)| (l + r) as f64)
        })
        .collect()
}

/// Left and right of a whole performance.
fn perform((choir, theme): (u32, u32), notes: &[Note]) -> Vec<[f32; 2]> {
    let score = Score::new(
        Choir::by_number(choir).unwrap(),
        Theme::by_number(theme).unwrap(),
        notes,
        5,
    );
    let mut performance = Performance::new(score, RATE);
    std::iter::from_fn(|| performance.block())
        .flat_map(|[left, right]| std::iter::zip(left, right).map(|(l, r)| [l, r]))
        .collect()
}

/// How strong a sound is at one frequency.
fn strength(sound: &[f64], hertz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, sample) in sound.iter().enumerate() {
        let way = i as f64 / sound.len() as f64;
        let window = (std::f64::consts::PI * way).sin().powi(2);
        let angle = std::f64::consts::TAU * hertz * i as f64 / RATE;
        re += window * sample * angle.cos();
        im += window * sample * angle.sin();
    }
    re.hypot(im)
}

#[test]
fn the_lone_voice_is_heard_at_exactly_the_pitch_it_sings() {
    for choir in 0..3 {
        for pitch in [1300.0, 2017.0, 2833.0, 4200.0] {
            let mut sound = Sound::new(&Choir::by_number(choir).unwrap(), RATE);
            sound.sing(&[lone(pitch)]);
            hear(&mut sound, 100);
            let heard = hear(&mut sound, 750);
            let at = |cents: f64| strength(&heard, 55.0 * ((pitch + cents) / 1200.0).exp2());
            let best = (-20..=20)
                .map(f64::from)
                .max_by(|&a, &b| at(a).total_cmp(&at(b)))
                .unwrap();
            assert!(best.abs() <= 2.0, "{pitch} was heard {best} cents away");
        }
    }
}

/// It is the one voice that has nothing added, so it mustn't throb. The room moves a little.
#[test]
fn a_held_lone_note_stays_level() {
    for choir in 0..3 {
        for pitch in [1300.0, 2800.0, 3600.0] {
            let mut sound = Sound::new(&Choir::by_number(choir).unwrap(), RATE);
            sound.sing(&[lone(pitch)]);
            hear(&mut sound, 400);
            let heard = hear(&mut sound, 1500);
            let levels: Vec<f64> = heard
                .as_chunks::<2400>()
                .0
                .iter()
                .map(|c| 10.0 * c.iter().map(|s| s * s).sum::<f64>().log10())
                .collect();
            let highest = levels.iter().copied().fold(f64::MIN, f64::max);
            let lowest = levels.iter().copied().fold(f64::MAX, f64::min);
            let swing = highest - lowest;
            assert!(swing < 4.5, "choir {choir}, {pitch}: {swing} dB");
        }
    }
}

#[test]
fn even_the_shortest_tap_is_heard() {
    let mut sound = Sound::new(&Choir::reference(), RATE);
    sound.sing(&[lone(3000.0)]);
    let mut heard = hear(&mut sound, 1);
    sound.sing(&[]);
    heard.extend(hear(&mut sound, 100));
    let loud = heard.iter().filter(|s| s.abs() > 0.05).count();
    assert!(loud as f64 > 0.05 * RATE, "only {loud} samples were loud");
}

#[test]
fn a_song_is_never_too_loud_and_ends_in_silence() {
    let extremes = [-12_000, -3000, 0, 1300, 4200, 9000, 12_000];
    let crowd: Vec<Note> = (0..14)
        .map(|i| Note {
            loudness: 127,
            ..note(1200 + i, 300 + 13 * i, extremes[i as usize % 7])
        })
        .collect();
    for pair in PAIRS {
        for notes in [&crowd[..], &[]] {
            let heard: Vec<f32> = perform(pair, notes)
                .into_iter()
                .map(|ears| ears.into_iter().map(f32::abs).fold(0.0, f32::max))
                .collect();
            assert!(heard.iter().all(|&s| s.is_finite() && s <= 1.0));
            assert!(heard.iter().any(|&s| s > 0.1));
            assert!(heard[heard.len() - BLOCK..].iter().all(|&s| s < 1e-4));
        }
    }
}

/// A click is a sudden bend in the wave, far sharper than what the highest voices do.
#[test]
fn nothing_clicks() {
    let mut taps: Vec<Note> = (0..12)
        .map(|i| note(300 + 97 * i, 1 + 20 * (i % 3), 2000 + 170 * i as i32))
        .collect();
    taps.push(Note {
        bends: vec![Bend {
            after: 60,
            pitch: 4200,
        }],
        ..note(1500, 240, 1300)
    });
    for pair in PAIRS {
        let sharpest = perform(pair, &taps)
            .windows(3)
            .flat_map(|w| [0, 1].map(|ear| (w[0][ear] - 2.0 * w[1][ear] + w[2][ear]).abs()))
            .fold(0.0, f32::max);
        assert!(sharpest < 0.02, "choir {}: {sharpest}", pair.0);
    }
}

#[test]
fn a_song_always_sounds_the_same() {
    let notes = [note(1300, 400, 2900)];
    assert_eq!(perform((0, 1), &notes), perform((0, 1), &notes));
}

#[test]
fn the_themes_suit_the_voices_they_are_written_for() {
    for (choir, theme) in PAIRS {
        let choir = Choir::by_number(choir).unwrap();
        let theme = Theme::by_number(theme).unwrap();
        assert_eq!((theme.alone.len(), theme.accompanying.len()), (5, 40));
        let harsh = |chord: Chord| harshness(&choir.overtones, &chord);
        let all: Vec<Chord> = (0..theme.beats()).map(|beat| theme.chord(beat)).collect();
        // The same chords with every part a little off, in all directions.
        let detuned = |chord: Chord, by: f64| [chord[0], chord[1] + by, chord[2] - by, chord[3]];
        let total = |by: f64| all.iter().map(|&c| harsh(detuned(c, by))).sum::<f64>();
        for by in [-60.0, 60.0] {
            assert!(total(0.0) < total(by));
        }
        for chord in all {
            assert!((300.0..=1900.0).contains(&chord[0]) && chord[3] < 4500.0);
            assert!(chord.windows(2).all(|pair| pair[1] - pair[0] >= 120.0));
        }
    }
}

#[test]
fn a_song_without_notes_is_the_opening_and_the_close() {
    let seconds = perform((1, 1), &[]).len() as f64 / RATE;
    // Ten seconds of theme, six of the last chord, and then the room.
    assert!((18.0..23.0).contains(&seconds), "{seconds}");
}
