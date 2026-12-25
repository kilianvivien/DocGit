import { test, expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { inflateSync } from "node:zlib";

const steps = JSON.parse(
  readFileSync(new URL("../fixtures/project.json", import.meta.url)),
);
const native = (...args) =>
  JSON.parse(
    execFileSync("cargo", [
      ...["run", "--locked", "--quiet", "--example", "project", "--"],
      ...args,
    ]),
  );
const text = "Agreement\nPayment is due within 30 days.\nThe end.";
const longer = text.replace("30", "45");

async function start(page) {
  await page.goto("/");
  await expect(page.locator("#newProject")).toBeEnabled();
}
async function create(page, title = "Ferry", body = text) {
  await page.getByRole("button", { name: "New project" }).click();
  await page.getByLabel("Title").fill(title);
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(body);
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#writing")).toHaveValue(body);
}
async function more(page, name) {
  if (!(await page.locator("#newBranch").isVisible()))
    await page.locator("#more").click();
  await page.getByRole("button", { name }).click();
}
async function branch(page, name) {
  await more(page, "New branch");
  await page.getByLabel("Branch name").fill(name);
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#branches")).toHaveValue(name);
}
const saved = (page, more = " · Uncommitted changes") =>
  expect(page.locator("#saved")).toHaveText("Saved in this browser" + more);
async function download(page, path) {
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Download project" }).click(),
  ]);
  await file.saveAs(path);
  return file.suggestedFilename();
}
async function openFile(page, path) {
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    page.getByRole("button", { name: "Open project" }).click(),
  ]);
  await chooser.setFiles(path);
}

/** A page with nothing but a way to talk to the projects worker. */
async function bare(page) {
  await page.goto("/style.css");
  await page.evaluate(() => {
    let count = 0;
    window.connect = async () => {
      window.worker = new Worker("/projects-worker.js", { type: "module" });
      await new Promise((done, fail) => {
        worker.onmessage = ({ data }) => {
          if (data.status === "ready") done();
          if (data.status === "failed") fail(new Error("failed"));
        };
      });
    };
    window.send = (message) =>
      new Promise((done) => {
        const id = ++count;
        worker.addEventListener("message", ({ data }) => {
          if (data.id === id) done(data.reply);
        });
        worker.postMessage({ ...message, id });
      });
  });
}

test("the browser answers the shared scenario like the desktop", async ({
  page,
}) => {
  await bare(page);
  const answers = await page.evaluate(async (steps) => {
    const answers = [];
    let file;
    for (const [request] of steps) {
      if (request.do === "create") {
        await connect();
        const reply = await send({ action: "create", request });
        file = reply.file;
        delete reply.file;
        answers.push(reply);
        continue;
      }
      if (request.do === "open") {
        worker.terminate();
        await connect();
        request.do = "state";
      }
      answers.push(await send({ action: "run", file, request }));
    }
    return answers;
  }, steps);
  expect(answers).toEqual(steps.map((step) => step[1]));
});

test("a worker stopped at any moment leaves a complete project", async ({
  page,
}) => {
  await bare(page);
  const result = await page.evaluate(async () => {
    const base = { seed: "0".repeat(32), who: "Chair", time: 1, offset: 0 };
    const body = (n) =>
      Array.from({ length: 200 }, (_, i) => `Line ${i} of round ${n}`).join(
        "\n",
      );
    await connect();
    const request = { ...base, title: "T", text: body(0), message: "0" };
    const { file } = await send({ action: "create", request });
    let known = 0;
    let stopped = 0;
    for (let round = 0; round < 25; round++) {
      let running = true;
      const work = (async () => {
        for (let n = known + 1; running; n++) {
          const seed = crypto.randomUUID();
          const run = (request) =>
            send({ action: "run", file, request: { ...base, ...request } });
          await run({ do: "save", text: body(n), seed });
          await run({ do: "prepare" });
          const done = await run({ do: "commit", message: String(n) });
          if (done.error) throw new Error(done.error);
          known = n;
        }
      })();
      work.catch(() => {});
      await new Promise((done) => setTimeout(done, 20 + round * 7));
      running = false;
      worker.terminate();
      await connect();
      const run = (request) => send({ action: "run", file, request });
      const state = await run({ do: "state" });
      if (state.error) return state;
      // Nothing that was acknowledged is lost, and the text is one whole version.
      const last = Number(state.history[0].message);
      if (last !== known && last !== known + 1) return { known, last };
      if (state.history.length !== last + 1) return { gap: last };
      const next = state.text === body(last + 1);
      if (state.text !== body(last) && !next) return { mixed: last };
      if (state.uncommitted !== next) return { wrong: last };
      if (next || last > known) stopped++;
      if ((await run({ do: "verify" })).damaged) return { damaged: last };
      known = last;
    }
    return { known, stopped };
  });
  expect(result).toEqual({
    known: expect.any(Number),
    stopped: expect.any(Number),
  });
  // Some of the stops must have fallen between two steps.
  expect(result.known).toBeGreaterThan(5);
  expect(result.stopped).toBeGreaterThan(2);
});

