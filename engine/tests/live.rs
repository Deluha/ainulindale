//! A song sung live: it holds what was heard, the choir answers even when someone else
//! does the thinking, and the land that grows with it is the land of the finished song.

use engine::answer::{Singers, Voice};
use engine::choir::Choir;
use engine::conductor::{Line, Question};
use engine::globe::Globe;
use engine::land::{GrowingLand, Land};
use engine::performance::{Performance, Phase, Score};
use engine::song::{HALF_BEAT, Note, Song, TICKS_PER_BEAT};
use engine::theme::Theme;

const RATE: f64 = 48_000.0;

/// What a singer does: when, with which finger, and what.
#[derive(Clone, Copy)]
enum Act {
    Press(i32, i32, u32),
    Bend(i32),
    Release,
    Finish,
}
use Act::*;

/// Two fingers that overlap, slides that start and stop, taps shorter than a tick, a note
/// before the choir is ready and one that ends in the middle of a slide.
const ACTS: &[(u32, usize, Act)] = &[
    (300, 0, Press(2500, 1000, 2000)),
    (420, 0, Release),
    (1250, 0, Press(2700, -4000, 17000)),
    (1300, 0, Bend(2900)),
    (1303, 0, Bend(3100)),
    (1330, 1, Press(3100, 8900, 100)),
    (1500, 0, Bend(2301)),
    (1700, 1, Release),
    (1801, 0, Bend(2650)),
    (1804, 0, Release),
    (1900, 0, Press(3300, 0, 35999)),
    (1900, 0, Release),
    (2040, 0, Press(3300, 10, 0)),
    (2041, 0, Release),
    (2100, 0, Finish),
    (2110, 0, Press(1700, 10, 0)),
    // Two at once, and the second is the first to end.
    (2700, 0, Press(2700, 10, 0)),
    (2700, 1, Press(3450, 10, 0)),
    (2850, 1, Release),
    (2645, 0, Bend(1710)),
    (2646, 0, Release),
    (3000, 0, Release),
];

fn score(choir: u32) -> Score {
    let theme = Theme::by_number(Theme::for_choir(choir).unwrap()).unwrap();
    Score::live(Choir::by_number(choir).unwrap(), theme)
}

fn act(score: &mut Score, fingers: &mut [Option<usize>; 2], finger: usize, act: Act) {
    match act {
        Press(pitch, latitude, longitude) => {
            fingers[finger] = score.press(pitch, 100, latitude, longitude);
            assert!(fingers[finger].is_some());
        }
        Bend(pitch) => score.bend(fingers[finger].unwrap(), pitch),
        Release => score.release(fingers[finger].take().unwrap()),
        Finish => score.finish(),
    }
}

/// Sings all of it, and calls `each` after every tick.
fn sing(score: &mut Score, mut each: impl FnMut(u32, &mut Score)) {
    let mut fingers = [None; 2];
    for tick in 0.. {
        for &(_, finger, what) in ACTS.iter().filter(|(at, ..)| *at == tick) {
            act(score, &mut fingers, finger, what);
        }
        score.step();
        each(tick, score);
        if score.is_over() {
            return;
        }
    }
}

fn in_order(mut sings: Vec<(Line, Voice)>) -> Vec<(Line, Voice)> {
    let kind = |line: &Line| match line {
        Line::Part(part) => *part,
        Line::Echo(_) => 10,
        Line::LowerEcho(_) => 11,
        Line::Lone(_) => 12,
    };
    sings.sort_by(|(a, x), (b, y)| kind(a).cmp(&kind(b)).then(x.pitch.total_cmp(&y.pitch)));
    sings
}

