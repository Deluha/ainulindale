//! The same song gives exactly the same land on every device. This test and
//! `web/tests/same-bytes.spec.ts` compare one song with the same stored fingerprint.

use engine::globe::Globe;
use engine::land::Land;
use engine::song::Song;
use sha2::{Digest, Sha256};
use tools::reference::songs;

const SONG: &[u8] = include_bytes!("../../songs/test-1.song");
const LAND: &str = include_str!("../../songs/test-1.land.sha256");

#[test]
fn the_stored_song_is_the_first_test_song() {
    let song = Song::new(0, 0, songs(1)[0].whole_notes()).unwrap();
    assert_eq!(Song::decode(SONG), Ok(song));
}

#[test]
fn the_land_has_the_same_bytes_as_everywhere_else() {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let land = Land::of_song(&globe, &Song::decode(SONG).unwrap()).unwrap();
    let mut hash = Sha256::new();
    for height in land.heights().above_sea {
        hash.update(height.to_le_bytes());
    }
    let found: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        found,
        LAND.trim(),
        "The land changed. If you meant that, store the new fingerprint in songs/test-1.land.sha256."
    );
}
