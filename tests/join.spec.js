// Two copies of a project, one from another computer, come together in the browser. The files
// come from the native core, so this also checks that both read the same projects.
import { test, expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { choose, expectText, read, useFrench, write } from "./window.js";

const fixture = (name) =>
  new URL("../fixtures/projects/" + name, import.meta.url).pathname;
const expected = JSON.parse(readFileSync(fixture("expected.json")));

async function start(page) {
  await page.goto("/");
  await expect(page.locator("#newProject")).toBeEnabled();
}
const open = (page, path) =>
  choose(
    page,
    page.locator("#openProject:visible, #startOpen:visible").first(),
    path,
  );
async function join(page, path) {
  await page.locator("#more").click();
  await choose(page, page.locator("#joinCopy"), path);
}
async function commit(page, change, message) {
  await write(page, change(await read(page)));
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill(message);
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
async function download(page, path) {
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#backup").click(),
  ]);
  await file.saveAs(path);
}
const refs = (path) => {
  const db = new DatabaseSync(path, { readOnly: true });
  const rows = db.prepare("SELECT name, target FROM ref ORDER BY name").all();
  db.close();
  return Object.fromEntries(
    rows.map(({ name, target }) => [name, Buffer.from(target).toString("hex")]),
  );
};

test("projects of every release open in the browser with the same commits", async ({
  page,
}, info) => {
  await start(page);
  for (const [i, name] of Object.keys(expected).entries()) {
    const known = expected[name].refs;
    await open(page, fixture(name + ".docgit"));
    // Both have the same title and text.
    await expect(page.locator("#projectList button")).toHaveCount(i + 1);
    await expect(page.locator("#projectTitle")).toHaveText("Traité du bac");
    await expect.poll(() => read(page)).toContain("Fin, non validé.");
    await expect(page.locator("#notice")).toBeHidden();
    const path = info.outputPath(name + ".docgit");
    await download(page, path);
    expect(refs(path)).toEqual(known);
  }
});

test("a copy from elsewhere joins, and undo takes it away", async ({
  page,
}, info) => {
  await start(page);
  await open(page, fixture("alpha-2.docgit"));
  await expect.poll(() => read(page)).toContain("Fin, non validé.");
  const base = info.outputPath("base.docgit");
  await download(page, base);
  await commit(
    page,
    (text) => text.replace("Fin, non validé.", "Fin, ici."),
    "Here",
  );
  const here = await read(page);

  // The same project went on elsewhere.
  const other = await (await page.context().browser().newContext()).newPage();
  await start(other);
  await open(other, base);
  await expect.poll(() => read(other)).toContain("Fin, non validé.");
  await commit(other, (text) => text.replace("Agreement", "Accord"), "There");
  await write(
    other,
    (await read(other)).replace("Fin, non validé.", "Fin là-bas."),
  );
  await expect(other.locator("#saved")).toHaveText("Saved, not committed");
  const there = await read(other);
  const copy = info.outputPath("copy.docgit");
  await download(other, copy);
  await other.context().close();

  // Closing the sheet adds nothing.
  await join(page, copy);
  const preview = page.locator("#askPreview");
  await expect(preview).toContainText("main → main-copy · 1 new commit");
  await expect(preview).toContainText("text not committed yet");
  await expect(preview).toContainText("Already here · delegation-a");
  await page.locator("#askCancel").click();
  await expect(page.locator("#branchList button")).toHaveCount(3);

  await join(page, copy);
  await expect(preview).toContainText("main-copy");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#notice")).toContainText(
    "Added from the other copy",
  );
  await expect(page.locator("#branchList button")).toHaveCount(4);
  await expectText(page, here);
  const joined = page.locator("#branchList").getByText("main-copy");
  await joined.click();
  await expectText(page, there);

  // Both working copies must be available to the page renderer after a join.
  await page.locator("#showTracks").click();
  await page.locator("#from").selectOption("=main");
  await page.locator("#to").selectOption("=main-copy");
  await page.locator("#comparePages").click();
  const proof = page.locator("#pageComparison .proof svg");
  await expect(proof).toHaveCount(2);
  await expect(proof.first()).toContainText("Fin, ici.");
  await expect(proof.last()).toContainText("Fin là-bas.");
  await page.keyboard.press("Escape");

  // It is all in the project file, and a second time adds nothing.
  await page.reload();
  await expect(page.locator("#projectList button")).toHaveCount(1);
  await page.locator("#projectList button").click();
  await expect(page.locator("#branchList button")).toHaveCount(4);
  await join(page, copy);
  await expect(page.locator("#askHint")).toContainText("already here");
  await expect(page.locator("#askOk")).toBeHidden();
  await page.locator("#askCancel").click();

  await useFrench(page);
  await page.locator("#more").click();
  await expect(page.locator("#undo")).toHaveText(
    "Annuler la réunion des copies",
  );
  await page.locator("#undo").click();
  await expect(page.locator("#branchList button")).toHaveCount(3);
  await expectText(page, here);
});

test("another project or another file cannot join", async ({ page }, info) => {
  await start(page);
  await open(page, fixture("alpha-1.docgit"));
  await expect.poll(() => read(page)).toContain("Fin, non validé.");
  const other = info.outputPath("other.docgit");
  const request = {
    title: "Other",
    text: "Something else",
    message: "First",
    who: "Ana",
    time: 1767600000,
    seed: "c".repeat(32),
  };
  execFileSync("cargo", [
    ...["run", "--locked", "--quiet", "--example", "project", "--"],
    ...[other, JSON.stringify(request)],
  ]);
  const newer = info.outputPath("newer.docgit");
  const whole = readFileSync(fixture("alpha-1.docgit"));
  const { writeFileSync } = await import("node:fs");
  writeFileSync(newer, whole);
  const db = new DatabaseSync(newer);
  db.exec("PRAGMA user_version=2");
  db.close();
  const cut = info.outputPath("cut.docgit");
  writeFileSync(cut, whole.subarray(0, whole.length / 2));
  const text = info.outputPath("text.docgit");
  writeFileSync(text, "not a project");
  for (const [path, message] of [
    [other, "not a copy of the open project"],
    [newer, "version"],
    [cut, /damaged/i],
    [text, /not a DocGit project/i],
  ]) {
    await join(page, path);
    await expect(page.locator("#notice")).toContainText(message);
    await expect(page.locator("#ask")).toBeHidden();
  }
  // What was tried is not left behind.
  await page.reload();
  await expect(page.locator("#projectList button")).toHaveCount(1);
  await page.locator("#projectList button").click();
  await expect.poll(() => read(page)).toContain("Fin, non validé.");
  await expect(page.locator("#branchList button")).toHaveCount(3);
});
