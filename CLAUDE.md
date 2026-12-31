# Working on this project

The plan is in `ROADMAP.md`. How it works, and what has been tested, is in `docs/DESIGN.md`.

- Do one roadmap step at a time, starting with the first unticked one. "Working from this file" in the roadmap says when a step may be ticked.
- Steps marked **Owner** need the project owner. Don't pass a "Stop and decide" without their go-ahead.
- When a result differs from `docs/DESIGN.md`, correct the document in the same change. Add decisions to the log in `ROADMAP.md`.

Always true:

- Never block, change or drop a note someone sang.
- Never use random noise to shape the land.
- Keep browser code, clocks, randomness and the device's own maths functions out of `engine/`. Use the `libm` package.
- Never record singing or send it off the device.
- Don't use names, characters or text from Tolkien's books in code or on screen. The project's name and the credit are the only exceptions.

## Commands

From the root:

```sh
cargo fmt && cargo clippy --all-targets -- -D warnings
cargo test                                             # includes the reference test, about half a minute
cargo run -p tools -- reference                        # print the reference test's table
cargo run -p tools -- draw songs/test-1.song out.png   # turn a song into a picture
```

From `web/`:

```sh
npm ci
npm run engine                # build the engine for the browser, always before testing
npm run check && npm test     # Chromium only; the automatic checks add Firefox and WebKit
```

If a change to the land is meant, the fingerprint in `songs/` and the results in `docs/DESIGN.md` may need updating. The failing test says which.
