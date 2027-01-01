import { test, expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { choose, expectText, read, useFrench, write } from "./window.js";

const path = (name) =>
  new URL(`../fixtures/documents/${name}`, import.meta.url).pathname;
const original = path("fr-library-original.docx");
const returned = path("fr-library-returned.docx");
const steps = JSON.parse(
  readFileSync(new URL("../fixtures/import.json", import.meta.url)),
);
const words = JSON.parse(
  readFileSync(new URL("../fixtures/words.json", import.meta.url)),
);
const stored = { name: "a.docx", mimeType: "" };

async function start(page, file = original) {
  await page.goto("/");
  await choose(page, page.locator("#startDocument"), file);
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
const receive = (page, file) =>
  choose(page, page.locator("#importDocument"), file);

test("the browser imports documents like the desktop", async ({ page }) => {
  const files = {};
  for (const [{ file }] of steps)
    if (file) files[file] = readFileSync(path(file)).toString("base64");
  await page.goto("/style.css");
  const answers = await page.evaluate(
    async ({ steps, files }) => {
      const worker = new Worker("/projects-worker.js", { type: "module" });
      await new Promise((done) => (worker.onmessage = done));
      const send = (message) =>
        new Promise((done) => {
          worker.onmessage = ({ data }) => done(data.reply);
          worker.postMessage(message);
        });
      const answers = [];
      let file;
      for (const [request] of steps) {
        const encoded = files[request.file];
        const bytes =
          encoded &&
          Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0)).buffer;
        const known = { create: 1, inspect: 1 }[request.do];
        const action = known ? request.do : "run";
        const reply = await send({ action, file, request, bytes });
        if (action === "create") {
          file = reply.file;
          delete reply.file;
        }
        answers.push(reply);
      }
      return answers;
    },
    { steps, files },
  );
  expect(answers).toEqual(steps.map((step) => step[1]));
});

test("a returned document is reviewed, committed on its branch and undone", async ({
  page,
}, info) => {
  const requests = [];
  page.on("request", (r) => requests.push([r.method(), r.url()]));
  await start(page);
  await expect(page.locator("#projectTitle")).toHaveText("fr-library-original");
  const text = await read(page);
  expect(text).toContain("trente jours");
  expect(requests.every(([method]) => method === "GET")).toBe(true);
  const before = requests.length;

  await receive(page, returned);
  const sheet = page.locator("#incoming");
  await expect(sheet).toBeVisible();
  await expect(page.locator("#reason")).toContainText("closest to the file");
  await expect(page.locator("#started option")).toHaveCount(1);
  const rows = page.locator("#incomingList > div");
  await expect(rows).toHaveCount(7);
  const row = (text) => rows.filter({ hasText: text });
  await expect(row("durée de prêt").locator("del")).toHaveText("trente");
  await expect(row("durée de prêt").locator("ins")).toHaveText("quinze");
  // One edit was tracked and the other was not.
  await expect(row("durée de prêt")).not.toContainText(
    "Not tracked in the file",
  );
  await expect(row("dotation")).toContainText("Not tracked in the file");

  // The doubtful passage can be linked to its original, or not, and changed again.
  const question = page.getByLabel("Which passage was it?");
  await expect(page.locator("#openHint")).toContainText("identify: 1");
  await question.focus();
  await question.selectOption({
    label: "8 · Les cartes papier restent valables.",
  });
  await expect(rows).toHaveCount(6);
  await expect(page.locator("#openHint")).toBeHidden();
  await expect(question).toBeFocused();
  await question.selectOption({ label: "Not answered" });
  await expect(rows).toHaveCount(7);
  await question.selectOption({ label: "A new passage" });
  await expect(page.locator("#openHint")).toBeHidden();

  const name = page.getByLabel("Branch name");
  await page.getByLabel("Received from").fill("Médiathèque de Valdor");
  await expect(name).toHaveValue("médiathèque-de-valdor");
  await name.fill("main");
  await page.locator("#incomingOk").click();
  await expect(page.locator("#incomingFeedback")).toContainText("already used");
  await name.fill("library");
  await page.getByRole("button", { name: "Commit to library" }).click();
  await expect(sheet).toBeHidden();

  // The map shows it, against the version its author had.
  await expect(page.locator("#lines")).toHaveText("mainlibrary");
  await expect(page.locator("#stationTitle")).toHaveText("fr-library-returned");
  await expect(page.locator("#facts")).toContainText("Médiathèque de Valdor");
  await expect(page.locator("#changed del").nth(2)).toHaveText("trente");
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: /^Save a copy of/ }).click(),
  ]);
  expect(file.suggestedFilename()).toBe("fr-library-returned.docx");
  await file.saveAs(info.outputPath("copy.docx"));
  expect(readFileSync(info.outputPath("copy.docx"))).toEqual(
    readFileSync(returned),
  );
  await page.locator("#write").click();
  await expectText(page, text);
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");

  await receive(page, returned);
  await expect(page.locator("#notice")).toContainText(
    "already in the history: fr-library-returned",
  );
  await expect(sheet).toBeHidden();

  await page.locator("#more").click();
  await page.getByRole("button", { name: "Undo import", exact: true }).click();
  await expect(page.locator("#branchList button")).toHaveText(["main"]);
  await expectText(page, text);
  // Nothing went anywhere.
  expect(requests.slice(before)).toEqual([]);
});

