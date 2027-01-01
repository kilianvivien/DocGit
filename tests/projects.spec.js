import { test, expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { inflateSync } from "node:zlib";
import { choose, expectText, read, useFrench, write } from "./window.js";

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

const textOf = ({ doc }) =>
  doc.map(({ runs }) => runs.map(([words]) => words).join("")).join("\n");

async function start(page) {
  await page.goto("/");
  await expect(page.locator("#newProject")).toBeEnabled();
}
async function create(page, title = "Ferry", body = text) {
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill(title);
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(body);
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#ask")).toBeHidden();
  await expectText(page, body);
}
async function more(page, name) {
  await page.locator("#more").click();
  if (name.startsWith("Export"))
    await page.locator("#exportMenu > summary").click();
  await page.locator("#moreMenu").getByRole("button", { name }).click();
}
const onBranch = (page, name) =>
  expect(page.locator("#branchList [aria-current=true]")).toHaveText(name);
const go = (page, name) =>
  page.locator("#branchList").getByRole("button", { name }).click();
async function commit(page, change, message) {
  await write(page, change(await read(page)));
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill(message);
  await page.locator("#askOk").click();
  await saved(page, true);
}
async function branch(page, name) {
  await more(page, "New branch");
  await page.getByLabel("Branch name").fill(name);
  await page.getByRole("button", { name: "Create" }).click();
  await onBranch(page, name);
}
const saved = (page, committed = false) =>
  expect(page.locator("#saved")).toHaveText(
    committed ? "Saved, all committed" : "Saved, not committed",
  );
async function download(page, path) {
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#backup").click(),
  ]);
  await file.saveAs(path);
  return file.suggestedFilename();
}
const openFile = (page, path) =>
  choose(
    page,
    page.locator("#openProject:visible, #startOpen:visible").first(),
    path,
  );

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
  test.setTimeout(90000);
  await bare(page);
  const result = await page.evaluate(async () => {
    const base = { seed: "0".repeat(32), who: "Chair", time: 1, offset: 0 };
    const body = (n) =>
      Array.from({ length: 200 }, (_, i) => `Line ${i} of round ${n}`).join(
        "\n",
      );
    const blocks = (text) =>
      text.split("\n").map((line, i) => {
        const id = i.toString(16).padStart(16, "0");
        return { id, kind: "paragraph", runs: [[line]] };
      });
    const textOf = ({ doc }) => doc.map((b) => b.runs[0][0]).join("\n");
    await connect();
    const request = { ...base, title: "T", text: body(0), message: "0" };
    const { file } = await send({ action: "create", request });
    let known = 0;
    let stopped = 0;
    for (let round = 0; round < 25; round++) {
      let running = true;
      // Anchor some cuts to actual progress even on slow machines.
      let reached;
      const progress = new Promise((resolve) => (reached = resolve));
      const work = (async () => {
        for (let n = known + 1; running; n++) {
          const seed = crypto.randomUUID();
          const run = (request) =>
            send({ action: "run", file, request: { ...base, ...request } });
          const doc = blocks(body(n));
          await run({ do: "save", doc, seed });
          if (round % 3 === 1) reached();
          await run({ do: "prepare" });
          const done = await run({ do: "commit", message: String(n) });
          if (done.error) throw new Error(done.error);
          known = n;
          reached();
        }
      })();
      work.catch(() => {});
      if (round % 3) await Promise.race([progress, work]);
      if (round % 3 !== 1)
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
      const next = textOf(state) === body(last + 1);
      if (textOf(state) !== body(last) && !next) return { mixed: last };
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
  await write(page, longer);
  await saved(page);
  await page.close();

  const next = await context.newPage();
  await start(next);
  await next
    .locator("#projectList")
    .getByRole("button", { name: "Ferry" })
    .click();
  await expectText(next, text);
  await saved(next, true);
  await go(next, "counter-proposal");
  await expectText(next, longer);
  await saved(next);

  await next.locator("#commit").click();
  await expect(next.locator("#askPreview del")).toHaveText("30");
  await expect(next.locator("#askPreview ins")).toHaveText("45");
  await next.getByLabel("What changed?").fill("Longer deadline");
  await next.locator("#askOk").click();
  await saved(next, true);
  await expect(next.locator("#notice")).toHaveText("Changes committed.");

  // Text typed just before the deletion comes back with the branch.
  await write(next, longer + "\nOne more line");
  await more(next, "Delete branch");
  await onBranch(next, "main");
  await expectText(next, text);
  await more(next, "Undo branch deletion");
  await onBranch(next, "counter-proposal");
  await expectText(next, longer + "\nOne more line");
  // Everything stays in the browser.
  for (const [method, url] of requests) {
    expect(method).toBe("GET");
    expect(url).toMatch(/^(http:\/\/127\.0\.0\.1:4174\/[\w./-]*|blob:.*)$/);
  }
});

test("typing is saved after a pause and during long typing", async ({
  page,
}) => {
  const startTime = new Date("2026-01-15T12:00:00Z");
  await page.clock.install({ time: startTime });
  await start(page);
  await create(page);
  const writing = page.locator("#writing .text");
  await writing.press("Control+End");
  await writing.pressSequentially(" More");
  await expect(page.locator("#saved")).toHaveText("Saving…");
  await saved(page);
  // Keep the worker and storage real. Advance only the page clock so there is
  // no race between the save acknowledgement and the next typed character.
  await page.clock.pauseAt(new Date(startTime.getTime() + 60_000));
  for (let i = 0; i < 20; i++) {
    await page.keyboard.insertText("x");
    await page.clock.runFor(400);
    if (i === 18) await expect(page.locator("#saved")).toHaveText("Saving…");
  }
  // 8 s since the first key and 400 ms since the last. The 800 ms pause
  // timer cannot have saved this last edit.
  await saved(page);
  expect(await read(page)).toContain(" More" + "x".repeat(20));
  await page.clock.resume();
  const now = await read(page);
  await page.reload();
  await page
    .locator("#projectList")
    .getByRole("button", { name: "Ferry" })
    .click();
  await expectText(page, now);
});

test("one tab writes and the next takes over", async ({ page, context }) => {
  await start(page);
  await create(page);
  const second = await context.newPage();
  await second.goto("/");
  await expect(second.locator("#projectsNote")).toContainText("another DocGit");
  await expect(second.locator("#newProject")).toBeDisabled();
  await expect(second.locator("#projectList button")).toHaveCount(0);
  await write(page, longer);
  await saved(page);
  await page.close();
  await second
    .locator("#projectList")
    .getByRole("button", { name: "Ferry" })
    .click();
  await expectText(second, longer);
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
  await write(page, large);
  await expect(page.locator("#saved")).toHaveText("Not saved");
  await expect(page.locator("#notice")).toContainText("may be full");
  // Leaving the branch or the project would lose the text, so it is refused.
  await more(page, "New branch");
  await page.getByLabel("Branch name").fill("other");
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#askFeedback")).toContainText("may be full");
  await page.keyboard.press("Escape");
  await expectText(page, large);
  await quota(undefined);
  // Saved again without another key.
  await expect(page.locator("#saved")).toContainText("Saved", {
    timeout: 10_000,
  });
  await page.reload();
  await page
    .locator("#projectList")
    .getByRole("button", { name: "Ferry" })
    .click();
  await expectText(page, large);
});

test("project files move between the browser and the desktop", async ({
  page,
  browser,
}, info) => {
  await start(page);
  await create(page, "COM¹.Ferry: été");
  await branch(page, "rival");
  await write(page, longer);
  const path = info.outputPath("project.docgit");
  expect(await download(page, path)).toBe("_COM¹.Ferry- été.docgit");
  const [main, verified] = native(path);
  expect(verified).toEqual({ damaged: 0 });
  expect(main.branches).toEqual(["main", "rival"]);
  expect(textOf(main)).toBe(text);

  const context = await browser.newContext();
  const other = await context.newPage();
  await start(other);
  await openFile(other, path);
  await expect(other.locator("#projectTitle")).toHaveText("COM¹.Ferry: été");
  await go(other, "rival");
  await expectText(other, longer);
  await saved(other);

  const desktop = info.outputPath("desktop.docgit");
  native(desktop, JSON.stringify({ ...steps[0][0], title: "From desktop" }));
  await openFile(other, desktop);
  await expect(other.locator("#projectTitle")).toHaveText("From desktop");
  await expectText(other, steps[0][0].text);
  await expect(other.locator("#projectList button")).toHaveCount(2);

  // A newer format can be read, not changed.
  const db = new DatabaseSync(desktop);
  db.exec("PRAGMA user_version=2");
  await openFile(other, desktop);
  await expect(other.locator("#notice")).toContainText("newer version");
  await expect(other.locator("#writing .text")).toHaveAttribute(
    "aria-readonly",
    "true",
  );
  await expect(other.locator("#commit")).toBeDisabled();
  await other.locator("#more").click();
  await expect(other.locator("#download")).toBeEnabled();
  await other.keyboard.press("Escape");

  db.close();

  // A damaged commit is reported. What does not need it still opens.
  await other
    .locator("#projectList")
    .getByRole("button", { name: "Ferry" })
    .first()
    .click();
  await go(other, "rival");
  await other.locator("#commit").click();
  await other.getByLabel("What changed?").fill("Longer deadline");
  await other.getByLabel("Your name").fill("Chair");
  await other.locator("#askOk").click();
  await saved(other, true);
  await more(other, "Delete branch");
  await onBranch(other, "main");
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
  await expect(other.locator("#notice")).toContainText("Damaged parts");
  await expectText(other, text);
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
  await useFrench(page);
  await page
    .locator("#newProject:visible, #startNew:visible")
    .first()
    .press("Enter");
  await expect(page.getByLabel("Titre")).toBeFocused();
  await page.keyboard.type("Traversée");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Présidente");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Délai de 30 jours.");
  await page.getByRole("button", { name: "Créer" }).press("Enter");
  await expect(page.locator("#projectTitle")).toHaveText("Traversée");
  await page.getByLabel("Texte du document").fill("Délai de 45 jours.");
  await expect(page.locator("#saved")).toContainText("non validé");
  await page.locator("#commit").press("Enter");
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
  await page.locator("#quickSettings").click();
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
    await page
      .locator("#projectList")
      .getByRole("button", { name: "Unreadable project" })
      .click();
    await expect(page.locator("#notice")).toContainText("not a DocGit project");
    await expect(page.locator("#writing")).toBeHidden();
  }
  const path = info.outputPath("kept.docgit");
  await download(page, path);
  const db = new DatabaseSync(path);
  db.exec("PRAGMA application_id=1148150599");
  db.close();
  const kept = native(path)[0];
  expect(kept.title).toBe("Ferry");
  expect(textOf(kept)).toBe(text);
  await more(page, "Delete project");
  await page.locator("#askOk").click();
  await expect(page.locator("#projectList button")).toHaveCount(0);
});