#[test]
fn a_live_song_holds_what_was_heard() {
    let mut live = score(0);
    let mut heard = Vec::new();
    sing(&mut live, |_, score| heard.push(score.sings()));
    let notes = live.so_far();
    let presses = ACTS.iter().filter(|(.., act)| matches!(act, Press(..)));
    assert_eq!(notes.len(), presses.count());

    let song = Song::new(1, 0, notes).unwrap();
    assert_eq!(Song::decode(&song.encode()).unwrap(), song);
    let mut finished = Score::of_song(&song).unwrap();
    for (tick, heard) in heard.iter().enumerate() {
        finished.step();
        // Notes that start together can have other numbers in the finished song.
        let again = in_order(finished.sings());
        let heard = in_order(heard.clone());
        assert_eq!(heard.len(), again.len(), "at tick {tick}");
        for ((line, voice), (_, voice_again)) in heard.iter().zip(&again) {
            assert_eq!(voice.singers, voice_again.singers);
            assert_eq!(voice.loudness, voice_again.loudness);
            // Only a note that ends in mid-slide is rounded, to whole cents.
            let apart = (voice.pitch - voice_again.pitch).abs();
            let of_choir = matches!(line, Line::Part(_));
            assert!(apart <= if of_choir { 0.0 } else { 0.5 }, "at tick {tick}");
        }
    }
    assert!(finished.is_over());
}

#[test]
fn a_slide_gets_where_it_was_wanted() {
    let mut score = score(0);
    score.step();
    let note = score.press(2700, 100, 0, 0).unwrap();
    let pitch = |score: &Score| {
        let lone = score
            .sings()
            .into_iter()
            .find(|(l, _)| *l == Line::Lone(note));
        lone.unwrap().1.pitch
    };
    for _ in 0..50 {
        score.step();
    }
    assert_eq!(pitch(&score), 2700.0);
    score.bend(note, 3000);
    // The first tick is where the slide begins, and it takes a twentieth of a second.
    score.step();
    assert_eq!(pitch(&score), 2700.0);
    for ticks in 1..=6 {
        score.step();
        assert_eq!(pitch(&score), 2700.0 + 50.0 * ticks as f64);
    }
    for _ in 0..500 {
        score.step();
        assert_eq!(pitch(&score), 3000.0);
    }
    // A held note needs no more room for being long.
    assert_eq!(score.so_far()[0].bends.len(), 2);
}

#[test]
fn the_growing_land_is_always_the_land_of_the_song_so_far() {
    let globe = Globe::new(3);
    for choir in 0..3 {
        let number = Theme::for_choir(choir).unwrap();
        let theme = || Theme::by_number(number).unwrap();
        let mut growing = GrowingLand::new(&globe, Choir::by_number(choir).unwrap(), theme());
        let mut known: Vec<Note> = Vec::new();
        let mut live = score(choir);
        sing(&mut live, |tick, score| {
            let news = score.take_news();
            if !news {
                // Whoever waits for news misses nothing.
                let begun =
                    |notes: &[Note]| notes.iter().map(|n| (n.start, n.pitch)).collect::<Vec<_>>();
                assert_eq!(begun(&known), begun(&score.so_far()));
                assert!(
                    !tick.is_multiple_of(HALF_BEAT) || score.phase() > Phase::Opening || tick == 0
                );
                return;
            }
            known = score.so_far();
            // Now and then the land is too slow, and leaves some news out.
            if tick % 7 == 3 && score.phase() < Phase::Close {
                return;
            }
            growing.follow(&globe, &known, score.beats_begun());
            if score.beats_begun() >= 5 {
                let song = Song::new(number, choir, known.clone()).unwrap();
                assert!(
                    growing.land() == &Land::of_song(&globe, &song).unwrap(),
                    "at tick {tick}"
                );
            }
        });
        let song = Song::new(number, choir, live.so_far()).unwrap();
        growing.follow(&globe, song.notes(), 5);
        assert!(growing.land() == &Land::of_song(&globe, &song).unwrap());
        // It can go back too, all the way.
        growing.follow(&globe, &[], 0);
        assert!(growing.land() == &Land::new(&globe));
    }
}

/// The same choir sings the same, whether it thinks for itself or is helped in time.
#[test]
fn help_changes_nothing_if_it_comes_in_time() {
    let mut alone = Vec::new();
    sing(&mut score(0), |_, score| alone.push(score.sings()));
    let mut ticks = 0;
    let choir = Choir::reference();
    sing(&mut score(0).with_help(), |tick, score| {
        for question in score.questions() {
            score.answer(&question, question.answer(&choir));
        }
        assert!(alone[tick as usize] == score.sings(), "at tick {tick}");
        ticks += 1;
    });
    assert_eq!(ticks, alone.len());
}

