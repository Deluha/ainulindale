# Roadmap

You sing a world into being, and you can't ruin it. A choir sings a perfect, symmetrical world. You join in, however well or badly, and the choir answers every note until it belongs. The land breaks into coasts, mountains and great rivers, and then its history begins.

How it works and what has been tested is in the [design document](docs/DESIGN.md). This file is the order of work.

## Status

- **Planning finished on 23 December 2026.** Milestone 1 has begun.
- **Next step:** [1.5, in front of people](#milestone-1-one-song-worth-singing-into). Everything the owner doesn't have to do is ready. What is left is in [TESTING.md](docs/TESTING.md).

| Phase | What people get | Milestones |
|---|---|---|
| **1. The browser version** | Sing a world, explore it and share it by link. Free, with no server and no accounts | 1 to 6 |
| **2. The phone apps** | The same on Android and iOS, with faster sound and things only a phone can do | 7 and 8 |
| **3. The web tool** | Accounts, a library of your songs and worlds on every device, an editor, and sharing | 9 to 12 |

## Working from this file

1. Start at the first unticked step. Do one step at a time.
2. Read the parts of the design document it touches, especially the promises.
3. Tick a step only when its *Done when* is true and all tests pass. A step without one is done when what it describes works and has tests. If a result differs from the design document, correct the document in the same change.
4. Steps marked **Owner** need the project owner. Ask, then wait. So does any check on a real phone, because dev sessions don't have one.
5. Don't pass a **Stop and decide** until the owner says so.
6. Add decisions and surprises to the [log](#decision-log).

## What later phases need from Phase 1

Each of these is cheap to do from the start and expensive to add later.

| From the start | Because |
|---|---|
| Store only the song, never the land | A song is about a kilobyte, so links, phones and accounts can all carry it |
| Keep browser code out of the engine | The apps run the same engine directly, and so might a server |
| Write the engine's version into every song | A saved world must look the same years later |
| Take a song's identity from its contents | Merging two devices just means adding up their songs |
| Let a song hold more than one lone voice | The shared world, layers and singing together all need it |
| Let each note shape the land on its own, whatever came before it | One note can be edited, and voices can join in any order, without disturbing the rest |
| Send all sound through one small interface | The apps replace the browser's sound with the phone's own |
| Design for touch and small screens first | The apps can reuse every screen |
| Load nothing from other sites | It works offline, and the stores' privacy forms stay simple |
| Never keep a recording of anyone's voice | Less to protect, and less to moderate in Phase 3 |

## Phase 1: the browser version

### Milestone 1: one song worth singing into

The smallest version in which your voice, the choir's answer and the land all work together. It tells us whether the idea moves people.

- [x] **1.1 The land.** Set up the project, its tests and automatic checks. Build the song format, the choir that turns to face you, and the land rule. Add a command that turns a song file into a picture.\
  *Done when* the numbers for "choir alone" and "random note, unanswered" come within 3% of the design document's [table](docs/DESIGN.md#results), and one song gives identical bytes on Linux and in a browser.
- [x] **1.2 The answer.** The choir checks every chord within reach, moves, and echoes your note. The land records both the landing and the answer.\
  *Done when* the rest of that table comes within 3% too, and 10,000 random performances never change or lose a sung note.
- [x] **1.3 The sound.** Build the voices, write a theme, and add a command that turns a song into an audio file. Make three different choirs, one of them with ordinary tuning. Make a file of each singing alone, and of each answering a lone voice.\
  **Owner:** listen on headphones and pick one, or none.\
  The owner kept all three, and suggested that their worlds differ too.\
  *Done when* one is picked and meets the design document's [targets](docs/DESIGN.md#targets). **If none is beautiful, stop and rework the sound.** Nothing after this can make up for it.
- [x] **1.4 The instrument, plainly drawn.** One page with the globe, the theme and your voice. Touch to choose where you sing from and slide to bend the pitch. The land grows as you sing.\
  Let people choose any of the three choirs.\
  *Done when* a whole song can be sung by touch on a 360-pixel-wide screen and with only a keyboard, the land keeps up with every half-beat without breaking the sound, and replaying a performance gives the same land.
- [ ] **1.5 In front of people.** Publish it with GitHub Pages, under a plain working title. Measure speed and sound delay on a real Android phone and an iPhone. Then settle the size of the land's grid for good, and run the targets again.\
  **Owner:** turn on GitHub Pages in the repository's settings, run the checks on the phones, then watch five people who don't know the project try it, without helping them. [TESTING.md](docs/TESTING.md) has a checklist for both.

**Stop and decide here.** Carry on only if at least three of the five start a second song without being asked, can say in their own words that the choir changed because of them, and like how it sounds. If not, rework the sound, the timing of the answer or the controls, and test again.

### Milestone 2: a world that remembers, and a public preview

- [ ] **2.1 Every place knows its song.** Touch a place to hear the moment that shaped it most, and see that moment on the song's timeline.\
  *Done when* the moments' contributions add up to the height of every place, and the moment played is the largest of them.
- [ ] **2.2 The look.** Sea, light and air, the singers, and the pattern visibly breaking as you sing.\
  *Done when* the **owner** approves it on their own phone and computer.
- [ ] **2.3 Your real voice.** Sing through the microphone. Pitch is found on the device, and nothing is recorded or sent. Suggest headphones, so the choir isn't heard as you. iPhones [turn playback down](https://bugs.webkit.org/show_bug.cgi?id=218012) while the microphone is open, so test that early.\
  *Done when* synthetic test voices are followed to within 30 cents, the **owner** has sung a whole song with it on a phone, and a phone that can't do it well says so.
- [ ] **2.4 Saving and sharing.** Songs are kept in the browser, and any song can be saved as a file, because Safari can [delete a site's data](https://webkit.org/blog/10218/full-third-party-cookie-blocking-and-more/) after seven days of browsing without a visit. A link carries a whole song.\
  **Owner:** settle the name and the web address first, because links and saved songs depend on them. Check the Tolkien Estate's rules on names.\
  *Done when* a link opens the same land on a phone and a computer, and a song of 100 plain notes fits in 1,500 characters.
- [ ] **2.5 Public preview, version 0.1.** A README with a short recording and a credit to the inspiration, and feedback through GitHub issues. Say plainly that links may change before 1.0.\
  *Done when* the **owner** has approved it and it is public at its permanent address.

### Milestone 3: rain, rivers and time

- [ ] **3.1 Rain and rivers.** When the song ends, the world is refined to a finer grid and gets wind, rain, rivers and lakes.\
  *Done when* every river runs downhill to a lake or the sea, and one song gives the same rivers on every device.
- [ ] **3.2 Ages pass.** Erosion, ice and plants. One slider runs through the song and on through the ages.\
  *Done when* erosion moves ground without creating or losing any, and the slider is smooth on a phone.
- [ ] **3.3 The echo in the water.** Come close to a river or a coast and hear the phrase that carved it.
- [ ] **3.4 Are flawed worlds richer?** Repeat the design document's count of climates with the real rain and rivers, on at least 64 songs. Publish the answer, whichever way it goes.

### Milestone 4: people

- [ ] **4.1 People arrive.** They settle, follow rivers, cross seas and disappear. Their choices are truly random.\
  *Done when* two runs of one song give the same land and different histories, and tests can repeat a history by supplying the random numbers.
- [ ] **4.2 Their story.** A short written chronicle of each history. Settlements hum the phrases of the place they live in. If you like a history, you can keep it.\
  *Done when* people the **owner** shows it to can retell what happened to one people after watching once.

### Milestone 5: the shared world

- [ ] **5.1 A voice by pull request.** The repository holds one great song. Each contributor adds one small file: a short phrase, a place, and where in the theme it begins. The phrases are sung one after another. Automatic checks sing the world again and show it before and after. They read the new file as data only, and run without write access or secrets.\
  *Done when* a clashing voice passes, and a broken or hostile file fails with a message its author can act on.
- [ ] **5.2 The shared world's page.** Explore it on the site, and touch a mountain to see whose voices raised it. The site's build works out this land in advance, because a song with many voices is long. Add a guide for contributors.

### Milestone 6: version 1.0

- [ ] **6.1 For everyone.** Harmony and clash can be seen as well as heard. The world is described in words for people who can't see it. Add a reduced-motion setting, and never show anything by colour alone.
- [ ] **6.2 Worlds that last.** The site keeps every released engine and opens each song with its own.\
  *Done when* a fixed set of old links is checked on every change and always gives the same land.
- [ ] **6.3 Release.** Version 1.0. **Owner:** run one last test from start to finish with new people, then announce it.

## Phase 2: the phone apps

The apps share their screens with the website, but not their sound. Sound in Android browsers can lag badly: [an old Chromium report](https://issues.chromium.org/issues/40103372) measured about 300 milliseconds from touch to sound, against about 70 in a native app. So the apps run our engine directly and play through the phone's own audio. That is also what makes them worth installing.

Android comes first. It can be built on Linux, and Google charges [US$25 once](https://support.google.com/googleplay/android-developer/answer/6112435). iOS has to be built on a Mac, which GitHub provides [free for public repositories](https://docs.github.com/en/billing/concepts/product-billing/github-actions), and Apple charges [US$99 a year](https://developer.apple.com/programs/whats-included/).

### Milestone 7: Android

- [ ] **7.1 Installable website.** It works offline from a home-screen icon. This rehearses the apps, and it helps protect saved songs on iPhones.
- [ ] **7.2 Choose the shell.** Build the same tiny app with [Tauri](https://v2.tauri.app/) and with [Capacitor](https://capacitorjs.com/): one of our screens, and one note played by our engine through the phone's own audio. Measure the website on the same phone too, in case browsers have improved since that report. Tauri is written in Rust, like our engine, but its phone support is younger. Capacitor 9 needs Node 24, and cloud sessions had Node 22 when this was planned.\
  *Done when* the choice and its measurements are in the log, and touch to sound takes under 100 milliseconds on a mid-range phone.
- [ ] **7.3 The Android app.** Everything from Phase 1 with the phone's own sound and microphone. Clashes can be felt as vibration. Links open in the app, sharing uses the phone's own menu, and songs can be brought over from the browser. As on the website, each song opens with the engine that made it. A song from a newer engine asks for an update.\
  **Owner:** add the signing key to the repository's secrets.\
  *Done when* a signed test version is built automatically, and the test songs give the same land on a real phone as on the website.
- [ ] **7.4 Inside the choir.** Hold the phone up and turn around: the singers stand all around you, and on headphones each voice comes from its own place.
- [ ] **7.5 Google's test period.** New personal accounts must first run a test with [at least 12 testers for 14 days in a row](https://support.google.com/googleplay/android-developer/answer/14151465). **Owner:** open the account early, and recruit testers from the preview's visitors.
- [ ] **7.6 Android release.** Store page, age rating and privacy form. The app collects nothing at this point. **Owner:** settle the price and approve the release.

### Milestone 8: iOS

- [ ] **8.1 The iOS app.** Built on GitHub's Macs and tested through TestFlight. The choir must keep its full volume while the microphone is open. [Apple's rules](https://developer.apple.com/app-store/review/guidelines/) ask for a minimum of functionality, so 7.3 and 7.4 need to work well here too. **Owner:** an Apple developer account, and an iPhone to test on.
- [ ] **8.2 iOS release.**\
  *Done when* the **owner** has approved it, the app is in the store, and one version number and one checklist cover the website and both apps.

## Phase 3: the web tool

The website grows into a place to keep, shape and share your work. Everything from Phase 1 keeps working without an account. The server stores songs, not worlds: the land is still made on the visitor's own device, except for preview pictures. Any step that stores something new about people updates the privacy policy first, and the **owner** approves it.

### Milestone 9: accounts and your library

- [ ] **9.1 Choose the service.** A decision session with no code. We need sign-in without passwords, easy export and deletion, a server that can run our engine to draw preview pictures, a way for contributors to run it all on their own computer, and a low bill at small scale. Compare at least Supabase and Cloudflare. Check Apple's rules on login services before choosing how people sign in. **Owner:** choose the service and the monthly budget.
- [ ] **9.2 Sign-in.** Always optional. Store only an email address, a display name and the songs.\
  **Owner:** approve the privacy policy.\
  *Done when* someone can sign in, download everything we hold about them, and delete the account.
- [ ] **9.3 Your library.** Your songs, worlds and kept histories on every device, with names, search and earlier versions. The first sign-in brings in the songs already on that device. If two devices disagree on a name or a deletion, the latest change wins.\
  *Done when* two devices used offline both end up with every song from both, and a deleted song stays deleted.
- [ ] **9.4 Accounts in the apps.** Apple requires that an account can be [deleted inside the app](https://developer.apple.com/support/offering-account-deletion-in-your-app). Update the privacy forms in both stores, because the apps now hold personal data.

### Milestone 10: the studio

- [ ] **10.1 The editor.** A timeline under the globe. Move, shorten, add or delete your own notes and undo any of it, while the choir answers again and the land reshapes. We never change your notes, but you can. An edited song keeps its engine unless you choose to move it to the newest.\
  *Done when* any saved song can be opened, changed and saved as a new version without losing the old one.
- [ ] **10.2 Layers and themes.** Sing over your own take, and choose between several themes and choirs.
- [ ] **10.3 Take it with you.** Export the music as audio, the world as a picture or short video, and the land as a height map and a 3D model.\
  *Done when* the exported land opens correctly in two common 3D programs.

### Milestone 11: sharing

- [ ] **11.1 World pages.** Each world is private until you share it, by link at first and publicly once 11.2 is done. Shared worlds get a short address and a preview picture in chats. The server draws that picture from the song, so nobody can upload one of their own.
- [ ] **11.2 Keeping it safe.** People can publish names and titles, but never recordings. Apple and [Google](https://support.google.com/googleplay/android-developer/answer/9876937) both ask for ways to report content and block people, and Apple also asks for filtering.\
  *Done when* all three work on the site and in the apps. No public pages before this.
- [ ] **11.3 Your page and your progress.** A page with the worlds you choose to show, how a song grew from version to version, and firsts such as your first great river. **Owner:** settle what counts as progress.
- [ ] **11.4 Sing into someone else's world.** Continue any world whose maker allows it. The new world links back to the one it grew from.\
  *Done when* the original is untouched, and both pages show the connection.
- [ ] **11.5 The shared world opens up.** Add a voice with an account, no GitHub needed.

### Milestone 12: extras, if people still want them

- [ ] **12.1 Singing together, live.** Several lone voices and one choir.
- [ ] **12.2 Real planets.** Work out a song that would have made the Earth, the Moon or Mars.
- [ ] **12.3 A code repository as a choir.** Every contributor is a voice, and the project's history is the song.

## Decisions for the owner

| Decision | Needed by | Suggestion |
|---|---|---|
| The public name | 2.4 | "Antiphon", a sung reply from a choir. One search found no app with that name, but check the stores and trademarks. "Ainulindalë" is Tolkien's own title, which is risky in an app store |
| The repository's name | 2.4 | Keep it, unless the Tolkien Estate's rules on names say otherwise |
| Web address | 2.4 | Buy a domain. Links and saved songs depend on it, and it lets us change hosting later |
| Price of the apps | 7.6 | Free, without ads |
| Service and monthly budget | 9.1 | Decide in that session. Until then the only costs are the domain and the store fees |
| What counts as progress | 11.3 | How your songs grew, and firsts. No points, streaks or rankings |

## Risks

| Risk | What we do about it |
|---|---|
| **It isn't beautiful.** The owner has chosen the choirs, but nobody else has heard them | The stop at 1.5 asks people who don't know the project. Ordinary tuning is a fallback that passed the same tests |
| People don't notice the choir answering them | The stop at 1.5 asks exactly that |
| Phones are too slow for live land | Measured at 1.5, before any link exists. The grid can be made coarser until then |
| Sound lags or drops on phones | Voices swell in gently, which hides delay. The apps use the phone's own audio |
| Two devices give different land | The engine brings its own maths. Checked on every change, and on real phones at 7.3 |
| Trouble over Tolkien's names | Our own words everywhere, and a check before the preview |
| Abuse once worlds are public | No recordings, very little text, and safety tools before public pages |

## Not planned

Music written by AI, recordings of people's voices, advertising, and a version that needs an account to play.

## Decision log

| Date | Decision | Why |
|---|---|---|
| 2026-12-23 | Build a world you sing into being | It turns the idea behind the Ainulindalë into how the software works. We also considered a tool that attacks your code and turns every break into a test, and a language where programs are polyphonic music |
| 2026-12-23 | Three phases: browser, phone apps, web tool with accounts | The owner's plan. Each phase is useful without the next |
| 2026-12-23 | The engine in Rust, the screens in TypeScript | The same song must give the same land everywhere, and the apps need the engine to run outside a browser |
| 2026-12-23 | The choir checks every chord within reach | Two simpler methods failed in testing |
| 2026-12-23 | The choir may move up to four semitones | Three removed about 68% of the wrongness of the harshest notes, and four about 81% |
| 2026-12-23 | One rule makes the land: it gathers where the sphere is still | A second rule, uplift where voices clash, was meant to raise mountains and lowered them instead |
| 2026-12-23 | The choir always turns to face you | With a choir that stood still, the crystal came back by the end of a whole song. Adding up turns from note to note worked too, but then editing one note would change everything after it |
| 2026-12-23 | After the theme, only your notes shape the land | When the choir's own pattern kept adding up during pauses, someone who sang only half the time got the crystal back |
| 2026-12-23 | The apps play sound through the phone, not the web page | Reported delays in Android browsers are too long for an instrument |
| 2026-12-23 | Never store recordings | Privacy, and less to moderate |
| 2026-12-31 | Add up the land in whole numbers | Ordinary sums depend on their order. These don't, so voices can join in any order and a note can be edited without leaving a trace |
| 2026-12-31 | Cut notes at the song's half-beats, and count each piece at its starting pitch | One rule covers held and sliding notes, and it fits a choir that answers on the half-beat |
| 2026-12-31 | Count time in ticks, 240 to a beat | The tempo can still change without changing any land |
| 2026-12-31 | Loudness is heard but doesn't shape the land | The design says a note's effect depends only on its pitch, place, length and chord |
| 2026-12-31 | List every voice in the air first, then work out the land from that list | The land and the sound can share one list, so what you hear is what shapes the land. The tests check the list, so they know a sung note always gets through |
| 2026-12-31 | If two answers are equally smooth, the first one tried wins | The choice must be the same on every device |
| 2026-12-31 | After the opening, the theme changes chord every two beats instead of every beat | When the choir moves in between, it moves because of you |
| 2026-12-31 | You always hear the choir from the lone voice's spot among the singers | The choir always faces you, so the sound doesn't depend on where on the globe you sing |
| 2026-12-31 | An answer that is due together with a new chord goes first, and the chord waits half a beat | Otherwise a note sung late in a beat would never be answered |
| 2026-12-31 | The sphere's theme rests on stacked twelfths and octaves, halved, not on triads | Halved triads are harsh for its voices, and those stacks are the smoothest chords we found |
| 2026-12-31 | The echo sounds half as loud as the land counts it | At full loudness it would cover the voice it answers |
| 2026-12-31 | Keep all three choirs, and make each one's worlds different | The owner's choice, for variety |
| 2026-12-31 | Each choir has a sphere of its own: how fine its patterns are, and how much sea it has | With the same sphere, one song gave nearly the same map with every choir. This way the difference follows from the song and the choir, and the sound stays as it was |
| 2026-12-31 | The lowest overtone of a voice always moves the land, however high it is | With the finer sphere of the glass choir, notes above about 1,180 Hz left no sea where you sing |
| 2026-12-31 | The land is always the land of the song so far, and only the difference is worked out | So the finished land doesn't depend on how it got there, and a slow device can skip steps without changing it |
| 2026-12-31 | The choir's answers are worked out away from the sound. If one is late, the choir moves late | Finding one takes longer than a block of sound lasts. The land never depends on it |
| 2026-12-31 | A song never closes on a note. Once its time is up, it waits for a rest | Cutting someone off would break the first promise |
| 2026-12-31 | You can sing before the theme is over | A sung note is never blocked |
| 2026-12-31 | A slide is kept in steps of a twentieth of a second | The song then holds what was heard, and a second of sliding takes about 60 bytes |
| 2026-12-31 | The browser must do several sums at once (SIMD) | The sound needs about a quarter of the time that way, and the results are the same |
| 2026-12-31 | At most four notes' worth of singers echo at once, and always at least four singers for each line | Someone who taps fast brought in more voices than a device can sing. The listening files stay exactly the same |
| 2026-12-31 | The page measures how well the sound keeps up | The song's own clock doesn't show gaps in the sound. Step 1.5 can read the same numbers on a phone |
| 2026-12-31 | The working title is "Sing a world" | It says what you do. The real name is settled in step 2.4 |
| 2026-12-31 | Publish only what has passed the checks, with each release's files in a folder of their own | A browser that still has some old files could otherwise mix them with a new engine |
| 2026-12-31 | `?measure` shows the measurements on the screen, and checks the test song's land | Phones have no console, and this shows early whether real phones make the same land |
