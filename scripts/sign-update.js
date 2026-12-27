// Sign a published version, so that the apps in use accept it. It runs on the computer of the
// owner, which is the only place with the key. See docs/UPDATES.md.
//   npm run update:key -- KEY                 make a key, protected by a passphrase
//   npm run update:sign -- KEY FOLDER v1.2.3  describe and sign the downloaded packages
//   npm run update:sign -- KEY FOLDER v1.2.3 mac,linux   the same for a release without Windows
import {
  createHash,
  createPrivateKey,
  createPublicKey,
  generateKeyPairSync,
  sign,
  verify,
} from "node:crypto";
import {
  readFileSync,
  readdirSync,
  realpathSync,
  writeFileSync,
} from "node:fs";
import { basename, dirname, join, resolve, sep } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";
import { systemsOf, verifyRelease } from "./verify-release.js";

const root = realpathSync(fileURLToPath(new URL("..", import.meta.url)));
/** The 32 bytes that go into desktop/src/update.rs. */
export const publicKey = (key) =>
  createPublicKey(key)
    .export({ format: "der", type: "spki" })
    .subarray(-32)
    .toString("base64");

/** Make a key in a new file, and answer its public half. */
export function makeKey(path, passphrase) {
  const file = resolve(path);
  if ((realpathSync(dirname(file)) + sep).startsWith(root + sep))
    throw Error(
      "Keep the key outside of the project, so that it is never published.",
    );
  if (passphrase.length < 12)
    throw Error("Use a passphrase of at least 12 characters.");
  const { privateKey } = generateKeyPairSync("ed25519");
  const text = privateKey.export({
    format: "pem",
    type: "pkcs8",
    cipher: "aes-256-cbc",
    passphrase,
  });
  // An existing key is never replaced.
  writeFileSync(file, text, { flag: "wx", mode: 0o600 });
  return publicKey(privateKey);
}

/** The list of news in both languages, from the notes of the release. */
export function news(notes) {
  const after = (start) => {
    const lines = notes.split(/\r?\n/);
    const at = lines.findIndex((line) => line.startsWith(start));
    const list = lines.slice(at + 1);
    const from = list.findIndex((line) => line.startsWith("- "));
    const rest = list.slice(from);
    const to = rest.findIndex((line) => line && !/^(- | )/.test(line));
    if (at < 0 || from < 0 || list.slice(0, from).some((line) => line.trim()))
      throw Error(`The notes need a list after “${start}…”`);
    return rest
      .slice(0, to < 0 ? undefined : to)
      .join("\n")
      .trim()
      .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
      .replace(/\*\*|`/g, "")
      .replace(/^- /gm, "• ");
  };
  return { en: after("**New since"), fr: after("**Nouveautés") };
}

export async function signUpdate(all) {
  const { key, folder, tag, notes, date, source, only } = all;
  const version = /const VERSION: &str = "(.+)";/.exec(source)[1];
  if (tag !== "v" + version)
    throw Error(
      `The app calls itself ${version}, not ${tag}. It would offer the same update for ever.`,
    );
  const known = /const KEYS: &\[&str\] = &\[([^\]]*)\];/.exec(source)[1];
  if (!known.includes(`"${publicKey(key)}"`))
    throw Error("The apps do not know this key. See KEYS in update.rs.");
  await verifyRelease(folder, only);
  const names = readdirSync(folder);
  const linux = names.find((name) => /^docgit_.+_amd64\.deb$/.test(name));
  const packages = {};
  const kinds = {
    mac: ["mac-arm64", "DocGit-mac-arm64.zip"],
    windows: ["windows-x64", "DocGit-windows-x64.zip"],
    linux: ["linux-x64", linux],
  };
  for (const one of systemsOf(only)) {
    const [system, name] = kinds[one];
    const bytes = readFileSync(join(folder, name));
    const sha256 = createHash("sha256").update(bytes).digest("hex");
    packages[system] = { name, size: bytes.length, sha256 };
  }
  const manifest = { product: "DocGit", format: 1, version, date };
  const text = JSON.stringify({ ...manifest, notes: news(notes), packages });
  const signature = sign(null, Buffer.from(text), key);
  if (!verify(null, Buffer.from(text), createPublicKey(key), signature))
    throw Error("The signature does not match.");
  const file = join(folder, "DocGit-update.json");
  writeFileSync(file, text);
  writeFileSync(file + ".sig", signature.toString("base64") + "\n");
  return [file, file + ".sig"];
}

/** A question on the terminal, without showing what is typed. */
function secret(question) {
  if (!process.stdin.isTTY) throw Error("Run this in a terminal.");
  process.stdout.write(question);
  const line = createInterface({ input: process.stdin, terminal: true });
  return new Promise((done) =>
    line.once("line", (text) => {
      line.close();
      process.stdout.write("\n");
      done(text);
    }),
  );
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const [what, path, folder, tag, only] = process.argv.slice(2);
  try {
    if (what === "key" && path) {
      const passphrase = await secret("Passphrase: ");
      if ((await secret("Again: ")) !== passphrase)
        throw Error("The two are not the same.");
      const known = makeKey(path, passphrase);
      console.log(`Made ${basename(path)}. Keep a copy of it in a safe place.`);
      console.log(
        `Add this line to KEYS in desktop/src/update.rs:\n"${known}",`,
      );
    } else if (what === "sign" && tag) {
      const key = createPrivateKey({
        key: readFileSync(path),
        passphrase: await secret("Passphrase: "),
      });
      const files = await signUpdate({
        key,
        folder,
        tag,
        only,
        notes: readFileSync(join(root, `docs/releases/${tag}.md`), "utf8"),
        source: readFileSync(join(root, "desktop/src/update.rs"), "utf8"),
        date: new Date().toISOString().slice(0, 10),
      });
      console.log(`Add both files to the release ${tag}:\n${files.join("\n")}`);
    } else
      throw Error("Usage: key KEY, or sign KEY FOLDER vVERSION [mac,linux]");
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