test("closing the tab keeps both branches and the uncommitted text", async ({
  page,
  context,
}) => {
  const requests = [];
  page.on("request", (r) => requests.push([r.method(), r.url()]));
  await start(page);
  await create(page);
  await branch(page, "counter-proposal");
  await page.locator("#writing").fill(longer);
  await saved(page);
  await page.close();

  const next = await context.newPage();
  await start(next);
  await next.getByRole("button", { name: "Ferry" }).click();
  await expect(next.locator("#writing")).toHaveValue(text);
  await saved(next, "");
  await next.locator("#branches").selectOption("counter-proposal");
  await expect(next.locator("#writing")).toHaveValue(longer);
  await saved(next);

  await next.getByRole("button", { name: "Commit changes" }).click();
  await expect(next.locator("#askPreview del")).toHaveText("30");
  await expect(next.locator("#askPreview ins")).toHaveText("45");
  await next.getByLabel("What changed?").fill("Longer deadline");
  await next.locator("#askOk").click();
  await saved(next, "");
  await expect(next.locator("#notice")).toContainText("Download project");

  // Text typed just before the deletion comes back with the branch.
  await next.locator("#writing").fill(longer + "\nOne more line");
  await more(next, "Delete branch");
  await expect(next.locator("#branches")).toHaveValue("main");
  await expect(next.locator("#writing")).toHaveValue(text);
  await more(next, "Undo branch deletion");
  await expect(next.locator("#branches")).toHaveValue("counter-proposal");
  await expect(next.locator("#writing")).toHaveValue(
    longer + "\nOne more line",
  );
  await next.locator("#history").click();
  await expect(next.locator("#commits button")).toHaveText([
    /^Longer deadline · Chair/,
    /^First version · Chair/,
  ]);
  await next.locator("#commits button").last().click();
  await expect(next.locator("#askPreview")).toHaveText(text);
  // Everything stays in the browser.
  for (const [method, url] of requests) {
    expect(method).toBe("GET");
    expect(url).toMatch(/^(http:\/\/127\.0\.0\.1:4174\/[\w./-]*|blob:.*)$/);
  }
});

test("typing is saved after a pause and during long typing", async ({
  page,
}) => {
  await start(page);
  await create(page);
  const writing = page.locator("#writing");
  await writing.press("Control+End");
  await writing.pressSequentially(" More");
  await expect(page.locator("#saved")).toHaveText("Saving…");
  await saved(page);
  // Never pause: the text is still saved within ten seconds.
  await writing.pressSequentially("x");
  await expect(page.locator("#saved")).toHaveText("Saving…");
  await page.evaluate(() => {
    window.savedAfter = undefined;
    const start = performance.now();
    new MutationObserver(() => {
      if (document.querySelector("#saved").textContent.startsWith("Saved"))
        window.savedAfter ??= performance.now() - start;
    }).observe(document.querySelector("#saved"), { childList: true });
  });
  const until = Date.now() + 10_000;
  let after;
  while (!after && Date.now() < until) {
    await writing.pressSequentially("x");
    await page.waitForTimeout(200);
    after = await page.evaluate(() => window.savedAfter);
  }
  // Later than one pause, so the typing really went on.
  expect(after).toBeGreaterThan(5000);
  await saved(page);
  const now = await writing.inputValue();
  await page.reload();
  await page.getByRole("button", { name: "Ferry" }).click();
  await expect(writing).toHaveValue(now);
});

