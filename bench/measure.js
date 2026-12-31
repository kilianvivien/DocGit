// Run serially. A missed latency budget should not suppress the other measurements.
import { readFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { spawnSync } from "node:child_process";

const sizes = {};
for (const [name, files, baseline] of [
  ["page at the start", ["app.js", "chunk.js"], 178500],
  ["page, just after", ["later.js"], 111000],
  ["core", ["docgit_core.wasm"], 1945000],
  ["reader", ["docgit_reader.wasm"], 3600000],
]) {
  const all = files.map((file) => readFileSync("dist/" + file));
  const gzip = all.reduce((sum, bytes) => sum + gzipSync(bytes).length, 0);
  const bytes = all.reduce((sum, { length }) => sum + length, 0);
  sizes[name] = { bytes, gzip, baseline };
  if (gzip > baseline * 1.05) {
    console.error(name, "exceeds the compressed size allowance");
    process.exitCode = 1;
  }
}
console.table(sizes);
if (!process.argv.includes("--sizes"))
  for (const script of ["typing", "negotiation"]) {
    const run = spawnSync(process.execPath, ["bench/" + script + ".js"], {
      stdio: "inherit",
    });
    if (run.error) throw run.error;
    if (run.status !== 0) process.exitCode = 1;
  }