test("the version is asked for when nothing points to one", async ({
  page,
}) => {
  await start(page);
  await write(page, "Something else");
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill("Rewritten");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await receive(page, path("en-mixed.docx"));
  await expect(page.locator("#reason")).toContainText("No version is close");
  await expect(page.locator("#incomingOk")).toBeDisabled();
  await expect(page.locator("#started")).toBeFocused();
  // What is not read is said.
  await expect(page.locator("#content")).toContainText(
    "Check formatting, tables and footnotes",
  );
  await expect(page.locator("#content")).toContainText(/pictures/i);
  const first = page.locator("#started option", { hasText: "First version" });
  await page
    .locator("#started")
    .selectOption(await first.getAttribute("value"));
  await expect(page.locator("#reason")).toContainText("You chose");
  await expect(page.locator("#incomingOk")).toBeEnabled();
  await expect(page.locator("#incomingList ins").first()).toBeVisible();
  // Leaving writes nothing.
  await page.keyboard.press("Escape");
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("#importDocument")).toBeFocused();
  await expect(page.locator("#branchList button")).toHaveText(["main"]);
  await expect(page.locator("#undo")).toHaveText("Undo commit");
});

test("a second document goes to the same source, in French", async ({
  page,
}) => {
  await start(page, path("en-ferry-original.docx"));
  await useFrench(page);
  await receive(page, path("en-ferry-returned.docx"));
  await page.getByLabel("Reçu de").fill("Operator");
  await expect(page.locator("#marked")).toContainText("pas de modifications");
  await page.getByRole("button", { name: "Valider sur operator" }).click();
  await expect(page.locator("#incoming")).toBeHidden();
  await receive(page, path("en-ferry-writer.docx"));
  await expect(page.locator("#reason")).toContainText(
    "est le même que dans cette version",
  );
  await expect(page.locator("#incomingChanges")).toHaveText(
    "Aucun changement dans le texte.",
  );
  await page.locator("#onto").selectOption("operator");
  await expect(page.getByLabel("Reçu de")).toHaveValue("Operator");
  await expect(page.locator("#newName")).toBeHidden();
  await page.getByRole("button", { name: "Valider sur operator" }).click();
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("#lines")).toHaveText("mainoperator");
  await expect(page.locator("#stations button")).toHaveCount(4);
  await expect(page.locator("#changed")).toHaveText(
    "Aucun changement dans le texte.",
  );
});