/// If help is late, the echo comes on time and the choir moves when it can. Nothing stops.
#[test]
fn late_help_still_moves_the_choir() {
    let choir = Choir::reference();
    let mut on_time = Vec::new();
    sing(&mut score(0), |_, score| on_time.push(score.sings()));
    let mut waiting: Vec<(u32, Question)> = Vec::new();
    const LATE: u32 = 90;
    let echoes = |sings: &[(Line, Voice)]| {
        let mut sings = sings.to_vec();
        sings.retain(|(_, voice)| !matches!(voice.singers, Singers::Part(_)));
        sings
    };
    let mut same = 0;
    sing(&mut score(0).with_help(), |tick, score| {
        waiting.extend(score.questions().into_iter().map(|q| (tick, q)));
        waiting.retain(|(asked, question)| {
            let still_late = tick < asked + LATE;
            if !still_late {
                score.answer(question, question.answer(&choir));
            }
            still_late
        });
        let (sings, expected) = (score.sings(), &on_time[tick as usize]);
        assert!(echoes(&sings) == echoes(expected), "at tick {tick}");
        assert_eq!(sings.len(), expected.len());
        // The close is asked for early, so it is on time all the same.
        if score.phase() == Phase::Close {
            assert!(sings == *expected, "at tick {tick}");
        }
        // By the end of every half-beat it has caught up.
        if tick % HALF_BEAT == HALF_BEAT - 1 {
            assert!(sings == *expected, "at tick {tick}");
            same += 1;
        }
    });
    assert!(same > 20);
}

#[test]
fn a_live_song_ends_when_the_voice_rests() {
    // Nobody sings, so it closes when the theme is over.
    let mut quiet = score(2);
    while quiet.phase() != Phase::Close {
        quiet.step();
    }
    assert_eq!(quiet.now(), 45 * TICKS_PER_BEAT);
    assert_eq!(quiet.press(2700, 100, 0, 0), None);

    // Someone sings on, for a minute longer than the theme.
    let mut long = score(2);
    for _ in 0..44 * TICKS_PER_BEAT {
        long.step();
    }
    let note = long.press(2700, 100, 0, 0).unwrap();
    for _ in 0..30 * TICKS_PER_BEAT {
        long.step();
    }
    assert_eq!(long.phase(), Phase::Late);
    long.release(note);
    while long.phase() != Phase::Close {
        long.step();
    }
    assert_eq!(long.now(), 75 * TICKS_PER_BEAT);

    // Finishing early never cuts the opening short.
    let mut early = score(2);
    early.step();
    early.finish();
    while early.phase() != Phase::Close {
        early.step();
    }
    assert_eq!(early.now(), 5 * TICKS_PER_BEAT);
}

#[test]
fn a_live_song_takes_no_note_it_could_not_keep() {
    let mut score = score(0);
    assert_eq!(score.press(2700, 0, 0, 0), None);
    assert_eq!(score.press(2700, 100, 9001, 0), None);
    assert_eq!(score.press(2700, 100, 0, 36000), None);
    assert_eq!(score.press(99_999, 100, 0, 0), None);
    let note = score.press(2700, 100, 0, 0).unwrap();
    score.bend(note, 99_999);
    for _ in 0..100 {
        score.step();
    }
    assert!(Song::new(1, 0, score.so_far()).is_ok());
    // Letting go twice, or of a note that never was, does nothing.
    score.release(note);
    score.release(note);
    score.release(7);
    score.bend(7, 0);
    assert_eq!(score.so_far().len(), 1);

    // A finished song can't be sung into.
    let song = Song::new(1, 0, score.so_far()).unwrap();
    assert_eq!(Score::of_song(&song).unwrap().press(2700, 100, 0, 0), None);
}

#[test]
fn a_live_performance_sounds_like_the_song_it_leaves() {
    let mut live = Performance::new(score(1), RATE);
    live.block();
    live.score().finish();
    let note = live.score().press(2700, 100, 3000, 4000).unwrap();
    let mut heard = Vec::new();
    while let Some(block) = live.block() {
        heard.push(block);
        if heard.len() == 2000 {
            live.score().release(note);
        }
    }
    let song = Song::new(1, 1, live.score().so_far()).unwrap();
    let mut again = Performance::new(Score::of_song(&song).unwrap(), RATE);
    again.block();
    for (i, block) in heard.iter().enumerate() {
        assert!(again.block().as_ref() == Some(block), "block {i}");
    }
    assert!(again.block().is_none());
}
