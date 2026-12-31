// The engine as JavaScript sees it. Every thread has one of its own. The doors are described
// in web/wasm/src.

interface Doors {
  memory: WebAssembly.Memory;
  room(length: number): number;
  numbers(): number;
  numbers_length(): number;
  bytes(): number;
  bytes_length(): number;

  think(choir: number): void;

  globe(): void;
  grow(beats: number): void;
  land_of_song(): void;
  check_of_song(): void;

  sing(choir: number, rate: number): number;
  sing_again(rate: number, beats: number): number;
  choir(): number;
  press(pitch: number, loudness: number, latitude: number, longitude: number): number;
  bend(note: number, pitch: number): void;
  release(note: number): void;
  finish(): void;
  block(): number;
  phase(): number;
  tick(): number;
  beats(): number;
  question(): number;
  answer(): void;
  news(): number;
  song_so_far(): void;
}

/** How far a song has come. */
export const Phase = { Opening: 0, Voice: 1, Late: 2, Close: 3, Over: 4 } as const;
export type Phase = (typeof Phase)[keyof typeof Phase];

/** Samples in a block of sound. An audio worklet works in blocks of the same size. */
export const BLOCK = 128;

export class Engine {
  readonly doors: Doors;

  /** Waits until the engine is ready. That's fine everywhere but on the page's own thread. */
  constructor(program: BufferSource) {
    const instance = new WebAssembly.Instance(new WebAssembly.Module(program));
    this.doors = instance.exports as unknown as Doors;
  }

  /** Leaves something in the room for the next door. */
  put(what: Uint8Array | Float64Array): void {
    const bytes = new Uint8Array(what.buffer, what.byteOffset, what.byteLength);
    // Asking for room can move the memory, so it comes first.
    const at = this.doors.room(bytes.length);
    new Uint8Array(this.doors.memory.buffer).set(bytes, at);
  }

  numbers(): Float64Array<ArrayBuffer> {
    const { memory, numbers, numbers_length } = this.doors;
    return new Float64Array(memory.buffer, numbers(), numbers_length()).slice() as Float64Array<ArrayBuffer>;
  }

  bytes(): Uint8Array<ArrayBuffer> {
    const { memory, bytes, bytes_length } = this.doors;
    return new Uint8Array(memory.buffer, bytes(), bytes_length()).slice() as Uint8Array<ArrayBuffer>;
  }
}
