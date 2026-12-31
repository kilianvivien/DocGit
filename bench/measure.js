// Run serially. A missed latency budget should not suppress the other measurements.
import { readFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { spawnSync } from "node:child_process";

const sizes = {};
for (const [file, baseline] of Object.entries({
  "app.js": 289000,
  "docgit_core.wasm": 1935000,
  "docgit_reader.wasm": 3600000,
})) {
  const bytes = readFileSync("dist/" + file);
  const gzip = gzipSync(bytes).length;
  sizes[file] = { bytes: bytes.length, gzip, baseline };
  if (gzip > baseline * 1.05) {
    console.error(file, "exceeds the compressed size allowance");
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
