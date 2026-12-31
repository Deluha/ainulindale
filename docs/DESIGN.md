# Design

This is the detail behind the [roadmap](../ROADMAP.md): what we are building, how it works, and what has been tested. The [roadmap](../ROADMAP.md#status) says how much of it is built. Unless it says otherwise, "tested" means a throwaway simulation run while planning, on 23 December 2026. The [reference test](#reference-test) gives the exact settings for the main results, so they can be repeated.

## The idea

You sing a world into being, and you can't ruin it.

It opens on a dark, silent sphere. A choir begins, and land gathers wherever the sound leaves the sphere still. On its own, the choir makes a perfect world: a crystal of identical little islands. Then you get a voice. Whatever you sing, your notes are never blocked, corrected or removed. The choir moves to a harmony where your note belongs, and the crystal breaks into coasts, mountains and great rivers. When the song ends, the world's history begins.

![Three planets, each shown at five moments of a song. On the left, regular patterns of small islands. Towards the right the islands merge into irregular continents, coasts and open seas.](unfolding.jpg)

*The first three test songs, drawn by the planning simulation. Dots mark the places the voice has sung from so far.*

The project is loosely inspired by the Ainulindalë, where music makes the world and the discord in it becomes part of something larger. We turn that idea into how the software works. We don't retell the story.

## A song from start to finish

1. **Dark.** You choose a choir, and one touch starts the sound.
2. **Theme**, about 10 seconds. The choir sings alone and the crystal world forms.
3. **Your voice**, about 80 seconds. Touch the globe to choose where you sing from, and slide to bend the pitch. A new touch starts at the pitch you left off at. A keyboard works too, and later your real voice. The choir turns to face you and answers every note, and the land changes as you sing. If you sing before the theme is over, that counts too.
4. **Close**, about 10 seconds. The song never closes on a note. Once its time is up, it waits until you rest for long enough to be answered, which takes 1 to 3 seconds. The land is finished. The choir settles on one last chord around your final note. Then silence.
5. **The ages.** Rain, rivers, erosion, ice, plants and people. Turn the globe, move through time, and touch any place to hear the moment that shaped it.

A beat lasts two seconds. In the opening every beat has a new chord. After that each chord stays for two beats, so when the choir moves in between, it moves because of you.

**Touch.** Touch the globe and hold to sing. While you hold, slide up or down to bend the pitch: 150 pixels are an octave, and your pitch goes from about 90 to 880 Hz. Each finger is a voice. Drag beside the globe to turn it. Otherwise it turns slowly by itself while nobody sings, unless the device asks for less motion.

**Keyboard.** Space starts the song. Then the arrow keys choose a place, and holding Space sings from it. While you hold it, the up and down arrows bend the pitch.

**Afterwards** you can hear the song again, and watch the same land grow.

## Promises

These hold in every phase. Tests should enforce them.

1. **A sung note is never blocked, corrected or removed.** Only the person who sang it can change it.
2. **The choir always answers.**
3. **The same song gives exactly the same land, on every device.**
4. **Every place can say which moments of the song shaped it.**
5. **No random noise shapes the land.** Everything comes from the song, or from water and weather acting on it.
6. **People are the exception.** Their choices are truly random, so one song has many histories. They never change the land.
7. **Your singing stays on your device.** We keep notes (pitch, time, place and loudness), never a recording.

## Words we use

| Word | Meaning |
|---|---|
| Choir, part, singer | The choir has four parts. Each part is a group of singers standing at fixed places around the sphere |
| Lone voice | You |
| Landing | Your note against the choir, before it answers |
| Answer | The choir moving to a chord where your note belongs |
| Facing you | The whole choir turning, so that you always stand at the same spot among the singers |
| Echo | The singers nearest to you taking up your note |
| Harshness | How much notes grate on each other when heard together |
| Stillness | How little a place moves. Land gathers there |

## How singing becomes land

A sphere rings like a bell. It has its own natural pitches, and a note sets off the patterns whose pitches are closest to it.

One rule turns that into land. **Land gathers where the sphere is still,** and the sea fills the places that move most. Sand does the same on a vibrating plate, which is how [Chladni figures](https://en.wikipedia.org/wiki/Ernst_Chladni) form.

Two things you do shape the land:

- **Where you sing.** The sphere moves most right beneath you. So a sea opens there, and land gathers elsewhere.
- **How high you sing.** Low notes draw broad land with smooth coasts, and often bigger rivers. High notes draw ragged coasts.

The choir you sing with matters too, because each has [its own kind of world](#the-sound).

Whether your note is "right" or "wrong" hardly matters. A note that clashes gives you about as much of a world as one that fits.

**The choir alone makes a crystal.** Its singers stand in a perfectly regular arrangement, so its land is perfectly regular too.

**The choir always faces you.** Wherever you sing from, all the singers turn together until you stand at the same spot among them. That spot lies off every line of the choir's symmetry, so any note of yours breaks the pattern, wherever you stand. This matters more than it seems. If the singers stood still, their pattern would add up beat after beat while yours averaged out, and the crystal would slowly come back.

**After the theme, only your notes shape the land.** Pauses leave it as it is, so take your time. Each note counts by its length, but never as less than half a beat, so a quick tap still leaves a mark. Half of that goes to how it lands against the choir, and half to the choir's answer. A held note lands again whenever the choir's chord changes, and a sliding note counts as a new pitch every half-beat.

The engine cuts every note at the half-beats of the song, not of the note. Each piece takes the pitch it starts with and the chord it starts under, and neighbouring pieces that share both count as one. If you sing on past the end of the theme's chords, the ones after the opening start again. How loudly you sing is heard but doesn't shape the land: in the sums, the lone voice always has loudness 2.

**Every note stands on its own.** What a note does to the land depends only on the choir, its pitch, its place, its length and the chord it meets. The land is the theme and all the notes, added up. So changing one note never disturbs what the others did, and in the shared world it doesn't matter who joined first.

**Every place knows its song.** Because the land is a sum, we can work out what each note did at any place. Its share is the stillness it brought there, less the average over the globe. The shares add up to the height of the place, before sea level is set. That is what makes "touch a mountain and hear it" possible.

## The choir's scale

Relative to the lowest one, a sphere's natural pitches are the square roots of 1, 3, 6, 10, 15, 21 and so on. That is for simple waves running over its surface; real planets are messier. We give the choir's voices the same overtones. Voices like that have their own set of smooth intervals, and each is exactly half the size of a familiar one:

| Interval on the sphere | Cents | Half of |
|---|---|---|
| √(4/3) | 249 | the perfect fourth, 4:3 |
| √(3/2) | 351 | the perfect fifth, 3:2 |
| √(5/3) | 442 | the major sixth, 5:3 |
| √2 | 600 | the octave, 2:1 |
| √(5/2) | 793 | 5:2 |
| √3 | 951 | 3:1 |
| √(7/2) | 1084 | 7:2 |
| √5 | 1393 | 5:1 |
| √6 | 1551 | 6:1 |

So the tritone, nicknamed "the devil in music", does the octave's job here. With these voices the perfect fifth came out harsher than the tritone in all 200 settings we tried. The settings varied the base pitch, the number of overtones and how fast they fade.

This gives us a way to compose: write in ordinary pure intervals, then halve every one.

We measure harshness with the model William Sethares describes in [Tuning, Timbre, Spectrum, Scale](https://sethares.engr.wisc.edu/ttss.html). It predicts how much notes grate. It does not predict beauty, so step 1.3 of the roadmap is a listening test.

## The answer

The choir answers on the next half-beat after your note lands, even if the note has already ended. Each of its four parts may move by up to four semitones. The choir checks every combination in quarter-semitone steps, about 1.2 million of them, and takes the least harsh one. That is cheap, because harshness is a sum over pairs of voices: work out a small table for each pair, then add the tables up.

"Wrongness removed" says how well this works. 0% means your note is as harsh as when it landed. 100% means it is as smooth as the best note you could have sung instead. It can pass 100%, because the choir also smooths its own chord as it moves.

| Each part may move up to | Random note: median | Worst tenth | Harshest note: median | Worst tenth |
|---|---|---|---|---|
| 2 semitones | 60% | 2% | 51% | 20% |
| 3 semitones | 80% | 32% | 68% | 44% |
| 4 semitones | 97% | 52% | 81% | 54% |

*Every note of the 48 test songs. "Worst tenth" means that one note in ten did no better than this.*

Ordinary voices in an ordinary scale did even better: 117% and 64% for random notes at four semitones, 84% and 56% for the harshest. They also made land just as well, and met all the [targets](#targets). So ordinary tuning is a real fallback if the sphere's own scale doesn't sound good.

With the answer, the singers nearest to you echo your note from where they stand. So you are always answered, even when the choir has no better chord to move to.

Voices glide between notes and swell in gently. That suits a choir, and it hides small delays.

**When notes follow or overlap each other.** The land takes every note on its own. The ear can't, because there is only one choir. So these rules hold for the sound alone:

- If the answer hasn't been found in time, the echo comes on the half-beat and the choir moves as soon as it can. That can happen to notes that begin just before a half-beat. The answer for the last chord is worked out early, while you rest.
- If the theme's next chord is due on the same half-beat as an answer, it waits half a beat.
- An answer lasts until the theme's next chord, or until the next answer.
- If several notes landed since the last half-beat, the choir moves for the last one and echoes all of them.
- If two notes start on the same tick and still sound together, they count in order of pitch, so that it doesn't matter which of them ends first.
- When many notes are echoed at once, only the nearest singers take up the later ones, as loudly together as all of them would. Otherwise fast tapping would bring in more voices than a device can sing.
- An echo lasts as long as its note or its answer, whichever is longer.
- When the song ends, the choir gives its last answer. Then it settles on the theme's first chord, moved to fit your final note.

## The sound

The owner listened to three choirs in step 1.3 and kept all of them. This is what has been built, and why.

**You hear the choir from where you stand.** The choir always turns to face you, so you always hear it from the same spot among the singers, wherever on the globe you sing from. Each singer is heard from their own side. Near ones are louder than far ones, and the echo starts next to you and spreads outwards.

**What you hear is what shapes the land.** The sound plays the same voices with the same overtones as the land's sums. It differs in a few ways that suit the ear:

- The echo is half as loud as in the land's sums, or it would cover the voice it answers.
- Your loudness counts. In the land it doesn't.
- Glass and voices sing to a finer and a coarser sphere, so the land feels every note as higher or lower than you hear it.
- Singers aren't quite together, and some choirs have vibrato or vowels. All of that is fixed, not random.
- Your own voice has none of it. It never glides to a note by itself, and is heard at exactly the pitch you sing. Even the shortest tap is heard for a quarter of a second.

**Three choirs.** They have the same singers in the same places, and are equally loud.

| Choir | Number | Overtones | Each overtone, against the one below | Character |
|---|---|---|---|---|
| Bells | 0 | The sphere's | 0.72 | The higher overtones bloom when a voice moves, then fade. This is the choir of the [reference test](#reference-test) |
| Glass | 1 | The sphere's | 0.5 | Purer and slower, with a little vibrato |
| Voices | 2 | Ordinary: 1, 2, 3, 4, 5 | 0.72 | Vowels and vibrato, like people |

**Each choir has its own kind of world.** It sings to a sphere of its own. *Fineness* says how fine the sphere's patterns are: at 2, a note draws what a note twice as high would draw at 1. The sea's share differs too. Neither can be heard.

| Choir | Fineness | Sea | Its worlds |
|---|---|---|---|
| Bells | 1 | 65% | In between, as in the reference test |
| Glass | 1.6 | 75% | Smaller, broken land with ragged coasts, often islands |
| Voices | 0.6 | 55% | Broader land with smooth coasts, often continents |

![Three rows of globes, for the choir alone, the lone voice of the listening test and test song 1. The top row shows regular islands for every choir. Below, bells on the left have medium-sized land, glass in the middle has smaller, broken land, and voices on the right have broad land.](choirs.jpg)

*Bells, glass and voices, each seen from two sides. In the top row the choir sings its own theme alone. Below, the same lone voice joins each of them.*

Before this, every choir had the same sphere, and the same lone voice gave nearly the same map with each: in four songs, land and sea agreed on 86% to 94% of the globe. Now they agree on 70% to 79%.

**Two themes.** Theme 1 suits the sphere's overtones, and theme 2 ordinary ones. Theme 0 is the chords of test song 1, and is only for tests. Each has 5 beats of opening and 40 more, and starts from the chord it comes home to. They are written in note names in `engine/src/theme.rs`.

Ordinary triads, halved, turned out to be harsh for the sphere's voices. Widely spaced ones are about as harsh as the random chords of the test songs, and close ones far harsher. The smoothest chords are stacks of √3 and √2, which are twelfths and octaves before halving. So theme 1 rests on such stacks and uses closer chords for tension. A search chose its notes from a sequence of bass notes and the shape of a melody, weighing harshness against how far the parts move. Overall it is about as harsh as random chords, because its tense chords offset its smooth ones. Theme 2 is an ordinary chorale in pure intervals.

**To make the files,** run `cargo run -p tools -- listen <folder>`. It makes two files for each choir: the whole theme alone, and the theme with a lone voice. The lone voice sings the same notes with every choir, with some that clash, a slide and a few quick taps.

**Speed.** On one thread in a cloud container, a minute of sound takes about 4 seconds. As WebAssembly it takes 7 to 9 seconds for a lone voice that sings most of the time, or 12% to 14% of the time there is. Twelve taps a second take about 20%. That depends on the browser doing several sums at once (SIMD), which every current browser can. Without it, the same test took 25 to 38 seconds. Real phones are slower and still untested.

## After the song

**Water and time.** The world is refined to a finer grid. Winds follow latitude, rain falls on windward slopes, and rivers run to the sea or to lakes. Then come erosion, ice and plants. All of it follows from the song.

**The echo in the water.** Come close to a river or a coast and you hear the phrase that carved it, as if through water.

**People.** They settle, follow rivers, cross seas and disappear. They hum the phrases of the place they live in. The engine asks for random numbers from outside, so tests can supply fixed ones. If you like a history, you can keep it: its random numbers are saved with the song.

## Look and sound

A starting point, for the owner to approve in step 2.2:

- The globe is the only object on the screen. The first screen has no explanation, only an invitation to touch.
- The working title is "Sing a world". It is only on the browser's tab, not on the page.
- The first page, from step 1.4, is plain. It has the globe, a line of words, the choirs and a few buttons. It doesn't show the singers yet.
- Singers are points of light around the sphere. The choir is pale gold, and the whole constellation turns to face you.
- Your voice has one colour of its own, used for nothing else. The echo spreads that colour from singer to singer.
- All sound is generated by the engine. We ship no samples, so there are no licences to track.

## How it's built

| Part | Language | Job |
|---|---|---|
| `engine/` | Rust | Songs, choir, land, sound and the ages |
| `tools/` | Rust | The `world` command, which draws, sings and measures songs, and the reference test |
| `web/` | TypeScript, WebGL2 | The site: globe, controls, saving, sharing. `web/src/messages.ts` says how its threads talk. `web/wasm/` is the engine's way into the browser |
| `songs/` | data | A test song and its fingerprints. The themes are in the engine |
| `voices/` | data | One file per contributor, from milestone 5 |
| `app/` | chosen in step 7.2 | The phone apps, phase 2 |
| `server/` | chosen in step 9.1 | Accounts and library, phase 3 |

**Rules for the engine.** It contains no browser code, no clock, no source of randomness, and none of the device's own maths functions. It is built without Rust's standard library, so using any of these by accident doesn't compile.

The last rule matters more than it looks. We ran 300,000 values each of sine, exponential, logarithm and power through Rust's built-in versions, once as a Linux program and once as WebAssembly, in Node and in Chromium. All four gave different bits. The `libm` package gave identical bits for all four, and so did a whole land calculation that used only `libm`. The automatic checks now compare a whole song's land, byte for byte, in Chromium, Firefox and WebKit, and on Intel and ARM processors. They also compare the sums before rounding, where the smallest difference in the maths shows. Real phones are still untested.

**Building for the browser.** `rustup target add wasm32-unknown-unknown` followed by a plain `cargo build` was enough. No extra tools were needed, and the test file was 56 KB. The whole engine is now about 360 KB, before compression. `esbuild` puts the TypeScript together.

**Speed.** Simple test code, not tuned for speed, on one thread in a cloud container. These are typical times for one half of a beat with the echo:

| Places on the globe | Linux program | WebAssembly in Chromium |
|---|---|---|
| 10,000 | 47 ms | 61 ms |
| 40,000 | 164 ms | 236 ms |

The engine now takes about 27 ms for a whole one-beat note at 10,242 places, landing and answer together, and about 50 ms in Chromium. Half of that goes into turning the choir, and about 3.5 ms into finding the answer.

Start the live land at 10,242 places, which is an evenly divided icosahedron. Seen from inside the choir, you always stand at the same spot. So much of the work can be done once, in advance, and then turned into place. Use a finer grid after the song ends, when nothing has to keep up with the music. Settle the size on real phones in step 1.5, before any links exist, because changing it later changes every world.

**Adding up exactly.** The engine rounds the stillness of each place to whole steps of 2⁻²⁰ before adding. Whole numbers give the same total in any order, so voices can join in any order, and a note can be taken out again without a trace.

**A song that is still being sung.** The engine keeps the time by counting the samples it has made, so a note starts on the tick on which it is first heard. A slide is kept in steps of a twentieth of a second, and the sound follows the same steps. So the song holds what was heard, to the nearest cent.

The land is always the land of the song so far, as if every note ended now. On every half-beat, and whenever a note starts or ends, the engine works out how much each pitch against each chord counts by now, and adds or takes away the difference. When the last note ends, this is exactly the land of the finished song. If the land falls behind, it skips to the latest news and loses nothing.

**Four threads.** The page draws. A second makes the sound, a third works out the choir's answers, and a fourth makes the land. None of them ever waits for another, so a slow land can't break the sound. In a cloud container, in Chromium, the land was never more than 0.2 seconds behind in the two whole songs that the tests sing, and the sound never more than 0.05.

**Sound and land run separately** and talk by messages. Shared memory between them would need server settings that GitHub Pages doesn't offer.

**Publishing.** Once a change to `main` has passed the checks, `.github/workflows/publish.yml` builds the page from it and puts it on GitHub Pages, at https://deluha.github.io/ainulindale/. That needs Pages to be turned on once, in the repository's settings. Browsers keep files from GitHub Pages for ten minutes. So everything but `index.html` lies in a folder named after its contents, and the files of two releases can't mix. The old folder is gone after a release. If a part doesn't load because of that, or for any other reason, the page asks to be reloaded.

**Measuring on a phone.** With `?measure` at the end of its address, the page shows how well it keeps up. It also makes the land of test song 1, compares it with the stored fingerprint and says how long that took. [TESTING.md](TESTING.md) explains each line and says how to test on phones and with people. The numbers stay on the screen. Nothing is sent.

**WebGL2, not WebGPU.** The browser in our cloud sessions runs WebGL2 as it is, and WebGPU only with special flags. Those sessions have no graphics card, so smoothness has to be judged on the owner's own devices.

**A song file** holds whole numbers only: the engine version, the theme, the choir, and for each note its singer, start, length, pitch, loudness, latitude and longitude. Pitch is in cents, and places are in hundredths of a degree. Time is in ticks, 240 to a beat, so changing the tempo doesn't change the land. A note that slides also keeps its pitch at each bend, and moves evenly in between. The singer is a number, so that a song can hold several lone voices later. The choir's answer isn't stored, because the engine works it out again. A hundred plain notes come to at most about 1,100 bytes. `engine/src/song.rs` describes the bytes.

There are limits, so that a broken or hostile file can't break the sums: 16,384 notes, about nine hours, and ten octaves either side of 55 Hz. A song outside them is refused as a whole. No note is ever quietly left out. The limits don't bound the time a song takes: a small file can still hold days of work. So the page must be able to stop a song from a link (step 2.4), and the checks need a limit of their own for a stranger's file (step 5.1).

A song's identity comes from these contents, so merging two devices means adding up their songs. Its name, the song it grew from and any kept histories are stored beside it and don't change its identity.

## What the tests showed

| Question | Answer |
|---|---|
| Does singing make believable worlds without random noise? | Yes. The choir alone gives a symmetrical crystal, and your voice breaks it into irregular coasts. Symmetry falls from 0.99 to 0.79 after 5 sung beats, 0.51 after 20 and 0.27 at the end |
| Does your voice change the land in a way that matters? | Yes. The largest river system was bigger than the choir's alone in 48 of 48 songs, and 5 times as big in the median song |
| Does it matter where you sing? | Yes. In 48 of 48 songs, the ground around the singing places ended up lower than average. Singing from one spot opened a sea there in 48 of 48 |
| Do low and high notes make different land? | Yes. With low notes, the land had less coast for its size in 47 of 48 songs, and the larger river system in 38 |
| Does it still work in a very long song, like the shared world? | Yes. After 200 notes, symmetry was close to 0 and the largest river system 8 to 11 times the crystal's, whether one voice sang them all or 40 voices sang five each. We tried 8 songs of each kind |
| Does the answer add anything to the land? | A little. It made the coasts smoother in 46 of 48 songs, and the largest river system bigger in 37. Its real work is in the sound |
| Does it matter whether a note is *wrong*? | **Hardly.** At the same pitch, the wrong note gave the bigger river system in 58 of 144 songs, the higher peak in 65 and the longer coast in 60. The typical difference was under 4%, and could be chance |
| Are flawed worlds, with your voice in them, richer in climates than the crystal? | **No.** In a crude climate model, only 1 of 48 was |

*"Wrong" and "right" were the harshest and the smoothest note within two semitones of the same random pitch, after removing the general trend that lower notes are harsher.*

**Tried, and didn't work:**

- *A choir that stands still.* It seemed to work in short tests of six notes. Over a whole song its pattern added up while the voice's averaged out, and the crystal came back: symmetry 0.92 at the end. So the choir now always faces you.
- *Letting the choir shape the land while you pause.* It went back to its starting position and added more crystal every time. Someone who sang only half the time ended with a symmetry of 0.95. So now only your notes count.
- *Letting the choir slide towards smoothness in small steps.* It got stuck. In the median case it removed none of the added harshness.
- *Choosing the answer from a prepared list of smooth chords.* It worked on smooth chords, but on the theme's real chords it did nothing for the harshest notes. Checking every combination fixed this.
- *Pushing the ground up where your voice clashes with the choir.* This was going to be a second land rule, so that harsh notes would raise mountains. Over about 600 short songs it did the opposite: the highest peak was about 11% lower. Rivers were about 14% bigger, but that wasn't worth a second rule.
- *Comparing the harshest note with the smoothest.* This made wrong notes look powerful. But the harshest notes were also about 21 semitones lower, and the difference came from that. Always compare notes at the same pitch.

## Reference test

Steps 1.1 and 1.2 rebuild this, so we know the engine behaves like the thing we tested. The test songs are random, but they come from a small generator, so everyone gets the same ones.

### Pitch and overtones

- Pitch is in cents above 55 Hz: `frequency = 55 × 2^(cents / 1200)`.
- Every voice has five overtones, k = 1 to 5, at `√(k(k+1)/2)` times its pitch. Overtone k has `0.72^(k−1)` times the voice's loudness.

### The sphere

- Patterns ℓ = 1 to 48. Pattern ℓ rings at `r(ℓ) = √(ℓ(ℓ+1)/2)`, in units of 55 Hz.
- An overtone of frequency `g` (same units), sung from place `s`, moves place `x` by the complex number `Σ c(ℓ) · P(ℓ, s·x)`. `P` is the Legendre polynomial, `s·x` is the cosine of the angle between the places, and `c(ℓ) = √(2ℓ+1) / (r(ℓ)² − g² + i·g·r(ℓ)/22)`. Scale the 48 values of `c` so that `Σ |c(ℓ)|² = 1`.
- Overtones at or above `r(48) = 34.2929` don't move the land. They still count for harshness. (The engine makes an exception for the lowest overtone of a voice, which then counts as `r(48)`. It never happens in this test.)
- The globe has 10,242 places. Start from an icosahedron with its corners at (0, ±1, ±φ), (±1, ±φ, 0) and (±φ, 0, ±1), where φ = (1+√5)/2, scaled to length 1. Five times, split every triangle into four by adding the middle of each edge, pushed out to the sphere. Places joined by an edge are neighbours.

### The choir

- A part's singers stand at every place you get by reordering three numbers and changing their signs, scaled to length 1. `(1, 0, 0)` gives 6 singers, `(1, 1, 1)` gives 8, `(1, 1, 0)` gives 12 and `(1, 2, 0.35)` gives 48.
- For each overtone, a part's movement is the sum over its singers, divided by the square root of their number, times the loudness of that overtone. Each part has loudness 1. The lone voice is one singer with loudness 2.
- The choir always faces the lone voice. Seen from inside the choir, the voice always stands at `(1, 2, 3)`, scaled to length 1. So for each sung note, take the singers' starting places and turn them by the shortest rotation that carries `(1, 2, 3)` to the place of the voice. While the choir is alone, nobody turns. (A voice exactly opposite has no single shortest rotation. Then the engine turns the choir half way round, in the plane that holds the z axis. It never happens in this test.)

### The test songs

- **Random numbers.** Start with `x = 12345`. Each draw replaces `x` with `48271·x mod 2147483647` and gives `x / 2147483647`, a number between 0 and 1. The songs follow one another in a single stream. The table uses songs 1 to 48.
- **A song** is five beats of choir alone, then 40 sung beats. Each beat has one chord, and each sung beat has one lone note that fills it.
- **Scale steps:** 0, 249, 351, 442, 600, 793, 951, 1084, 1393. A draw `u` picks step number `⌊9u⌋`, counting from 0.
- **A chord** takes five draws. The first picks the root, which is half of a scale step. The other four pick one step each, and the notes are `root + 1551·o + step`, for o = 0, 1, 1 and 2 in that order. The middle two can be the same. Sort them. The lowest goes to the part with 6 singers, then 8, 12 and 48.
- **A lone note** takes four more draws, straight after its chord: `u`, `a`, `b` and `c`.
- **Its pitch** is `1300 + 2900u` cents. "Low" notes are `1300 + 1000u` instead, and "high" notes `3200 + 1000u`. The "harshest" note is the one that is harshest together with that chord, from 1300 to 4200 in steps of 20.
- **Its place.** In the first sung beat, `z = 2a − 1` and the longitude is `2πb`, measured from the x axis towards the y axis. `c` isn't used. In each later one, add `2.6·(a − ½)`, `2.6·(b − ½)` and `2.6·(c − ½)` to the three coordinates of the last place, and scale back to length 1.
- **"Right" and "wrong" notes** compare harshness at the same pitch. Take the random note, moved into 1500 to 4000 cents if it lies outside. Among 1300, 1320 and so on up to 4200, look at the notes within 200 cents of it, and subtract a straight-line fit from their harshness, because lower notes are harsher in general. The smoothest that remains is the right note and the harshest is the wrong one.
- **Staying in one spot:** in each later beat, add `0.35·(a − ½)` and so on to the *first* place, and scale back to length 1.
- **Ordinary voices,** for comparison: overtones at 1, 2, 3, 4 and 5 times the pitch, scale steps 0, 204, 316, 386, 498, 702, 814, 884 and 1018, 1200 cents in place of 1551, and an echo 1200 cents below instead of 951.

### Harshness

- For two overtones at `f1 ≤ f2` Hz, with `d = f2 − f1` and `s = 0.24 / (0.0207·f1 + 18.96)`: `K = e^(−3.51·s·d) − e^(−5.75·s·d)`.
- The harshness of a group of voices is the sum, over every pair of overtones counted once, of `K` times the smaller of the two loudnesses. Pairs within the same voice count too. Every voice has loudness 1 here, including the lone voice.

### The answer and the echo

- Each part may move by −400 to +400 cents in steps of 25. Choose the combination that is least harsh together with the lone note. The parts must stay in order and at least 120 cents apart, and at least 60 cents from the lone note. If the best isn't better than the original chord, the choir stays put, even where the original breaks these spacing rules.
- The next beat starts from its own chord, not from the answer.
- Echo: the parts with 8, 12 and 48 singers each also sing the lone note at loudness 1.4, and the note 951 cents below it at loudness 1.0. Weight each singer's echo by `e^(2.2·(cos a − 1))`, where `a` is the angle from the singer, after turning, to the lone voice. Scale a part's weights so that their squares add up to its number of singers. The singers' own notes have no weights. The echo has the usual overtones, and doesn't count towards harshness.

### The land

- Every beat has two halves, which count the same. While the choir is alone, both halves are just the choir. In a sung beat, the first half is *landed*: the choir and the lone voice. The second is *answered*: the moved choir, the lone voice and the echo.
- Movement at a place, `E`: go through all overtones from the lowest up. Each one not yet used forms a group with all unused ones within 0.6 Hz of it. Add up each group as complex numbers, then sum the squared sizes of the groups.
- Stillness of a half: `−ln(E / (average of E over all places) + 0.15)`.
- The height of a place is the sum of its stillness over all halves, shifted and scaled so that all places together average 0 with a standard deviation of 1.
- The sea covers the lowest 65% of places (this is the sphere of the bells), so sea level is the 65% quantile. Heights are measured from there, and the sea floor has negative ones.
- All versions of a song share its chords and places. "Choir alone" sings the same 45 chords without the lone voice, and never turns. In "unanswered", both halves of a sung beat are the landed one.

### Measures

- **Symmetry:** the correlation, over all places and with the sea floor included, between the height at (x, y, z) and the height at the place nearest to (−y, x, z). That is a quarter turn about the z axis.
- **Largest river system:** start from all sea places that touch land, counted at sea level. Repeatedly take the lowest place reached so far and reach its unvisited neighbours. A neighbour lower than the place it was reached from counts as level with it. Each land place drains to the place it was reached from. The result is the largest number of places upstream of any one land place, itself included, divided by 10,242 and times 510, in million km².
- **Highest peak:** 1.3 times the greatest height, read as kilometres. The 1.3 is arbitrary.
- **Largest landmass:** the biggest piece of land connected through neighbours, as a share of all land.
- **Coast:** the number of pairs of neighbours where one is land and the other sea, divided by the number of land places. Ragged coasts and small islands make it larger. With the choir alone, a few places lie exactly at sea level, so the third decimal can vary.
- **Ground where you sing:** the average height of all places within 15 degrees of you, measured from the globe's average instead of from sea level, then averaged over your notes. The whole globe comes out at 0.
- **Wrongness removed:** `(landed − answered) / (landed − best)`, in harshness. "Best" is the least harsh note against the original chord, from 1300 to 4200 cents in steps of 20. Leave out notes where landed is at most 1.05 times best.
- **Worst tenth:** the 10th percentile of wrongness removed, over all notes of all songs.
- **Number of climates:** `e^H`, where `H` is the entropy of how the land divides over 12 climates. These are four temperature bands, split at −6, 4 and 17 °C, times three bands of rainfall. The temperature is `28 − 46·sin²(latitude)`, less 6.5 °C for every kilometre of height. Our rainfall model was crude, so step 3.4 uses the engine's own.

### Results

Medians over songs 1 to 48. An engine that follows this recipe should come within 3% of them. Storing the songs as whole numbers moves them by up to 2%. In a single song, the river system and the landmass can jump when a thin strip of land appears or disappears.

| | Symmetry | Largest river system (million km²) | Highest peak (km) | Largest landmass | Coast | Ground where you sing |
|---|---|---|---|---|---|---|
| Choir alone | 0.995 | 0.797 | 1.333 | 2.2% | 0.862 |  |
| Random note, unanswered | 0.311 | 3.137 | 3.267 | 47.6% | 0.692 | −0.459 |
| Random note, answered | 0.271 | 4.208 | 3.133 | 58.5% | 0.633 | −0.486 |
| Low note, answered | 0.213 | 5.403 | 2.979 | 51.1% | 0.510 | −0.383 |
| High note, answered | 0.319 | 4.008 | 3.206 | 74.8% | 0.691 | −0.545 |
| Random note, answered, from one spot | −0.076 | 3.486 | 1.546 | 63.1% | 0.496 | −3.303 |

The engine gives the same numbers to three decimals, apart from the choir's coast, which came out at 0.859. It also matches the table of [wrongness removed](#the-answer) to the percent, and meets every [target](#targets). With the songs stored as whole numbers, the third row moves by less than 2%.

If they don't match, start with song 1. Its first chord is 1126.5, 2677.5, 3119.5 and 3719.5 cents. Its first lone note is 3988.87 cents, sung from (0.6571, −0.4879, 0.5746) against 566.5, 2759.5, 3068.5 and 4177.5. The choir answers with 441.5, 2434.5, 3393.5 and 4577.5, and harshness falls from 1.5656 to 0.8788. The whole song gives:

| | Symmetry | Largest river system (million km²) | Highest peak (km) | Largest landmass | Coast | Ground where you sing |
|---|---|---|---|---|---|---|
| Choir alone | 0.995 | 0.747 | 1.335 | 2.2% | 0.897 |  |
| Random note, unanswered | 0.280 | 2.639 | 2.432 | 56.5% | 0.664 | −0.524 |
| Random note, answered | 0.240 | 2.838 | 2.584 | 88.2% | 0.598 | −0.602 |

We tested this description too. A second agent rebuilt it from the text alone, without seeing our program. For songs 1 to 4 it got the same numbers to three decimals, in all four versions we compared. We then cleared up the phrases it had to guess at.

### Targets

The table checks an engine that follows the recipe exactly. The targets are for changing it, such as a new choir in step 1.3 or a new grid in step 1.5. Use songs 1 to 48 again.

1. **The choir alone makes a crystal:** median symmetry of at least 0.98.
2. **Your voice breaks it, to the end of the song:** median symmetry of at most 0.6.
3. **Your voice matters:** a larger river system than the choir's alone in at least 45 songs, and at least 3 times larger in the median song.
4. **Where you sing matters:** the ground where you sing is below average in at least 45 songs.
5. **How high you sing matters:** less coast with low notes than with high ones in at least 40 songs.
6. **The answer works:** a median of at least 75% of the wrongness removed, for random and for harshest notes, and at least 40% in the worst tenth for the harshest.

All three [choirs](#the-sound) meet all six. `cargo run -p tools -- targets` prints this table. The voices are the ordinary ones described [above](#the-test-songs).

| Choir | Symmetry, alone | Symmetry, sung | Songs with larger rivers | How much larger, median | Songs with low ground where you sing | Songs with less coast when low | Random note: median, worst tenth | Harshest note: median, worst tenth |
|---|---|---|---|---|---|---|---|---|
| Bells | 0.995 | 0.271 | 48 | 5.4 times | 48 | 47 | 97%, 52% | 81%, 54% |
| Glass | 0.993 | 0.281 | 48 | 10.6 times | 48 | 45 | 99%, 49% | 83%, 54% |
| Voices | 0.996 | 0.284 | 48 | 10.4 times | 48 | 48 | 117%, 64% | 84%, 56% |

We also tried the same songs over each choir's own theme, instead of random chords. The land meets targets 1 to 5 with every choir. Target 6 is a near miss with theme 1. The answer removes a median of 72.3% from random notes with bells and 72.1% with glass. From the harshest notes it removes 74.6% with bells and 77.6% with glass. The target is 75% for both kinds. Theme 2 meets all six.

## Names and rights

The project is loosely inspired by the Ainulindalë from J. R. R. Tolkien's *The Silmarillion*. It isn't affiliated with or endorsed by the Tolkien Estate.

- No text, names or characters from the books appear in the software, apart from the project's name and the credit. Our MIT licence can't cover them.
- We couldn't open the Estate's website while planning, so its rules on invented names are unchecked. Start from its [FAQ](https://www.tolkienestate.com/frequently-asked-questions-and-links/). This matters for the repository's name, and more for a name in an app store.

## Related work

A few searches found neighbours, but nothing that does this:

- [Terrain from audio spectra](https://www.researchgate.net/publication/320585047_Audio_Spectrum-based_Height-map_Approach_to_Generate_Multipurpose_Procedural_Terrains): flat landscapes made from recordings.
- [Proteus](https://en.wikipedia.org/wiki/Proteus_(video_game)): an island where everything you pass adds to the music.
- [Excavara](https://zinstrel.substack.com/p/this-video-game-turns-ai-songs-into): a game about digging mines generated from songs.
- [Herbie Hancock on Miles Davis](https://www.openculture.com/2016/04/what-miles-davis-taught-herbie-hancock-about-mistakes-and-improvising.html): Hancock played a wrong chord, and Davis played notes that made it right. The choir's answer is that story as an algorithm.

## Open questions

1. **Does it sound beautiful?** The owner kept all three choirs. Step 1.5 asks people who don't know the project.
2. **Does the choir move too much?** Four semitones for every note may feel restless, and the choir may keep drifting to the same few smooth chords. It could move only for long or loud notes and just echo the rest, or prefer smaller moves when they are nearly as good.
3. **Do people hear that the choir is answering them?**
4. **Do they like that a sea opens where they sing?** They may expect land to rise there. Watch for it in step 1.5.
5. **Does the crystal break fast enough?** It takes about ten sung beats to bring its symmetry down to 0.6. If people who sing only a little are disappointed, let the theme count for less.
6. **How do several lone voices work together?** Untested. The search can handle them, because each voice only adds to the tables. But the choir can only face one of them, perhaps whoever sang last.
7. **Are flawed worlds richer in any way we can measure?** Step 3.4 asks again with a better climate.
