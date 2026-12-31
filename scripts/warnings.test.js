import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");

test("every loss that a reader names has its sentence in English and French", () => {
  const files = readdirSync(new URL("src/formats", root), { recursive: true })
    // What a text copy leaves out has sentences of its own.
    .filter((name) => name.endsWith(".rs") && name !== "text.rs")
    .map((name) => read("src/formats/" + name.replaceAll("\\", "/")));
  const kinds = new Set(["frames", "styles", "flow", "cells"]);
  for (const code of files)
    for (const [, kind] of code.matchAll(
      /(?:found\.insert|\.find)\("([a-zA-Z]+)"\)/g,
    ))
      kinds.add(kind);
  assert.ok(kinds.size > 20, "the readers were not understood");
  const parts = read("web/project-words.ts")
    .split(/^ {2}found: \{$/m)
    .slice(1);
  assert.equal(parts.length, 2);
  for (const part of parts) {
    const said = part.slice(0, part.search(/^ {2}\}/m));
    for (const kind of kinds)
      assert.match(said, new RegExp(`^ {4}${kind}:`, "m"), kind);
  }
});