test("the tracks show where branches leave, and compare any two versions", async ({
  page,
}) => {
  await start(page);
  await create(page);
  await branch(page, "council");
  await commit(page, (t) => t.replace("30", "45"), "Council position");
  await go(page, "main");
  await onBranch(page, "main");
  await commit(page, (t) => t + "\nAnnex", "Annex added");
  await go(page, "council");
  await onBranch(page, "council");
  await write(page, longer.replace("45", "60"));
  await page.locator("#showTracks").click();
  const stations = page.locator("#stations button");
  // The list says in words what the lines say, in time order.
  await expect(stations).toHaveCount(4);
  await expect(stations.nth(0)).toHaveAccessibleName(
    /^First version .*Branch main\.$/,
  );
  const position = page.getByRole("button", { name: /^Council position/ });
  await expect(position).toHaveAccessibleName(
    /Branch council\. Starts from First version\.$/,
  );
  await expect(stations.nth(3)).toHaveAccessibleName(
    /^Working copy Uncommitted changes Branch council\. Starts from Council/,
  );
  await expect(stations.nth(3)).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#lines")).toHaveText("maincouncil");
  await expect(page.locator("#changed del")).toHaveText("45");
  await expect(page.locator("#changed ins")).toHaveText("60");

  await stations.nth(0).focus();
  await page.keyboard.press("ArrowRight");
  await expect(stations.nth(1)).toBeFocused();
  await position.press("Enter");
  await expect(position).toBeFocused();
  await expect(page.locator("#changed del")).toHaveText("30");
  await expect(page.locator("#changed ins")).toHaveText("45");
  await page.getByRole("button", { name: "Compare with today" }).click();
  await expect(page.locator("#changed del")).toHaveText("45");
  await expect(page.locator("#changed ins")).toHaveText("60");
  // Any two versions, in either direction.
  const option = (name) => page.locator("#to option", { hasText: name });
  const annex = await option("Annex added").getAttribute("value");
  await page.locator("#to").selectOption(annex);
  await expect(page.locator("#changed del")).toHaveText("45");
  await expect(page.locator("#changed ins")).toHaveText(["30", "Annex"]);
  await page.locator("#from").selectOption(annex);
  await expect(page.locator("#changed")).toHaveText("No change to the text.");

  // An old commit can be read beside its facts, without leaving the tracks.
  await stations.nth(0).click();
  await page.locator("#versionText").click();
  await expect(page.locator("#version p")).toHaveText(text.split("\n"));
  await expect(page.locator("#changed")).toBeHidden();
  // Commits of the same second on two branches have no order of their own.
  await position.click();
  await expect(page.locator("#version p")).toHaveText(longer.split("\n"));
  await expect(page.locator("#version [contenteditable=true]")).toHaveCount(0);
  await page.locator("#differences").click();
  await expect(page.locator("#version")).toBeHidden();
  await expect(page.locator("#changed")).toBeVisible();

  // It also opens on the page, where it cannot be edited.
  await stations.nth(0).click();
  await page.getByRole("button", { name: "Open this version" }).click();
  await expect(page.locator("#reading")).toContainText("First version");
  await expect(page.locator("#old p")).toHaveText(text.split("\n"));
  await expect(page.locator("#writing")).toBeHidden();
  await expect(page.locator("#commit")).toBeDisabled();
  await page.getByRole("button", { name: "Back to today" }).click();
  await expectText(page, longer.replace("45", "60"));
  await expect(page.locator("#commit")).toBeEnabled();

  // A branch can start from an old commit. The text being written stays behind.
  await page.locator("#showTracks").click();
  await stations.nth(0).click();
  await page.locator("#branchHere").click();
  await page.getByLabel("Branch name").fill("idea");
  await page.locator("#askOk").click();
  await onBranch(page, "idea");
  await expect(page.locator("#lines")).toHaveText("maincouncilidea");
  await page.locator("#write").click();
  await expectText(page, text);
  await go(page, "council");
  await expectText(page, longer.replace("45", "60"));
});

