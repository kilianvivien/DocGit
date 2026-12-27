// Collect the licences of everything that is part of the page and of the apps into
// web/licences.json, for the settings and for LICENSES.txt. Run it with `npm run licences` after
// a dependency has changed. A test fails when it was forgotten.
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

const run = (program, ...args) =>
  execFileSync(program, args, { encoding: "utf8", maxBuffer: 1 << 28 });

/** The packages of Rust inside the apps, by name and version. Tools of the build are not. */
export function crates() {
  const found = new Set();
  const targets = [
    ["aarch64-apple-darwin"],
    ["x86_64-pc-windows-msvc", "--features", "shell"],
    ["x86_64-unknown-linux-gnu", "--features", "shell"],
  ];
  for (const [target, ...features] of targets)
    for (const line of run(
      "cargo",
      ...["tree", "--locked", "-p", "docgit-desktop", ...features],
      ...["-e", "normal,no-proc-macro", "--target", target],
      ...["--prefix", "none", "-f", "{p}"],
    ).split("\n")) {
      const [, name, version] = /^(\S+) v(\S+)/.exec(line) ?? [];
      if (name && !name.startsWith("docgit")) found.add(`${name} ${version}`);
    }
  return [...found].sort();
}

/** The packages of the page, as in its package.json. The others are tools. */
export const modules = () => {
  const { packages } = JSON.parse(readFileSync("package-lock.json", "utf8"));
  const inside =
    /^node_modules\/(prosemirror-.+|orderedmap|rope-sequence|w3c-keyname|@sqlite\.org\/sqlite-wasm)$/;
  return Object.entries(packages)
    .filter(([path]) => inside.test(path))
    .map(([path, { version }]) => `${path.slice(13)} ${version}`)
    .sort();
};

export const rust = () =>
  /channel = "(.+)"/.exec(readFileSync("rust-toolchain.toml", "utf8"))[1];
const rustText = "share/doc/clippy/LICENSE-MIT";

// These packages come without the text. Their repositories have it.
const holders = {
  dlopen2: [
    "Copyright (c) 2017 Szymon Wieloch",
    "Copyright (C) 2019 Ahmed Masud <ahmed.masud@saf.ai>",
    "Copyright (C) 2022 OpenByte <development.openbyte@gmail.com>",
  ],
  include_dir: ["Copyright (c) Michael Bryan"],
  "webview2-com": ["Copyright (c) 2021 Bill Avery"],
  "webview2-com-sys": ["Copyright (c) 2021 Bill Avery"],
};
const mit = (names) => `MIT License

${names.join("\n")}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

const legal = /^(licen[cs]e|copying|notice|unlicense|copyright)/i;
function texts(folder, licence) {
  let names = readdirSync(folder).filter((name) => legal.test(name));
  // Where there is a choice, DocGit takes the shorter one.
  const mit = names.filter((name) => /mit/i.test(name));
  if (mit.length && / OR |\//.test(licence) && !/ AND /.test(licence))
    names = [...mit, ...names.filter((name) => /^notice/i.test(name))];
  return names
    .filter((name) => !/\.(spdx|json|toml)$/.test(name))
    .map((name) => {
      try {
        return readFileSync(join(folder, name), "utf8")
          .replaceAll("\r", "")
          .replace(/[ \t]+$/gm, "")
          .trim();
      } catch {
        return ""; // A folder.
      }
    })
    .filter(Boolean);
}

function collect() {
  const all = [];
  const parts = [];
  const add = (name, version, licence, found) => {
    if (!found.length) throw Error(`No licence text: ${name} (${licence})`);
    const at = found.map((text) => {
      if (!all.includes(text)) all.push(text);
      return all.indexOf(text);
    });
    parts.push({ name, version, licence, texts: at });
  };
  const read = (path) => readFileSync(path, "utf8").trim();
  add("DocGit", "", "Apache-2.0", [read("LICENSE")]);
  add("DocGit Serif", "", "OFL-1.1", [read("fonts/LICENSE")]);
  for (const one of modules()) {
    const at = one.lastIndexOf(" ");
    const [name, version] = [one.slice(0, at), one.slice(at + 1)];
    const folder = join("node_modules", name);
    const about = JSON.parse(readFileSync(join(folder, "package.json")));
    const found = name.startsWith("@sqlite")
      ? [readFileSync(join(folder, "dist/LICENSE.md"), "utf8").trim()]
      : texts(folder, about.license);
    add(name, version, about.license, found);
  }
  const { packages } = JSON.parse(
    run(
      "cargo",
      "metadata",
      "--locked",
      "--all-features",
      "--format-version=1",
    ),
  );
  for (const one of crates()) {
    const [name, version] = one.split(" ");
    const about = packages.find(
      (p) => p.name === name && p.version === version,
    );
    const licence = about.license.replaceAll("/", " OR ");
    const found = texts(dirname(about.manifest_path), licence);
    // It comes from the same repository as the package that has the text.
    if (name === "alloc-stdlib") {
      const whole = packages.find((p) => p.name === "alloc-no-stdlib");
      found.push(...texts(dirname(whole.manifest_path), licence));
    }
    if (!found.length && holders[name]) found.push(mit(holders[name]));
    add(name, version, licence, found);
  }
  add("Rust standard library", rust(), "MIT OR Apache-2.0", [
    read(join(run("rustc", "--print", "sysroot").trim(), rustText)),
  ]);
  return { parts, texts: all };
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const out = collect();
  writeFileSync("web/licences.json", JSON.stringify(out));
  console.log(`${out.parts.length} components, ${out.texts.length} texts`);
}
