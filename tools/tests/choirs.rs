//! The choirs of the listening test meet the targets in `docs/DESIGN.md`. The first one is
//! the choir of the reference test, so `reference.rs` checks it.

use tools::recording::CHOIRS;
use tools::reference::{Over, try_choir};

#[test]
fn the_other_choirs_meet_every_target() {
    for choir in &CHOIRS[1..] {
        let found = try_choir(*choir, Over::RandomChords, 48);
        assert_eq!(found.targets(), [true; 6], "{}: {found:?}", choir.0);
    }
}
