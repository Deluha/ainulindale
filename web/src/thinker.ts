// Works out the choir's answers.

import { Engine } from "./engine.ts";
import type { Meet, Thought } from "./messages.ts";

addEventListener("message", ({ data: { program, singer } }: MessageEvent<Meet>) => {
  const engine = new Engine(program);
  singer.onmessage = ({ data }: MessageEvent<Thought>) => {
    engine.put(data.numbers);
    engine.doors.think(data.choir);
    const numbers = Float64Array.of(...data.numbers, ...engine.numbers());
    singer.postMessage({ ...data, numbers } satisfies Thought);
  };
});
