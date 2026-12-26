// Bundle the page. Its security policy allows no script from elsewhere and none in the page.
import { readFileSync, rmSync, writeFileSync } from "node:fs";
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
  metafile: true,
});
// The licences ask that their text goes with each copy.
const names = Object.keys(metafile.inputs)
  .map((path) => /^node_modules\/((?:@[^/]+\/)?[^/]+)\//.exec(path)?.[1])
  .filter(Boolean);
const licences = [...new Set(names)]
  .sort()
  .map(
    (name) =>
      `${name}\n\n${readFileSync(`node_modules/${name}/LICENSE`, "utf8")}`,
  );
licences.push(`DocGit Serif\n\n${readFileSync("fonts/LICENSE", "utf8")}`);
writeFileSync("dist/LICENSES.txt", licences.join("\n\n"));

// A running tab needs its own build identity even if a deployment happens
// before its first network check.
import { createHash } from "node:crypto";
const app = readFileSync("dist/app.js", "utf8");
const hash = createHash("sha256");
for (const path of [
  "dist/app.js",
  "dist/projects-worker.js",
  "web/index.html",
  "web/style.css",
  "package-lock.json",
  "target/wasm32-unknown-unknown/release/docgit_core.wasm",
])
  hash.update(readFileSync(path));
const version = hash.digest("hex");
writeFileSync("dist/version.txt", version);
writeFileSync("dist/app.js", app.replaceAll("__DOCGIT_BUILD__", version));
