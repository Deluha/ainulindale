# Testing step 1.5

This is for the project owner. The page is at https://deluha.github.io/ainulindale/ once GitHub Pages is on: in the repository, open **Settings**, then **Pages**, and under **Build and deployment** set **Source** to **GitHub Actions**. The first try to publish failed because this was off, so then tell Claude, or run it again yourself: **Actions**, **Publish**, the newest run, **Re-run jobs**, **Re-run failed jobs**. From then on it runs by itself.

## On each phone

Do this on an Android phone and on an iPhone, about ten minutes each. Use the phone's speaker or wired headphones, because Bluetooth adds a delay of its own. Turn off battery saving.

1. Open https://deluha.github.io/ainulindale/?measure in Chrome on Android, or in Safari on the iPhone.
2. Wait until the line "Same land" says yes or no.
3. On the iPhone, turn on silent mode, with the switch on its side or in Control Center. The choir should still be heard.
4. Choose Bells and sing a whole song. For most of it, sing as you like. For about ten seconds, tap as fast as you can with several fingers.
5. When the song is over, **take a screenshot**.
6. Do the same with Voices.
7. Start one more song. In the middle of it, lock the phone, unlock it and touch the globe. The song should go on.

Then send the screenshots with these answers:

- Which phone is it, and which version of Android or iOS?
- Did the sound ever crackle, stop or stutter?
- On the iPhone, was the choir heard in silent mode?
- When you touch the globe, does your voice come at once, or noticeably late?
- Did the globe turn and change smoothly?
- Did the song go on after step 7? Did anything else go wrong?

**What the lines mean.**

| Line | Meaning | Good enough |
|---|---|---|
| Release | Which version of the page this is | |
| Same land | Whether this phone makes exactly the same land from the test song, and how long that takes | Yes |
| Sound | How much of its time the sound needs, on average and in its busiest second | At most 70% in the busiest second |
| Gaps | How often the sound was late by more than a tenth of a second, and the most it was ever late | 0 |
| Answers | How many of its questions about chords the choir got answered | All, or all but the last |
| Touch to sound | The usual delay: up to the first piece of the sound ("here"), and then in the phone, as far as the browser knows ("after"). The voice also swells in | About 100 ms or less. Trust your ears more than this number |
| Land | How far the land was behind the song, usually and at most | At most 1,000 ms |
| Drawing | Pictures a second, on average and in the slowest second | At least 30 |
| Went wrong | Only there if something did | |

If the land can't keep up, its grid gets coarser. If the sound can't, we make the singing cheaper, because the grid doesn't touch it. After that the size of the grid is settled for good.

## Watching five people

Five people who don't know the project, one at a time. Use a phone that passed, with headphones if you can, and the address **without** `?measure`. Say only: "Try this for as long as you like." Don't explain, help or answer questions until they stop. Don't record their singing or write down their names.

**While they try it,** note:

- Did they start a second song without being asked? That means "Sing another". "Hear it again" only plays the first one.
- Where did they get stuck, and what did they try first?
- Did anything surprise them? A sea opens where they sing, and they may expect land.

**Afterwards, ask in this order,** and note their own words:

1. What happened?
2. Tell me about what you heard.
3. How did it sound to you?

| | Second song without being asked | Said that the choir changed because of them | Liked how it sounds | Notes |
|---|---|---|---|---|
| Person 1 | | | | |
| Person 2 | | | | |
| Person 3 | | | | |
| Person 4 | | | | |
| Person 5 | | | | |

The second column is a yes only if they say, in their own words, that the other voices followed, answered or changed because of what they did. "They changed" isn't enough. Don't suggest it.

**Then decide.** Go on to milestone 2 only if at least three of the five have a yes in all three columns. If not, we rework the sound, the timing of the answer or the controls, and test again.
