use std::error::Error;
use std::fs;
use std::io::BufWriter;
use std::path::Path;
use std::process::ExitCode;

use engine::choir::Choir;
use engine::globe::Globe;
use engine::land::Heights;
use engine::performance::{Performance, Score};
use engine::song::Song;
use engine::theme::Theme;
use engine::vector::Vector;
use tools::in_parallel;
use tools::measures::{Measures, medians, quantile};
use tools::picture::{Picture, draw};
use tools::recording::{self, CHOIRS};
use tools::reference::{self, Over};

const HELP: &str = "\
Usage:
  world draw <song file> <picture.png>   Turn a song into a picture of its land
  world sing <song file> <sound.wav>     Turn a song into sound
  world listen <folder>                  Make the listening test: each choir, alone and answering
  world measure <song file>              Measure the land of a song
  world show <song file>                 Print a song in words
  world test-song <file>                 Write the first test song to a file
  world targets [number of songs]        Try every choir on the targets
  world reference [number of songs]      Print the tables of the reference test";

const UNKNOWN: &str = "this engine doesn't know the song's theme or choir";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["draw", song, picture] => draw_song(song.as_ref(), picture.as_ref()),
        ["sing", song, sound] => sing_song(song.as_ref(), sound.as_ref()),
        ["listen", folder] => listening_test(folder.as_ref()),
        ["measure", song] => measure_song(song.as_ref()),
        ["show", song] => show_song(song.as_ref()),
        ["test-song", file] => write_test_song(file.as_ref()),
        ["reference"] => reference_table(48),
        ["reference", count] => number_of_songs(count).and_then(reference_table),
        ["targets"] => targets_table(48),
        ["targets", count] => number_of_songs(count).and_then(targets_table),
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

type Outcome = Result<(), Box<dyn Error>>;

fn number_of_songs(count: &str) -> Result<usize, Box<dyn Error>> {
    match count.parse() {
        Ok(count) if count > 0 => Ok(count),
        _ => Err(format!("{count} isn't a number of songs").into()),
    }
}

fn read_song(file: &Path) -> Result<Song, Box<dyn Error>> {
    let bytes = fs::read(file).map_err(|e| format!("can't read {}: {e}", file.display()))?;
    Ok(Song::decode(&bytes).map_err(|e| format!("{}: {e}", file.display()))?)
}

fn land_of(globe: &Globe, song: &Song) -> Result<Heights, Box<dyn Error>> {
    Ok(Heights::of_song(globe, song).ok_or(UNKNOWN)?)
}

fn places(song: &Song) -> Vec<Vector> {
    song.notes().iter().map(|note| note.place()).collect()
}

fn draw_song(file: &Path, picture: &Path) -> Outcome {
    let song = read_song(file)?;
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let heights = land_of(&globe, &song)?;
    write_png(picture, &draw(&globe, &heights, &places(&song), 700))
}

fn sing_song(file: &Path, sound: &Path) -> Outcome {
    let song = read_song(file)?;
    let score = Score::of_song(&song).ok_or(UNKNOWN)?;
    write_sound(sound, Performance::new(score, recording::RATE as f64))
}

fn write_sound(file: &Path, performance: Performance) -> Outcome {
    let sound = recording::wav(performance)?;
    fs::write(file, sound).map_err(|e| format!("can't write {}: {e}", file.display()))?;
    Ok(())
}

fn listening_test(folder: &Path) -> Outcome {
    fs::create_dir_all(folder).map_err(|e| format!("can't make {}: {e}", folder.display()))?;
    let files: Vec<_> = CHOIRS
        .into_iter()
        .flat_map(|choir| [(choir, false), (choir, true)])
        .collect();
    let results = in_parallel(&files, |&((name, choir, theme), with_voice)| {
        let kind = if with_voice { "answering" } else { "alone" };
        let file = folder.join(format!("{name}-{kind}.wav"));
        let performance = recording::for_listening(choir, theme, with_voice);
        write_sound(&file, performance).map_err(|error| error.to_string())
    });
    for result in results {
        result?;
    }
    Ok(())
}