test("one tab writes and the next takes over", async ({ page, context }) => {
  await start(page);
  await create(page);
  const second = await context.newPage();
  await second.goto("/");
  await expect(second.locator("#projectsNote")).toContainText("another DocGit");
  await expect(second.locator("#newProject")).toBeDisabled();
  await expect(second.locator("#projectList button")).toHaveCount(0);
  await expect(second.locator("#paste")).toBeEnabled();
  await page.locator("#writing").fill(longer);
  await saved(page);
  await page.close();
  await second.getByRole("button", { name: "Ferry" }).click();
  await expect(second.locator("#writing")).toHaveValue(longer);
});

test("text stays on screen when the browser has no room for it", async ({
  page,
  context,
}) => {
  await start(page);
  await create(page);
  const client = await context.newCDPSession(page);
  const origin = new URL(page.url()).origin;
  const quota = (size) =>
    client.send("Storage.overrideQuotaForOrigin", { origin, quotaSize: size });
  await quota(1);
  const lines = Array.from(
    { length: 1000 },
    (_, i) => `${i} ${"word ".repeat(20)}`,
  );
  const large = lines.join("\n");
  await page.locator("#writing").fill(large);
  await expect(page.locator("#saved")).toHaveText("Not saved");
  await expect(page.locator("#notice")).toContainText("out of space");
  // Leaving the branch or the project would lose the text, so it is refused.
  await more(page, "New branch");
  await page.getByLabel("Branch name").fill("other");
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#askFeedback")).toContainText("out of space");
  await page.keyboard.press("Escape");
  await expect(page.locator("#writing")).toHaveValue(large);
  await quota(undefined);
  // Saved again without another key.
  await expect(page.locator("#saved")).toContainText("Saved", {
    timeout: 10_000,
  });
  await page.reload();
  await page.getByRole("button", { name: "Ferry" }).click();
  await expect(page.locator("#writing")).toHaveValue(large);
});

test("project files move between the browser and the desktop", async ({
  page,
  browser,
}, info) => {
  await start(page);
  await create(page, "Ferry: été");
  await branch(page, "rival");
  await page.locator("#writing").fill(longer);
  const path = info.outputPath("project.docgit");
  expect(await download(page, path)).toBe("Ferry- été.docgit");
  const [main, verified] = native(path);
  expect(verified).toEqual({ damaged: 0 });
  expect(main).toMatchObject({ text, branches: ["main", "rival"] });

  const context = await browser.newContext();
  const other = await context.newPage();
  await start(other);
  await openFile(other, path);
  await expect(other.locator("#projectTitle")).toHaveText("Ferry: été");
  await other.locator("#branches").selectOption("rival");
  await expect(other.locator("#writing")).toHaveValue(longer);
  await saved(other);

  const desktop = info.outputPath("desktop.docgit");
  native(desktop, JSON.stringify({ ...steps[0][0], title: "From desktop" }));
  await openFile(other, desktop);
  await expect(other.locator("#projectTitle")).toHaveText("From desktop");
  await expect(other.locator("#writing")).toHaveValue(steps[0][0].text);
  await expect(other.locator("#projectList button")).toHaveCount(2);

  // A newer format can be read, not changed.
  const db = new DatabaseSync(desktop);
  db.exec("PRAGMA user_version=2");
  await openFile(other, desktop);
  await expect(other.locator("#saved")).toContainText("newer version");
  await expect(other.locator("#writing")).toHaveJSProperty("readOnly", true);
  await expect(other.locator("#commit")).toBeDisabled();
  await expect(other.locator("#download")).toBeEnabled();

  db.close();

  // A damaged commit is reported. What does not need it still opens.
  await other.getByRole("button", { name: "Ferry" }).first().click();
  await other.locator("#branches").selectOption("rival");
  await other.getByRole("button", { name: "Commit changes" }).click();
  await other.getByLabel("What changed?").fill("Longer deadline");
  await other.getByLabel("Your name").fill("Chair");
  await other.locator("#askOk").click();
  await saved(other, "");
  await more(other, "Delete branch");
  await expect(other.locator("#branches")).toHaveValue("main");
  const damaged = info.outputPath("damaged.docgit");
  await download(other, damaged);
  const file = new DatabaseSync(damaged);
  const objects = file.prepare("SELECT id, data FROM object WHERE kind='blob'");
  const found = objects
    .all()
    .filter(({ data }) => inflateSync(data).includes("45 days"));
  expect(found).toHaveLength(1);
  const damage = file.prepare("UPDATE object SET data=x'00' WHERE id=?");
  damage.run(found[0].id);
  file.close();
  await openFile(other, damaged);
  await expect(other.locator("#notice")).toContainText("Damaged items");
  await expect(other.locator("#writing")).toHaveValue(text);
  await context.close();
});

