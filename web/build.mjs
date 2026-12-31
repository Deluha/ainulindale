// Puts the site together in dist/. The engine must be built first: `npm run engine`.
// `node build.mjs --serve` also shows it on this computer, and `--port` says where.

import { cp, mkdir, rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { context } from "esbuild";

const { values } = parseArgs({
  options: { serve: { type: "boolean", default: false }, port: { type: "string", default: "4173" } },
});
const here = (path) => new URL(path, import.meta.url);

await rm(here("dist"), { recursive: true, force: true });
await mkdir(here("dist"));
await cp(here("index.html"), here("dist/index.html"));
await cp(here("style.css"), here("dist/style.css"));
await cp(here("../target/wasm32-unknown-unknown/release/engine_wasm.wasm"), here("dist/engine.wasm"));

const build = await context({
  absWorkingDir: fileURLToPath(here(".")),
  entryPoints: ["main", "singer", "thinker", "land"].map((name) => `src/${name}.ts`),
  outdir: "dist",
  bundle: true,
  // Every file is a program of its own, so nothing may leak out of it.
  format: "iife",
  target: "es2022",
  minify: true,
  sourcemap: true,
  logLevel: "info",
});
await build.rebuild();
if (values.serve) {
  await build.serve({ host: "127.0.0.1", port: Number(values.port), servedir: "dist" });
} else {
  await build.dispose();
}