test("on a small screen the sidebar gives way to the page", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 760 });
  await start(page);
  await expect(page.locator("#sidebar")).toBeHidden();
  await page.locator("#toggle").click();
  await create(page);
  await expect(page.locator("#sidebar")).toBeHidden();
  await more(page, "New branch");
  await page.getByLabel("Branch name").fill("idea");
  await page.locator("#askOk").click();
  await expect(page.locator("#branchName")).toHaveText("idea");
  await page.locator("#branchMenu summary").click();
  await page.locator("#branchChoices").getByRole("button").last().click();
  await expect(page.locator("#branchName")).toHaveText("main");
  await expect(page.locator("#branchChoices")).toBeHidden();
  await page.locator("#showTracks").click();
  await expect(page.locator("#map")).toBeVisible();
  // Only the map scrolls sideways, never the page.
  const wide = () =>
    document.documentElement.scrollWidth > document.documentElement.clientWidth;
  expect(await page.evaluate(wide)).toBe(false);
});

test("branches are renamed, commits are tagged and restored, and undo reverses each", async ({
  page,
}) => {
  await start(page);
  await create(page);
  await branch(page, "talks");
  await commit(page, () => longer, "Longer deadline");
  await more(page, "Rename branch");
  const name = page.getByLabel("Branch name");
  await expect(name).toHaveValue("talks");
  await name.fill("main");
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).toContainText("already used");
  await name.fill("council");
  await page.locator("#askOk").click();
  await onBranch(page, "council");
  await more(page, "Undo renaming");
  await onBranch(page, "talks");
  // The next undo reaches the commit, not the renaming again.
  await page.locator("#more").click();
  await expect(page.locator("#undo")).toHaveText("Undo commit");
  await page.keyboard.press("Escape");

  await page.locator("#showTracks").click();
  const stations = page.locator("#stations button");
  await expect(page.locator("#restore")).toBeHidden();
  await stations.nth(0).click();
  await page.locator("#tag").click();
  await page.getByLabel("Tag name").fill("proposal");
  await page.locator("#askOk").click();
  await expect(stations.nth(0)).toContainText("proposal");
  await expect(stations.nth(0)).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("button", { name: "Remove tag proposal" }).click();
  await expect(stations.nth(0)).not.toContainText("proposal");
  await expect(page.locator("#tag")).toBeFocused();
  await expect(stations.nth(0)).toHaveAttribute("aria-pressed", "true");
  await more(page, "Undo tag removal");
  await expect(stations.nth(0)).toContainText("proposal");

  // Text that is not committed must not be replaced.
  await page.locator("#write").click();
  await write(page, longer + " Something else");
  await page.locator("#showTracks").click();
  await stations.nth(0).click();
  await page.locator("#restore").click();
  await expect(page.locator("#notice")).toHaveText(
    "Commit your changes first.",
  );
  await page.locator("#write").click();
  await write(page, longer);
  await saved(page, true);
  await page.locator("#showTracks").click();
  await stations.nth(0).click();
  await page.locator("#restore").click();
  await expect(page.locator("#askPreview del")).toHaveText("45");
  await expect(page.locator("#askPreview ins")).toHaveText("30");
  await page.locator("#askOk").click();
  await expect(stations).toHaveCount(3);
  await expect(stations.nth(2)).toContainText("Restored: First version");
  await page.locator("#write").click();
  await expectText(page, text);
  await more(page, "Undo restore");
  await expectText(page, longer);

  // From the page of an old commit too.
  await page.locator("#showTracks").click();
  await stations.nth(0).click();
  await page.locator("#read").click();
  await page.locator("#restoreOld").click();
  await page.locator("#askOk").click();
  await expect(page.locator("#reading")).toBeHidden();
  await expectText(page, text);
});

