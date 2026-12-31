// Sings into the page the way people do, in real time.

import { expect, type Page, test } from "@playwright/test";
import type { Globe } from "../src/globe.ts";
import type { Instrument } from "../src/instrument.ts";

declare const instrument: Instrument;
declare const view: Globe;

const PHONE = { width: 360, height: 640 };

/** Fingers on a touch screen. Only Chromium lets a test hold and slide them. */
async function fingers(page: Page) {
  const devtools = await page.context().newCDPSession(page);
  const down = new Map<number, { x: number; y: number }>();
  const send = (type: "touchStart" | "touchMove" | "touchEnd") =>
    devtools.send("Input.dispatchTouchEvent", {
      type,
      touchPoints: [...down].map(([id, point]) => ({ id, ...point })),
    });
  return {
    async press(id: number, x: number, y: number) {
      down.set(id, { x, y });
      await send("touchStart");
    },
    async slide(id: number, x: number, y: number) {
      down.set(id, { x, y });
      await send("touchMove");
    },
    async lift(id: number) {
      down.delete(id);
      await send("touchEnd");
    },
  };
}

// If something goes wrong in the page, this says what.
test.beforeEach(({ page }) => {
  page.on("console", (message) => {
    if (message.type() === "error") console.log(`the page says: ${message.text()}`);
  });
  page.on("pageerror", (error) => console.log(`the page failed: ${error}`));
});

test.afterEach(async ({ page }, { status, expectedStatus }) => {
  if (status === expectedStatus) return;
  const found = page.evaluate(() => ({
    state: document.body.dataset.state,
    hint: document.querySelector("#hint")?.textContent,
    sound: instrument["audio"]?.context.state,
    time: instrument["audio"]?.context.currentTime,
    health: instrument.health,
  }));
  const tooLong = new Promise((next) => setTimeout(next, 10_000, "nothing, the page is stuck"));
  console.log("the page has", await Promise.race([found, tooLong]).catch(String));
});

/** Opens the page, and waits until there is a globe to sing to. */
async function open(page: Page, search = ""): Promise<void> {
  await page.goto(`./${search}`);
  await page.waitForFunction(() => view["places"].length > 0);
}

/** Waits for the choir to finish its opening. */
async function waitForYourTurn(page: Page): Promise<void> {
  await expect(page.locator("#hint")).toContainText("Now you", { timeout: 40_000 });
}

/** Waits for the end of the song, and returns what it left. */
async function ending(page: Page): Promise<{ song: number[]; heights: number[] }> {
  await expect(page.locator("body")).toHaveAttribute("data-state", "done", { timeout: 60_000 });
  return page.evaluate(() => {
    const { song, heights } = instrument.sung!;
    return { song: Array.from(song), heights: Array.from(new Uint8Array(heights.buffer)) };
  });
}

/** The land that a fresh engine makes from a song, all at once. */
async function landOf(page: Page, song: number[]): Promise<number[]> {
  return page.evaluate(async (song) => {
    const { src } = document.querySelector("script")!;
    const program = await (await fetch(new URL("engine.wasm", src))).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(program);
    const doors = instance.exports as {
      memory: WebAssembly.Memory;
      room(length: number): number;
      land_of_song(): void;
      numbers(): number;
      numbers_length(): number;
    };
    const room = doors.room(song.length);
    new Uint8Array(doors.memory.buffer).set(song, room);
    doors.land_of_song();
    return Array.from(new Uint8Array(doors.memory.buffer, doors.numbers(), doors.numbers_length() * 8));
  }, song);
}

/** The land was there on every half-beat, the choir got its answers, and the sound never
 * stopped for any of it. */
