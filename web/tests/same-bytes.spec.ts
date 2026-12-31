// The same song gives exactly the same land on every device. This test and
// tools/tests/same_bytes.rs compare one song with the same stored fingerprints.

import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";

const root = new URL("../../", import.meta.url);

const checks = [
  { title: "the land has the same bytes as on Linux", door: "land_of_song", file: "test-1.land.sha256" },
  { title: "the sums are the same before rounding too", door: "check_of_song", file: "test-1.unrounded.sha256" },
] as const;

for (const { title, door, file } of checks) {
  test(title, async ({ page }) => {
    const engine = await readFile(new URL("target/wasm32-unknown-unknown/release/engine_wasm.wasm", root));
    const song = await readFile(new URL("songs/test-1.song", root));
    const fingerprint = await readFile(new URL(`songs/${file}`, root), "utf8");

    const bytes = await page.evaluate(
      async ([program, song, door]) => {
        const { instance } = await WebAssembly.instantiate(Uint8Array.from(program));
        const doors = instance.exports as {
          memory: WebAssembly.Memory;
          room(length: number): number;
          land_of_song(): void;
          check_of_song(): void;
          numbers(): number;
          numbers_length(): number;
        };
        const room = doors.room(song.length);
        new Uint8Array(doors.memory.buffer).set(song, room);
        doors[door]();
        return Array.from(new Uint8Array(doors.memory.buffer, doors.numbers(), doors.numbers_length() * 8));
      },
      [Array.from(engine), Array.from(song), door] as const,
    );

    expect(bytes.length).toBe(10_242 * 8);
    expect(createHash("sha256").update(Uint8Array.from(bytes)).digest("hex")).toBe(fingerprint.trim());
  });
}
