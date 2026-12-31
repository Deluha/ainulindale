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

export class Instrument {
  /** The last song that was sung to its end. */
  sung?: Sung;
  /** The most seconds that the land took to catch up in this song. */
  slowest = 0;
  health?: Health;

  private readonly listener: Listener;
  private readonly program: Promise<ArrayBuffer>;
  private readonly thinker = new Worker("thinker.js");
  private readonly land = new Worker("land.js");
  private audio?: { context: AudioContext; volume: GainNode; singer: Promise<AudioWorkletNode> };
  private run = 0;
  private active = false;
  private fingers = 0;
  private last?: { news: number; heights: Float64Array };
  private ending?: { news: number; beats: number; song: Uint8Array };

  constructor(listener: Listener) {
    this.listener = listener;
    this.program = fetch("engine.wasm").then((response) => {
      if (!response.ok) throw new Error(`engine.wasm: ${response.status}`);
      return response.arrayBuffer();
    });
    const toThinker = new MessageChannel();
    const toLand = new MessageChannel();
    this.ports = { thinker: toThinker.port1, land: toLand.port1 };
    for (const worker of [this.thinker, this.land]) {
      worker.onerror = (event) => listener.broken(event.message);
    }
    this.land.onmessage = ({ data }: MessageEvent<FromLand>) => this.hearLand(data);
    this.program.then(
      (program) => {
        this.thinker.postMessage({ program, singer: toThinker.port2 } satisfies Meet, [toThinker.port2]);
        this.land.postMessage({ program, singer: toLand.port2 } satisfies Meet, [toLand.port2]);
      },
      (why) => listener.broken(why),
    );
  }

  private readonly ports: { thinker: MessagePort; land: MessagePort };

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
    this.slowest = 0;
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
      const [program] = await Promise.all([this.program, context.audioWorklet.addModule("singer.js")]);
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

  /** Starts a note, and returns a number for it. */
  press(pitch: number, loudness: number, place: Place): number {
    const finger = ++this.fingers;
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
    this.slowest = Math.max(this.slowest, this.audio.context.currentTime - message.time);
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
