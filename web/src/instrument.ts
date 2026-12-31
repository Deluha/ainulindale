// Everything behind the globe: the singer, the thinker and the land, and how they meet.

import type { Phase } from "./engine.ts";
import type { FromLand, FromSinger, Health, Meet, Place, ToSinger } from "./messages.ts";

export interface Listener {
  /** The shape of the globe. It comes once, before any land. */
  globe(places: Float32Array, triangles: Uint32Array): void;
  /** The land has changed. */
  land(surface: Float32Array): void;
  progress(phase: Phase, tick: number): void;
  /** The song is over, and its land is finished. */
  over(): void;
  /** The sound started, or stopped for a reason of its own. */
  playing(): void;
  /** The instrument can't go on. */
  broken(why: unknown): void;
}

/** A finished song, and the land it grew into while it was sung. */
export interface Sung {
  song: Uint8Array;
  /** How long it was, which isn't part of the song. */
  beats: number;
  heights: Float64Array;
}

const FADE_SECONDS = 0.05;

/** The folder that this script came from. Every release has one of its own, so a browser never
 * mixes the files of two. */
const folder = new URL(".", (document.currentScript as HTMLScriptElement).src);
const address = (file: string) => new URL(file, folder).href;
/** The name of this release. */
export const release = folder.pathname.split("/").at(-2)!;

/** A file of the page couldn't be loaded, which trying again may well fix. */
export class Missing extends Error {
  constructor(file: string) {
    super(`${file} didn't load`);
  }
}

export function worker(name: string, broken: (why: unknown) => void): Worker {
  const worker = new Worker(address(`${name}.js`));
  // If the file didn't load, the browser has no message.
  worker.onerror = ({ message }) => broken(message ? new Error(message) : new Missing(`${name}.js`));
  return worker;
}

export class Instrument {
  /** The last song that was sung to its end. */
  sung?: Sung;
  /** For each time the land changed in this song, the seconds it took to catch up. */
  lags: number[] = [];
  /** For each note, the seconds from the touch to its first block of sound, and from there to
   * the ear. The second is what the browser says about itself, and may be missing or wrong. */
  delays: { singer: number; ear: number }[] = [];
  health?: Health;

  private readonly listener: Listener;
  private readonly program: Promise<ArrayBuffer>;
  private readonly thinker: Worker;
  private readonly land: Worker;
  private audio?: { context: AudioContext; volume: GainNode; singer: Promise<AudioWorkletNode> };
  private run = 0;
  private active = false;
  private fingers = 0;
  /** When each note was touched, in milliseconds by the real clock. */
  private readonly touched = new Map<number, number>();
  private last?: { news: number; heights: Float64Array };
  private ending?: { news: number; beats: number; song: Uint8Array };

  constructor(listener: Listener) {
    this.listener = listener;
    const broken = (why: unknown) => listener.broken(why);
    this.thinker = worker("thinker", broken);
    this.land = worker("land", broken);
    this.program = load("engine.wasm");
    const toThinker = new MessageChannel();
    const toLand = new MessageChannel();
    this.ports = { thinker: toThinker.port1, land: toLand.port1 };
    this.land.onmessage = ({ data }: MessageEvent<FromLand>) => this.hearLand(data);
    this.program.then(
      (program) => {
        this.thinker.postMessage({ program, singer: toThinker.port2 } satisfies Meet, [toThinker.port2]);
        this.land.postMessage({ program, singer: toLand.port2 } satisfies Meet, [toLand.port2]);
      },
      broken,
    );
  }

  private readonly ports: { thinker: MessagePort; land: MessagePort };

  /** The most seconds that the land took to catch up in this song. */
  get slowest(): number {
    return Math.max(0, ...this.lags);
  }

  /** Begins a song. Call this straight from a touch or a key, or the browser stays silent. */
  sing(choir: number): Promise<void> {
    return this.begin((run) => ({ kind: "sing", run, choir }));
  }

  singAgain({ song, beats }: Sung): Promise<void> {
    return this.begin((run) => ({ kind: "sing again", run, song, beats }));
  }

  private async begin(song: (run: number) => ToSinger): Promise<void> {
    const run = ++this.run;
    this.active = true;
    this.lags = [];
    this.delays = [];
    this.touched.clear();
    this.health = undefined;
    this.last = undefined;
    this.ending = undefined;
    this.audio ??= this.openAudio();
    const { context, volume, singer } = this.audio;
    this.wake();
    const { port } = await singer;
    if (run !== this.run) return;
    volume.gain.cancelScheduledValues(context.currentTime);
    volume.gain.setValueAtTime(1, context.currentTime);
    port.postMessage(song(run));
  }