test("a deleted project leaves nothing in the browser", async ({
  page,
}, info) => {
  await start(page);
  await create(page, "Other");
  await create(page, "Ferry", "Marker 7Q. " + text);
  await write(page, "Not saved yet");
  await more(page, "Delete project");
  await expect(page.locator("#askCancel")).toBeFocused();
  await page.locator("#askCancel").click();
  await expectText(page, "Not saved yet");
  await more(page, "Delete project");
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askExtra").click(),
  ]);
  const path = info.outputPath("last.docgit");
  await file.saveAs(path);
  expect(textOf(native(path)[0])).toBe("Not saved yet");
  await page.locator("#askOk").click();
  await expect(page.locator("#start")).toBeVisible();
  await expect(page.locator("#projectsNote")).toHaveText("Project deleted");
  await expect(page.locator("#projectList button")).toHaveText(["Other"]);
  await expectText(page, "");
  await page.goto("/style.css");
  const full = await page.evaluate(async () => {
    const root = await navigator.storage.getDirectory();
    const folder = await (
      await root.getDirectoryHandle("docgit")
    ).getDirectoryHandle(".opaque");
    let full = 0;
    for await (const file of folder.values())
      if ((await file.getFile()).size > 4096) full++;
    return full;
  });
  expect(full).toBe(1);
  await start(page);
  await page.locator("#projectList button").click();
  await expectText(page, text);
});

test("the server sends the deployed security rules", async ({ page }) => {
  const reply = await page.goto("/");
  const rules = reply.headers()["content-security-policy"];
  // Encrypted, or on this computer, for a service that the person has a key for.
  expect(rules).toContain(
    "connect-src 'self' https: http://localhost:* http://127.0.0.1:*;",
  );
  expect(rules).toContain("script-src 'self' 'wasm-unsafe-eval';");
  const refused = await page.evaluate(
    () =>
      new Promise((done) => {
        addEventListener("securitypolicyviolation", (event) =>
          done(event.effectiveDirective),
        );
        fetch("http://example.com").catch(() => {});
      }),
  );
  expect(refused).toBe("connect-src");
});

test("Points preserve a decision, show origins and block clean copies while open", async ({
  page,
}) => {
  test.setTimeout(60000);
  await start(page);
  await create(page);
  await branch(page, "council");
  await commit(page, () => longer, "Council mandate");
  await go(page, "main");
  await onBranch(page, "main");
  await page.locator("#openPoints").click();
  const sheet = page.locator("#points");
  const click = (name) =>
    sheet.getByRole("button", { name, exact: true }).click();
  const finish = async () => {
    await expect(sheet.locator(".pointDocument")).toBeVisible();
    await click("Commit to main");
    await expect(sheet.locator(".pointDocument")).toHaveCount(0);
  };
  await click("council");
  await click("Take in positions");
  await expect(sheet.locator(".pointList")).toContainText("45 days");
  await finish();
  await page.locator("#openPoints").click();
  await more(page, "Export Word copy");
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).toContainText(
    "copy with brackets",
  );
  const [copy] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askExtra").click(),
  ]);
  expect(copy.suggestedFilename()).toContain("[]");
  await page.locator("#openPoints").click();
  const card = sheet.locator(".pointList details").first();
  await card.locator("summary").click();
  await card.getByLabel("New wording").fill("Payment within 45 calendar days.");
  await click("Propose");
  await finish();
  await card.locator("summary").click();
  await click("Add a reason or condition");
  await card.getByLabel("Condition").fill("After signature");
  await click("Record agreement");
  await finish();
  await expect(card).toContainText("Provisionally agreed");
  await sheet.locator(".pointHistory summary").click();
  await sheet.getByLabel("Choose a clause").selectOption({ index: 1 });
  await click("Show history");
  await expect(sheet.locator(".pointHistory")).toContainText("Council mandate");
  await expect(sheet.locator(".pointHistory")).toContainText("After signature");
  await page.locator("#openPoints").click();
  await expectText(
    page,
    text.replace(
      "Payment is due within 30 days.",
      "Payment within 45 calendar days.",
    ),
  );
  await page.reload();
  await page.locator("#projectList button").click();
  await useFrench(page);
  await page.locator("#openPoints").click();
  await expect(card).toContainText("Accord provisoire");
  await card.locator("summary").click();
  await expect(card).toContainText("After signature");
  await click("Rouvrir");
  await click("Valider sur main");
  await expect(card.locator(".pointState")).toHaveText("Ouvert");
  await page.locator("#openPoints").click();
  await page.locator("#quickUndo").click();
  await expectText(
    page,
    text.replace(
      "Payment is due within 30 days.",
      "Payment within 45 calendar days.",
    ),
  );
});

test("a merge preview leaves the document alone until committed", async ({
  page,
}) => {
  await start(page);
  await create(page);
  await branch(page, "idea");
  await commit(page, () => longer, "Try 45");
  await go(page, "main");
  await onBranch(page, "main");
  const sheet = page.locator("#points");
  const click = (name) =>
    sheet.getByRole("button", { name, exact: true }).click();
  await page.locator("#openPoints").click();
  await click("idea");
  for (const cancel of [true, false]) {
    await click("Merge branches");
    await expect(sheet.locator(".pointDocument")).toContainText("45 days");
    if (cancel) {
      // Hiding the pane keeps the review, and Back leaves it.
      await page.locator("#openPoints").click();
      await expectText(page, text);
      await page.locator("#openPoints").click();
      await click("Back");
    } else {
      await click("Commit to main");
      await expect(sheet.locator(".pointDocument")).toHaveCount(0);
      await page.locator("#openPoints").click();
      await expectText(page, longer);
    }
  }
  await page.locator("#quickUndo").click();
  await saved(page);
  await expectText(page, longer);
  await page.locator("#quickRedo").click();
  await saved(page, true);
});

