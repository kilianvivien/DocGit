// Check a complete download against the SHA256SUMS.txt published by release.yml.
// This is an integrity check. Authenticity requires a trusted copy of the manifest.
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const files = {
  mac: ["DocGit-mac-arm64.zip"],
  windows: ["DocGit-windows-x64.zip", "DocGit-setup-x64.exe"],
  linux: ["linux"],
};
/** `only` names the systems of a release that is not for all three, such as "mac,linux". */
export function systemsOf(only) {
  const systems = only === undefined ? Object.keys(files) : only.split(",");
  if (
    new Set(systems).size !== systems.length ||
    systems.some((name) => !Object.hasOwn(files, name))
  )
    throw Error("Name the systems as in “mac,linux”.");
  return systems;
}
export async function verifyRelease(folder, only) {
  const systems = systemsOf(only);
  const sums = await readFile(join(folder, "SHA256SUMS.txt"), "utf8");
  const required = new Set(systems.flatMap((name) => files[name]));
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
    throw Error("Usage: npm run verify:release -- DIRECTORY [mac,linux]");
  await verifyRelease(folder, only);
  console.log(
    `The packages for ${systemsOf(only).join(", ")} match SHA256SUMS.txt.`,
  );
}
