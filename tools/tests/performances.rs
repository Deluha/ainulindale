//! Promises 1 and 2 of `docs/DESIGN.md`: a sung note is never blocked, corrected or
//! removed, and the choir always answers.

use engine::answer::{ECHO_LOUDNESS, LOWER_ECHO_LOUDNESS, Singers, VOICE_LOUDNESS, Voice};
use engine::choir::{Choir, Chord};
use engine::conductor::Line;
use engine::globe::Globe;
use engine::land::Land;
use engine::moments::{Moment, moments};
use engine::performance::Score;
use engine::song::{Bend, HALF_BEAT, MAX_CENTS, MAX_LOUDNESS, Note, Song, TICKS_PER_BEAT};
use engine::theme::Theme;
use engine::vibration::Stance;
use tools::reference::Draws;

const PERFORMANCES: usize = 10_000;

/// Someone singing whatever they like, often badly. Now and then they go as low, as high
/// or as close to a pole as a song allows.
fn performance(draws: &mut Draws) -> Vec<Note> {
    let mut between = |low: i32, high: i32| low + (draws.draw() * (high - low + 1) as f64) as i32;
    let count = between(1, 3);
    (0..count)
        .map(|_| {
            let furthest = if between(1, 5) == 1 { MAX_CENTS } else { 4200 };
            let lowest = if furthest == MAX_CENTS {
                -MAX_CENTS
            } else {
                1300
            };
            let length = between(1, TICKS_PER_BEAT as i32) as u32;
            let mut bends = Vec::new();
            let mut after = 0;
            for _ in 0..between(0, 1) {
                after += between(1, HALF_BEAT as i32) as u32;
                if after <= length {
                    let pitch = between(lowest, furthest);
                    bends.push(Bend { after, pitch });
                }
            }
            Note {
                start: between(0, 50 * TICKS_PER_BEAT as i32) as u32,
                singer: between(0, 2) as u32,
                length,
                pitch: between(lowest, furthest),
                loudness: between(1, MAX_LOUDNESS as i32) as u8,
                latitude: between(-9000, 9000),
                longitude: between(0, 35999) as u32,
                bends,
            }
        })
        .collect()
}

/// Checks one half of a moment: the lone voice is there once, exactly as it was sung.
fn assert_heard(voices: &[Voice], pitch: f64) {
    let lone: Vec<&Voice> = voices
        .iter()
        .filter(|v| v.singers == Singers::Lone)
        .collect();
    let sung = Voice {
        singers: Singers::Lone,
        pitch,
        loudness: VOICE_LOUDNESS,
    };
    assert_eq!(lone, [&sung]);
}

fn assert_answered(choir: &Choir, chord: &[f64; 4], pitch: f64) {
    let landing = choir.landing(chord, pitch);
    assert_heard(&landing, pitch);
    assert_eq!(landing[..4], choir.alone(chord));

    let answer = choir.answer(chord, pitch);
    assert_heard(&answer, pitch);
    for (pitch, loudness) in [
        (pitch, ECHO_LOUDNESS),
        (pitch - choir.echo_below, LOWER_ECHO_LOUDNESS),
    ] {
        assert!(answer.contains(&Voice {
            singers: Singers::Echo,
            pitch,
            loudness,
        }));
    }

    let moved: [f64; 4] = std::array::from_fn(|part| {
        assert_eq!(answer[part].singers, Singers::Part(part));
        answer[part].pitch
    });
    if moved != *chord {
        for (from, to) in chord.iter().zip(moved) {
            assert!((to - from).abs() <= 400.0 && (to - from) % 25.0 == 0.0);
            assert!((to - pitch).abs() >= 60.0);
        }
        assert!(moved.windows(2).all(|pair| pair[1] - pair[0] >= 120.0));
    }
}

/// Every tick of a note is in exactly one moment, at the pitch that was sung.
fn assert_whole(note: &Note, theme: &Theme, choir: &Choir) {
    let moments = moments(note, theme);
    assert_eq!(moments[0].start, note.start);
    let mut piece = note.start;
    while piece < note.end() {
        let moment = moments.iter().rfind(|m| m.start <= piece).unwrap();
        assert_eq!(moment.pitch, note.pitch_after(piece - note.start));
        assert_eq!(moment.chord, theme.chord(piece / TICKS_PER_BEAT));
        piece = (piece / HALF_BEAT + 1) * HALF_BEAT;
    }
    let weight: u32 = moments.iter().map(|m| m.weight).sum();
    assert_eq!(weight, note.length.max(HALF_BEAT));
    for moment in moments {
        assert_answered(choir, &moment.chord, moment.pitch);
    }
}

