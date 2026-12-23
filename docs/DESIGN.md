# Design

This is the detail behind the [roadmap](../ROADMAP.md): what we are building, how it works, and what has been tested. Nothing is built yet. "Tested" means a throwaway simulation run while planning, on 23 December 2026. The [reference test](#reference-test) gives the exact settings, so the results can be repeated.

## The idea

You sing a world into being, and you can't ruin it.

It opens on a dark, silent sphere. A choir begins, and land gathers wherever the sound leaves the sphere still. On its own, the choir makes a perfect world: a crystal of identical little islands. Then you get a voice. Whatever you sing, your notes are never blocked, corrected or removed. The choir moves to a harmony where your note belongs, and the crystal breaks into coasts, mountains and great rivers. When the song ends, the world's history begins.

The project is loosely inspired by the Ainulindalë, where music makes the world and the discord in it becomes part of something larger. We turn that idea into how the software works. We don't retell the story.

## A song from start to finish

1. **Dark.** One touch starts the sound.
2. **Theme**, about 20 seconds. The choir sings alone and the crystal world forms.
3. **Your voice**, about 80 seconds. Touch the globe to choose where you sing from, and slide to bend the pitch. A keyboard works too, and later your real voice. The choir answers within the beat, and the land changes as you sing.
4. **Close**, about 10 seconds. The choir settles on one last chord around your final note. Then silence.
5. **The ages.** Rain, rivers, erosion, ice, plants and people. Turn the globe, move through time, and touch any place to hear the moment that shaped it.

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
| Landing | The moment your note sounds against the choir, before it answers |
| Answer | The choir moving to a chord where your note belongs |
| Echo | The singers nearest to you taking up your note |
| Harshness | How much notes grate on each other when heard together |
| Stillness | How little a place moves. Land gathers there |

## How singing becomes land

A sphere rings like a bell. It has its own natural pitches, and a note sets off the patterns whose pitches are closest to it.

One rule turns that into land. **Land gathers where the sphere is still,** and the sea fills the places that move most. Sand does the same on a vibrating plate, which is how [Chladni figures](https://en.wikipedia.org/wiki/Ernst_Chladni) form.

Two things you do shape the land:

- **Where you stand.** The singers stand in a perfectly regular arrangement, so the choir alone always makes a symmetrical world. You stand wherever you like, so any note of yours breaks the symmetry.
- **How high you sing.** Low notes make broad patterns, which become continents. High notes make fine ones, which become scattered islands.

Whether your note is right or wrong makes no clear difference to the land. A wrong note is worth as much as a right one.

Each beat has two halves. In the first, your note lands. In the second, the choir has answered. The land records both.

Because the land is a sum over moments, we can always work out which moment did the most at any place. That is what makes "touch a mountain and hear it" possible.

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

When your note lands, each of the choir's four parts may move by up to four semitones. The choir checks every combination in quarter-semitone steps, about 1.2 million of them, and takes the least harsh one. That is cheap, because harshness is a sum over pairs of voices: work out a small table for each pair, then add the tables up.

"Wrongness removed" says how well this works. 0% means your note is as harsh as when it landed. 100% means it is as smooth as the best note you could have sung instead. It can pass 100%, because the choir also smooths its own chord as it moves.

| Each part may move up to | Random note: median | Worst tenth | Harshest note: median | Worst tenth |
|---|---|---|---|---|
| 2 semitones | 64% | 0% | 52% | 22% |
| 3 semitones | 82% | 29% | 69% | 46% |
| 4 semitones | 102% | 48% | 81% | 55% |

*48 random songs of six chords each. "Worst tenth" means that one note in ten did no better than this.*

Ordinary voices in an ordinary scale did at least as well: 121% and 70% for random notes at four semitones, 85% and 57% for the harshest. They made land just as well: in 24 songs, the largest river system beat the choir's alone every time. So ordinary tuning is a real fallback if the sphere's own scale doesn't sound good.

After the answer, the singers nearest to you echo your note from where they stand. So you are always answered, even when the choir has no better chord to move to.

Voices glide between notes and swell in gently. That suits a choir, and it hides small delays.

## After the song

**Water and time.** The world is refined to a finer grid. Winds follow latitude, rain falls on windward slopes, and rivers run to the sea or to lakes. Then come erosion, ice and plants. All of it follows from the song.

**The echo in the water.** Come close to a river or a coast and you hear the phrase that carved it, as if through water.

**People.** They settle, follow rivers, cross seas and disappear. They hum the phrases of the place they live in. The engine asks for random numbers from outside, so tests can supply fixed ones. If you like a history, you can keep it: its random numbers are saved with the song.

## Look and sound

A starting point, for the owner to approve in step 2.2:

- The globe is the only object on the screen. The first screen has no explanation, only an invitation to touch.
- Singers are points of light around the sphere. The choir is pale gold.
- Your voice has one colour of its own, used for nothing else. The echo spreads that colour from singer to singer.
- All sound is generated by the engine. We ship no samples, so there are no licences to track.

## How it's built

| Part | Language | Job |
|---|---|---|
| `engine/` | Rust | Songs, choir, land, sound and the ages |
| `web/` | TypeScript, WebGL2 | The site: globe, controls, saving, sharing |
| `songs/` | data | Themes and test songs |
| `voices/` | data | One file per contributor, from milestone 5 |
| `app/` | chosen in step 7.2 | The phone apps, phase 2 |
| `server/` | chosen in step 9.1 | Accounts and library, phase 3 |

**Rules for the engine.** It contains no browser code, no clock, no source of randomness, and none of the device's own maths functions.

The last rule matters more than it looks. We ran 300,000 values each of sine, exponential, logarithm and power through Rust's built-in versions, once as a Linux program and once as WebAssembly, in Node and in Chromium. All four gave different bits. The `libm` package gave identical bits for all four, and so did a whole land calculation that used only `libm`. Safari, Firefox and phone processors are still untested.

**Building for the browser.** `rustup target add wasm32-unknown-unknown` followed by a plain `cargo build` was enough. No extra tools were needed, and the test file was 56 KB.

**Speed.** Simple test code, not tuned for speed, on one thread in a cloud container. These are typical times for one half of a beat with the echo:

| Places on the globe | Linux program | WebAssembly in Chromium |
|---|---|---|
| 10,000 | 47 ms | 61 ms |
| 40,000 | 164 ms | 236 ms |

Start the live land at 10,242 places, which is an evenly divided icosahedron. The singers never change places, so much of the work can be done once in advance. Use a finer grid after the song ends, when nothing has to keep up with the music. Settle the size on real phones in step 1.5, before any links exist, because changing it later changes every world.

**Sound and land run separately** and talk by messages. Shared memory between them would need server settings that GitHub Pages doesn't offer.

**WebGL2, not WebGPU.** The browser in our cloud sessions runs WebGL2 as it is, and WebGPU only with special flags. Those sessions have no graphics card, so smoothness has to be judged on the owner's own devices.

**A song file** holds whole numbers only: the engine version, the theme, and for each of your notes its start, length, pitch, loudness, latitude and longitude. A note that slides also keeps its pitch at each bend. The choir's answer isn't stored, because the engine works it out again. A song's identity comes from its contents, so two devices can always merge their songs without conflicts. A hundred notes come to about 1,000 bytes.

## What the tests showed

| Question | Answer |
|---|---|
| Does singing make believable worlds without random noise? | Yes. The choir alone gives a symmetrical crystal, and a lone voice breaks it into irregular coasts |
| Does the lone voice change the land in a way that matters? | Yes. With the answer, the largest river system was bigger than the choir's alone in 48 of 48 songs, and 4 times as big in the median song |
| Does the answer add anything to the land? | Yes. It made the largest river system bigger than the unanswered voice did in 42 of 48 songs |
| Do low and high notes make different land? | Yes. The largest landmass was bigger with low notes in 45 of 48 songs |
| Does it take a *wrong* note? | **No.** At the same pitch, the wrong note gave the bigger river system in 31 of 48 songs and the higher peak in 23. That could be chance |
| Are flawed worlds, with your voice in them, richer in climates than the crystal? | **No.** In a crude climate model, only 2 of 48 were. They did have a little more land beside rivers, in 39 of 48 |

*"Wrong" and "right" were the harshest and the smoothest note within two semitones of the same random pitch, after removing the general trend that lower notes are harsher.*

**Tried, and didn't work:**

- *Letting the choir slide towards smoothness in small steps.* It got stuck. In the median case it removed none of the added harshness.
- *Choosing the answer from a prepared list of smooth chords.* It worked on smooth chords, but on the theme's real chords it did nothing for the harshest notes. Checking every combination fixed this.
- *Pushing the ground up where your voice clashes with the choir.* This was going to be a second land rule. It made the mountains lower, and leaving it out lost nothing.
- *Comparing the harshest note with the smoothest.* This made wrong notes look powerful. But the harshest notes were also about 21 semitones lower, and the difference came from that. Always compare notes at the same pitch.

## Reference test

Step 1.1 rebuilds this, so we know the engine behaves like the thing we tested. The songs are random, so new ones give slightly different numbers. The targets allow for that.

### Pitch and overtones

- Pitch is in cents above 55 Hz: `frequency = 55 × 2^(cents / 1200)`.
- Every voice has five overtones, k = 1 to 5, at `√(k(k+1)/2)` times its pitch. Overtone k has `0.72^(k−1)` times the voice's loudness.

### The sphere

- Patterns ℓ = 1 to 48. Pattern ℓ rings at `r(ℓ) = √(ℓ(ℓ+1)/2)`, in units of 55 Hz.
- An overtone of frequency `g` (same units), sung from place `s`, moves place `x` by the complex number `Σ c(ℓ) · P(ℓ, s·x)`. `P` is the Legendre polynomial, `s·x` is the cosine of the angle between the places, and `c(ℓ) = √(2ℓ+1) / (r(ℓ)² − g² + i·g·r(ℓ)/22)`. Scale the 48 values of `c` so that `Σ |c(ℓ)|² = 1`.
- Overtones at or above `r(48) = 34.29` don't move the land. They still count for harshness.
- The test used 8,000 places on a spiral. Place n, counting from 0, has `z = 1 − 2(n+½)/8000` and longitude `π(1+√5)(n+½)`.

### The choir

- A part's singers stand at every place you get by reordering three numbers and changing their signs, scaled to length 1. `(1, 0, 0)` gives 6 singers, `(1, 1, 1)` gives 8, `(1, 1, 0)` gives 12 and `(1, 2, 0.35)` gives 48.
- For each overtone, a part's movement is the sum over its singers, divided by the square root of their number, times the loudness of that overtone. Each part has loudness 1. The lone voice is one singer with loudness 2.

### A random song

- Six moments, each with one chord and one lone note.
- Scale steps: 0, 249, 351, 442, 600, 793, 951, 1085, 1393. (1084 would be more exact than 1085, but this is what we ran.)
- For each chord, pick a root: half of a random scale step. The four notes are `root + 1551·o + a random scale step`, for o = 0, 1, 1 and 2, with a new step for each note. The middle two can be the same. Sort them. The lowest goes to the part with 6 singers, then 8, 12 and 48.
- The lone voice starts at a random place. Before every moment, the first included, add a normally distributed number with a standard deviation of 0.75 to each of its three coordinates and scale back to length 1.
- Its note is random, evenly spread from 1300 to 4200 cents. "Low" notes are spread from 1300 to 2300 instead, and "high" notes from 3200 to 4200. The "harshest" note is the one that is harshest together with that chord, from 1300 to 4200 in steps of 20.

### Harshness

- For two overtones at `f1 ≤ f2` Hz, with `d = f2 − f1` and `s = 0.24 / (0.0207·f1 + 18.96)`: `K = e^(−3.51·s·d) − e^(−5.75·s·d)`.
- The harshness of a group of voices is the sum, over every pair of overtones, of `K` times the smaller of the two loudnesses. Pairs within the same voice count too. Every voice has loudness 1 here, including the lone voice.

### The answer and the echo

- Each part may move by −400 to +400 cents in steps of 25. Choose the combination that is least harsh together with the lone note. The parts must stay in order and at least 120 cents apart, and at least 60 cents from the lone note. If the best isn't better than the original chord, the choir stays put, even where the original breaks these spacing rules.
- The next moment starts from its own chord, not from the answer.
- Echo: the parts with 8, 12 and 48 singers each also sing the lone note at loudness 1.4, and the note 951 cents below it at loudness 1.0. Weight each singer by `e^(2.2·(cos a − 1))`, where `a` is the angle to the lone voice, and scale a part's weights so that their squares add up to its number of singers. The echo doesn't count towards harshness.

### The land

- Each moment has two halves. *Landed* is the choir and the lone voice. *Answered* is the moved choir, the lone voice and the echo.
- Movement at a place, `E`: go through the overtones voice by voice: the choir's parts, the lone voice, then the echo. Each overtone not yet used forms a group with all unused ones within 0.6 Hz of it. Add up each group as complex numbers, then sum the squared sizes of the groups.
- Stillness of a half: `−ln(E / (average of E over all places) + 0.15)`.
- The height of a place is the sum of its stillness over all halves, shifted and scaled so that all places together average 0 with a standard deviation of 1.
- The sea covers the lowest 65% of places, so sea level is the 65% quantile. Heights are measured from there, and the sea floor has negative ones.
- "Choir alone" is the unmoved choir only. "Unanswered" uses the landed halves only.

### Measures

- **Symmetry:** the correlation between all heights, sea floor included, and the same heights after a quarter turn about the z axis. Use the nearest place.
- **Largest river system:** the neighbours of a place are the six places nearest to it. Start from all sea places that touch land, counted at sea level. Repeatedly take the lowest place reached so far and reach its unvisited neighbours. A neighbour lower than the place it was reached from counts as level with it. Each land place drains to the place it was reached from. The result is the largest area upstream of any one land place, itself included, as a share of the sphere, times 510, in million km².
- **Highest peak:** 1.3 times the greatest height, read as kilometres. The 1.3 is arbitrary.
- **Largest landmass:** the biggest piece of land connected through those neighbours, as a share of all land.
- **Wrongness removed:** `(landed − answered) / (landed − best)`, in harshness. "Best" is the least harsh note available against the original chord, from the same steps of 20 cents. Leave out moments where landed is within 5% of best.

### Results

Medians over 48 random songs:

| | Symmetry | Largest river system (million km²) | Highest peak (km) | Largest landmass | Wrongness removed: median | Worst tenth |
|---|---|---|---|---|---|---|
| Choir alone | 1.00 | 0.77 | 1.5 | 4% | | |
| Random note, unanswered | 0.73 | 1.94 | 2.5 | 46% | | |
| Random note, answered | 0.63 | 3.12 | 2.5 | 42% | 102% | 48% |
| Low note, answered | 0.34 | 3.31 | 2.5 | 74% | | |
| High note, answered | 0.74 | 1.85 | 2.3 | 27% | | |
| Harshest note, answered | | | | | 81% | 55% |

We also had a second version written from this text alone, by a second agent that never saw the first one's code. On 600 other songs it came out close to this table and met all four targets.

### Targets

The engine must reach these on at least 32 new random songs. When we drew 32 songs at random from our own 48, each target was met more than 99% of the time, so a miss is more likely a mistake than bad luck.

1. Choir alone: median symmetry of at least 0.98.
2. Random note, answered, against choir alone: a larger river system in at least 30 of 32 songs, and at least 2.5 times larger in the median song.
3. Low note against high, both answered: a bigger largest landmass in at least 26 of 32 songs.
4. Wrongness removed: a median of at least 75% for random and for harshest notes, and at least 40% in the worst tenth for the harshest.

## Names and rights

The project is loosely inspired by the Ainulindalë from J. R. R. Tolkien's *The Silmarillion*. It isn't affiliated with or endorsed by the Tolkien Estate.

- No text, names or characters from the books appear in the software. Our MIT licence can't cover them.
- We couldn't open the Estate's website while planning, so its rules on invented names are unchecked. Start from its [FAQ](https://www.tolkienestate.com/frequently-asked-questions-and-links/). This matters for the repository's name, and more for a name in an app store.

## Related work

A few searches found neighbours, but nothing that does this:

- [Terrain from audio spectra](https://www.researchgate.net/publication/320585047_Audio_Spectrum-based_Height-map_Approach_to_Generate_Multipurpose_Procedural_Terrains): flat landscapes made from recordings.
- [Proteus](https://en.wikipedia.org/wiki/Proteus_(video_game)): an island where everything you pass adds to the music.
- [Excavara](https://zinstrel.substack.com/p/this-video-game-turns-ai-songs-into): a game about digging mines generated from songs.
- [Herbie Hancock on Miles Davis](https://www.openculture.com/2016/04/what-miles-davis-taught-herbie-hancock-about-mistakes-and-improvising.html): Hancock played a wrong chord, and Davis played notes that made it right. The choir's answer is that story as an algorithm.

## Open questions

1. **Does it sound beautiful?** Nobody has heard it yet. Steps 1.3 and 1.5 decide.
2. **Does the choir move too much?** Four semitones on every beat may feel restless, and the choir may keep drifting to the same few smooth chords. It could move only for long or loud notes and just echo the rest, or prefer smaller moves when they are nearly as good.
3. **Do people hear that the choir is answering them?**
4. **How should free timing count?** In the tests, every note filled exactly one beat. Real singing won't. A first rule: count each stretch of sound by how long it lasts.
5. **Are flawed worlds richer in any way we can measure?** Step 3.4 asks again with a better climate.