test("a dropped file is received, and a wrong one is refused", async ({
  page,
}) => {
  const drop = (name, bytes) =>
    page.evaluate(
      ({ name, bytes }) => {
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(new File([new Uint8Array(bytes)], name));
        const options = { dataTransfer, bubbles: true, cancelable: true };
        document.body.dispatchEvent(new DragEvent("drop", options));
      },
      { name, bytes: [...bytes] },
    );
  await page.goto("/");
  await expect(page.locator("#startDocument")).toBeEnabled();
  await drop("notes.docx", Buffer.from("Hello"));
  await expect(page.locator("#projectsNote")).toContainText(
    "name does not match its content",
  );
  await drop("draft.docx", readFileSync(original));
  await expect(page.locator("#askPreview")).toContainText("trente jours");
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  for (const [bytes, message] of [
    [Buffer.from("Hello"), "name does not match its content"],
    [Buffer.from([0xd0, 0xcf, 0x11, 0xe0]), "password"],
    [readFileSync(returned).subarray(0, 500), "damaged"],
    [Buffer.alloc(20 * 2 ** 20 + 1), "20 MB"],
  ]) {
    await receive(page, { ...stored, buffer: bytes });
    await expect(page.locator("#notice")).toContainText(message);
    await expect(page.locator("#incoming")).toBeHidden();
  }
  await drop("back.docx", readFileSync(returned));
  await expect(page.locator("#incoming")).toBeVisible();
});

test("the browser shows the exact bilingual word groups, spaces included", async ({
  page,
}) => {
  const lines = (skip) =>
    words
      .map(({ runs }) =>
        runs
          .filter(([kind]) => kind !== skip)
          .map(([, value]) => value)
          .join(""),
      )
      .join("\n");
  await page.goto("/");
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill("Words");
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(lines("ins"));
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await write(page, lines("del"));
  await page.locator("#commit").click();
  const changed = words.filter(({ runs }) =>
    runs.some(([kind]) => kind !== "same"),
  );
  const rows = page.locator("#askPreview p");
  await expect(rows).toHaveCount(changed.length);
  for (const [i, example] of changed.entries()) {
    const runs = await rows
      .nth(i)
      .evaluate((p) =>
        Array.from(p.children, (part) => [
          part.localName === "span" ? "same" : part.localName,
          part.textContent,
        ]),
      );
    expect.soft(runs, example.case).toEqual(example.runs);
  }
  // A change of space would be invisible without its name.
  const space = page.locator("#askPreview ins[aria-label]").first();
  expect(
    await space.evaluate((e) => getComputedStyle(e, "::before").content),
  ).toContain("space");
});

test("Markdown starts a project and its verified Word copy comes back", async ({
  page,
}, info) => {
  await start(page, path("terms.md"));
  const text = page.locator("#writing .text");
  await expect(text.locator("strong")).toHaveText("30 days");
  await expect(text.locator("th")).toHaveText(["Type", "Prix"]);
  await expect(text.locator("blockquote a")).toHaveAttribute(
    "href",
    "https://example.org/rules?a=1&b=2",
  );
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  await expect(page.locator("#askHint")).toContainText("without the history");
  const [copy] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(copy.suggestedFilename()).toBe("terms.docx");
  const output = info.outputPath("terms.docx");
  await copy.saveAs(output);
  await page.reload();
  await page.locator("#projectList button").click();
  await receive(page, output);
  await expect(page.locator("#reason")).toContainText(
    /copy of this version|exported this file/,
  );
  await expect(page.locator("#incomingList > div")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await useFrench(page);
  await receive(page, {
    name: "version.md",
    mimeType: "text/markdown",
    buffer: Buffer.from(
      readFileSync(path("terms.md"), "utf8").replace("30 days", "45 days"),
    ),
  });
  await expect(page.locator("#incomingList ins").first()).toHaveText("45");
  await page.keyboard.press("Escape");
  await page.locator("#more").click();
  await expect(page.locator("#exportMenu")).toContainText("Exporter");
});

test("a Word copy shows the changes since a version, and says what it cannot", async ({
  page,
}, info) => {
  await start(page, path("terms.md"));
  const text = page.locator("#writing .text");
  await text.locator("strong").first().dblclick();
  await page.keyboard.press("End");
  await page.keyboard.insertText(" Added words");
  await page.locator("#commit").click();
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toContainText("all committed");
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  const since = page.getByLabel("Show the changes since");
  await expect(since.locator("option")).toHaveCount(2);
  await expect(page.locator("#askPreview")).toBeEmpty();
  await since.selectOption({ index: 1 });
  await expect(page.locator("#askPreview")).toContainText("Tracked changes: 1");
  const [copy] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(copy.suggestedFilename()).toBe("terms (changes).docx");
  const output = info.outputPath("changes.docx");
  await copy.saveAs(output);
  // Our own changes come back as part of what was sent, not as changes of a reviewer.
  await receive(page, output);
  await expect(page.locator("#reason")).toContainText(
    /copy of this version|exported this file/,
  );
  await expect(page.locator("#incomingList > div")).toHaveCount(0);
  await page.keyboard.press("Escape");

  // Formatting alone cannot be tracked, and the dialog says so before a file is written.
  await text.locator("p").first().click({ clickCount: 3 });
  await page.locator("#em").click();
  await page.locator("#commit").click();
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toContainText("all committed");
  await useFrench(page);
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  await page
    .getByLabel("Montrer les modifications depuis")
    .selectOption({ index: 1 });
  await expect(page.locator("#askPreview")).toContainText(
    "Nouvelle mise en forme, non suivie",
  );
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).toHaveText(
    "Aucune de ces modifications ne peut être montrée comme modification suivie.",
  );
});

