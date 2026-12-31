// Sings into the page the way people do, in real time.

import { expect, type Page, test } from "@playwright/test";
import type { Instrument } from "../src/instrument.ts";

declare const instrument: Instrument;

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

/** Waits for the choir to finish its opening. */
async function waitForYourTurn(page: Page): Promise<void> {
  await expect(page.locator("#hint")).toContainText("Now you", { timeout: 40_000 });
}

/** Notes how far the song's clock and the real one have come, to compare them later. */
async function clocks(page: Page): Promise<{ song: number; real: number }> {
  return page.evaluate(async () => {
    const { context } = instrument["audio"]!;
    // The song's clock moves in small jumps.
    const before = context.currentTime;
    while (context.currentTime === before) await new Promise((next) => setTimeout(next));
    return { song: context.currentTime, real: performance.now() / 1000 };
  });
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
    const program = await (await fetch("engine.wasm")).arrayBuffer();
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

/** The land was there on every half-beat, and the sound never stopped for it. */
async function expectNoDelays(page: Page, start: { song: number; real: number }): Promise<void> {
  const end = await clocks(page);
  const [song, real] = [end.song - start.song, end.real - start.real];
  expect(Math.abs(song - real)).toBeLessThan(0.3);
  expect(await page.evaluate(() => instrument.slowest)).toBeLessThan(1);
}

/** What a song's first bytes say: engine, theme, choir and number of notes, if below 128. */
const head = ({ song }: { song: number[] }) => song.slice(0, 4);

test.describe("on a phone", () => {
  test.use({ viewport: PHONE, hasTouch: true });
  test.skip(({ browserName }) => browserName !== "chromium", "only Chromium lets a test hold a finger");

  test("a whole song can be sung by touch", async ({ page }) => {
    await page.goto("/");
    await page.getByText("Glass").tap();
    await page.getByRole("button", { name: "Touch to begin" }).tap();
    await waitForYourTurn(page);
    const start = await clocks(page);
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
    await expectNoDelays(page, start);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(PHONE.width);

    const sung = await ending(page);
    expect(notes).toBeGreaterThan(30);
    expect(head(sung)).toEqual([0, 1, 1, notes]);
    expect(await landOf(page, sung.song)).toEqual(sung.heights);
  });

  test("everything on the page is there to touch", async ({ page }) => {
    await page.goto("/");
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
  await page.goto("/");
  // Safari only moves to buttons with Tab if asked, so begin without it.
  await page.keyboard.press("Space");
  await waitForYourTurn(page);
  const start = await clocks(page);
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
  await expectNoDelays(page, start);
  const sung = await ending(page);
  expect(notes).toBeGreaterThan(20);
  expect(head(sung)).toEqual([0, 1, 0, notes]);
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
  await page.goto("/");
  await page.getByText("Voices").click();
  await page.getByRole("button", { name: "Touch to begin" }).click();
  // Nobody has to wait for the choir.
  await page.waitForTimeout(3000);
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

test("a song can be broken off and another begun", async ({ page }) => {
  await page.goto("/");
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
  await page.getByRole("button", { name: "Touch to begin" }).click();
  await expect(page.getByRole("button", { name: "Finish" })).toBeEnabled({ timeout: 40_000 });
  await page.getByRole("button", { name: "Finish" }).click();
  expect(head(await ending(page))).toEqual([0, 1, 1, 0]);
});
