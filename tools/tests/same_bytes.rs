//! The same song gives exactly the same land on every device. This test and
//! `web/tests/same-bytes.spec.ts` compare one song with the same stored fingerprints.

use engine::globe::Globe;
use engine::land::{Land, unrounded_check};
use engine::song::Song;
use sha2::{Digest, Sha256};
use tools::reference::stored_song;

const SONG: &[u8] = include_bytes!("../../songs/test-1.song");

fn assert_fingerprint(numbers: &[f64], file: &str, expected: &str) {
    let mut hash = Sha256::new();
    for number in numbers {
        hash.update(number.to_le_bytes());
    }
    let found: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        found,
        expected.trim(),
        "The land changed. If you meant that, store the new fingerprint in songs/{file}."
    );
}

#[test]
fn the_stored_song_is_the_first_test_song() {
    assert_eq!(Song::decode(SONG), Ok(stored_song()));
}

#[test]
fn the_land_has_the_same_bytes_as_everywhere_else() {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let land = Land::of_song(&globe, &stored_song()).unwrap();
    let expected = include_str!("../../songs/test-1.land.sha256");
    assert_fingerprint(&land.heights().above_sea, "test-1.land.sha256", expected);
}

#[test]
fn the_sums_are_the_same_before_rounding_too() {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let sums = unrounded_check(&globe, &stored_song()).unwrap();
    let expected = include_str!("../../songs/test-1.unrounded.sha256");
    assert_fingerprint(&sums, "test-1.unrounded.sha256", expected);
}