test("Word export prompts for a commit before sharing edits", async ({
  page,
}) => {
  await start(page);
  await page.locator("#writing .text").click();
  await page.keyboard.insertText("Extra");
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  await expect(page.locator("#askHint")).toHaveText(
    "Commit your changes first.",
  );
  await page.locator("#askOk").click();
  await expect(page.locator("#askTitle")).toHaveText("Commit to main");
  await page.keyboard.press("Escape");
  await expect(page.locator("#writing .text")).toContainText("Extra");
});

test("queue, place a chapter, undo and redo both commits after reopening", async ({
  page,
}) => {
  const md = (name, body) => ({
    name,
    mimeType: "text/markdown",
    buffer: Buffer.from(body),
  });
  await start(
    page,
    md("plan.md", "# Energy\n\nExisting\n\n# Transport\n\nTrains"),
  );
  await receive(page, [
    md("chapter.md", "# Energy\n\nExisting\n\nSolar panels"),
    md("other.md", "More text"),
  ]);
  await page.getByRole("button", { name: "Review chapter.md" }).click();
  await page.locator("#importKind").selectOption("chapter");
  const places = page.locator("#incomingList select");
  await expect(places).toHaveCount(3);
  await expect(places.first()).toHaveValue("omit");
  await expect(places.last()).toHaveValue("2");
  await places.last().selectOption("omit");
  await expect(page.locator("#incomingOk")).toBeDisabled();
  await places.last().selectOption("2");
  await page.locator("#source").fill("Energy");
  await page.locator("#incomingOk").click();
  await expect(page.locator("#queue")).toBeVisible();
  await expect(page.locator("#queueList")).toContainText("other.md");
  await page.locator("#queueClose").click();
  await expect(page.locator("#changed")).toContainText("Solar panels");
  await expect(page.locator("#branchList button")).toHaveCount(2);
  await page.locator("#quickUndo").click();
  await expect(page.locator("#branchList button")).toHaveCount(1);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(page.locator("#quickRedo")).toHaveAttribute(
    "title",
    /Redo import/,
  );
  await page.locator("#quickRedo").click();
  await expect(page.locator("#branchList button")).toHaveCount(2);
  await page
    .locator("#branchList button")
    .filter({ hasText: "energy" })
    .click();
  await expectText(page, "Energy\nExisting\nSolar panels\nTransport\nTrains");
});