test("session views agree and publish only a frozen room copy", async ({
  page,
}) => {
  test.setTimeout(80000);
  await start(page);
  await create(page, "Private project");
  await branch(page, "secret-source");
  await commit(page, () => longer, "Private mandate");
  await go(page, "main");
  await onBranch(page, "main");
  await page.locator("#openPoints").click();
  const sheet = page.locator("#points");
  const click = (name) =>
    sheet.getByRole("button", { name, exact: true }).click();
  const finish = async () => {
    await click("Commit to main");
    await expect(sheet.locator(".pointDocument")).toHaveCount(0);
  };
  await click("secret-source");
  await click("Take in positions");
  await finish();
  const key = await sheet.locator(".chosen").getAttribute("data-point");
  await page.locator("#showCompare").click();
  await click("Changes");
  await expect(sheet.locator(".chosen")).toHaveAttribute("data-point", key);
  await expect(sheet.locator(".reviewWords ins")).toHaveText("45");
  await click("Session");
  const row = sheet.locator(".pointRow", { has: page.locator(".pointCard") });
  await expect(row).toHaveAttribute("data-point", key);
  await row.locator("summary").click();
  await click("Add a reason or condition");
  await row.getByLabel("Reason").fill("Private note");
  await click("Room preview");
  await row.getByLabel("Public wording").fill("Public proposal");
  const [room] = await Promise.all([
    page.waitForEvent("popup"),
    click("Show this to the room"),
  ]);
  await expect(room.locator("body")).toContainText("Public proposal");
  await row.getByLabel("Public wording").fill("Next private proposal");
  await expect(room.locator("body")).not.toContainText(
    /private|secret|45 days|Chair/i,
  );
  expect(await room.evaluate(() => window.opener === null)).toBe(true);
  await click("Clear room");
  await expect(room.locator("body")).toBeEmpty();
  await room.close();
  // Nothing is committed before the review.
  await row.getByLabel("New wording").fill("Public proposal");
  await click("Propose");
  await expect(sheet.locator(".pointDocument")).toContainText(
    "Public proposal",
  );
  await finish();
  await row.locator("summary").click();
  await click("Approve");
  await finish();
  await click("Changes");
  await expect(sheet.locator(".pointRow")).toHaveCount(1);
  await sheet.locator(".filter summary").click();
  await sheet.getByLabel("Filter points").selectOption("open");
  await expect(sheet.locator(".pointRow")).toHaveCount(0);
  await click("Reset filters");
  await click("Session");
  await expect(sheet.locator(".reviewDesk")).toContainText("Approved · 1");
  await click("Close session");
  await finish();
  await click("Since last session");
  await expect(sheet.locator(".timeReview ins")).toHaveText([
    "Public",
    "proposal",
  ]);
  // Back to the page with its pane. Without the pane, the page has a button for the lens.
  await page.locator("#openPoints").click();
  await page.locator("#openPoints").click();
  await page.locator("#pageLens").click();
  await expect(sheet.locator(".lensPage .text > *").nth(1)).toContainText(
    "45 days",
  );
  await page.locator("#openPoints").click();
  await expectText(
    page,
    text.replace("Payment is due within 30 days.", "Public proposal"),
  );
  await page.locator("#showTracks").click();
  await page.locator("#exploreHistory").click();
  const dlg = page.locator("#explore");
  await dlg.locator("select").first().selectOption("minutes");
  const from = dlg.getByLabel("From", { exact: true });
  await from.selectOption({
    index: (await from.locator("option").count()) - 1,
  });
  await dlg.locator("form button").click();
  const preview = dlg.locator(".exploreResults p");
  await expect(preview).toContainText("Approved");
  await expect(preview).toContainText("Public proposal");
  const [minutes] = await Promise.all([
    page.waitForEvent("download"),
    dlg.getByText("Export minutes (.txt)").click(),
  ]);
  expect(readFileSync(await minutes.path(), "utf8")).toEqual(
    await preview.textContent(),
  );
});

test("commit suggestion follows checked items and leaves the rest on the page", async ({
  page,
}) => {
  await start(page);
  await create(page);
  await write(page, longer.replace("The end.", "The new end."));
  await page.locator("#commit").click();
  const message = page.getByLabel("What changed?");
  await expect(message).toHaveValue("Edited 2 passages");
  // The words stand beside their box, inside the list.
  const list = await page.locator("#askPreview").boundingBox();
  for (const words of await page.locator(".commitItem p").all()) {
    const { x, width } = await words.boundingBox();
    expect(width).toBeGreaterThan(200);
    expect(x + width).toBeLessThanOrEqual(list.x + list.width);
  }
  await page.locator(".commitItem input").last().uncheck();
  await expect(message).toHaveValue("Edited 1 passage");
  await page.locator("#askOk").click();
  await saved(page);
  await page.locator("#commit").click();
  await expect(page.locator(".commitItem")).toHaveCount(1);
  await expect(page.locator(".commitItem")).toContainText("new");
});

test("Tracks folds a quiet run and expands all stations with the keyboard", async ({
  page,
}) => {
  await bare(page);
  await page.evaluate(async () => {
    await connect();
    const base = { seed: crypto.randomUUID(), who: "Writer", time: 1700000000 };
    const { file, doc } = await send({
      action: "create",
      request: {
        ...base,
        title: "Many versions",
        text: "First",
        message: "Start",
      },
    });
    const run = (request) =>
      send({ action: "run", file, request: { ...base, ...request } });
    for (let i = 1; i <= 24; i++) {
      doc[0].runs = [["Line " + i]];
      await run({ do: "save", doc });
      await run({ do: "prepare" });
      const done = await run({ do: "commit", message: "Version " + i });
      if (done.error) throw new Error(done.error);
    }
    worker.terminate();
  });
  await start(page);
  await page.locator("#projectList button").click();
  await page.locator("#showTracks").click();
  await expect(page.locator("#toggleHistory")).toBeVisible();
  await expect(page.locator("#stations button")).toHaveCount(4);
  await page.locator("#stations button").nth(1).press("Enter");
  await expect(page.locator("#stations button")).toHaveCount(26);
  await page.locator("#toggleHistory").click();
  await expect(page.locator("#stations button")).toHaveCount(4);
});

