// Type into the large fixture through the browser's own input pipeline, on loopback.
// By default the browser skips layout of blocks far from the window. --all lays out every block.
import { createServer } from "node:http";
import { readFileSync, existsSync } from "node:fs";
import { once } from "node:events";
import { deepStrictEqual, strictEqual, ok } from "node:assert";
import { join, extname } from "node:path";
import { chromium } from "@playwright/test";

const packages = Object.fromEntries(
  [
    ..."commands history keymap model state tables transform view"
      .split(" ")
      .map((n) => "prosemirror-" + n),
    "orderedmap",
    "rope-sequence",
    "w3c-keyname",
  ].map((name) => {
    const { module } = JSON.parse(
      readFileSync(join("node_modules", name, "package.json")),
    );
    return [name, `/node_modules/${name}/${module}`];
  }),
);
const skip = process.argv.includes("--all")
  ? ""
  : ".ProseMirror>*{content-visibility:auto;contain-intrinsic-size:auto 5rem}";
const assets = new Map([
  [
    "/",
    `<!doctype html><html lang="fr"><meta charset="utf-8"><link rel="icon" href="data:,">
    <link rel="stylesheet" href="/node_modules/prosemirror-view/style/prosemirror.css">
    <style>body{font:16px/1.5 serif;margin:0}#editor{height:100vh;overflow:auto}
    .ProseMirror{max-width:42rem;margin:auto}td{border:1px solid}.changed{background:#fe8}${skip}</style>
    <script type="importmap">${JSON.stringify({ imports: packages })}</script>
    <div id="editor"></div><script type="module" src="./typing-page.js"></script></html>`,
  ],
  ["/typing-page.js", readFileSync("bench/typing-page.js")],
  ["/worker.js", readFileSync("dist/worker.js")],
  ["/docgit_core.wasm", readFileSync("dist/docgit_core.wasm")],
]);
for (const path of [
  ...Object.values(packages),
  "/node_modules/prosemirror-view/style/prosemirror.css",
])
  assets.set(path, readFileSync("." + path));

const types = { ".js": "text/javascript", ".css": "text/css" };
types[".wasm"] = "application/wasm";
const server = createServer((req, res) => {
  const asset = assets.get(req.url);
  if (!asset) return res.writeHead(404).end();
  res.setHeader("Content-Type", types[extname(req.url)] ?? "text/html");
  res.end(asset);
});
server.listen(0, "127.0.0.1");
await once(server, "listening");

const executablePath =
  process.env.DOCGIT_BROWSER ||
  (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
const browser = await chromium.launch({ executablePath });
const p95 = (values) =>
  [...values].sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1];
