// Exercise all views of a six-source negotiation in a disposable browser profile.
import { once } from "node:events";
import { existsSync } from "node:fs";
import { deepStrictEqual } from "node:assert";
import { chromium, expect } from "@playwright/test";
import { serve } from "../tests/serve.js";

const server = serve().listen(0, "127.0.0.1");
await once(server, "listening");
let browser;
try {
  const url = "http://127.0.0.1:" + server.address().port;
  const executablePath =
    process.env.DOCGIT_BROWSER ||
    (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined);
  browser = await chromium.launch({ executablePath });
  const page = await browser.newPage({
    locale: "en-US",
    viewport: { width: 1440, height: 900 },
  });
  const failures = [];
  page.on("pageerror", (e) => failures.push(e));
  await page.goto(url + "/style.css");
  await page.evaluate(async () => {
    const worker = new Worker("/projects-worker.js", { type: "module" });
    await new Promise((done) => (worker.onmessage = done));
    let time = 1700000000;
    let file;
    const run = (request) =>
      new Promise((resolve, reject) => {
        worker.onmessage = ({ data: { reply } }) =>
          reply.error ? reject(Error(reply.error)) : resolve(reply);
        worker.postMessage({
          action: file ? "run" : "create",
          file,
          request: {
            seed: crypto.randomUUID(),
            who: "Chair",
            time: time++,
            offset: 0,
            branch: "main",
            ...request,
          },
        });
      });
    const text = (i, days) =>
      "Clause " + i + " — payment within " + days + " days.";
    const first = await run({
      title: "Negotiation",
      message: "Draft",
      text: Array.from({ length: 200 }, (_, i) => text(i, 30)).join("\n"),
    });
    file = first.file;
    const sources = [];
    for (let n = 1; n <= 6; n++) {
      const branch = "source-" + n;
      sources.push(branch);
      await run({ do: "branch", name: branch });
      const { doc } = await run({ do: "state", branch });
      await run({
        do: "save",
        branch,
        doc: doc.map((b, i) => ({ ...b, runs: [[text(i, 30 + n)]] })),
      });
      await run({ do: "prepare", branch });
      await run({ do: "commit", branch, message: "Offer" });
    }
    const { head } = await run({ do: "points" });
    const { token } = await run({
      do: "negotiate",
      mode: "take",
      sources,
      head,
    });
    await run({ do: "finish", token, message: "Session" });
    // A fresh table starts with just four other branches. Keep all six for this workload.
    await run({
      do: "arrange",
      table: {
        columns: ["main", ...sources].map((branch, hue) => ({
          id: "col" + hue,
          at: { branch },
          hue,
        })),
        final: { at: { branch: "main" } },
        rows: {},
        picks: {},
      },
    });
    worker.terminate();
  });
  await page.goto(url);
  const pane = page.locator("#points");
  const click = (name) =>
    pane.getByRole("button", { name, exact: true }).click();
  // Optional Chromium counters separate script time from layout work.
  const profile = process.argv.includes("--profile")
    ? await page.context().newCDPSession(page)
    : undefined;
  await profile?.send("Performance.enable");
  const sample = async () => {
    const metrics =
      (await profile?.send("Performance.getMetrics"))?.metrics ?? [];
    return Object.fromEntries(metrics.map(({ name, value }) => [name, value]));
  };
  const measure = async (label, run) => {
    const before = await sample();
    const start = performance.now();
    await run();
    await page.evaluate(
      () =>
        new Promise((r) =>
          requestAnimationFrame(() => requestAnimationFrame(r)),
        ),
    );
    console.log(label, Math.round(performance.now() - start), "ms");
    if (profile) {
      const after = await sample();
      const elapsed = (key) => Math.round(1000 * (after[key] - before[key]));
      console.log({
        scriptMs: elapsed("ScriptDuration"),
        layoutMs: elapsed("LayoutDuration"),
        styleMs: elapsed("RecalcStyleDuration"),
        heapMB: Math.round(after.JSHeapUsedSize / 1e6),
        nodes: after.Nodes,
      });
    }
  };
  await measure("Write", async () => {
    await page.locator("#projectList button").first().click();
    await page
      .locator("#writing")
      .getByText("Clause 199 —", { exact: false })
      .first()
      .waitFor();
  });
  await measure("Points", async () => {
    await page.locator("#openPoints").click();
    await expect(pane.locator(".pointRow > details")).toHaveCount(200, {
      timeout: 30000,
    });
  });
  await measure("Lens", async () => {
    await click("Lens");
    await pane.locator(".lensPlace").waitFor();
  });
  await measure("Changes", async () => {
    await page.locator("#showCompare").click();
    await click("Changes");
    await pane.locator(".reviewWords").first().waitFor();
  });
  await measure("Table", async () => {
    await click("Table");
    await expect(
      pane.locator("section.board .line:not(.boardHead)"),
    ).toHaveCount(200, {
      timeout: 30000,
    });
    for (let i = 1; i <= 6; i++)
      await expect(pane.locator("section.board .boardHead")).toContainText(
        "source-" + i,
      );
  });
  await measure("Session", async () => {
    await click("Session");
    await expect(pane.locator(".reviewDesk")).toContainText("200");
  });
  await measure("Tracks", async () => {
    await page.locator("#showTracks").click();
    await page.locator("#tracks").waitFor();
  });
  deepStrictEqual(failures, []);
} finally {
  await browser?.close();
  server.close();
}