  private openAudio(): NonNullable<typeof this.audio> {
    // Otherwise iPhones stay silent when their ring switch is off.
    const session = (navigator as { audioSession?: { type: string } }).audioSession;
    if (session) session.type = "playback";

    const context = new AudioContext({ latencyHint: "interactive" });
    context.onstatechange = () => this.listener.playing();
    const volume = new GainNode(context);
    volume.connect(context.destination);
    const singer = (async () => {
      const module = context.audioWorklet.addModule(address("singer.js")).catch((why) => {
        throw why instanceof DOMException && why.name === "AbortError" ? new Missing("singer.js") : why;
      });
      const [program] = await Promise.all([this.program, module]);
      const singer = new AudioWorkletNode(context, "singer", {
        numberOfInputs: 0,
        outputChannelCount: [2],
        processorOptions: program,
      });
      singer.onprocessorerror = () => this.listener.broken("the singer stopped");
      singer.port.onmessage = ({ data }: MessageEvent<FromSinger>) => this.hearSinger(data);
      const { thinker, land } = this.ports;
      singer.port.postMessage({ kind: "meet", thinker, land } satisfies ToSinger, [thinker, land]);
      singer.connect(volume);
      return singer;
    })();
    singer.catch((why) => this.listener.broken(why));
    return { context, volume, singer };
  }

  /** Whether a song has begun and was then interrupted by the browser or the phone. */
  get interrupted(): boolean {
    return this.active && this.health !== undefined && this.audio?.context.state !== "running";
  }

  /** Goes on after an interruption, if a song has begun. */
  wake(): void {
    if (!this.active || !this.audio) return;
    // The browser may still say "running" while it is about to stop, so always ask.
    this.audio.context.resume().catch(() => {
      // It wants a touch first, and the page asks for one.
    });
  }

  /** Stands still, and time in the song with it. */
  pause(): void {
    void this.audio?.context.suspend();
  }

  /** Starts a note, and returns a number for it. `touched` is when the finger came down, by
   * `performance.now()`. It is only for the measurements. */
  press(pitch: number, loudness: number, place: Place, touched = performance.now()): number {
    const finger = ++this.fingers;
    this.touched.set(finger, Date.now() - (performance.now() - touched));
    this.tell({ kind: "press", finger, pitch: Math.round(pitch), loudness, ...place });
    return finger;
  }

  bend(finger: number, pitch: number): void {
    this.tell({ kind: "bend", finger, pitch: Math.round(pitch) });
  }

  release(finger: number): void {
    this.tell({ kind: "release", finger });
  }

  /** Lets the song end as soon as the voice rests. */
  finish(): void {
    this.tell({ kind: "finish" });
  }

  /** Breaks off, and leaves the land as it is. */
  stop(): void {
    if (!this.audio || !this.active) return;
    this.active = false;
    const run = ++this.run;
    const { context, volume } = this.audio;
    volume.gain.setTargetAtTime(0, context.currentTime, FADE_SECONDS);
    setTimeout(() => {
      if (run === this.run) this.rest();
    }, 6000 * FADE_SECONDS);
  }

  private rest(): void {
    this.tell({ kind: "stop" });
    this.pause();
  }

  private tell(message: ToSinger): void {
    // Messages arrive in order, so what is said before the singer is there isn't lost.
    void this.audio?.singer.then(
      ({ port }) => port.postMessage(message),
      () => {},
    );
  }

  private hearSinger(message: FromSinger): void {
    if (message.run !== this.run) return;
    if (message.kind === "progress") {
      this.health = message.health;
      this.listener.progress(message.phase, message.tick);
    } else if (message.kind === "pressed") {
      const { context } = this.audio!;
      const singer = Math.max(0, message.time - this.touched.get(message.finger)!) / 1000;
      this.delays.push({ singer, ear: context.baseLatency + (context.outputLatency ?? 0) });
    } else {
      this.ending = message;
      this.endIfDone();
    }
  }

  private hearLand(message: FromLand): void {
    if (message.kind === "globe") {
      this.listener.globe(message.places, message.triangles);
      return;
    }
    if (message.run !== this.run || !this.audio) return;
    this.lags.push(this.audio.context.currentTime - message.time);
    this.last = message;
    this.listener.land(message.surface);
    this.endIfDone();
  }

  /** The song is over once its last sound was heard and its last news reached the land. */
  private endIfDone(): void {
    const { ending, last } = this;
    if (!ending || !last || last.news !== ending.news) return;
    this.sung = { song: ending.song, beats: ending.beats, heights: last.heights };
    this.ending = undefined;
    this.active = false;
    this.rest();
    this.listener.over();
  }
}

async function load(file: string): Promise<ArrayBuffer> {
  try {
    const response = await fetch(address(file));
    if (response.ok) return await response.arrayBuffer();
  } catch {
    // No connection.
  }
  throw new Missing(file);
}
