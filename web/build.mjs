// Puts the site together in dist/. The engine must be built first: `npm run engine`.
// `node build.mjs --serve` also shows it on this computer. `--port` says where, and `--root`
// which folder is the top of the site.
//
// Everything but index.html goes into a folder named after its contents. So a browser that
// still has an old file never uses it together with new ones.

import { createHash } from "node:crypto";
import { cp, mkdir, readdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { build, context } from "esbuild";

const { values } = parseArgs({
  options: {
    serve: { type: "boolean", default: false },
    port: { type: "string", default: "4173" },
    root: { type: "string", default: "dist" },
  },
});
const here = (path) => new URL(path, import.meta.url);
const absWorkingDir = fileURLToPath(here("."));

await rm(here("dist"), { recursive: true, force: true });
await mkdir(here("dist/release"), { recursive: true });
await cp(here("style.css"), here("dist/release/style.css"));
await cp(here("../target/wasm32-unknown-unknown/release/engine_wasm.wasm"), here("dist/release/engine.wasm"));
await build({
  absWorkingDir,
  entryPoints: ["main", "singer", "thinker", "land", "check"].map((name) => `src/${name}.ts`),
  outdir: "dist/release",
  bundle: true,
  // Every file is a program of its own, so nothing may leak out of it.
  format: "iife",
  target: "es2022",
  minify: true,
  sourcemap: true,
  loader: { ".song": "binary", ".sha256": "text" },
  logLevel: "info",
});

const contents = createHash("sha256");
for (const file of (await readdir(here("dist/release"))).sort()) {
  contents.update(`${file}\n`).update(await readFile(here(`dist/release/${file}`)));
}
const release = contents.digest("hex").slice(0, 8);
await rename(here("dist/release"), here(`dist/${release}`));
const page = await readFile(here("index.html"), "utf8");
await writeFile(here("dist/index.html"), page.replaceAll('"release/', `"${release}/`));

if (values.serve) {
  const site = await context({ absWorkingDir, logLevel: "info" });
  await site.serve({ host: "127.0.0.1", port: Number(values.port), servedir: values.root });
}