test("the French queue allows skipping a bad file and cancelling a contribution", async ({
  page,
}) => {
  await start(page, path("terms.md"));
  await useFrench(page);
  await receive(page, [
    { ...stored, buffer: Buffer.from("bad") },
    {
      name: "texte.md",
      mimeType: "text/markdown",
      buffer: Buffer.from("Texte indépendant."),
    },
  ]);
  await page.getByRole("button", { name: "Examiner a.docx" }).click();
  await expect(page.locator("#queueFeedback")).toContainText(
    "nom ne correspond pas à son contenu",
  );
  await page.getByRole("button", { name: "Examiner texte.md" }).click();
  await page
    .locator("#importKind")
    .selectOption({ label: "Contribution distincte" });
  await expect(page.locator("#incomingList select")).toHaveValue("");
  await expect(page.locator("#incomingOk")).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(page.locator("#branchList button")).toHaveCount(1);
  await expect(page.locator("#quickUndo")).toBeDisabled();
});

test("confirming a series keeps the working branch and the chosen order", async ({
  page,
}) => {
  await start(page, path("terms.md"));
  const earlier = await page.locator("#writing").innerText();
  await receive(
    page,
    ["later", "first"].map((s) => ({
      name: s + ".md",
      mimeType: "text/markdown",
      buffer: Buffer.from(s),
    })),
  );
  await page.getByRole("button", { name: "Move up first.md" }).click();
  await page.locator("#series").click();
  await page.getByLabel("New branch", { exact: true }).fill("versions");
  await page.getByLabel("Version author").fill("Writer");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  expect(await page.locator("#writing").innerText()).toBe(earlier);
  await page
    .locator("#branchList button")
    .filter({ hasText: "versions" })
    .click();
  await expectText(page, "later");
});

test("the export of a Word copy says what it keeps, in both languages", async ({
  page,
}) => {
  await start(page, path("en-mixed.docx"));
  const open = async () => {
    await page.locator("#more").click();
    await page.locator("#exportMenu > summary").click();
    await page.locator("#exportWord").click();
  };
  await open();
  const facts = page.locator("#preflight");
  await expect(facts).toContainText(/Unchanged from the original.*: \d/);
  await expect(page.locator("#askPreview p").first()).toBeVisible();
  const lost = await page.locator("#askPreview p").count();
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(file.suggestedFilename()).toBe("en-mixed.docx");
  await useFrench(page);
  await open();
  await expect(facts).toContainText(/Inchangés depuis le fichier Word.* : \d/);
  await expect(page.locator("#askPreview p")).toHaveCount(lost);
  await page.keyboard.press("Escape");
  // A text that never was a Word file has nothing to keep.
  await page.goto("/");
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Titre").fill("Ferry");
  await page.getByLabel("Texte", { exact: true }).fill("One\nTwo");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await open();
  await expect(facts).toContainText("mise en page de DocGit");
  await expect(facts).not.toContainText(/fichier Word d’origine/);
});

test("a Word copy takes the look of a file that the person chooses", async ({
  page,
}) => {
  await start(page, {
    name: "note.md",
    mimeType: "text/markdown",
    buffer: Buffer.from("# Scope\n\nThe ferry sails **daily**."),
  });
  const open = async () => {
    await page.locator("#more").click();
    await page.locator("#exportMenu > summary").click();
    await page.locator("#exportWord").click();
  };
  const lend = (name, file) =>
    choose(page, page.getByRole("button", { name }), file);
  const pick = "Use the look of a Word file…";
  await open();
  const facts = page.locator("#preflight");
  await expect(facts).toContainText("DocGit’s own layout");
  // A file that cannot be used is named, and nothing can be made with it.
  await lend(pick, {
    name: "broken.docx",
    mimeType: "application/octet-stream",
    buffer: Buffer.from("not a document"),
  });
  await expect(facts).toContainText("Choose another Word file");
  await expect(page.locator("#askOk")).toBeDisabled();
  await page.getByRole("button", { name: "Back to the usual look" }).click();
  await expect(facts).toContainText("DocGit’s own layout");
  await lend(pick, path("en-mixed.docx"));
  await expect(page.locator(".look [role=status]")).toHaveText("en-mixed.docx");
  await expect(facts).toContainText("With the look of the chosen file");
  await expect(page.locator("#askPreview")).toContainText("none of its text");
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  const copy = await file.path();
  // Back in the project, its look is not taken for a change of the text.
  await receive(page, {
    name: "back.docx",
    mimeType: "application/octet-stream",
    buffer: readFileSync(copy),
  });
  await expect(page.locator("#openHint")).toContainText("look of another file");
  await expect(page.locator("#beyond")).toBeHidden();
  await page.keyboard.press("Escape");
  await useFrench(page);
  await open();
  await lend("Prendre celle d’un fichier Word…", path("en-mixed.docx"));
  await expect(facts).toContainText("Avec l’apparence du fichier choisi");
});

