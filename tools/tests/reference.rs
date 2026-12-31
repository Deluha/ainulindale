//! The reference test of `docs/DESIGN.md`.

use engine::choir::Choir;
use engine::harshness::harshness;
use tools::measures::{Measures, medians, quantile};
use tools::reference::{ROWS, Sings, results, songs, songs_with, wrongness};

/// In the order of [`Measures::NAMES`].
type Row = [Option<f64>; 6];

const fn row([a, b, c, d, e, f]: [f64; 6]) -> Row {
    [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)]
}

const fn row_without_voice([a, b, c, d, e]: [f64; 5]) -> Row {
    [Some(a), Some(b), Some(c), Some(d), Some(e), None]
}

/// The document's table, in the order of [`ROWS`]. The song in whole numbers has no row of
/// its own there. It should come close to the exact one.
const TABLE: [Row; 7] = [
    row_without_voice([0.995, 0.797, 1.333, 0.022, 0.862]),
    row([0.311, 3.137, 3.267, 0.476, 0.692, -0.459]),
    row([0.271, 4.208, 3.133, 0.585, 0.633, -0.486]),
    row([0.213, 5.403, 2.979, 0.511, 0.510, -0.383]),
    row([0.319, 4.008, 3.206, 0.748, 0.691, -0.545]),
    row([-0.076, 3.486, 1.546, 0.631, 0.496, -3.303]),
    row([0.271, 4.208, 3.133, 0.585, 0.633, -0.486]),
];

/// The first three rows for song 1 alone.
const FIRST_SONG: [Row; 3] = [
    row_without_voice([0.995, 0.747, 1.335, 0.022, 0.897]),
    row([0.280, 2.639, 2.432, 0.565, 0.664, -0.524]),
    row([0.240, 2.838, 2.584, 0.882, 0.598, -0.602]),
];

/// Checks that a row is within `share` of the document's. The document rounds to three
/// decimals, so that much is allowed on top.
fn assert_close(name: &str, found: Row, expected: Row, share: f64) {
    for ((measure, found), expected) in Measures::NAMES.iter().zip(found).zip(expected) {
        let (Some(found), Some(expected)) = (found, expected) else {
            assert_eq!(found, expected, "{name}: {measure}");
            continue;
        };
        let allowed = share * expected.abs() + 0.000_501;
        assert!(
            (found - expected).abs() <= allowed,
            "{name}: {measure} is {found:.4}, and should be within {allowed:.4} of {expected}"
        );
    }
}

#[test]
fn the_first_song_begins_as_documented() {
    let song = &songs(1)[0];
    assert_eq!(song.chords[0], [1126.5, 2677.5, 3119.5, 3719.5]);
    assert_eq!(song.chords[5], [566.5, 2759.5, 3068.5, 4177.5]);
    let first = song.notes[0];
    assert!((first.pitch - 3988.87).abs() < 0.005);
    for (found, expected) in first.place.into_iter().zip([0.6571, -0.4879, 0.5746]) {
        assert!((found - expected).abs() < 0.00005);
    }
}

#[test]
fn the_first_note_is_answered_as_documented() {
    let song = &songs(1)[0];
    let choir = Choir::reference();
    let (note, chord) = (song.notes[0].pitch, song.chords[5]);
    let answer = choir.answering_chord(&chord, note);
    assert_eq!(answer, [441.5, 2434.5, 3393.5, 4577.5]);
    let harsh = |[a, b, c, d]: [f64; 4]| harshness(&choir.overtones, &[a, b, c, d, note]);
    assert!((harsh(chord) - 1.5656).abs() < 0.00005);
    assert!((harsh(answer) - 0.8788).abs() < 0.00005);
}

#[test]
fn versions_of_a_song_share_their_chords_and_places() {
    let [random, low, high, one_spot] =
        [Sings::Random, Sings::Low, Sings::High, Sings::OneSpot].map(|sings| songs_with(3, sings));
    for i in 0..3 {
        for song in [&low[i], &high[i], &one_spot[i]] {
            assert_eq!(song.chords, random[i].chords);
        }
        assert_eq!(low[i].places(), random[i].places());
        assert_eq!(high[i].places(), random[i].places());
        assert_eq!(one_spot[i].places()[0], random[i].places()[0]);
    }
}

#[test]
fn songs_1_to_48_match_the_table_and_meet_the_targets() {
    let results = results(48);
    for (i, expected) in FIRST_SONG.into_iter().enumerate() {
        // The choir's coast can vary, because a few places lie exactly at sea level.
        let share = if i == 0 { 0.004 } else { 0.0 };
        let name = format!("song 1, {}", ROWS[i]);
        assert_close(&name, results[0][i].values(), expected, share);
    }
    for (i, expected) in TABLE.into_iter().enumerate() {
        let version: Vec<Measures> = results.iter().map(|r| r[i]).collect();
        assert_close(ROWS[i], medians(&version), expected, 0.03);
    }

    // The document's targets 1 to 5.
    let median =
        |value: fn(&[Measures; 7]) -> f64| quantile(results.iter().map(value).collect(), 0.5);
    let songs = |holds: fn(&[Measures; 7]) -> bool| results.iter().filter(|r| holds(r)).count();
    assert!(median(|r| r[0].symmetry) >= 0.98);
    assert!(median(|r| r[2].symmetry) <= 0.6);
    assert!(songs(|r| r[2].largest_river > r[0].largest_river) >= 45);
    assert!(median(|r| r[2].largest_river / r[0].largest_river) >= 3.0);
    assert!(songs(|r| r[2].ground_where_you_sing.unwrap() < 0.0) >= 45);
    assert!(songs(|r| r[3].coast < r[4].coast) >= 40);
}

/// Median and worst tenth, for each reach. The last pair of each kind also meets the
/// document's target 6.
#[test]
fn the_answer_removes_as_much_wrongness_as_documented() {
    let expected = [
        [[0.60, 0.02], [0.80, 0.32], [0.97, 0.52]],
        [[0.51, 0.20], [0.68, 0.44], [0.81, 0.54]],
    ];
    for (found, expected) in wrongness(48, [8, 12, 16]).into_iter().zip(expected) {
        for (values, [median, worst_tenth]) in found.into_iter().zip(expected) {
            // The document rounds to whole percents.
            assert!((quantile(values.clone(), 0.5) - median).abs() < 0.0051);
            assert!((quantile(values, 0.1) - worst_tenth).abs() < 0.0051);
        }
    }
}
