import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { verifyRelease } from "./verify-release.js";

test("release verification requires all four intact packages exactly once", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "docgit-packages-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const lines = [];
  for (const name of [
    "DocGit-mac-arm64.zip",
    "docgit_0.1.0_amd64.deb",
    "DocGit-setup-x64.exe",
    "DocGit-windows-x64.zip",
  ]) {
    await writeFile(join(folder, name), name);
    lines.push(createHash("sha256").update(name).digest("hex") + "  " + name);
  }
  const manifest = (entries) =>
    writeFile(join(folder, "SHA256SUMS.txt"), entries.join("\r\n") + "\r\n");
  await manifest(lines);
  await verifyRelease(folder);
  await manifest(lines.slice(1));
  await assert.rejects(verifyRelease(folder), /Missing packages/);
  await manifest([...lines, lines[0]]);
  await assert.rejects(verifyRelease(folder), /duplicate/);
  await manifest([lines[0].replace("DocGit-", "../DocGit-")]);
  await assert.rejects(verifyRelease(folder), /Unexpected/);
  await manifest(lines);
  await writeFile(join(folder, "DocGit-setup-x64.exe"), "truncated");
  await assert.rejects(verifyRelease(folder), /Checksum mismatch/);
});

test("every PRD requirement has one evidence entry and remaining checks", async () => {
  const read = (path) =>
    readFile(new URL("../docs/" + path, import.meta.url), "utf8");
  const ids = (text) =>
    [...text.matchAll(/^\| (R\d+) +\|/gm)].map((match) => match[1]);
  const required = ids(await read("PRD.md"));
  const record = await read("QUALIFICATION.md");
  assert.ok(required.length > 0);
  assert.deepEqual(ids(record), required);
  for (const row of record
    .split("\n")
    .filter((line) => /^\| R\d+ /.test(line))) {
    const [, id, evidence, remaining] = row
      .split("|")
      .map((cell) => cell.trim());
    assert.ok(evidence && remaining, id);
  }
});
