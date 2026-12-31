use engine::choir::{Choir, Chord};
use engine::harshness::harshness;
use engine::theme::Theme;

fn harsh(choir: &Choir, [a, b, c, d]: Chord, note: f64) -> f64 {
    harshness(&choir.overtones, &[a, b, c, d, note])
}

/// Tries every combination the slow way, straight from the document.
fn least_harsh(choir: &Choir, chord: &Chord, note: f64, reach: i32) -> f64 {
    let choices = 2 * reach + 1;
    let mut best = harsh(choir, *chord, note);
    for combination in 0..choices.pow(4) {
        let moved: Chord = std::array::from_fn(|part| {
            let choice = combination / choices.pow(part as u32) % choices;
            chord[part] + 25.0 * (choice - reach) as f64
        });
        let in_order = moved.windows(2).all(|pair| pair[1] - pair[0] >= 120.0);
        let clear = moved.iter().all(|pitch| (pitch - note).abs() >= 60.0);
        if in_order && clear {
            best = best.min(harsh(choir, moved, note));
        }
    }
    best
}

#[test]
fn the_answer_is_the_least_harsh_chord_within_reach() {
    let choir = Choir::reference();
    let theme = Theme::by_number(0).unwrap();
    // The chords on beats 4, 10 and 21 hold the same pitch twice.
    for beat in 0..45 {
        let chord = theme.chord(beat);
        for note in [chord[1], chord[3] + 30.0, 1300.0 + 60.0 * beat as f64] {
            let answer = choir.answering_chord_within(&chord, note, 3);
            let best = least_harsh(&choir, &chord, note, 3);
            assert!((harsh(&choir, answer, note) - best).abs() < 1e-12);
        }
    }
}

#[test]
fn the_choir_stays_put_when_it_has_nothing_better() {
    let choir = Choir::reference();
    // Two equal pitches break the spacing rules, so even this chord isn't a choice here.
    for chord in [
        [1126.5, 2677.5, 3119.5, 3719.5],
        [1268.5, 2377.5, 2377.5, 4019.5],
    ] {
        assert_eq!(choir.answering_chord_within(&chord, 2500.0, 0), chord);
    }
}

#[test]
fn the_choir_never_answers_with_something_harsher() {
    let choir = Choir::reference();
    let theme = Theme::by_number(0).unwrap();
    for note in (-12_000_i32..=12_000).step_by(400) {
        let chord = theme.chord(note.unsigned_abs() / 400);
        let note = note as f64;
        let answer = choir.answering_chord(&chord, note);
        assert!(harsh(&choir, answer, note) <= harsh(&choir, chord, note) + 1e-12);
    }
}

#[test]
fn the_nearest_singers_echo_loudest() {
    let choir = Choir::reference();
    let voice = Choir::place_of_voice();
    for part in 1..4 {
        let shares = choir.echo_shares(part);
        let mut singers: Vec<(f64, f64)> = Vec::new();
        for (&singer, [near, far]) in choir.parts[part].iter().zip(shares) {
            let closeness = engine::vector::dot(singer, voice);
            singers.extend([(closeness, near), (-closeness, far)]);
        }
        assert_eq!(singers.len(), [6, 8, 12, 48][part]);
        singers.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            singers
                .windows(2)
                .all(|pair| pair[0].1 <= pair[1].1 * (1.0 + 1e-12))
        );
        let squares: f64 = singers.iter().map(|(_, share)| share * share).sum();
        assert!((squares - 1.0).abs() < 1e-12);
    }
}
