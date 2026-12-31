// The same song gives exactly the same land on every device. This test and
// tools/tests/same_bytes.rs compare one song with the same stored fingerprint.

import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";

const root = new URL("../../", import.meta.url);

test("the land has the same bytes as on Linux", async ({ page }) => {
  const engine = await readFile(new URL("target/wasm32-unknown-unknown/release/engine_wasm.wasm", root));
  const song = await readFile(new URL("songs/test-1.song", root));
  const fingerprint = await readFile(new URL("songs/test-1.land.sha256", root), "utf8");

  const land = await page.evaluate(
    async ([engine, song]) => {
      const { instance } = await WebAssembly.instantiate(Uint8Array.from(engine));
      const doors = instance.exports as {
        memory: WebAssembly.Memory;
        room_for_song(length: number): number;
        land_of_song(): number;
        heights(): number;
      };
      const room = doors.room_for_song(song.length);
      new Uint8Array(doors.memory.buffer).set(song, room);
      const places = doors.land_of_song();
      return Array.from(new Uint8Array(doors.memory.buffer, doors.heights(), places * 8));
    },
    [Array.from(engine), Array.from(song)] as const,
  );

  expect(land.length).toBe(10_242 * 8);
  expect(createHash("sha256").update(Uint8Array.from(land)).digest("hex")).toBe(fingerprint.trim());
});
