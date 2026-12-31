// Makes the land of the test song on this device, and compares it with the stored fingerprint.
// Only `?measure` asks for it.

import fingerprint from "../../songs/test-1.land.sha256";
import song from "../../songs/test-1.song";
import { Engine } from "./engine.ts";

export interface Checked {
  same: boolean;
  seconds: number;
}

async function check(): Promise<Checked> {
  const response = await fetch("engine.wasm");
  if (!response.ok) throw new Error(`engine.wasm: ${response.status}`);
  const engine = new Engine(await response.arrayBuffer());
  const began = performance.now();
  engine.put(song);
  engine.doors.land_of_song();
  const seconds = (performance.now() - began) / 1000;
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", engine.numbers()));
  const found = Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
  return { same: found === fingerprint.trim(), seconds };
}

check().then(postMessage, (why) => {
  // Outside the promise, the page hears of it.
  setTimeout(() => {
    throw why;
  });
});
