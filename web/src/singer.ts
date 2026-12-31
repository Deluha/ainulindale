// Makes the sound, on the browser's audio thread. It gets under 3 milliseconds for each
// block, so anything slow is left to others.

import { BLOCK, Engine, Phase } from "./engine.ts";
import type { FromSinger, Health, News, Thought, ToSinger } from "./messages.ts";

/** The page hears how far the song is about every tenth of a second. */
const BLOCKS_PER_PROGRESS = Math.round((0.1 * sampleRate) / BLOCK);
const BLOCKS_PER_SECOND = Math.round(sampleRate / BLOCK);

/** The share of the time there is, for some milliseconds of work on some blocks. */
const share = (busy: number, blocks: number) => (busy * sampleRate) / (1000 * BLOCK * blocks);
const unknown = (): Health => ({ load: 0, busiest: 0, behind: 0, gaps: 0, asked: 0, answered: 0 });

class Singer extends AudioWorkletProcessor {
  private readonly engine: Engine;
  private thinker?: MessagePort;
  private land?: MessagePort;
  private run = 0;
  private choir = 0;
  private singing = false;
  private news = 0;
  private phase: Phase = Phase.Over;
  private blocks = 0;
  /** The last beat before the close. */
  private beats = 0;
  private health = unknown();
  /** Milliseconds spent on the song so far. The clock is coarse, but it averages out. */
  private busy = 0;
  /** The same, up to the start of this second. */
  private busyBefore = 0;
  /** The least that the real clock was ever ahead of the song's, in milliseconds. */
  private ahead = Infinity;
  /** The engine's number for the note of each finger. */
  private readonly notes = new Map<number, number>();
  /** The fingers whose notes begin with the next block. */
  private pressed: number[] = [];

  constructor(options: AudioWorkletNodeOptions) {
    super();
    this.engine = new Engine(options.processorOptions as ArrayBuffer);
    this.port.onmessage = ({ data }: MessageEvent<ToSinger>) => this.hear(data);
  }

  private hear(message: ToSinger): void {
    const { engine, notes } = this;
    const { doors } = engine;
    switch (message.kind) {
      case "meet":
        this.thinker = message.thinker;
        this.land = message.land;
        this.thinker.onmessage = ({ data }: MessageEvent<Thought>) => {
          if (data.run !== this.run) return;
          engine.put(data.numbers);
          doors.answer();
          this.health.answered++;
        };
        break;
      case "sing":
        this.begin(message.run, doors.sing(message.choir, sampleRate));
        this.choir = message.choir;
        break;
      case "sing again":
        engine.put(message.song);
        this.begin(message.run, doors.sing_again(sampleRate, message.beats));
        this.choir = doors.choir();
        break;
      case "press": {
        const { finger, pitch, loudness, latitude, longitude } = message;
        const note = doors.press(pitch, loudness, latitude, longitude);
        if (note >= 0) {
          notes.set(finger, note);
          this.pressed.push(finger);
        }
        break;
      }
      case "bend": {
        const note = notes.get(message.finger);
        if (note !== undefined) doors.bend(note, message.pitch);
        break;
      }
      case "release": {
        const note = notes.get(message.finger);
        if (note !== undefined) doors.release(note);
        notes.delete(message.finger);
        break;
      }
      case "finish":
        doors.finish();
        break;
      case "stop":
        this.singing = false;
        break;
    }
  }

  private begin(run: number, known: number): void {
    this.run = run;
    this.singing = known !== 0;
    this.news = 0;
    this.blocks = 0;
    this.beats = 0;
    this.health = unknown();
    this.busy = 0;
    this.busyBefore = 0;
    this.ahead = Infinity;
    this.phase = Phase.Opening;
    this.notes.clear();
    this.pressed = [];
  }

  process(_: Float32Array[][], [output]: Float32Array[][]): boolean {
    if (!this.singing || !output) return true;
    const began = Date.now();
    this.listenForGaps(began);
    for (const finger of this.pressed) this.tell({ kind: "pressed", run: this.run, finger, time: began });
    if (this.pressed.length > 0) this.pressed = [];
    const goesOn = this.goOn(output);
    this.busy += Date.now() - began;
    if (this.blocks % BLOCKS_PER_SECOND === 0) {
      this.health.busiest = Math.max(this.health.busiest, share(this.busy - this.busyBefore, BLOCKS_PER_SECOND));
      this.busyBefore = this.busy;
    }
    if (!goesOn) this.singing = false;
    return true;
  }

  /** Sings one block. Returns false when the song is over. */
  private goOn(output: Float32Array[]): boolean {
    const { doors } = this.engine;
    const at = doors.block();
    if (at === 0) {
      doors.song_so_far();
      const { run, beats, news } = this;
      this.tell({ kind: "over", run, song: this.engine.bytes(), beats, news });
      return false;
    }
    const heard = new Float32Array(doors.memory.buffer, at, 2 * BLOCK);
    const [left, right] = output;
    left?.set(heard.subarray(0, BLOCK));
    right?.set(heard.subarray(BLOCK));

    while (doors.question()) {
      const { run, choir } = this;
      this.health.asked++;
      this.thinker?.postMessage({ run, choir, numbers: this.engine.numbers() } satisfies Thought);
    }
    if (doors.news()) {
      this.news++;
      const { run, news } = this;
      const song = this.engine.bytes();
      this.land?.postMessage({ run, news, time: currentTime, song, beats: doors.beats() } satisfies News);
    }
    const phase = doors.phase() as Phase;
    if (phase !== this.phase || this.blocks % BLOCKS_PER_PROGRESS === 0) {
      this.phase = phase;
      this.health.load = this.blocks === 0 ? 0 : share(this.busy, this.blocks);
      this.tell({ kind: "progress", run: this.run, phase, tick: doors.tick(), health: this.health });
    }
    if (phase < Phase.Close) this.beats = doors.beats();
    this.blocks++;
    return true;
  }

  /** If a block comes late, the real clock has moved further than the song's. */
  private listenForGaps(now: number): void {
    const ahead = now - 1000 * currentTime;
    const behind = (ahead - this.ahead) / 1000;
    // After more than a second, the page was paused rather than slow.
    const slow = behind > 0 && behind <= 1;
    if (slow) this.health.behind = Math.max(this.health.behind, behind);
    if (slow && behind > 0.1) this.health.gaps++;
    if (!slow || behind > 0.1) this.ahead = ahead;
  }

  private tell(message: FromSinger): void {
    this.port.postMessage(message);
  }
}

registerProcessor("singer", Singer);
