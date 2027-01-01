// Type into a 150,000-word document in the app itself, through the browser's input pipeline.
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { deepStrictEqual, ok, strictEqual } from "node:assert";
import { chromium } from "@playwright/test";

const BLOCKS = 6000;
const PORT = 4175;
const server = spawn("node", ["tests/serve.js", String(PORT)]);
const executablePath =
  process.env.DOCGIT_BROWSER ||
  (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
const p95 = (values) =>
  [...values].sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1];
let browser;
try {
  const url = `http://127.0.0.1:${PORT}`;
  for (let i = 0; i < 50; i++) {
    if (await fetch(url).catch(() => false)) break;
    await new Promise((done) => setTimeout(done, 100));
  }
  browser = await chromium.launch({ executablePath });
  const page = await browser.newPage({ locale: "en-US" });
  const failures = [];
  page.on("pageerror", (e) => failures.push(e));

  // A project with headings, 100 tables, and an uncommitted word in every fifth block.
  await page.goto(url + "/style.css");
  await page.evaluate(async (BLOCKS) => {
    const worker = new Worker("/projects-worker.js", { type: "module" });
    await new Promise((done) => (worker.onmessage = done));
    const send = (message) =>
      new Promise((done, fail) => {
        worker.onmessage = ({ data: { reply } }) =>
          reply.error ? fail(Error(reply.error)) : done(reply);
        worker.postMessage(message);
      });
    const word = (i, j) => "mot" + ((i * 7919 + j * 239 + i * j * 17) % 8000);
    const id = (n) => n.toString(16).padStart(16, "0");
    const document = (edited) => {
      const blocks = [];
      let i = 0;
      const text = () => {
        const words = Array.from({ length: 25 }, (_, j) => word(i, j));
        if (edited && i % 5 === 0) words[1] = "nouveau";
        return { id: id(i++), runs: [[words.join(" ")]] };
      };
      const cell = () => ({ ...text(), kind: "cell" });
      while (i < BLOCKS)
        if (blocks.length % 56 === 40 && i < BLOCKS - 100)
          blocks.push({
            id: id(100_000 + i),
            kind: "table",
            rows: [
              [cell(), cell()],
              [cell(), cell()],
            ],
          });
        else if (i % 20 === 1)
          blocks.push({ ...text(), kind: "heading", level: 2, numbered: true });
        else blocks.push({ ...text(), kind: "paragraph" });
      return blocks;
    };
    const base = { seed: "0".repeat(32), who: "Bench", time: 1, offset: 0 };
    const request = { ...base, title: "Large", text: "", message: "Start" };
    const { file } = await send({ action: "create", request });
    const run = (request) =>
      send({ action: "run", file, request: { ...base, ...request } });
    await run({ do: "save", doc: document(false) });
    await run({ do: "prepare" });
    await run({ do: "commit", message: "Text", seed: "1".repeat(32) });
    await run({ do: "save", doc: document(true) });
    worker.terminate();
  }, BLOCKS);

  await page.addInitScript(() => {
    window.saves = 0;
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...rest) {
      if (message.request?.do === "save") saves++;
      return post.call(this, message, ...rest);
    };
  });
  await page.goto(url);
  const project = page.locator("#projectList button");
  await project.waitFor();
  const started = Date.now();
  await project.click();
  const text = page.locator("#writing .text");
  await text.locator(".changed").first().waitFor();
  const openMs = Date.now() - started;
  strictEqual(await text.locator(".changed").count(), BLOCKS / 5);
  // The words of each change too, as when a person reviews while writing.
  await page.locator("#tracked").click();

  const cdp = await page.context().newCDPSession(page);
  await page.evaluate(() => {
    window.samples = [];
    const channel = new MessageChannel();
    const waiting = [];
    channel.port1.onmessage = () => {
      const now = performance.now();
      for (const start of waiting.splice(0)) samples.push(now - start);
    };
    // From the moment the browser received the input to the first task after the next frame.
    const measure = (e) => {
      waiting.push(e.timeStamp);
      requestAnimationFrame(() => channel.port2.postMessage(0));
    };
    for (const kind of ["keydown", "compositionstart", "compositionupdate"])
      document
        .querySelector("#writing .text")
        .addEventListener(kind, measure, { capture: true });
  });
  const block = (n) => `[data-id="${n.toString(16).padStart(16, "0")}"]`;
  const wordsOf = (n) =>
    page.evaluate((at) => {
      const copy = document.querySelector("#writing " + at).cloneNode(true);
      for (const gone of copy.querySelectorAll(".gone")) gone.remove();
      return copy.textContent;
    }, block(n));
  const caret = async (n) => {
    await page.evaluate((at) => {
      const node = document.querySelector("#writing " + at);
      node.scrollIntoView({ block: "center" });
      document.querySelector("#writing .text").focus({ preventScroll: true });
      getSelection().selectAllChildren(node.querySelector("p") ?? node);
      getSelection().collapseToEnd();
    }, block(n));
    await page.waitForTimeout(300);
  };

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

  const phrase = " la clé de voûte reçoit déjà un même maïs très élevé";
  const places = {};
  const cell = await page.evaluate(() =>
    parseInt(
      document.querySelectorAll("#writing td .inner")[202].dataset.id,
      16,
    ),
  );
  for (const [place, n] of Object.entries({
    start: 2,
    middle: 3003,
    end: 5998,
    cell,
  })) {
    const before = await wordsOf(n);
    await caret(n);
    const from = await page.evaluate(() => samples.length);
    for (let i = 0; i < 2; i++) await type(phrase);
    strictEqual(await wordsOf(n), before + phrase.repeat(2), "Lost input");
    await page.waitForTimeout(50);
    places[place] = await page.evaluate((n) => samples.slice(n), from);
  }

  // A longer composition, and one that is abandoned.
  await caret(102);
  const plain = await wordsOf(102);
  await compose(["に", "にほ", "にほん"], "日本");
  strictEqual(await wordsOf(102), plain + "日本");
  for (const text of ["´", ""])
    await cdp.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  strictEqual(await wordsOf(102), plain + "日本", "Abandoned accent stayed");
  const ids = await page.evaluate(() =>
    [...document.querySelectorAll("#writing [data-id]")].map(
      (node) => node.dataset.id,
    ),
  );
  strictEqual(new Set(ids).size, ids.length, "Duplicated ID");
  const saves = await page.evaluate(() => window.saves);
  ok(saves > 1, "Nothing was saved and compared while typing");
  deepStrictEqual(failures, []);

  const every = Object.values(places).flat();
  const passed = p95(every) <= 50;
  const round = (n) => Number(n.toFixed(1));
  console.log(
    JSON.stringify(
      {
        browser: "Chromium " + browser.version(),
        openMs,
        samples: every.length,
        p95Ms: Object.fromEntries(
          Object.entries({ all: every, ...places }).map(([k, v]) => [
            k,
            round(p95(v)),
          ]),
        ),
        slowestMs: round(Math.max(...every)),
        saves,
        passed,
      },
      null,
      2,
    ),
  );
  if (!passed) process.exitCode = 1;
} finally {
  await browser?.close();
  server.kill();
}
