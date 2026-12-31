// The page: one globe, and your voice.

import { Phase } from "./engine.ts";
import { Globe, type Mark, place } from "./globe.ts";
import { Instrument, Missing } from "./instrument.ts";
import { Measures } from "./measures.ts";
import type { Place } from "./messages.ts";

/** Your first note, and as far as a slide goes, in cents above 55 Hz. */
const FIRST_PITCH = 2700;
const LOWEST = 900;
const HIGHEST = 4800;
const LOUDNESS = 100;

/** Sliding this far up the page, in its pixels, is an octave. */
const PIXELS_PER_OCTAVE = 150;
/** A finger that moves less than this isn't sliding. */
const STILL = 8;

/** What an arrow key does at once, and then in each second that it is held. */
const KEY_DEGREES = [3, 60] as const;
const KEY_CENTS = [25, 900] as const;

/** The globe turns by itself this fast, in degrees per second, while nobody touches it. */
const DRIFT = 4;
/** How long to say how the globe is turned, in seconds. */
const LAST_HINT = 8;

type State = "start" | "singing" | "again" | "done" | "broken";

function find<T extends Element>(selector: string): T {
  const found = document.querySelector<T>(selector);
  if (!found) throw new Error(`the page has no ${selector}`);
  return found;
}

const canvas = find<HTMLCanvasElement>("#globe");
const start = find<HTMLFormElement>("#start");
const begin = find<HTMLButtonElement>("#begin");
const hint = find<HTMLElement>("#hint");
const finish = find<HTMLButtonElement>("#finish");
const again = find<HTMLButtonElement>("#again");
const another = find<HTMLButtonElement>("#another");

let state: State = "start";
/** Whether the page is broken only because a part of it didn't load. */
let missing = false;
let phase: Phase = Phase.Opening;
let pitch = FIRST_PITCH;

/** A note that sounds now, and where the page's marks for it are. */
interface Note {
  finger: number;
  place: Place;
}
interface Touch extends Note {
  /** Where on the page the pitch would be `from`. Missing until the finger slides. */
  zero?: number;
  startedAt: number;
  from: number;
  pitch: number;
}
/** Fingers and mouse buttons on the globe, and those that turn it instead. */
const touches = new Map<number, Touch>();
const turning = new Map<number, { x: number; y: number }>();
/** The note of the space bar. */
let held: Note | undefined;
/** Where the space bar sings from, once the keys are used. */
let cursor: { latitude: number; longitude: number } | undefined;
const keys = new Set<string>();
/** Every place that was sung from in this song. */
let sungFrom: Place[] = [];

/** What the singer has done so far, which decides what the page says next. */
let used: "touch" | "mouse" | "keys" = "touch";
let hasSung = false;
let slidAt: number | undefined;
/** Whether the song was asked to end. */
let finishing = false;

const calm = matchMedia("(prefers-reduced-motion: reduce)");

let cantDraw: unknown = new Error("no WebGL2");
const globe = (() => {
  try {
    return Globe.on(canvas);
  } catch (why) {
    cantDraw = why;
  }
})();
const instrument = new Instrument({
  globe: (places, triangles) => globe?.shape(places, triangles),
  land: (surface) => globe?.land(surface),
  progress: (now) => {
    phase = now;
    // The song is closing. The engine lets no new note begin, and none is held.
    if (phase >= Phase.Close) endNotes();
    say();
  },
  playing: () => say(),
  over: () => {
    become("done");
    if (used === "keys") again.focus();
  },
  broken: (why) => {
    instrument.stop();
    fail(why);
  },
});
/** For the tests on phones, which have no console. */
const measures = new URLSearchParams(location.search).has("measure") ? new Measures(instrument) : undefined;
if (!globe) fail(cantDraw);

/** For the tests, and for looking behind the scenes. */
Object.assign(globalThis, { instrument, view: globe });

function canSing(): boolean {
  return state === "singing" && phase < Phase.Close;
}

function fail(why: unknown): void {
  if (state === "broken") return;
  console.error(why);
  missing = why instanceof Missing;
  measures?.wrong(why);
  become("broken");
}

function become(next: State): void {
  // Whoever is turning the globe can go on.
  endNotes();
  state = next;
  document.body.dataset.state = next;
  start.hidden = next !== "start";
  // Before the song, the only thing to do is to begin.
  canvas.tabIndex = next === "start" || next === "broken" ? -1 : 0;
  finish.hidden = next !== "singing" && next !== "again";
  finish.textContent = next === "again" ? "Stop" : "Finish";
  again.hidden = another.hidden = next !== "done";
  say();
  measures?.song(next === "singing" || next === "again");
  void keepAwake(next === "singing" || next === "again");
}

function say(): void {
  const words = wordsNow();
  if (hint.textContent !== words) hint.textContent = words;
  // There is nothing to finish until you have a voice.
  finish.disabled = state === "singing" && (phase === Phase.Opening || phase >= Phase.Close || finishing);
}

