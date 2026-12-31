// Shows what the page measures about itself, for the tests on phones, which have no console.
// docs/TESTING.md says how to use it. Nothing leaves the device.

import type { Checked } from "./check.ts";
import { type Instrument, release, worker } from "./instrument.ts";

const NOTHING = "–";

export class Measures {
  private readonly instrument: Instrument;
  private readonly panel = document.createElement("dl");
  private readonly lines = new Map<string, HTMLElement>();
  /** Whether a song goes on. Afterwards its numbers stay. */
  private on = false;
  private frames = 0;
  private seconds = 0;
  /** The fewest frames in a whole second, and those of this second. */
  private fewest = Infinity;
  private second = { frames: 0, seconds: 0 };
  private before?: number;

  constructor(instrument: Instrument) {
    this.instrument = instrument;
    this.panel.id = "measures";
    document.body.append(this.panel);
    this.line("Release", release);
    this.line("Same land", "checking");
    const checker = worker("check", (why) => this.line("Same land", `failed: ${reason(why)}`));
    checker.onmessage = ({ data }: MessageEvent<Checked>) => {
      this.line("Same land", `${data.same ? "yes" : "NO"}, made in ${data.seconds.toFixed(1)} s`);
      checker.terminate();
    };
    addEventListener("error", ({ message }) => this.wrong(message));
    addEventListener("unhandledrejection", ({ reason }) => this.wrong(reason));
    document.addEventListener("visibilitychange", () => {
      this.before = undefined;
    });
    this.show();
    setInterval(() => {
      if (this.on) this.show();
    }, 500);
  }

  /** A song begins, or it is over. */
  song(on: boolean): void {
    if (on) {
      this.frames = this.seconds = 0;
      this.fewest = Infinity;
      this.second = { frames: 0, seconds: 0 };
      this.before = undefined;
      if (!this.on) requestAnimationFrame(this.count);
    }
    this.on = on;
    this.show();
  }

  wrong(why: unknown): void {
    this.line("Went wrong", reason(why));
  }

  private readonly count = (now: number): void => {
    if (!this.on) return;
    requestAnimationFrame(this.count);
    const passed = this.before === undefined ? 0 : (now - this.before) / 1000;
    this.before = now;
    if (passed <= 0) return;
    this.frames++;
    this.seconds += passed;
    this.second.frames++;
    this.second.seconds += passed;
    if (this.second.seconds < 1) return;
    this.fewest = Math.min(this.fewest, this.second.frames / this.second.seconds);
    this.second = { frames: 0, seconds: 0 };
  };

  private show(): void {
    const { health, lags, slowest, delays } = this.instrument;
    this.line("Sound", health && `${percent(health.load)} busy, at most ${percent(health.busiest)}`);
    this.line("Gaps", health && `${health.gaps}, at most ${thousandths(health.behind)} late`);
    this.line("Answers", health && `${health.answered} of ${health.asked}`);
    const singer = middle(delays.map((delay) => delay.singer));
    const ear = middle(delays.map((delay) => delay.ear));
    this.line(
      "Touch to sound",
      delays.length > 0 && `${thousandths(singer + ear)}: ${thousandths(singer)} here, ${thousandths(ear)} after`,
    );
    this.line("Land", lags.length > 0 && `${thousandths(middle(lags))} behind, at most ${thousandths(slowest)}`);
    const { frames, seconds, fewest } = this;
    this.line(
      "Drawing",
      fewest < Infinity && `${Math.round(frames / seconds)} a second, at least ${Math.round(fewest)}`,
    );
  }

  private line(name: string, text: string | false | undefined): void {
    let value = this.lines.get(name);
    if (!value) {
      const label = document.createElement("dt");
      label.textContent = name;
      value = document.createElement("dd");
      this.lines.set(name, value);
      this.panel.append(label, value);
    }
    value.textContent = text || NOTHING;
  }
}

const reason = (why: unknown) => (why instanceof Error ? why.message : String(why));
const percent = (share: number) => `${Math.round(100 * share)}%`;
const thousandths = (seconds: number) => `${Math.round(1000 * seconds)} ms`;

function middle(numbers: number[]): number {
  return [...numbers].sort((a, b) => a - b)[numbers.length >> 1] ?? 0;
}