test("the right button acts on the row or station under it", async ({
  page,
}) => {
  await start(page);
  await create(page);
  await branch(page, "council");
  await commit(page, () => longer, "Council mandate");
  const menu = page.locator("#context");
  const choose = (name) =>
    menu.getByRole("menuitem", { name, exact: true }).click();
  const row = (name) =>
    page.locator("#branchList").getByRole("button", { name });

  // Another branch than the one shown: it opens first.
  await row("main").click({ button: "right" });
  await onBranch(page, "council");
  await choose("Rename branch");
  await expect(page.getByLabel("Branch name")).toHaveValue("main");
  await page.getByLabel("Branch name").fill("trunk");
  await page.locator("#askOk").click();
  await onBranch(page, "trunk");
  await row("council").click({ button: "right" });
  await choose("Delete branch");
  await expect(page.locator("#branchList button")).toHaveText(["trunk"]);
  await row("trunk").click({ button: "right" });
  await expect(
    menu.getByRole("menuitem", { name: "Delete branch" }),
  ).toBeDisabled();

  // Nothing is marked under the mouse yet. The keys start at the first action that can be used,
  // and Escape goes back to the row.
  await page.keyboard.press("ArrowDown");
  await expect(
    menu.getByRole("menuitem", { name: "New branch" }),
  ).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(
    menu.getByRole("menuitem", { name: "Rename branch" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await expect(row("trunk")).toBeFocused();

  // A click elsewhere only closes it.
  await page.locator("#projectList button").click({ button: "right" });
  await expect(menu).toContainText("Delete project");
  await page.locator("#writing").click();
  await expect(menu).toHaveCount(0);

  await page.locator("#showTracks").click();
  await page.locator("#stations button").first().click({ button: "right" });
  await choose("Open this version");
  await expect(page.locator("#reading")).toContainText("First version");

  // With Shift, the text gives the menu of the system, with its spelling.
  await page.locator("#back").click();
  const kept = page.locator("#writing .text p").first();
  expect(
    await kept.evaluate((text) =>
      text.dispatchEvent(
        new MouseEvent("contextmenu", {
          bubbles: true,
          cancelable: true,
          shiftKey: true,
        }),
      ),
    ),
  ).toBe(true);
  await expect(menu).toHaveCount(0);
});

test("the pane beside the text follows the page, keeps drafts and gives way in small windows", async ({
  page,
}) => {
  test.setTimeout(60000);
  await page.setViewportSize({ width: 1280, height: 800 });
  await start(page);
  await page.locator("#river").click();
  await expect(page.locator("#projectTitle")).toContainText("Marel");
  await page.locator("#openPoints").click();
  const pane = page.locator("#points");
  const cards = pane.locator(".pointRow > details");
  await expect(cards).toHaveCount(3);
  // From the pane to the page. The caret stays where it was.
  await cards.nth(1).locator("summary").first().click();
  const marked = page.locator("#writing .pointed");
  await expect(marked).toContainText("30 days");
  await cards.nth(1).getByLabel("New wording").fill("Within 45 days.");
  // From the page to the pane.
  await page.getByText("Samples will be taken at 16 stations.").first().click();
  await expect(cards.nth(0)).toHaveAttribute("open", "");
  await expect(cards.nth(1)).not.toHaveAttribute("open", "");
  await expect(marked).toContainText("16 stations");
  // With edits on the page the points can be read, not settled.
  await page.keyboard.press("End");
  await page.keyboard.type(" Always.");
  await expect(pane.locator(".pointWarning")).toContainText("Commit your");
  await expect(pane.getByRole("button", { name: "Propose" })).toHaveCount(0);
  await expect(page.locator("#writing")).toContainText("stations. Always.");
  await page.locator("#commit").click();
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await saved(page);
  // What was being written for a point is still there.
  await cards.nth(1).locator("summary").first().click();
  await expect(cards.nth(1).getByLabel("New wording")).toHaveValue(
    "Within 45 days.",
  );
  // The lens follows the article of the caret.
  await pane.getByRole("button", { name: "Lens", exact: true }).click();
  await page
    .locator("#writing")
    .getByText("The partners will review this agreement every 4 years.")
    .click();
  await expect(pane.locator(".lensPlace")).toContainText("Review");
  // The edge moves with the keyboard, and the width is kept.
  const width = async () => (await pane.boundingBox()).width;
  await page.locator("#paneEdge").press("ArrowLeft");
  await expect.poll(width).toBe(400);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(pane).toBeVisible();
  await expect.poll(width).toBe(400);
  // Without room for both, the left side folds, and returns with the room.
  const inside = async () => {
    const paper = await page.locator("#project .paper").boundingBox();
    const box = await pane.boundingBox();
    return paper.x >= 0 && paper.x + paper.width <= box.x + 1;
  };
  await expect.poll(inside).toBe(true);
  await page.setViewportSize({ width: 900, height: 700 });
  await expect(page.locator("#sidebar")).toBeHidden();
  await expect.poll(inside).toBe(true);
  await expect(page.locator("#format")).toBeVisible();
  await page.setViewportSize({ width: 1280, height: 700 });
  await expect(page.locator("#sidebar")).toBeVisible();
  // On a small screen it takes the whole width, and its button hides it again.
  await page.setViewportSize({ width: 420, height: 800 });
  await expect.poll(width).toBe(420);
  await page.locator("#openPoints").click();
  await expect(pane).toBeHidden();
  await page.locator("#openPoints").click();
  await pane.locator("button").first().focus();
  await page.keyboard.press("Escape");
  await expect(pane).toBeHidden();
  await expect(page.locator("#writing .text")).toBeFocused();
});

test("no button lies over another at any width, with either side open", async ({
  page,
}) => {
  test.setTimeout(60000);
  await start(page);
  await useFrench(page);
  await page.locator("#river").click();
  await expect(page.locator("#projectTitle")).toContainText("Marel");
  for (const view of ["write", "openPoints", "showCompare", "showTracks"]) {
    await page.setViewportSize({ width: 1400, height: 800 });
    await page.locator("#" + view).click();
    for (const side of [true, false]) {
      await page.setViewportSize({ width: 1400, height: 800 });
      if ((await page.locator("#sidebar").isVisible()) !== side)
        await page.locator("#toggle").click();
      for (const width of [1400, 1180, 1000, 860, 770, 620, 390]) {
        await page.setViewportSize({ width, height: 800 });
        const clashes = () =>
          page.evaluate(() => {
            const all = [
              ...document.querySelectorAll(
                "#toggle, #bar button:not(.menu *), #bar summary, #saved, #points .reviewNav button",
              ),
            ].filter((one) => one.checkVisibility());
            const found = [];
            all.forEach((one, i) => {
              const a = one.getBoundingClientRect();
              if (a.left < 0 || a.right > innerWidth) found.push(one.id);
              for (const other of all.slice(i + 1)) {
                const b = other.getBoundingClientRect();
                if (
                  Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 &&
                  Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 1
                )
                  found.push(`${one.id} ${other.id || other.textContent}`);
              }
            });
            if (document.documentElement.scrollWidth > innerWidth)
              found.push("sideways");
            return found;
          });
        await expect.poll(clashes, { message: `${view} ${width}` }).toEqual([]);
      }
    }
  }
});

test("Compare leads from one version to differences that are settled", async ({
  page,
}, info) => {
  await start(page);
  await create(page);
  const sheet = page.locator("#points");
  const compare = page.locator("#showCompare");
  const changes = async () => {
    await compare.click();
    await sheet.getByRole("button", { name: "Changes", exact: true }).click();
  };
  await compare.click();
  await expect(sheet.locator("section.board")).toContainText(
    "Put a version beside it",
  );
  await changes();
  await expect(sheet).toContainText("One version so far");
  await sheet.getByRole("button", { name: "New branch" }).click();
  await page.locator("#askFields input").first().fill("friend");
  await page.locator("#askOk").click();
  await onBranch(page, "friend");
  await changes();
  await expect(sheet).toContainText("The branches have the same text");
  await sheet.getByRole("button", { name: "Write" }).click();
  await commit(page, () => longer, "Mandate");

  // On the branch that changed, the differences are there, and the way on is named.
  await changes();
  const cells = sheet.locator(".startCompare td");
  await expect(cells.first()).toContainText("30");
  await expect(sheet.locator(".startCompare ins").first()).toContainText("45");
  await expect(sheet.locator(".startCompare th")).toHaveText([
    "Starting version",
    "friend",
  ]);
  await page.screenshot({ path: info.outputPath("compare.png") });
  await sheet.getByRole("button", { name: "Go to main" }).click();
  await onBranch(page, "main");
  await sheet.getByRole("button", { name: "Settle on main" }).click();
  await sheet.getByRole("button", { name: "Commit to main" }).click();
  await expect(sheet.locator(".startCompare")).toHaveCount(0);
  await expect(sheet.locator("[data-point]").first()).toBeVisible();
});

test("private notes stay out of HTML, Git and Writer copies", async ({
  page,
}) => {
  await start(page);
  await create(page);
  await more(page, "Private notes");
  await page.locator("#askFields textarea").fill("Private-Zebra-17");
  await page.locator("#askOk").click();
  await more(page, "Private notes");
  await expect(page.locator("#askFields textarea")).toHaveValue(
    "Private-Zebra-17",
  );
  await page.locator("#askCancel").click();
  for (const [label, ext] of [
    ["Export HTML report", ".html"],
    ["Export Git repository", ".zip"],
    ["Export Writer copy", ".odt"],
  ]) {
    await more(page, label);
    const [download] = await Promise.all([
      page.waitForEvent("download"),
      page.locator("#askOk").click(),
    ]);
    expect(download.suggestedFilename()).toMatch(new RegExp(ext + "$"));
    const bytes = readFileSync(await download.path());
    expect(bytes.includes(Buffer.from("Private-Zebra-17"))).toBe(false);
    if (ext === ".html") expect(bytes.toString()).not.toContain("<script");
  }
});

test("permanent masking requires review and survives reopening", async ({
  page,
}) => {
  await start(page);
  await create(page, "Plan", "A synthetic example");
  await write(page, "A synthetic example revised");
  await saved(page);
  await more(page, "Project maintenance");
  await page.getByRole("textbox", { name: "Exact text" }).fill("nowhere");
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).toContainText(
    "is not in the project",
  );
  await page.getByRole("textbox", { name: "Exact text" }).fill("synthetic");
  await page.locator("#askOk").click();
  await expect(page.locator("#askPreview")).toContainText("text");
  await expect(page.locator("#askPreview")).toContainText("Not committed");
  await page.locator("#askOk").click();
  await expectText(page, "A █████████ example revised");
  await page.reload();
  await page.locator("#projectList button").first().click();
  await expectText(page, "A █████████ example revised");
  await more(page, "Project maintenance");
  await expect(page.locator("#ask")).toContainText(
    "already been masked for good",
  );
});

test("a passage is masked with every wording it had", async ({ page }) => {
  await start(page);
  await create(page, "Plan", "First secret wording\nOther words");
  const next = () => "Second secret wording\nOther words";
  await commit(page, next, "Second");
  await page.locator(".ProseMirror p").first().click();
  await more(page, "Project maintenance");
  await page.getByLabel("What to mask").selectOption("passage");
  await expect(page.getByRole("textbox", { name: "Exact text" })).toBeHidden();
  await page.locator("#askOk").click();
  await expect(page.locator("#askPreview")).toContainText(
    "Different wordings · 2",
  );
  await page.locator("#askOk").click();
  await expectText(page, "█████████████████████\nOther words");
  const path = test.info().outputPath("plan.docgit");
  await download(page, path);
  const project = new DatabaseSync(path);
  for (const { data } of project.prepare("select data from object").all())
    expect(inflateSync(data).includes("secret wording")).toBe(false);
});

test("reloading a new build keeps uncommitted text", async ({ page }) => {
  await start(page);
  await create(page);
  await page.route("**/version.txt", (route) =>
    route.fulfill({ body: "c".repeat(64) }),
  );
  await page.evaluate(() =>
    document.dispatchEvent(new Event("visibilitychange")),
  );
  const reload = page.locator("#upgrade").getByText("Reload");
  await expect(reload).toBeVisible();
  await write(page, longer);
  await Promise.all([page.waitForEvent("load"), reload.click()]);
  await page.locator("#projectList button").first().click();
  await expectText(page, longer);
  await saved(page);
});

test("masking imported text says that the originals go", async ({ page }) => {
  await start(page);
  await choose(page, page.locator("#startDocument"), {
    name: "fictional.md",
    mimeType: "text/markdown",
    buffer: Buffer.from("A synthetic example"),
  });
  await page.getByLabel("Your name").fill("Test writer");
  await page.locator("#askOk").click();
  await expectText(page, "A synthetic example");
  await more(page, "Project maintenance");
  await page.getByRole("textbox", { name: "Exact text" }).fill("synthetic");
  await page.locator("#askOk").click();
  await expect(page.locator("#askPreview")).toContainText(
    "All original files kept in the project are deleted",
  );
  await page.locator("#askOk").click();
  await expectText(page, "A █████████ example");
});

test("Explore finds earlier wording and follows a chosen copy without editing", async ({
  page,
}) => {
  await start(page);
  await create(page, "Agreement", "Price 30 €\nDelivery");
  await commit(page, (body) => body + "\nPrice 30 €", "Duplicate");
  await commit(page, (body) => body.replace(/30 €$/, "45 €"), "New price");
  await page.locator("#showTracks").click();
  await page.locator("#exploreHistory").click();
  const dlg = page.locator("#explore");
  const find = dlg.getByRole("searchbox");
  await find.fill("absent");
  await find.press("Enter");
  await expect(dlg.getByRole("status")).toHaveText("No results.");
  await find.fill("PRICE 30");
  await find.press("Enter");
  await expect(dlg.locator("article")).toHaveCount(1);
  await expect(dlg.locator("small")).toHaveText("3 versions");
  await dlg.getByRole("button", { name: "Follow" }).click();
  await dlg.locator("form button").click();
  await dlg.getByLabel("Possible successors").selectOption({ index: 2 });
  await expect(dlg.locator(".exploreResults")).toContainText("45 €");
  await dlg.locator("article button").first().click();
  await expect(page.locator("#version .foundPassage")).toContainText(
    "Price 30",
  );
  await page.locator("#returnStation").click();
  await expect(page.locator("#stationTitle")).toHaveText("New price");
  await page.locator("#write").click();
  await expectText(page, "Price 30 €\nDelivery\nPrice 45 €");
});

test("figure filters keep the spelling and separate amount formatting from changed dates", async ({
  page,
}) => {
  await start(page);
  await create(
    page,
    "Amounts",
    "Fee 1 200,50 €\nDue 2026-03-10\nRate 3 %\nLoad 10 kg",
  );
  await commit(
    page,
    () => "Fee 1200.50 €\nDue 2026-04-10\nRate 4 %\nLoad 14 kg",
    "Revised",
  );
  await page.locator("#showTracks").click();
  const figures = page.getByLabel("Check figures");
  for (const [kind, words] of [
    ["format", "Fee"],
    ["unit", "Load"],
    ["percent", "Rate"],
    ["date", "Due"],
  ]) {
    await figures.selectOption(kind);
    await expect(page.locator("#changed p")).toHaveCount(1);
    await expect(page.locator("#changed")).toContainText(words);
  }
  await figures.selectOption("amount");
  await expect(page.locator("#changed")).toContainText("Number formatting");
  await figures.selectOption("");
  await expect(page.locator("#changed p")).toHaveCount(4);
  await useFrench(page);
  await expect(page.getByLabel("Vérifier les chiffres")).toBeVisible();
});

test("the text can be edited before the rest of the page arrives, or without it", async ({
  page,
}) => {
  await page.route("**/later.js", (route) => route.abort());
  const told = [];
  page.on("dialog", (dialog) => {
    told.push(dialog.message());
    void dialog.accept();
  });
  await start(page);
  await create(page);
  await write(page, longer);
  await saved(page);
  // Nobody asked for the rest yet.
  expect(told).toEqual([]);
  await page.locator("#quickGuide").click();
  await expect.poll(() => told.length).toBeGreaterThan(0);
  expect(told.at(-1)).toContain("did not load");
  await expect(page.locator("#handbook")).toBeHidden();
  // The connection is back.
  await page.unroute("**/later.js");
  await page.locator("#quickGuide").click();
  await expect(page.locator("#handbook")).toBeVisible();
  await expectText(page, longer);
});

test("parts of another build are not run", async ({ page }) => {
  await page.route("**/later.js", async (route) => {
    const response = await route.fetch();
    const text = await response.text();
    const version = readFileSync(
      new URL("../dist/version.txt", import.meta.url),
      "utf8",
    );
    await route.fulfill({
      response,
      body: text.replaceAll(version, "0".repeat(64)),
    });
  });
  const told = new Promise((done) =>
    page.on("dialog", (dialog) => {
      done(dialog.message());
      void dialog.accept();
    }),
  );
  await start(page);
  await page.locator("#quickGuide").click();
  expect(await told).toContain("did not load");
});

test("typing that is taken back at once does not stop what is saved later", async ({
  page,
}) => {
  await start(page);
  await create(page, "Ferry", "First line");
  await page.locator("#writing .text p").first().click();
  await page.keyboard.press("End");
  await page.keyboard.type("x");
  await page.keyboard.press("Backspace");
  // The save that this called for finds nothing to do.
  await page.waitForTimeout(1200);
  await page.keyboard.type(" and more");
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await page.reload();
  await page.locator("#projectList button").click();
  await expectText(page, "First line and more");
});