async function expectNoDelays(page: Page): Promise<void> {
  const [slowest, health] = await page.evaluate(() => [instrument.slowest, instrument.health!] as const);
  console.log(`the land was ${slowest.toFixed(2)} s behind, the singer`, health);
  expect(slowest).toBeLessThan(1);
  // The machine that runs the checks is busy and stalls now and then. A singer who can't
  // keep up has a gap every few seconds.
  expect(health.gaps).toBeLessThan(5);
  expect(health.load).toBeLessThan(0.7);
  expect(health.asked).toBeGreaterThan(0);
  expect(health.answered).toBe(health.asked);
}

/** How loud the page is, over the next half second. */
async function loudness(page: Page): Promise<number> {
  return page.evaluate(async () => {
    const { context, volume } = instrument["audio"]!;
    const ear = new AnalyserNode(context, { fftSize: 8192 });
    volume.connect(ear);
    await new Promise((next) => setTimeout(next, 500));
    const heard = new Float32Array(ear.fftSize);
    ear.getFloatTimeDomainData(heard);
    volume.disconnect(ear);
    return Math.sqrt(heard.reduce((sum, x) => sum + x * x, 0) / heard.length);
  });
}

/** What a song's first bytes say: engine, theme, choir and number of notes, if below 128. */
const head = ({ song }: { song: number[] }) => song.slice(0, 4);

test.describe("on a phone", () => {
  test.use({ viewport: PHONE, hasTouch: true });
  test.skip(({ browserName }) => browserName !== "chromium", "only Chromium lets a test hold a finger");

  test("a whole song can be sung by touch", async ({ page }) => {
    await open(page);
    await page.getByText("Glass").tap();
    await page.getByRole("button", { name: "Touch to begin" }).tap();
    await waitForYourTurn(page);
    const hand = await fingers(page);
    const late = page.getByText("Rest, and the choir will end the song");

    let notes = 0;
    for (; !(await late.isVisible()); notes++) {
      // All over the globe, now with one finger and now with two.
      const x = 180 + 120 * Math.cos(2.4 * notes);
      const y = 320 + 120 * Math.sin(2.4 * notes);
      await hand.press(1, x, y);
      if (notes % 5 === 4) {
        await hand.press(2, 180, 320);
        notes++;
      }
      for (let step = 0; step < 12; step++) {
        await hand.slide(1, x, y + 9 * step * (notes % 3 === 0 ? 1 : -1));
        await page.waitForTimeout(60);
      }
      await page.waitForTimeout(300 * (notes % 4));
      if (notes % 5 === 0 && notes > 0) await hand.lift(2);
      await hand.lift(1);
      await page.waitForTimeout(150);
    }
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(PHONE.width);

    const sung = await ending(page);
    await expectNoDelays(page);
    // How many fit depends on how fast the machine passes on the fingers.
    expect(notes).toBeGreaterThan(8);
    expect(head(sung)).toEqual([0, 1, 1, notes]);
    expect(await landOf(page, sung.song)).toEqual(sung.heights);
  });

  test("everything on the page is there to touch", async ({ page }) => {
    await open(page);
    for (const locator of [page.locator("#begin"), ...(await page.locator("label span").all())]) {
      const box = (await locator.boundingBox())!;
      expect(box.height).toBeGreaterThanOrEqual(44);
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(PHONE.width);
    }
  });
});

test("a whole song can be sung with only a keyboard", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "a whole song in one browser is enough");
  await open(page);
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Space");
  await waitForYourTurn(page);
  await expect(page.locator("#hint")).toContainText("Hold Space to sing");
  const late = page.getByText("Rest, and the choir will end the song");
  const arrows = ["ArrowRight", "ArrowUp", "ArrowRight", "ArrowDown"];
  let notes = 0;
  for (; !(await late.isVisible()); notes++) {
    await page.keyboard.down(arrows[notes % 4]!);
    await page.waitForTimeout(500);
    await page.keyboard.up(arrows[notes % 4]!);
    await page.keyboard.down("Space");
    await page.waitForTimeout(400);
    await page.keyboard.down(notes % 8 < 4 ? "ArrowUp" : "ArrowDown");
    await page.waitForTimeout(400);
    await page.keyboard.up(notes % 8 < 4 ? "ArrowUp" : "ArrowDown");
    await page.waitForTimeout(200);
    await page.keyboard.up("Space");
  }
  const sung = await ending(page);
  await expectNoDelays(page);
  expect(notes).toBeGreaterThan(8);
  expect(head(sung)).toEqual([0, 2, 2, notes]);
  expect(await landOf(page, sung.song)).toEqual(sung.heights);

  // The keyboard is still enough afterwards.
  await expect(page.getByRole("button", { name: "Hear it again" })).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: "Touch to begin" })).toBeFocused();
});