try {
  const page = await browser.newPage();
  const failures = [];
  page.on("pageerror", (e) => failures.push(e));
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.waitForFunction(() => window.bench);
  const openMs = await page.evaluate(() => bench.ready);
  const cdp = await page.context().newCDPSession(page);
  const run = (name, ...args) =>
    page.evaluate(([n, a]) => bench[n](...a), [name, args]);
  const blocks = () => run("blocks");
  const textOf = async (id) => (await blocks()).find((b) => b.id === id)?.text;
  const check = async (count) => {
    const all = await blocks();
    strictEqual(all.length, count, "Unexpected number of blocks");
    ok(
      all.every((b) => b.id),
      "A block has no ID",
    );
    strictEqual(new Set(all.map((b) => b.id)).size, count, "Duplicated ID");
    return all;
  };
  const original = await check(6000);
  const at = (id) => original.findIndex((b) => b.id === id);
  const text = (id) => original[at(id)].text;
  await run("compare");

  // A dead key or an input method shows provisional text, then commits the result.
  const compose = async (steps, result) => {
    for (const step of steps)
      await cdp.send("Input.imeSetComposition", {
        text: step,
        selectionStart: step.length,
        selectionEnd: step.length,
      });
    await cdp.send("Input.insertText", { text: result });
  };
  const dead = { é: "´", è: "`", ê: "^", ç: "¸", à: "`", ï: "¨", û: "^" };
  // About 15 inputs a second, faster than most people. Sent back to back, inputs queue
  // behind each other's frames and the queue is measured instead of the editor.
  const type = async (words) => {
    for (const c of words) {
      const turn = page.waitForTimeout(66);
      if (dead[c]) await compose([dead[c]], c);
      else await page.keyboard.press(c === " " ? "Space" : c);
      await turn;
    }
  };

  // 1. Latency at the start, the middle and the end, in prose and in a table cell.
  const phrase = " la clé de voûte reçoit déjà un même maïs très élevé";
  const cell = await page.evaluate(
    () => document.querySelectorAll("td p")[202].dataset.id,
  );
  const places = {};
  for (const [place, id] of Object.entries({
    start: "b2",
    middle: "b3003",
    end: "b5998",
    cell,
  })) {
    await run("caret", id, -1);
    const from = await page.evaluate(() => bench.samples.length);
    for (let i = 0; i < 2; i++) await type(phrase);
    strictEqual(await textOf(id), text(id) + phrase.repeat(2), "Lost input");
    await page.waitForTimeout(50);
    places[place] = await page.evaluate((n) => bench.samples.slice(n), from);
  }
  await check(6000);

  // 2. A longer composition inside a word, and one that is abandoned.
  await run("caret", "b100", 3);
  await compose(["に", "にほ", "にほん"], "日本");
  strictEqual(await textOf("b100"), "mot日本" + text("b100").slice(3));
  const composed = await textOf("b100");
  await cdp.send("Input.imeSetComposition", {
    text: "´",
    selectionStart: 1,
    selectionEnd: 1,
  });
  await cdp.send("Input.imeSetComposition", {
    text: "",
    selectionStart: 0,
    selectionEnd: 0,
  });
  strictEqual(await textOf("b100"), composed, "Abandoned accent left a trace");

  // 3. Split keeps the ID on the first part, joining keeps the first ID, undo restores both.
  await run("caret", "b200", 7);
  await page.keyboard.press("Enter");
  let all = await check(6001);
  const cut = all.findIndex((b) => b.id === "b200");
  strictEqual(all[cut].text + all[cut + 1].text, text("b200"));
  ok(!original.some((b) => b.id === all[cut + 1].id), "Second part reused ID");
  await compose(["´"], "é");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  all = await check(6000);
  strictEqual(all[cut].id, "b200");
  strictEqual(all[cut].text, text("b200"));
  await page.keyboard.press("Control+z");
  await page.keyboard.press("Control+y");
  await check(6000);

  // 4. Copies get new IDs, whether the original stays or was cut.
  await run("select", "b301", "b303");
  await page.keyboard.press("Control+c");
  await run("caret", "b400", -1);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Control+v");
  all = await check(6003);
  for (const id of ["b301", "b302", "b303"]) {
    strictEqual(all.filter((b) => b.text === text(id)).length, 2);
    strictEqual(all.find((b) => b.id === id).text, text(id));
  }
  await run("select", "b500", "b502");
  await page.keyboard.press("Control+x");
  await page.keyboard.press("Control+v");
  all = await blocks();
  ok(!all.some((b) => b.id === "b501"), "A pasted block kept its ID");
  ok(
    all.some((b) => b.text === text("b501")),
    "Pasted text is missing",
  );
  await check(all.length);

  // 5. Undoing everything returns the first document, IDs included.
  for (let i = 0; i < 400; i++) {
    await page.keyboard.press("Control+z");
    if (i % 20) continue;
    const now = await blocks();
    if (
      now.length === 6000 &&
      now.every(
        (b, j) => b.text === original[j].text && b.id === original[j].id,
      )
    )
      break;
  }
  deepStrictEqual(await blocks(), original, "Undo did not restore the text");

  const comparisons = await run("comparisons");
  ok(comparisons > 10, "The comparison was not running");
  deepStrictEqual(failures, []);
  const every = Object.values(places).flat();
  const passed = p95(every) <= 50;
  console.log(
    JSON.stringify(
      {
        browser: "Chromium " + browser.version(),
        layout: skip ? "near the window" : "every block",
        openMs: Math.round(openMs),
        samples: every.length,
        p95Ms: Object.fromEntries(
          Object.entries({ all: every, ...places }).map(([k, v]) => [
            k,
            Number(p95(v).toFixed(1)),
          ]),
        ),
        editorP95Ms: Number(
          p95(await page.evaluate(() => bench.updates)).toFixed(1),
        ),
        slowestMs: Number(Math.max(...every).toFixed(1)),
        comparisons,
        passed,
      },
      null,
      2,
    ),
  );
  if (!passed) process.exitCode = 1;
} finally {
  await browser.close();
  server.close();
}
