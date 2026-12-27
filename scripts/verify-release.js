// Check a complete download against the SHA256SUMS.txt published by release.yml.
// This is an integrity check. Authenticity requires a trusted copy of the manifest.
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

/** `only` is "mac" for a release that was built on a Mac alone. */
export async function verifyRelease(folder, only) {
  if (only && only !== "mac") throw Error("Only “mac” can stand alone.");
  const sums = await readFile(join(folder, "SHA256SUMS.txt"), "utf8");
  const required = new Set([
    "DocGit-mac-arm64.zip",
    ...(only
      ? []
      : ["DocGit-windows-x64.zip", "DocGit-setup-x64.exe", "linux"]),
  ]);
  for (const line of sums.replace(/\r?\n$/, "").split(/\r?\n/)) {
    const entry = /^([a-f0-9]{64})  (.+)$/.exec(line);
    if (!entry) throw Error("Invalid checksum entry");
    const [, digest, name] = entry;
    const linux = /^docgit_\d+\.\d+\.\d+_amd64\.deb$/.test(name);
    if (name === "linux" || !required.delete(linux ? "linux" : name))
      throw Error("Unexpected or duplicate package");
    const path = join(folder, name);
    const file = await lstat(path);
    if (!file.isFile() || !file.size) throw Error("Invalid package: " + name);
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(path)) hash.update(chunk);
    if (hash.digest("hex") !== digest)
      throw Error("Checksum mismatch: " + name);
  }
  if (required.size)
    throw Error("Missing packages: " + [...required].join(", "));
}

if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(process.argv[1]).href
) {
  const [folder, only, more] = process.argv.slice(2);
  if (!folder || more)
    throw Error("Usage: npm run verify:release -- DIRECTORY [mac]");
  await verifyRelease(folder, only);
  console.log(
    only
      ? "The Mac package matches SHA256SUMS.txt."
      : "All four packages match SHA256SUMS.txt.",
  );
}
