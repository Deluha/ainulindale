//! The reference test of `docs/DESIGN.md`.

use engine::choir::Choir;
use engine::globe::Globe;
use tools::measures::{Measures, medians};
use tools::reference::songs;

/// In the order of [`Measures::NAMES`].
type Row = [Option<f64>; 6];

const CHOIR_ALONE: Row = [
    Some(0.995),
    Some(0.797),
    Some(1.333),
    Some(0.022),
    Some(0.862),
    None,
];
const UNANSWERED: Row = [
    Some(0.311),
    Some(3.137),
    Some(3.267),
    Some(0.476),
    Some(0.692),
    Some(-0.459),
];

const FIRST_CHOIR_ALONE: Row = [
    Some(0.995),
    Some(0.747),
    Some(1.335),
    Some(0.022),
    Some(0.897),
    None,
];
const FIRST_UNANSWERED: Row = [
    Some(0.280),
    Some(2.639),
    Some(2.432),
    Some(0.565),
    Some(0.664),
    Some(-0.524),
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
fn songs_1_to_48_match_the_table() {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let choir = Choir::reference();
    let songs = songs(48);
    let results = tools::in_parallel(&songs, |song| {
        let places = song.places();
        [
            Measures::of(&globe, &song.choir_alone(&globe, &choir), &[]),
            Measures::of(&globe, &song.unanswered(&globe, &choir), &places),
            Measures::of(&globe, &song.from_whole_notes(&globe, &choir), &places),
        ]
    });
    let version = |i: usize| -> Row {
        let all: Vec<Measures> = results.iter().map(|r| r[i]).collect();
        medians(&all)
    };

    assert_close(
        "song 1, alone",
        results[0][0].values(),
        FIRST_CHOIR_ALONE,
        0.004,
    );
    assert_close(
        "song 1, unanswered",
        results[0][1].values(),
        FIRST_UNANSWERED,
        0.0,
    );
    assert_close("choir alone", version(0), CHOIR_ALONE, 0.03);
    assert_close("unanswered", version(1), UNANSWERED, 0.03);
    assert_close("unanswered, in whole numbers", version(2), UNANSWERED, 0.03);
}