#[test]
fn ten_thousand_performances_keep_every_note() {
    // A small globe is enough, because this isn't about the shape of the land.
    let globe = Globe::new(1);
    let choir = Choir::reference();
    let theme = Theme::by_number(0).unwrap();
    let mut draws = Draws::default();
    let performances: Vec<Vec<Note>> = (0..PERFORMANCES).map(|_| performance(&mut draws)).collect();

    let numbered: Vec<_> = performances.iter().enumerate().collect();
    tools::in_parallel(&numbered, |&(number, sung)| {
        let stored = Song::new(0, 0, sung.clone()).unwrap().encode();
        let song = Song::decode(&stored).unwrap();
        let mut expected = sung.clone();
        expected.sort();
        assert_eq!(song.notes(), expected);
        for note in song.notes() {
            assert_whole(note, &theme, &choir);
        }

        // The land takes longer, so only some of them are followed that far.
        if number % 20 == 0 {
            let mut land = Land::new(&globe);
            land.add_theme(&globe, &choir, &theme);
            for note in song.notes() {
                let before = land.clone();
                land.add_note(&globe, &choir, &theme, note);
                assert_ne!(land, before, "a note left no mark: {note:?}");

                // It is exactly the mark of the voices checked above.
                let mut expected = before;
                let stance = Stance::facing(&globe, &choir, note.place());
                for moment in moments(note, &theme) {
                    let (chord, pitch) = (&moment.chord, moment.pitch);
                    for voices in [choir.landing(chord, pitch), choir.answer(chord, pitch)] {
                        expected.add(&stance.stillness(&voices), moment.weight);
                    }
                }
                assert_eq!(land, expected, "the land heard something else: {note:?}");
            }
            assert_eq!(Land::of_song(&globe, &song), Some(land));
        }
    });
}

/// Every tick of a performance is heard as it was sung, and every landing is answered on
/// the next half-beat.
fn assert_performed(number: u32, sung: &[Note]) {
    let theme_number = number % 3;
    let choir = || Choir::by_number(number % 3).unwrap();
    let theme = || Theme::by_number(theme_number).unwrap();
    let mut notes = sung.to_vec();
    notes.sort();
    let mut landings: Vec<(usize, Moment)> = Vec::new();
    for (i, note) in notes.iter().enumerate() {
        landings.extend(moments(note, &theme()).into_iter().map(|m| (i, m)));
    }
    landings.sort_by_key(|&(i, moment)| (moment.start, i));

    let mut score = Score::new(choir(), theme(), &notes, 5);
    let (choir, theme) = (choir(), theme());
    let mut heard_chord: Option<Chord> = None;
    let mut answered = 0;
    for tick in 0.. {
        score.step();
        if score.is_over() {
            break;
        }
        let sings = score.sings();
        let lone: Vec<(Line, Voice)> = sings
            .iter()
            .copied()
            .filter(|(_, voice)| voice.singers == Singers::Lone)
            .collect();
        let expected: Vec<(Line, Voice)> = notes
            .iter()
            .enumerate()
            .filter(|(_, note)| (note.start..note.end()).contains(&tick))
            .map(|(i, note)| {
                let voice = Voice {
                    singers: Singers::Lone,
                    pitch: note.pitch_after(tick - note.start),
                    loudness: VOICE_LOUDNESS * note.loudness as f64 / 100.0,
                };
                (Line::Lone(i), voice)
            })
            .collect();
        assert_eq!(lone, expected);

        let voice = |line: Line| sings.iter().find(|(l, _)| *l == line).map(|(_, v)| *v);
        let chord: Chord = std::array::from_fn(|part| voice(Line::Part(part)).unwrap().pitch);
        if !tick.is_multiple_of(HALF_BEAT) {
            assert_eq!(
                heard_chord,
                Some(chord),
                "the choir moved between half-beats"
            );
            continue;
        }
        heard_chord = Some(chord);
        let landed: Vec<_> = landings
            .iter()
            .filter(|(_, m)| (tick.saturating_sub(HALF_BEAT)..tick).contains(&m.start))
            .collect();
        for (i, moment) in &landed {
            // Several notes of one singer can land within a half-beat. Each note's latest
            // pitch is the one that is echoed.
            let latest = landed.iter().rfind(|(other, _)| other == i).unwrap();
            if latest.1 != *moment {
                continue;
            }
            let answer = choir.answer(&moment.chord, moment.pitch);
            assert_eq!(voice(Line::Echo(*i)), Some(answer[5]));
            assert_eq!(voice(Line::LowerEcho(*i)), Some(answer[6]));
            answered += 1;
        }
        match landed.last() {
            Some((_, last)) => {
                assert_eq!(chord, choir.answering_chord(&last.chord, last.pitch));
            }
            // With nothing new to answer, the choir can only stay or go on with the theme.
            None if tick == 0 => assert_eq!(chord, theme.chord(0)),
            None => {}
        }
    }
    assert_eq!(answered, landings.len(), "a landing was never answered");
}

#[test]
fn performances_are_heard_as_they_were_sung() {
    let mut draws = Draws::default();
    let performances: Vec<(u32, Vec<Note>)> =
        (0..600).map(|i| (i, performance(&mut draws))).collect();
    tools::in_parallel(&performances, |(number, sung)| {
        assert_performed(*number, sung)
    });
}
