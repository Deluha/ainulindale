// What the threads tell each other. There are four:
//
// - the page draws, and listens to fingers and keys
// - the singer (singer.ts) makes the sound, on the browser's audio thread
// - the thinker (thinker.ts) works out the choir's answers, which would take the singer
//   too long
// - the land (land.ts) makes the land
//
// The singer keeps the time. Nobody ever waits for anybody else, so a slow land can't break
// the sound. Every song has a number, `run`, so that news of an old one can be ignored.

import type { Phase } from "./engine.ts";

/** Where a note is sung from, in hundredths of a degree, as in a song. */
export interface Place {
  latitude: number;
  longitude: number;
}

export type ToSinger =
  /** Ports to the thinker and the land. */
  | { kind: "meet"; thinker: MessagePort; land: MessagePort }
  /** A live song with this choir. */
  | { kind: "sing"; run: number; choir: number }
  /** A finished song, which closes after this many beats or later. */
  | { kind: "sing again"; run: number; song: Uint8Array; beats: number }
  /** `finger` is a number that the page makes up for each note. */
  | ({ kind: "press"; finger: number; pitch: number; loudness: number } & Place)
  | { kind: "bend"; finger: number; pitch: number }
  | { kind: "release"; finger: number }
  | { kind: "finish" }
  | { kind: "stop" };

export type FromSinger =
  | { kind: "progress"; run: number; phase: Phase; tick: number; health: Health }
  /** The first block of a note is being made, at this time by the real clock. */
  | { kind: "pressed"; run: number; finger: number; time: number }
  /** The song is over. This is all of it, how many beats came before its close, and the
   * number of its last news. */
  | { kind: "over"; run: number; song: Uint8Array; beats: number; news: number };

/** How well the singer has kept up in this song. */
export interface Health {
  /** The share of its time that it needed, from 0 to 1. */
  load: number;
  /** The same share in its busiest second. */
  busiest: number;
  /** The most seconds that the sound fell behind the real clock. */
  behind: number;
  /** How often it fell behind by more than a tenth of a second, which can be heard. */
  gaps: number;
  /** The choir's questions, and the answers that came. */
  asked: number;
  answered: number;
}

/** A chord of four pitches and the pitch of a note. The answer adds four more. */
export interface Thought {
  run: number;
  choir: number;
  numbers: Float64Array;
}

/** The land has changed. `news` counts these within a song, and `time` is the singer's. */
export interface News {
  run: number;
  news: number;
  time: number;
  song: Uint8Array;
  beats: number;
}

export type FromLand =
  /** Three numbers for each place, and three places for each triangle. */
  | { kind: "globe"; places: Float32Array; triangles: Uint32Array }
  | {
      kind: "land";
      run: number;
      news: number;
      time: number;
      /** Above sea level, for each place, exactly as the engine gave them. */
      heights: Float64Array;
      /** For drawing: each place's height, and the direction and steepness of its climb. */
      surface: Float32Array;
    };

/** The first message to the thinker and to the land. */
export interface Meet {
  program: ArrayBuffer;
  singer: MessagePort;
}