test("an unfinished contribution goes on where it was closed", async ({
  page,
}) => {
  const md = (name, body) => ({
    name,
    mimeType: "text/markdown",
    buffer: Buffer.from(body),
  });
  await start(
    page,
    md("plan.md", "# Energy\n\nExisting\n\n# Transport\n\nTrains"),
  );
  // Twelve passages that no title claims, over two pages of the list.
  const words = Array.from({ length: 12 }, (_, i) => `Passage ${i + 1} xyz`);
  const chapter = md("chapter.md", words.join("\n\n"));
  const places = page.locator("#incomingList select");
  const begin = async () => {
    await receive(page, chapter);
    await expect(page.locator("#incoming")).toBeVisible();
  };
  await begin();
  await page.locator("#importKind").selectOption("chapter");
  await expect(places).toHaveCount(10);
  await expect(page.locator("#resumed")).toBeHidden();
  await places.nth(0).selectOption("2");
  await places.nth(1).selectOption("omit");
  await page.locator("#nextPage").click();
  await expect(places).toHaveCount(2);
  await places.nth(1).selectOption("4");
  await page.locator("#source").fill("Energy team");
  await page.locator("#incomingCancel").click();
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("body")).toContainText(
    "Your answers are saved on this device.",
  );
  // The device holds the answers, and neither the name nor the words of the file.
  const kept = await page.evaluate(() => JSON.stringify({ ...localStorage }));
  expect(kept).toContain("unfinished");
  expect(kept).not.toContain("xyz");
  expect(kept).not.toContain("chapter.md");

  await page.reload();
  await page.locator("#projectList button").first().click();
  await expect(page.locator("#importDocument")).toBeEnabled();
  await begin();
  await expect(page.locator("#resumed")).toContainText(
    "Your earlier answers for this file were kept.",
  );
  await expect(page.locator("#importKind")).toHaveValue("chapter");
  await expect(page.locator("#source")).toHaveValue("Energy team");
  await expect(page.locator("#newName")).toHaveValue("energy-team");
  await expect(places).toHaveCount(2);
  await expect(places.nth(0)).toHaveValue("");
  await expect(places.nth(1)).toHaveValue("4");
  await expect(page.locator("#incomingOk")).toBeDisabled();
  await places.nth(0).selectOption("omit");
  await page.locator("#previousPage").click();
  await expect(places).toHaveCount(10);
  await expect(places.nth(0)).toHaveValue("2");
  await expect(places.nth(1)).toHaveValue("omit");
  for (let i = 2; i < 10; i++) await places.nth(i).selectOption("omit");
  await page.locator("#incomingOk").click();
  await expect(page.locator("#incoming")).toBeHidden();
  await page
    .locator("#branchList button")
    .filter({ hasText: "energy-team" })
    .click();
  await expectText(
    page,
    "Energy\nExisting\nPassage 1 xyz\nTransport\nTrains\nPassage 12 xyz",
  );
  // What is taken in is no longer unfinished.
  const left = await page.evaluate(() => JSON.stringify({ ...localStorage }));
  expect(left).toContain('\\"unfinished\\":[]');
});

