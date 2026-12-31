//! The choirs of the listening test meet the targets in `docs/DESIGN.md`. The first one is
//! the choir of the reference test, so `reference.rs` checks it.

use engine::choir::Choir;
use engine::globe::Globe;
use engine::land::Heights;
use engine::song::Song;
use engine::theme::Theme;
use tools::measures::Measures;
use tools::recording::{CHOIRS, lone_voice};
use tools::reference::{Over, try_choir};

#[test]
fn the_other_choirs_meet_every_target() {
    for (name, choir, theme) in &CHOIRS[1..] {
        let choir = Choir::by_number(*choir).unwrap();
        let theme = Theme::by_number(*theme).unwrap();
        let found = try_choir(&choir, &theme, Over::RandomChords, 48);
        assert_eq!(found.targets(), [true; 6], "{name}: {found:?}");
    }
}

/// The same notes give each choir a world of its own: glass has islands, voices have
/// continents, and bells lie in between.
#[test]
fn every_choir_makes_its_own_kind_of_world() {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let worlds = CHOIRS.map(|(_, choir, theme)| {
        let song = Song::new(theme, choir, lone_voice()).unwrap();
        Heights::of_song(&globe, &song).unwrap()
    });
    let [bells, glass, voices] = worlds.each_ref().map(|heights| {
        let coast = Measures::of(&globe, heights, &[]).coast;
        let land = heights.above_sea.iter().filter(|&&h| h > 0.0).count();
        (coast, land as f64 / globe.places.len() as f64)
    });
    for ((ragged, less_land), (smooth, more_land)) in [(glass, bells), (bells, voices)] {
        assert!(ragged > 1.2 * smooth, "coasts of {ragged} and {smooth}");
        assert!(
            less_land + 0.08 < more_land,
            "land of {less_land} and {more_land}"
        );
    }
}
