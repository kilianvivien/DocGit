// Bundle the page. Its security policy allows no script from elsewhere and none in the page.
import { copyFileSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { build } from "esbuild";

rmSync("dist", { recursive: true, force: true });
const { metafile } = await build({
  entryPoints: ["web/app.ts", "web/projects-worker.ts"],
  outdir: "dist",
  bundle: true,
  format: "esm",
  target: "es2022",
  minify: true,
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
// Apart from the page: they are loaded only when someone opens them.
await build({
  entryPoints: ["web/licences.ts", "web/tutorial.ts"],
  outdir: "dist",
  bundle: true,
  format: "esm",
  target: "es2022",
  minify: true,
});
// The licences ask that their text goes with each copy.
const { parts, texts } = JSON.parse(readFileSync("web/licences.json", "utf8"));
const all = new Set(parts.map(({ name }) => name));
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
const app = readFileSync("dist/app.js", "utf8");
const hash = createHash("sha256");
for (const ext of ["svg", "ico"]) {
  const name = "dist/favicon." + ext;
  copyFileSync("desktop/packaging/docgit." + ext, name);
  hash.update(readFileSync(name));
}
for (const path of [
  "dist/app.js",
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
writeFileSync("dist/app.js", app.replaceAll("__DOCGIT_BUILD__", version));