function wordsNow(): string {
  if (missing) return "A part of this page didn't load. Reload it to try again";
  if (state === "broken") return "This browser can't sing. Please try a newer one.";
  if (state !== "singing" && state !== "again") return "";
  if (instrument.interrupted && document.visibilityState === "visible") {
    return used === "keys" ? "Press any key to go on" : "Touch to go on";
  }
  if (state === "again") return "";
  if (phase === Phase.Opening && !hasSung) return "Listen";
  if (phase === Phase.Late || (finishing && phase === Phase.Voice)) return "Rest, and the choir will end the song";
  if (phase >= Phase.Close) return "";
  if (!hasSung) {
    if (used === "keys") return "Now you. Hold Space to sing. Arrow keys choose where";
    return used === "mouse" ? "Now you. Press the globe and hold" : "Now you. Touch the globe and hold";
  }
  if (slidAt === undefined) {
    return used === "keys" ? "While you sing, bend the note with ↑ and ↓" : "While you hold, slide up or down";
  }
  if (performance.now() - slidAt < 1000 * LAST_HINT) {
    return used === "keys" ? "Let go, and choose another place" : "Drag beside the globe to turn it";
  }
  return "";
}

// Beginning and ending.

function reset(): void {
  phase = Phase.Opening;
  hasSung = false;
  slidAt = undefined;
  finishing = false;
}

function sound(begun: Promise<void>): void {
  begun.catch(fail);
}

start.addEventListener("submit", (event) => {
  event.preventDefault();
  const choir = Number(new FormData(start).get("choir"));
  sound(instrument.sing(choir));
  reset();
  pitch = FIRST_PITCH;
  sungFrom = [];
  globe?.clear();
  become("singing");
  if (used === "keys") {
    useKeys();
    canvas.focus();
  }
});

again.addEventListener("click", () => {
  if (!instrument.sung) return;
  sound(instrument.singAgain(instrument.sung));
  reset();
  globe?.clear();
  become("again");
});

another.addEventListener("click", () => {
  globe?.clear();
  sungFrom = [];
  cursor = undefined;
  become("start");
  if (used === "keys") begin.focus();
});

finish.addEventListener("click", () => {
  if (state === "again") {
    instrument.stop();
    become("done");
  } else {
    instrument.finish();
    finishing = true;
    say();
  }
});

// Singing.

function press(at: Place, { timeStamp }: Event): number {
  hasSung = true;
  sungFrom.push(at);
  const finger = instrument.press(pitch, LOUDNESS, at, timeStamp);
  say();
  return finger;
}

function slide(finger: number, to: number): void {
  pitch = Math.max(LOWEST, Math.min(HIGHEST, to));
  slidAt ??= performance.now();
  instrument.bend(finger, pitch);
}

/** Ends every note, whoever holds it. */
function endNotes(): void {
  for (const { finger } of touches.values()) instrument.release(finger);
  if (held) instrument.release(held.finger);
  held = undefined;
  touches.clear();
}

/** Forgets every finger and key as well. */
function letGo(): void {
  endNotes();
  turning.clear();
  keys.clear();
}

// Whatever was used last decides how the page puts things. This comes before anything else
// hears of it.
addEventListener(
  "pointerdown",
  ({ pointerType }) => {
    used = pointerType === "mouse" ? "mouse" : "touch";
  },
  { capture: true },
);
addEventListener(
  "keydown",
  (event) => {
    if (!event.ctrlKey && !event.metaKey && !event.altKey) used = "keys";
    // A key that is still held from singing mustn't press a button that has just come up.
    if (event.repeat && event.target instanceof HTMLButtonElement) event.preventDefault();
  },
  { capture: true },
);

canvas.addEventListener("pointerdown", (event) => {
  instrument.wake();
  if (event.button !== 0 || !globe) return;
  canvas.setPointerCapture(event.pointerId);
  if (!held) cursor = undefined;
  const { clientX: x, clientY: y, pointerId } = event;
  const at = globe.placeAt(x, y);
  if (at && canSing()) {
    touches.set(pointerId, { finger: press(at, event), place: at, startedAt: y, from: pitch, pitch });
  } else {
    turning.set(pointerId, { x, y });
  }
});

canvas.addEventListener("pointermove", ({ pointerId, clientX: x, clientY: y }) => {
  const touch = touches.get(pointerId);
  if (touch) {
    if (touch.zero === undefined) {
      const moved = y - touch.startedAt;
      if (Math.abs(moved) < STILL) return;
      // The slide begins here, so the pitch doesn't jump.
      touch.zero = touch.startedAt + Math.sign(moved) * STILL;
    }
    slide(touch.finger, touch.from + ((touch.zero - y) * 1200) / PIXELS_PER_OCTAVE);
    touch.pitch = pitch;
    return;
  }
  const last = turning.get(pointerId);
  if (last && globe) {
    // The globe follows the finger.
    const degrees = 180 / Math.PI / globe.radius;
    globe.turnBy((last.x - x) * degrees, (y - last.y) * degrees);
    turning.set(pointerId, { x, y });
  }
});

