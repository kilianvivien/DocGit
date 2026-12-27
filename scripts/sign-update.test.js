import test from "node:test";
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync } from "node:crypto";
import { mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crates, modules, rust } from "./licences.js";
import { makeKey, news, publicKey, signUpdate } from "./sign-update.js";

// The whole way, from the key to the app, is in tests/update.spec.js.
test("a key is private, protected and never replaced", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "docgit-key-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const file = join(folder, "key.pem");
  assert.throws(() => makeKey(file, "short"), /12 characters/);
  assert.equal(
    Buffer.from(makeKey(file, "long enough for this"), "base64").length,
    32,
  );
  assert.match(await readFile(file, "utf8"), /BEGIN ENCRYPTED PRIVATE KEY/);
  if (process.platform !== "win32")
    assert.equal((await stat(file)).mode & 0o777, 0o600);
  assert.throws(() => makeKey(file, "long enough for this"), /EEXIST/);
  const inside = new URL("key.pem", import.meta.url).pathname;
  assert.throws(() => makeKey(inside, "long enough for this"), /outside/);
});

test("only the version and the key of the app are signed", async () => {
  const { privateKey: key } = generateKeyPairSync("ed25519");
  const source = (keys) =>
    `const VERSION: &str = "1.0.0";\nconst KEYS: &[&str] = &[${keys}];`;
  const give = (tag, keys) => signUpdate({ key, tag, source: source(keys) });
  await assert.rejects(give("v1.0.1", `"${publicKey(key)}"`), /calls itself/);
  await assert.rejects(give("v1.0.0", ""), /do not know this key/);
});

test("a release for some systems is signed when they are named", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "docgit-mac-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const { privateKey: key } = generateKeyPairSync("ed25519");
  const name = "DocGit-mac-arm64.zip";
  const sum = createHash("sha256").update(name).digest("hex");
  await writeFile(join(folder, name), name);
  await writeFile(join(folder, "SHA256SUMS.txt"), `${sum}  ${name}\n`);
  const notes = "**New since x**\n\n- One\n\n**Nouveautés**\n\n- Un\n";
  const source = `const VERSION: &str = "1.0.0";\nconst KEYS: &[&str] = &["${publicKey(key)}"];`;
  const ask = { key, folder, tag: "v1.0.0", notes, date: "d", source };
  await assert.rejects(signUpdate(ask), /Missing packages/);
  await assert.rejects(signUpdate({ ...ask, only: "mac,linux" }), /Missing/);
  for (const only of ["", "mac,mac", "Mac", "mac,"])
    await assert.rejects(signUpdate({ ...ask, only }), /Name the systems/);
  const [manifest] = await signUpdate({ ...ask, only: "mac" });
  assert.deepEqual(JSON.parse(await readFile(manifest, "utf8")).packages, {
    "mac-arm64": { name, size: name.length, sha256: sum },
  });
  const deb = "docgit_1.0.0_amd64.deb";
  const other = createHash("sha256").update(deb).digest("hex");
  await writeFile(join(folder, deb), deb);
  await writeFile(
    join(folder, "SHA256SUMS.txt"),
    `${sum}  ${name}\n${other}  ${deb}\n`,
  );
  await assert.rejects(signUpdate({ ...ask, only: "mac" }), /Unexpected/);
  await signUpdate({ ...ask, only: "mac,linux" });
  const { packages } = JSON.parse(await readFile(manifest, "utf8"));
  assert.deepEqual(Object.keys(packages), ["mac-arm64", "linux-x64"]);
  assert.equal(packages["linux-x64"].sha256, other);
});

test("the notes of the version in the app can be signed", async () => {
  const read = (path) =>
    readFile(new URL("../" + path, import.meta.url), "utf8");
  const version = /const VERSION: &str = "(.+)";/.exec(
    await read("desktop/src/update.rs"),
  )[1];
  const { en, fr } = news(await read(`docs/releases/v${version}.md`));
  assert.ok(en && fr);
});

test("the published notes give the news in both languages", async () => {
  const notes = new URL("../docs/releases/v0.1.0-alpha.2.md", import.meta.url);
  const { en, fr } = news(await readFile(notes, "utf8"));
  assert.match(en, /^• /);
  assert.match(fr, /^• Un volet à droite/);
  assert.doesNotMatch(en + fr, /\*\*|Known limits|Limites connues/);
  assert.throws(() => news("**New since**\n\ntext"), /need a list/);
});

test("the licences are those of what is inside", async () => {
  const file = new URL("../web/licences.json", import.meta.url);
  const { parts, texts } = JSON.parse(await readFile(file, "utf8"));
  const listed = parts.map(({ name, version }) => `${name} ${version}`.trim());
  const inside = ["DocGit", "DocGit Serif", ...modules(), ...crates()];
  // Otherwise: npm run licences
  assert.deepEqual(listed, [...inside, `Rust standard library ${rust()}`]);
  for (const part of parts)
    assert.ok(part.texts.length && part.texts.every((at) => texts[at]));
});
