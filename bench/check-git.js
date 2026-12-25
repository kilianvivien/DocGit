import {
  readFileSync,
  mkdtempSync,
  mkdirSync,
  writeFileSync,
  rmSync,
} from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { strictEqual } from "node:assert";

// Exercise the same Wasm object writer with Git as the independent reader.
const root = mkdtempSync(join(tmpdir(), "docgit-bench-objects-"));
const git = (...args) =>
  execFileSync("git", ["-C", root, ...args], { encoding: "utf8" }).trim();
try {
  git("init", "--bare", "--object-format=sha256", "--initial-branch=main");
  const bytes = (ptr, n) => Buffer.from(wasm.memory.buffer, ptr, n);
  const {
    instance: { exports: wasm },
  } = await WebAssembly.instantiate(
    readFileSync("target/wasm32-unknown-unknown/release/examples/storage.wasm"),
    {
      store: {
        insert(id, p, n) {
          const oid = bytes(id, 32).toString("hex");
          const dir = root + "/objects/" + oid.slice(0, 2);
          mkdirSync(dir, { recursive: true });
          writeFileSync(dir + "/" + oid.slice(2), bytes(p, n));
        },
        lookup() {
          throw Error("unexpected lookup");
        },
      },
    },
  );
  let head;
  for (let i = 0; i <= 500; i++)
    head = bytes(wasm.advance(), 32).toString("hex");
  git("update-ref", "refs/heads/main", head);
  git("fsck", "--strict", "--no-progress");
  strictEqual(git("rev-list", "--count", "main"), "501");
  strictEqual(head, readFileSync("bench/head.txt", "utf8").trim());
  console.log("Git verified 501 commits and the expected final head.");
} finally {
  rmSync(root, { recursive: true, force: true });
}
