use engine::choir::Choir;
use engine::globe::Globe;
use engine::land::Land;
use engine::moments::moments;
use engine::song::{Bend, Note, TICKS_PER_BEAT};
use engine::theme::Theme;
use engine::vector::{Rotation, dot, from_degrees, unit};

fn note() -> Note {
    Note {
        start: 5 * TICKS_PER_BEAT,
        singer: 0,
        length: TICKS_PER_BEAT,
        pitch: 2500,
        loudness: 100,
        latitude: 2000,
        longitude: 7000,
        bends: vec![],
    }
}

fn setting() -> (Globe, Choir, Theme) {
    (
        Globe::new(4),
        Choir::reference(),
        Theme::by_number(0).unwrap(),
    )
}

#[test]
fn the_globe_is_an_evenly_divided_icosahedron() {
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    assert_eq!(globe.places.len(), 10_242);
    assert_eq!(globe.triangles.len(), 20_480);
    let corners = |edges| globe.neighbours.iter().filter(|n| n.len() == edges).count();
    assert_eq!((corners(5), corners(6)), (12, 10_230));
}

#[test]
fn walking_finds_the_nearest_place() {
    let globe = Globe::new(4);
    for i in 0..500 {
        let point = from_degrees(-89.0 + 0.356 * i as f64, 137.5 * i as f64);
        let closeness = |i: usize| dot(globe.places[i], point);
        let best = (0..globe.places.len()).map(closeness).fold(-1.0, f64::max);
        assert_eq!(closeness(globe.nearest(point, i)), best);
    }
}

#[test]
fn the_choir_has_the_right_number_of_singers() {
    let counts = Choir::reference().parts.map(|pairs| 2 * pairs.len());
    assert_eq!(counts, [6, 8, 12, 48]);
}

#[test]
fn turning_carries_one_place_to_another_even_when_they_are_opposite() {
    let from = Choir::place_of_voice();
    let opposite = from.map(|x| -x);
    let almost = unit([opposite[0] + 1e-5, opposite[1], opposite[2]]);
    let pole = [0.0, 0.0, 1.0];
    let cases = [
        (from, [1.0, 0.0, 0.0]),
        (from, from),
        (from, opposite),
        (from, almost),
        (pole, [0.0, 0.0, -1.0]),
    ];
    for (from, to) in cases {
        let turn = Rotation::shortest(from, to);
        assert!(dot(turn.turn(from), to) > 1.0 - 1e-12);
        // Lengths and angles stay as they were, and nothing is mirrored.
        let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], pole].map(|axis| turn.turn(axis));
        assert!((dot(engine::vector::cross(x, y), z) - 1.0).abs() < 1e-12);
        assert!(dot(x, y).abs() < 1e-12 && dot(x, z).abs() < 1e-12);
    }
}

#[test]
fn a_held_note_lands_again_when_the_chord_changes() {
    let theme = Theme::by_number(0).unwrap();
    let held = Note {
        start: 5 * 240 + 100,
        length: 400,
        ..note()
    };
    let parts = moments(&held, &theme);
    let summary: Vec<_> = parts.iter().map(|m| (m.start, m.weight, m.chord)).collect();
    assert_eq!(
        summary,
        [
            (1300, 140, theme.chord(5)),
            (1440, 240, theme.chord(6)),
            (1680, 20, theme.chord(7)),
        ]
    );
}

#[test]
fn a_sliding_note_counts_as_a_new_pitch_every_half_beat() {
    let theme = Theme::by_number(0).unwrap();
    let bends = vec![Bend {
        after: 240,
        pitch: 2740,
    }];
    let slide = Note {
        length: 480,
        bends,
        ..note()
    };
    let parts = moments(&slide, &theme);
    let summary: Vec<_> = parts.iter().map(|m| (m.start, m.weight, m.pitch)).collect();
    // The last two half-beats share a pitch and a chord, so they are one moment.
    assert_eq!(
        summary,
        [
            (1200, 120, 2500.0),
            (1320, 120, 2620.0),
            (1440, 240, 2740.0)
        ]
    );
}

#[test]
fn a_quick_tap_counts_for_half_a_beat_wherever_it_falls() {
    let theme = Theme::by_number(0).unwrap();
    for length in [1, 2, 7, 50, 119, 120] {
        for start in 1200..1450 {
            let tap = Note {
                start,
                length,
                ..note()
            };
            let weights: u32 = moments(&tap, &theme).iter().map(|m| m.weight).sum();
            assert_eq!(weights, 120);
        }
    }
}