test("other files are refused and leave nothing behind", async ({
  page,
}, info) => {
  await start(page);
  const path = info.outputPath("other.docgit");
  const db = new DatabaseSync(path);
  db.exec("CREATE TABLE t(a); INSERT INTO t VALUES(1)");
  db.close();
  const text = { name: "a.docgit", mimeType: "", buffer: Buffer.from("Hello") };
  const cut = { ...text, buffer: readFileSync(path).subarray(0, 4096) };
  const empty = { ...text, buffer: Buffer.alloc(0) };
  const project = "not a DocGit project";
  for (const [file, message] of [
    [path, project],
    [text, project],
    [empty, project],
    [cut, "damaged"],
  ]) {
    await openFile(page, file);
    await expect(page.locator("#projectsNote")).toContainText(message);
    await expect(page.locator("#projectList button")).toHaveCount(0);
  }
  await page.reload();
  await expect(page.locator("#newProject")).toBeEnabled();
  await expect(page.locator("#projectList button")).toHaveCount(0);
});

test("a project works in French with the keyboard", async ({ page }) => {
  await start(page);
  await page.locator("#language").click();
  await page.getByRole("button", { name: "Nouveau projet" }).press("Enter");
  await expect(page.getByLabel("Titre")).toBeFocused();
  await page.keyboard.type("Traversée");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Présidente");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Délai de 30 jours.");
  await page.getByRole("button", { name: "Créer" }).press("Enter");
  await expect(page.locator("#projectTitle")).toHaveText("Traversée");
  await page.getByLabel("Texte du document").fill("Délai de 45 jours.");
  await expect(page.locator("#saved")).toContainText("non validées");
  await page.getByRole("button", { name: "Valider" }).press("Enter");
  await expect(page.getByLabel("Qu’est-ce qui change ?")).toBeFocused();
  await page.keyboard.type("Délai allongé");
  await page.keyboard.press("Enter");
  await expect(page.locator("#notice")).toContainText("Modifications validées");
  await expect(page.locator("#commit")).toBeFocused();
  await more(page, "Nouvelle branche");
  await page.getByLabel("Nom de la branche").fill("deux mots");
  await page.keyboard.press("Enter");
  await expect(page.locator("#askFeedback")).toContainText("espace");
  await page.keyboard.press("Escape");
  // A sample hides the project without losing it.
  await page.locator("#list button").first().click();
  await expect(page.locator("#project")).toBeHidden();
  await page.getByRole("button", { name: "Traversée" }).click();
  await expect(page.locator("#writing")).toHaveValue("Délai de 45 jours.");
  await page.getByRole("button", { name: "Réglages" }).click();
  await expect(page.locator("#storage")).toContainText("Mo");
});

test("an unreadable project is kept and can be downloaded", async ({
  page,
}, info) => {
  await start(page);
  await create(page);
  await page.goto("/style.css");
  // Damage the marker that tells a DocGit project from other files.
  const changed = await page.evaluate(async () => {
    const root = await navigator.storage.getDirectory();
    const folder = await (
      await root.getDirectoryHandle("docgit")
    ).getDirectoryHandle(".opaque");
    let changed = 0;
    for await (const file of folder.values()) {
      if ((await file.getFile()).size <= 8192) continue;
      const out = await file.createWritable({ keepExistingData: true });
      await out.write({ type: "write", position: 4096 + 68, data: "none" });
      await out.close();
      changed++;
    }
    return changed;
  });
  expect(changed).toBe(1);
  for (let visit = 0; visit < 2; visit++) {
    await start(page);
    await page.getByRole("button", { name: "Unreadable project" }).click();
    await expect(page.locator("#notice")).toContainText("not a DocGit project");
    await expect(page.locator("#writing")).toBeHidden();
  }
  const path = info.outputPath("kept.docgit");
  await download(page, path);
  const db = new DatabaseSync(path);
  db.exec("PRAGMA application_id=1148150599");
  db.close();
  expect(native(path)[0]).toMatchObject({ title: "Ferry", text });
});
