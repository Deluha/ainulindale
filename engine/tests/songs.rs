use engine::song::{Bend, HALF_BEAT, MAX_TICKS, Note, Song, SongError};

/// Whole numbers that are the same in every run.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = 48271 * self.0 % 2_147_483_647;
        self.0 % limit
    }

    fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.below((high - low + 1) as u64) as i32
    }
}

fn plain_note(start: u32, pitch: i32) -> Note {
    Note {
        start,
        singer: 0,
        length: 240,
        pitch,
        loudness: 100,
        latitude: 1234,
        longitude: 5678,
        bends: vec![],
    }
}

fn any_note(n: &mut Numbers) -> Note {
    let length = 1 + n.below(2000) as u32;
    let mut after = 0;
    let mut bends = vec![];
    for _ in 0..n.below(4) {
        after += 1 + n.below(300) as u32;
        if after <= length {
            bends.push(Bend {
                after,
                pitch: n.between(-12000, 12000),
            });
        }
    }
    Note {
        start: n.below(20_000) as u32,
        singer: n.below(3) as u32 * 150,
        length,
        pitch: n.between(-12000, 12000),
        loudness: n.between(1, 127) as u8,
        latitude: n.between(-9000, 9000),
        longitude: n.below(36000) as u32,
        bends,
    }
}

fn any_song(n: &mut Numbers) -> Song {
    let count = n.below(30);
    let notes = (0..count).map(|_| any_note(n)).collect();
    Song::new(n.below(300) as u32, n.below(300) as u32, notes).unwrap()
}

#[test]
fn a_song_survives_being_written_and_read() {
    let mut n = Numbers(1);
    for _ in 0..2000 {
        let song = any_song(&mut n);
        assert_eq!(Song::decode(&song.encode()), Ok(song));
    }
}

#[test]
fn no_note_is_changed_or_lost() {
    let mut n = Numbers(2);
    for _ in 0..500 {
        let mut notes: Vec<Note> = (0..40).map(|_| any_note(&mut n)).collect();
        let song = Song::new(0, 0, notes.clone()).unwrap();
        notes.sort();
        assert_eq!(Song::decode(&song.encode()).unwrap().notes(), notes);
    }
}

#[test]
fn identity_depends_on_the_contents_and_not_on_the_order() {
    let notes = vec![
        plain_note(0, 1300),
        plain_note(240, 2000),
        plain_note(240, 1000),
    ];
    let mut shuffled = notes.clone();
    shuffled.rotate_left(1);
    let song = Song::new(0, 0, notes.clone()).unwrap();
    assert_eq!(
        song.identity(),
        Song::new(0, 0, shuffled).unwrap().identity()
    );

    let mut louder = notes;
    louder[1].loudness += 1;
    assert_ne!(song.identity(), Song::new(0, 0, louder).unwrap().identity());
}

#[test]
fn a_song_can_only_be_written_one_way() {
    let mut n = Numbers(3);
    let mut readable = 0;
    for _ in 0..20_000 {
        let mut bytes = any_song(&mut n).encode();
        for _ in 0..1 + n.below(3) {
            let at = n.below(bytes.len() as u64) as usize;
            bytes[at] = n.below(256) as u8;
        }
        // Broken bytes must never cause a panic. If they still make a song, writing it
        // must give the same bytes again, or one song could have two identities.
        if let Ok(song) = Song::decode(&bytes) {
            readable += 1;
            assert_eq!(song.encode(), bytes);
        }
    }
    assert!(readable > 100, "only {readable} were readable");
}

#[test]
fn a_song_cut_short_or_with_extra_bytes_is_refused() {
    let bytes = Song::new(0, 0, vec![plain_note(0, 1300)]).unwrap().encode();
    for length in 0..bytes.len() {
        assert_eq!(Song::decode(&bytes[..length]), Err(SongError::TooShort));
    }
    let longer = [&bytes[..], &[0]].concat();
    assert_eq!(Song::decode(&longer), Err(SongError::TooLong));
}

#[test]
fn a_song_from_another_engine_says_which_one() {
    let mut bytes = Song::new(0, 0, vec![]).unwrap().encode();
    bytes[0] = 7;
    assert_eq!(Song::decode(&bytes), Err(SongError::OtherEngine(7)));
}

#[test]
fn a_note_outside_the_limits_is_an_error_and_never_dropped() {
    let good = plain_note(0, 1300);
    let bad = [
        Note {
            length: 0,
            ..good.clone()
        },
        Note {
            start: MAX_TICKS,
            ..good.clone()
        },
        Note {
            start: u32::MAX,
            ..good.clone()
        },
        Note {
            pitch: 12001,
            ..good.clone()
        },
        Note {
            loudness: 0,
            ..good.clone()
        },
        Note {
            loudness: 128,
            ..good.clone()
        },
        Note {
            latitude: 9001,
            ..good.clone()
        },
        Note {
            longitude: 36000,
            ..good.clone()
        },
        Note {
            bends: vec![Bend { after: 0, pitch: 0 }],
            ..good.clone()
        },
        Note {
            bends: vec![Bend {
                after: 241,
                pitch: 0,
            }],
            ..good.clone()
        },
        Note {
            bends: vec![Bend { after: 9, pitch: 0 }; 2],
            ..good.clone()
        },
    ];
    for note in bad {
        let result = Song::new(0, 0, vec![good.clone(), note]);
        assert_eq!(result, Err(SongError::BadNote(1)));
    }
}

/// Step 2.4 of the roadmap wants 100 plain notes in a link of 1,500 characters.
/// Base64 turns three bytes into four characters.
#[test]
fn a_hundred_plain_notes_fit_in_a_link() {
    let mut n = Numbers(4);
    let mut start = 0;
    let notes = (0..100)
        .map(|_| {
            start += HALF_BEAT + n.below(480) as u32;
            Note {
                length: 1 + n.below(960) as u32,
                pitch: n.between(1300, 4200),
                ..Note {
                    start,
                    bends: vec![],
                    singer: 0,
                    ..any_note(&mut n)
                }
            }
        })
        .collect();
    let bytes = Song::new(0, 0, notes).unwrap().encode();
    let characters = bytes.len().div_ceil(3) * 4;
    assert!(characters < 1480, "{characters} characters");
}