test("a performance gives the same land when it is heard again", async ({ page }) => {
  const strangers: string[] = [];
  page.on("request", (request) => {
    if (!request.url().startsWith("http://127.0.0.1:") && !request.url().startsWith("data:")) {
      strangers.push(request.url());
    }
  });
  await open(page);
  await page.getByText("Voices").click();
  await page.getByRole("button", { name: "Touch to begin" }).click();
  // Nobody has to wait for the choir.
  await page.waitForTimeout(3000);
  expect(await loudness(page)).toBeGreaterThan(0.01);
  const { width, height } = page.viewportSize()!;
  await page.mouse.move(width / 2 - 100, height / 2);
  await page.mouse.down();
  await page.mouse.move(width / 2 - 100, height / 2 - 90, { steps: 20 });
  await page.waitForTimeout(1500);
  await page.mouse.up();
  await page.mouse.click(width / 2 + 50, height / 2 + 100);
  await expect(page.getByRole("button", { name: "Finish" })).toBeEnabled({ timeout: 40_000 });
  await page.mouse.down();
  // The page lets go of a note if it can't know when you do.
  await page.evaluate(() => dispatchEvent(new Event("blur")));
  await page.waitForTimeout(3000);
  await page.mouse.up();
  await page.getByRole("button", { name: "Finish" }).click();

  const first = await ending(page);
  expect(head(first)).toEqual([0, 2, 2, 3]);
  // The last note is short and has no bends, so its loudness is the last byte. Before it
  // come the pitch, as far from the last one as before, and the length in ticks.
  expect(first.song.slice(-3)).toEqual([expect.any(Number), 0, 100]);
  expect(first.song.at(-3)).toBeLessThan(100);
  expect(await landOf(page, first.song)).toEqual(first.heights);

  await page.getByRole("button", { name: "Hear it again" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-state", "again");
  const second = await ending(page);
  expect(second).toEqual(first);
  expect(strangers).toEqual([]);
});

test("a song goes on after an interruption, and the globe turns while it closes", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Touch to begin" }).click();
  await expect(page.getByRole("button", { name: "Finish" })).toBeEnabled({ timeout: 40_000 });
  // As when a phone rings.
  await page.evaluate(() => instrument["audio"]!.context.suspend());
  await expect(page.locator("#hint")).toHaveText("Touch to go on");
  const { width, height } = page.viewportSize()!;
  await page.mouse.click(5, height / 2);
  await expect(page.locator("#hint")).toContainText("Now you");
  // Off for a moment and on again, before the browser has had time to stop.
  await page.evaluate(() => {
    instrument.pause();
    instrument.wake();
  });
  await page.getByRole("button", { name: "Finish" }).click();
  await page.waitForTimeout(2500);

  // By now the choir sings its last chord, and all that is left is to look.
  const middle = () => page.evaluate(() => ({ longitude: view.longitude }));
  const before = await middle();
  await page.mouse.move(5, height / 2);
  await page.mouse.down();
  await page.mouse.move(5 + width / 4, height / 2, { steps: 30 });
  await page.waitForTimeout(500);
  await page.mouse.move(5 + width / 2, height / 2, { steps: 30 });
  await page.mouse.up();
  const after = await middle();
  const turned = (before.longitude - after.longitude + 360) % 360;
  expect(turned).toBeGreaterThan(30);
  expect(turned).toBeLessThan(330);
  await ending(page);
});

test("the page measures itself when asked, and never gets in the way", async ({ page }) => {
  await open(page);
  await expect(page.locator("#measures")).toHaveCount(0);

  await page.setViewportSize(PHONE);
  await open(page, "?measure");
  const measured = (name: string) => page.locator(`#measures dt:text-is("${name}") + dd`);
  await expect(measured("Same land")).toHaveText(/^yes, made in \d+\.\d s$/, { timeout: 60_000 });
  await page.getByRole("button", { name: "Touch to begin" }).click();
  await page.waitForTimeout(1000);
  // Right on the numbers.
  const { x, y, width } = (await page.locator("#measures").boundingBox())!;
  expect(x + width).toBeLessThanOrEqual(PHONE.width);
  await page.mouse.move(x + width / 2, y + 5);
  await page.mouse.down();
  await page.waitForTimeout(700);
  await page.mouse.up();
  await expect(measured("Touch to sound")).toHaveText(/^\d+ ms: \d+ ms here, \d+ ms after$/);
  // From the touch itself, even if the page is too busy to see it at once.
  const [note] = await page.evaluate(() => {
    const before = instrument.delays.length;
    const place = { latitude: 0, longitude: 0 };
    instrument.release(instrument.press(2700, 100, place, performance.now() - 200));
    return new Promise<typeof instrument.delays>((done) => {
      setTimeout(() => done(instrument.delays.slice(before)), 500);
    });
  });
  expect(note!.singer).toBeGreaterThanOrEqual(0.19);
  await expect(measured("Answers")).toHaveText(/^(\d+) of \1$/);
  await expect(measured("Land")).toHaveText(/^\d+ ms behind, at most \d+ ms$/);
  await expect(measured("Drawing")).toHaveText(/^\d+ a second, at least \d+$/);
  await expect(measured("Sound")).toHaveText(/^\d+% busy, at most [1-9]\d*%$/);
  await expect(measured("Gaps")).toHaveText(/^\d+, at most \d+ ms late$/);
  await expect(measured("Went wrong")).toHaveCount(0);
});

test("a page that didn't load whole says so", async ({ page }) => {
  await page.route("**/engine.wasm", (route) => route.fulfill({ status: 404 }));
  await page.goto("./?measure");
  await expect(page.locator("#hint")).toContainText("Reload it to try again");
  await expect(page.locator("#measures")).toContainText("engine.wasm");
  await expect(page.locator("#begin")).toBeHidden();

  // As when a new release has taken the old one's place.
  await page.route(/main\.js|style\.css/, (route) => route.fulfill({ status: 404 }));
  await page.goto("./");
  await expect(page.locator("#hint")).toBeVisible({ timeout: 10_000 });
  await expect(page.locator("#hint")).toContainText("reload the page");
  await expect(page.locator("#begin")).toBeHidden();
});

test("a song can be broken off and another begun", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Touch to begin" }).click();
  await expect(page.getByRole("button", { name: "Finish" })).toBeEnabled({ timeout: 40_000 });
  await page.getByRole("button", { name: "Finish" }).click();
  const crystal = await ending(page);
  expect(head(crystal)).toEqual([0, 1, 0, 0]);

  await page.getByRole("button", { name: "Hear it again" }).click();
  await page.waitForTimeout(1000);
  await page.getByRole("button", { name: "Stop" }).click();
  await page.getByRole("button", { name: "Sing another" }).click();
  await page.getByText("Glass").click();
  // Without a wait, the end of the last song is still under way.
  await page.getByRole("button", { name: "Touch to begin" }).click();
  await expect(page.getByRole("button", { name: "Finish" })).toBeEnabled({ timeout: 40_000 });
  expect(await loudness(page)).toBeGreaterThan(0.01);
  await page.getByRole("button", { name: "Finish" }).click();
  expect(head(await ending(page))).toEqual([0, 1, 1, 0]);
});