test("earlier answers for a file can be dropped, in French too", async ({
  page,
}) => {
  await start(page, path("terms.md"));
  await useFrench(page);
  const file = {
    name: "texte.md",
    mimeType: "text/markdown",
    buffer: Buffer.from("Texte indépendant."),
  };
  const place = page.locator("#incomingList select");
  await receive(page, file);
  await page.locator("#importKind").selectOption("chapter");
  await place.selectOption("0");
  await page.keyboard.press("Escape");
  await expect(page.locator("body")).toContainText(
    "Vos réponses sont enregistrées sur cet appareil.",
  );
  await receive(page, file);
  await expect(page.locator("#resumed")).toContainText("ont été gardées");
  await expect(place).toHaveValue("0");
  await page.getByRole("button", { name: "Recommencer" }).click();
  await expect(place).toHaveValue("");
  await expect(page.locator("#resumed")).toBeHidden();
  await page.keyboard.press("Escape");
  await receive(page, file);
  await expect(page.locator("#importKind")).toHaveValue("return");
  await expect(page.locator("#resumed")).toBeHidden();
});

test("five contributions are closed halfway and all come in", async ({
  page,
}) => {
  const teams = ["Transport", "Housing", "Energy", "Finance", "Nature"];
  const md = (name, body) => ({
    name,
    mimeType: "text/markdown",
    buffer: Buffer.from(body),
  });
  const body = (team) =>
    `${team} one xyz\n\n${team} two xyz\n\n${team} three xyz`;
  await start(page, md("plan.md", "# Aims\n\nExisting\n\n# Means\n\nBudget"));
  const places = page.locator("#incomingList select");
  for (const team of teams) {
    await receive(page, md(team + ".md", body(team)));
    await page.locator("#importKind").selectOption("chapter");
    await expect(places).toHaveCount(3);
    await places.nth(0).selectOption(team === "Nature" ? "omit" : "2");
    await page.locator("#incomingCancel").click();
    await expect(page.locator("#incoming")).toBeHidden();
  }
  await page.reload();
  await page.locator("#projectList button").first().click();
  for (const team of teams) {
    await expect(page.locator("#importDocument")).toBeEnabled();
    await receive(page, md(team + ".md", body(team)));
    await expect(page.locator("#resumed")).toBeVisible();
    // What was not answered is still asked, so nothing is dropped in silence.
    await expect(places.nth(0)).toHaveValue(team === "Nature" ? "omit" : "2");
    await expect(places.nth(1)).toHaveValue("");
    await expect(page.locator("#incomingOk")).toBeDisabled();
    await places.nth(1).selectOption("4");
    await places.nth(2).selectOption("4");
    await page.locator("#source").fill(team);
    await page.locator("#incomingOk").click();
    await expect(page.locator("#incoming")).toBeHidden();
    const branches = page.locator("#branchList button");
    await branches.filter({ hasText: team.toLowerCase() }).click();
    const first = team === "Nature" ? "" : `${team} one xyz\n`;
    await expectText(
      page,
      `Aims\nExisting\n${first}Means\nBudget\n${team} two xyz\n${team} three xyz`,
    );
    await branches.filter({ hasText: "main" }).click();
  }
  await expect(page.locator("#branchList button")).toHaveCount(6);
});

for (const french of [false, true])
  test(`what a returned file changed beside its words is named, french = ${french}`, async ({
    page,
  }) => {
    const md = (name, body) => ({
      name,
      mimeType: "text/markdown",
      buffer: Buffer.from(body),
    });
    const text = (days, more, receipt) =>
      `# Rules\n\nPay in ${days} days.\n\n${receipt}\n\n| A | B |\n| - | - |\n| 1 | 2 |\n${more}`;
    await start(page, md("rules.md", text(30, "", "Keep the receipt.")));
    if (french) await useFrench(page);
    const beyond = page.locator("#beyond");
    // Nothing to name: nothing on screen.
    await receive(page, md("rules.md", text(45, "", "Keep the receipt.")));
    await expect(page.locator("#incomingList del")).toHaveText("30");
    await expect(beyond).toBeHidden();
    await page.locator("#incomingCancel").click();

    await receive(
      page,
      md("rules.md", text(45, "| 3 | 4 |\n", "Keep the **receipt**.")),
    );
    await expect(beyond.locator("summary")).toHaveText(
      french
        ? "Autres changements du fichier, non ajoutés (2)"
        : "Other changes in the file, not added (2)",
    );
    // A table changed, so the list is open.
    await expect(beyond.locator("div")).toContainText("2 × 2 → 3 × 2");
    await expect(beyond.locator("div")).toContainText("Keep the receipt.");
    await expect(beyond.locator("div")).toContainText(
      french ? "Ajouté : gras" : "Added: bold",
      { ignoreCase: true },
    );
    // By the keyboard too.
    await beyond.locator("summary").focus();
    await page.keyboard.press("Enter");
    await expect(beyond.locator("div")).toBeHidden();
  });

