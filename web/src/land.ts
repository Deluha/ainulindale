// Makes the land of the song so far, whenever there is news of it.

import { Engine } from "./engine.ts";
import type { FromLand, Meet, News } from "./messages.ts";

// The page's types describe the page's own thread, where this has other arguments.
const tell = postMessage as unknown as (message: FromLand, give: Transferable[]) => void;

addEventListener("message", ({ data: { program, singer } }: MessageEvent<Meet>) => {
  const engine = new Engine(program);
  engine.doors.globe();
  const places = Float32Array.from(engine.numbers());
  const triangles = new Uint32Array(engine.bytes().buffer);
  tell({ kind: "globe", places, triangles }, []);

  // If the land falls behind, it goes straight to the latest news. It loses nothing that
  // way, because each is about the whole song so far.
  let latest: News | undefined;
  const work = () => {
    if (!latest) return;
    const { run, news, time, song, beats } = latest;
    latest = undefined;
    engine.put(song);
    engine.doors.grow(beats);
    const heights = engine.numbers();
    const surface = surfaceOf(places, triangles, heights);
    tell({ kind: "land", run, news, time, heights, surface }, [heights.buffer, surface.buffer]);
  };
  singer.onmessage = ({ data }: MessageEvent<News>) => {
    if (!latest) setTimeout(work);
    latest = data;
  };
});

/** Every place's height, then the direction and steepness of its climb. */
function surfaceOf(places: Float32Array, triangles: Uint32Array, heights: Float64Array): Float32Array<ArrayBuffer> {
  const surface = new Float32Array(heights.length * 4);
  const edges = new Uint8Array(heights.length);
  for (let i = 0; i < triangles.length; i++) {
    const a = triangles[i]!;
    const b = triangles[i % 3 === 2 ? i - 2 : i + 1]!;
    const x = places[3 * b]! - places[3 * a]!;
    const y = places[3 * b + 1]! - places[3 * a + 1]!;
    const z = places[3 * b + 2]! - places[3 * a + 2]!;
    // Seen from the other end, both the climb and the direction change sign.
    const climb = (2 * (heights[b]! - heights[a]!)) / (x * x + y * y + z * z);
    for (const place of [a, b]) {
      surface[4 * place + 1]! += climb * x;
      surface[4 * place + 2]! += climb * y;
      surface[4 * place + 3]! += climb * z;
      edges[place]!++;
    }
  }
  for (let place = 0; place < heights.length; place++) {
    surface[4 * place] = heights[place]!;
    for (let k = 1; k < 4; k++) surface[4 * place + k]! /= edges[place]!;
  }
  return surface;
}