fn write_png(file: &Path, picture: &Picture) -> Outcome {
    let out = fs::File::create(file).map_err(|e| format!("can't write {}: {e}", file.display()))?;
    let mut encoder = png::Encoder::new(
        BufWriter::new(out),
        picture.width as u32,
        picture.height as u32,
    );
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&picture.pixels)?;
    Ok(writer.finish()?)
}

fn measure_song(file: &Path) -> Outcome {
    let song = read_song(file)?;
    let globe = Globe::new(Globe::LIVE_DIVISIONS);
    let heights = land_of(&globe, &song)?;
    print_header();
    let measures = Measures::of(&globe, &heights, &places(&song));
    print_row("this song", measures.values());
    Ok(())
}

fn show_song(file: &Path) -> Outcome {
    let song = read_song(file)?;
    let identity: String = song.identity().iter().map(|b| format!("{b:02x}")).collect();
    println!("identity {identity}");
    println!("theme {}, choir {}", song.theme, song.choir);
    println!("singer  start  length  pitch  loudness  latitude  longitude");
    for note in song.notes() {
        println!(
            "{:>6} {:>6} {:>7} {:>6} {:>9} {:>9.2} {:>10.2}",
            note.singer,
            note.start,
            note.length,
            note.pitch,
            note.loudness,
            note.latitude as f64 / 100.0,
            note.longitude as f64 / 100.0,
        );
        for bend in &note.bends {
            println!("        bends to {} after {}", bend.pitch, bend.after);
        }
    }
    Ok(())
}

fn write_test_song(file: &Path) -> Outcome {
    let song = reference::stored_song();
    fs::write(file, song.encode()).map_err(|e| format!("can't write {}: {e}", file.display()))?;
    Ok(())
}

fn reference_table(count: usize) -> Outcome {
    let results = reference::results(count);
    print_header();
    for (i, name) in reference::ROWS.into_iter().enumerate() {
        let version: Vec<Measures> = results.iter().map(|r| r[i]).collect();
        print_row(name, medians(&version));
    }

    println!("\nWrongness removed, when each part may move that many semitones:");
    println!("{:26}{:>10}{:>10}", "", "median", "worst 10%");
    let [random, harshest] = reference::wrongness(count, [8, 12, 16]);
    for (name, columns) in [("random", random), ("harshest", harshest)] {
        for (semitones, values) in [2, 3, 4].into_iter().zip(columns) {
            let [middle, worst] = [0.5, 0.1].map(|share| 100.0 * quantile(values.clone(), share));
            let name = format!("{name}, {semitones} semitones");
            println!("{name:26}{middle:>9.1}%{worst:>9.1}%");
        }
    }
    Ok(())
}

fn targets_table(count: usize) -> Outcome {
    println!(
        "{:24}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>16}{:>16}  targets",
        "", "alone", "sung", "rivers", "ratio", "ground", "coast", "random", "harshest"
    );
    for choir in CHOIRS {
        for (over, name) in [
            (Over::RandomChords, "random"),
            (Over::ItsTheme, "its theme"),
        ] {
            let found = reference::try_choir(
                &Choir::by_number(choir.1).ok_or(UNKNOWN)?,
                &Theme::by_number(choir.2).ok_or(UNKNOWN)?,
                over,
                count,
            );
            let percents = |[median, worst]: [f64; 2]| {
                format!("{:.1}% / {:.1}%", 100.0 * median, 100.0 * worst)
            };
            let met = found.targets().iter().filter(|&&met| met).count();
            println!(
                "{:24}{:>8.3}{:>8.3}{:>8}{:>8.1}{:>8}{:>8}{:>16}{:>16}  {met} of 6",
                format!("{}, {name}", choir.0),
                found.symmetry[0],
                found.symmetry[1],
                found.larger_rivers,
                found.river_ratio,
                found.low_ground,
                found.smoother_when_low,
                percents(found.removed[0]),
                percents(found.removed[1]),
            );
        }
    }
    Ok(())
}

fn print_header() {
    print!("{:26}", "");
    for name in Measures::NAMES {
        print!("{name:>10}");
    }
    println!();
}

fn print_row(name: &str, values: [Option<f64>; 6]) {
    print!("{name:26}");
    for value in values {
        match value {
            Some(value) => print!("{value:>10.3}"),
            None => print!("{:>10}", ""),
        }
    }
    println!();
}