function lift({ pointerId }: PointerEvent): void {
  const touch = touches.get(pointerId);
  if (touch) instrument.release(touch.finger);
  touches.delete(pointerId);
  turning.delete(pointerId);
}
canvas.addEventListener("pointerup", lift);
canvas.addEventListener("pointercancel", lift);
canvas.addEventListener("lostpointercapture", lift);
canvas.addEventListener("contextmenu", (event) => event.preventDefault());
// Without this, a long touch on an iPhone brings up its magnifying glass.
canvas.addEventListener("touchstart", (event) => event.preventDefault(), { passive: false });

const ARROWS: Record<string, readonly [east: number, north: number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, 1],
  ArrowDown: [0, -1],
};

/** From now on, the page shows where the keys would sing from. */
function useKeys(): void {
  if (globe) cursor ??= { latitude: globe.latitude, longitude: globe.longitude };
}

/** Moves by a step for a key that was just pressed, or for some seconds of holding it. */
function keyMove([east, north]: readonly [number, number], seconds?: number): void {
  const far = ([step, speed]: readonly [number, number]) => (seconds === undefined ? step : speed * seconds);
  if (held) {
    if (north !== 0) slide(held.finger, pitch + north * far(KEY_CENTS));
  } else if (cursor) {
    // Near the poles, a step east is still about as long.
    const round = 1 / Math.max(0.2, Math.cos((cursor.latitude * Math.PI) / 180));
    cursor.longitude += east * round * far(KEY_DEGREES);
    cursor.latitude = Math.max(-90, Math.min(90, cursor.latitude + north * far(KEY_DEGREES)));
  }
}

addEventListener("keydown", (event) => {
  instrument.wake();
  // Buttons keep their own keys. A choir is already chosen, so Space begins there too.
  if (event.target instanceof HTMLButtonElement) return;
  if (event.target instanceof HTMLInputElement && event.key !== " ") return;
  if (event.ctrlKey || event.metaKey || event.altKey || !globe) return;
  const arrow = ARROWS[event.key];
  if (!arrow && event.key !== " ") return;
  event.preventDefault();
  if (event.repeat || state === "broken") return;
  if (state === "start") {
    if (arrow) return;
    begin.focus();
    start.requestSubmit(begin);
    return;
  }
  useKeys();
  if (arrow) {
    keys.add(event.key);
    keyMove(arrow);
  } else if (canSing() && !held && cursor) {
    const at = place(cursor.latitude, cursor.longitude);
    held = { finger: press(at, event), place: at };
  }
  say();
});

canvas.addEventListener("focus", () => {
  if (canvas.matches(":focus-visible") && touches.size === 0) useKeys();
});

addEventListener("keyup", ({ key }) => {
  keys.delete(key);
  if (key === " " && held) {
    instrument.release(held.finger);
    held = undefined;
  }
});

// A key or finger that is let go elsewhere would never be heard to end.
addEventListener("blur", letGo);
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") {
    letGo();
    instrument.pause();
  } else {
    instrument.wake();
    void keepAwake(state === "singing" || state === "again");
  }
});

/** The screen would go dark in a long song that is only listened to. */
let awake: WakeLockSentinel | undefined;
async function keepAwake(wanted: boolean): Promise<void> {
  try {
    if (!wanted) await awake?.release();
    else if ("wakeLock" in navigator) awake = await navigator.wakeLock.request("screen");
  } catch {
    // The phone would rather save its battery.
  }
}

// Drawing.

let before = performance.now();
function draw(now: number): void {
  requestAnimationFrame(draw);
  if (!globe) return;
  const seconds = Math.min(0.1, (now - before) / 1000);
  before = now;

  for (const key of keys) keyMove(ARROWS[key]!, seconds);
  if (cursor) {
    // The view follows the keys.
    const pull = 1 - Math.exp(-3 * seconds);
    const east = ((((cursor.longitude - globe.longitude) % 360) + 540) % 360) - 180;
    globe.turnBy(pull * east, pull * (0.8 * cursor.latitude - globe.latitude));
  } else if (touches.size === 0 && turning.size === 0 && !calm.matches) {
    globe.turnBy(DRIFT * seconds, 0);
  }
  if (state === "singing") say();

  const marks: Mark[] = sungFrom.map((place) => ({ place }));
  for (const touch of touches.values()) marks.push({ place: touch.place, pitch: touch.pitch });
  if (held) marks.push({ place: held.place, pitch });
  else if (cursor) marks.push({ place: place(cursor.latitude, cursor.longitude), cursor: true });
  globe.draw(marks);
}

say();
start.hidden = state !== "start";
document.body.dataset.state = state;
requestAnimationFrame(draw);