#[test]
fn notes_can_join_in_any_order() {
    let (globe, choir, theme) = setting();
    let notes = [
        note(),
        Note {
            start: 1300,
            pitch: 1400,
            latitude: -3000,
            ..note()
        },
        Note {
            start: 2000,
            pitch: 4100,
            longitude: 30000,
            length: 700,
            ..note()
        },
    ];
    let sing = |order: &[usize]| {
        let mut land = Land::new(&globe);
        for &i in order {
            land.add_note(&globe, &choir, &theme, &notes[i]);
        }
        land.add_theme(&globe, &choir, &theme);
        land
    };
    assert_eq!(sing(&[0, 1, 2]), sing(&[2, 0, 1]));
}

#[test]
fn every_note_shapes_the_land_whatever_its_pitch_and_place() {
    let (globe, choir, theme) = setting();
    let mut before = Land::new(&globe);
    before.add_theme(&globe, &choir, &theme);
    // The place exactly opposite the choir's own spot for the voice is about
    // 53.3 degrees south and 116.57 degrees west.
    for (latitude, longitude) in [(9000, 0), (-9000, 0), (0, 0), (-5330, 24343)] {
        for pitch in [-12000, 1300, 4200, 12000] {
            let mut land = before.clone();
            let sung = Note {
                latitude,
                longitude,
                pitch,
                length: 1,
                ..note()
            };
            land.add_note(&globe, &choir, &theme, &sung);
            assert_ne!(land, before);
            assert!(land.heights(0.65).above_sea.iter().all(|h| h.is_finite()));
        }
    }
}

#[test]
fn a_sea_opens_where_you_sing_however_high() {
    let globe = Globe::new(4);
    let theme = Theme::by_number(1).unwrap();
    let place = note().place();
    for choir in 0..3 {
        let choir = Choir::by_number(choir).unwrap();
        for pitch in (0..=9600).step_by(400) {
            let mut land = Land::new(&globe);
            land.add_note(&globe, &choir, &theme, &Note { pitch, ..note() });
            let heights = land.heights(choir.sphere.sea).above_sea;
            let here = heights[globe.nearest(place, 0)];
            let lower = heights.iter().filter(|&&h| h < here).count();
            let share = lower as f64 / heights.len() as f64;
            assert!(share < 0.2, "{pitch}: {share} of the globe is lower");
        }
    }
}

#[test]
fn loudness_does_not_shape_the_land() {
    let (globe, choir, theme) = setting();
    let [quiet, loud] = [1, 127].map(|loudness| {
        let mut land = Land::new(&globe);
        land.add_note(&globe, &choir, &theme, &Note { loudness, ..note() });
        land
    });
    assert_eq!(quiet, loud);
}

#[test]
fn a_very_long_note_gives_the_same_land_as_its_pieces() {
    let (globe, choir, theme) = setting();
    let beats = 100;
    let mut whole = Land::new(&globe);
    let long = Note {
        length: beats * TICKS_PER_BEAT,
        ..note()
    };
    whole.add_note(&globe, &choir, &theme, &long);
    let mut pieces = Land::new(&globe);
    for beat in 0..beats {
        let start = note().start + beat * TICKS_PER_BEAT;
        pieces.add_note(&globe, &choir, &theme, &Note { start, ..note() });
    }
    assert_eq!(whole, pieces);
}

#[test]
fn heights_are_scaled_and_measured_from_the_sea() {
    let (globe, choir, theme) = setting();
    let mut land = Land::new(&globe);
    land.add_theme(&globe, &choir, &theme);
    let heights = land.heights(0.65);
    let count = globe.places.len() as f64;
    let h: Vec<f64> = heights
        .above_sea
        .iter()
        .map(|h| h + heights.sea_level)
        .collect();
    assert!((h.iter().sum::<f64>() / count).abs() < 1e-9);
    assert!((h.iter().map(|h| h * h).sum::<f64>() / count - 1.0).abs() < 1e-9);
    let sea = heights.above_sea.iter().filter(|&&h| h <= 0.0).count() as f64;
    assert!((sea / count - 0.65).abs() < 0.01);
}

#[test]
fn an_empty_land_is_flat() {
    let heights = Land::new(&Globe::new(1)).heights(0.65);
    assert!(heights.above_sea.iter().all(|&h| h == 0.0));
}

#[test]
fn a_theme_goes_on_as_long_as_you_sing() {
    let theme = Theme::by_number(0).unwrap();
    assert_eq!(theme.chord(45), theme.chord(5));
    assert_eq!(theme.chord(4), theme.alone[4]);
}
