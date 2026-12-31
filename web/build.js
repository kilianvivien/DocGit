// Bundle the page. Its security policy allows no script from elsewhere and none in the page.
import { copyFileSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { build } from "esbuild";

rmSync("dist", { recursive: true, force: true });
const { metafile } = await build({
  entryPoints: ["web/app.ts"],
  outdir: "dist",
  bundle: true,
  format: "esm",
  target: "es2022",
  minify: true,
  // Modules are always read as UTF-8, and accents weigh less that way.
  charset: "utf8",
  // `later.js` is fetched after the page. What both need is in `chunk.js`. The desktop apps list
  // their files, so there must be no other.
  splitting: true,
  chunkNames: "[name]",
  // The instructions of the agent.
  loader: { ".md": "text" },
  plugins: [
    {
      name: "licences",
      setup: ({ onResolve }) =>
        onResolve({ filter: /^\.\/(licences|tutorial)\.js$/ }, ({ path }) => ({
          path,
          external: true,
        })),
    },
  ],
  metafile: true,
});
// Apart from the page: the worker, and what is loaded only when someone opens it.
await build({
  entryPoints: ["web/licences.ts", "web/tutorial.ts", "web/projects-worker.ts"],
  outdir: "dist",
  bundle: true,
  format: "esm",
  target: "es2022",
  minify: true,
});
// The licences ask that their text goes with each copy.
const { parts, texts } = JSON.parse(readFileSync("web/licences.json", "utf8"));
const all = new Set(parts.map(({ name }) => name));
const made = Object.keys(metafile.outputs).sort().join();
if (made !== "dist/app.js,dist/chunk.js,dist/later.js")
  throw Error(`List the new files in both desktop apps: ${made}`);
for (const path of Object.keys(metafile.inputs)) {
  const name = /^node_modules\/((?:@[^/]+\/)?[^/]+)\//.exec(path)?.[1];
  if (name && !all.has(name)) throw Error(`Run npm run licences: ${name}`);
}
writeFileSync(
  "dist/LICENSES.txt",
  texts
    .map((text, at) => {
      const users = parts.filter((part) => part.texts.includes(at));
      const names = users.map(({ name, version }) => `${name} ${version}`);
      return `${names.map((name) => name.trim()).join("\n")}\n\n${text}\n`;
    })
    .join(`\n${"-".repeat(72)}\n\n`),
);

// A running tab needs its own build identity even if a deployment happens
// before its first network check.
import { createHash } from "node:crypto";
const hash = createHash("sha256");
for (const ext of ["svg", "ico"]) {
  const name = "dist/favicon." + ext;
  copyFileSync("desktop/packaging/docgit." + ext, name);
  hash.update(readFileSync(name));
}
for (const path of [
  "dist/app.js",
  "dist/chunk.js",
  "dist/later.js",
  "dist/projects-worker.js",
  "dist/licences.js",
  "dist/tutorial.js",
  "web/index.html",
  "web/style.css",
  "package-lock.json",
  "target/wasm32-unknown-unknown/release/docgit_core.wasm",
  "target/wasm32-unknown-unknown/release/docgit_reader.wasm",
])
  hash.update(readFileSync(path));
const version = hash.digest("hex");
writeFileSync("dist/version.txt", version);
for (const path of ["dist/app.js", "dist/chunk.js", "dist/later.js"]) {
  const text = readFileSync(path, "utf8");
  writeFileSync(path, text.replaceAll("__DOCGIT_BUILD__", version));
}