test("a match that DocGit found can be corrected and put back", async ({
  page,
}) => {
  const md = (name, body) => ({
    name,
    mimeType: "text/markdown",
    buffer: Buffer.from(body),
  });
  await start(page, md("a.md", "Fees are due on Monday.\n\nEnd."));
  await receive(page, md("a.md", "Fees are due on Friday.\n\nEnd."));
  const list = page.locator("#incomingList");
  const choice = list.locator("select");
  await expect(choice).toHaveCount(0);
  await list.getByRole("button", { name: "Not the same passage?" }).click();
  await expect(choice).toBeFocused();
  await expect(choice.locator("option:checked")).toHaveText(
    "As matched by DocGit",
  );
  await choice.selectOption("-1");
  await expect(list.locator("ins")).toHaveText("Fees are due on Friday.");
  await expect(list.locator("del")).toHaveText("Fees are due on Monday.");
  await choice.selectOption("");
  await expect(list.locator("del")).toHaveText("Monday");
  await choice.selectOption("-1");
  await expect(list.locator("ins")).toHaveText("Fees are due on Friday.");
  await page.locator("#source").fill("Council");
  await page.locator("#incomingOk").click();
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("#changed del")).toHaveText(
    "Fees are due on Monday.",
  );
});

test("a Word copy keeps picture positions and drops private names", async ({
  page,
}) => {
  await start(page, path("en-pictures.docx"));
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  await expect(page.locator("#preflight")).toContainText(
    /Unchanged from the original.*: 5/,
  );
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  const xml = execFileSync(
    "unzip",
    ["-p", await file.path(), "word/document.xml"],
    { encoding: "utf8" },
  );
  expect(xml.match(/<a:srcRect l="1234"\/>/g)).toHaveLength(3);
  expect(xml).toContain("<wp:posOffset>-1270</wp:posOffset>");
  expect(xml).toContain("East</w:t></w:r><w:r><w:drawing>");
  expect(xml).not.toContain("SECRET");
});

test("marked Word objects can be found, moved and deleted whole", async ({
  page,
}) => {
  await start(page, path("en-objects.docx"));
  const blocks = page.locator("#writing .text .word-object");
  const equation = blocks.filter({ hasText: "(12)/(5)" });
  const box = blocks.filter({ hasText: "Cabin fare" });
  await expect(blocks).toHaveCount(4);
  await expect(equation).toHaveAttribute("contenteditable", "false");
  await expect(page.locator("#writing")).not.toContainText("SECRET");
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  await expect(page.locator("#preflight")).toContainText(
    "Embedded objects are omitted",
  );
  await expect(page.locator("#preflight")).toContainText("Text boxes");
  await page.keyboard.press("Escape");
  await box.click();
  await page.keyboard.press("ControlOrMeta+f");
  await page.locator("#findWords").fill("Cabin");
  await expect(page.locator("#findCount")).toHaveText("1 of 1");
  await expect(box.locator("..")).toHaveClass(/hit/);
  await page.locator("#findReplace").click();
  await page.locator("#replaceWords").fill("Edited");
  await page.locator("#replaceAll").click();
  await expect(box).toBeVisible();
  await page.keyboard.press("Escape");
  await box.click();
  await expect(box.locator("..")).toHaveClass(/ProseMirror-selectednode/);
  await page.keyboard.press("Alt+ArrowUp");
  await expect(blocks.first()).toContainText("Cabin fare");
  await page.keyboard.press("Delete");
  await expect(blocks).toHaveCount(3);
  await expect(box).toHaveCount(0);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(box).toBeVisible();
  await useFrench(page);
  await expect(equation.locator("span:visible")).toContainText("Équation");
});
