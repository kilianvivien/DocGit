// Automatic backups in the settings, over the real desktop host.
import { expect, test } from "./desk.js";
import * as fs from "node:fs";
import { join } from "node:path";
import { expectText, useFrench, write } from "./window.js";

async function commit(page, text) {
  await write(page, text);
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await page.locator("#commit").click();
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
}
async function start(page, desk) {
  desk.choices.push(desk.at("Plan.docgit"));
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill("Plan");
  await page.getByLabel("Your name").fill("Ana");
  await page.getByLabel("Text", { exact: true }).fill("Aim\nShips wait.");
  await page.locator("#askOk").click();
  // Typing starts once the text is there.
  await expectText(page, "Aim\nShips wait.");
  await commit(page, "Aim\nShips sail.");
}
async function storage(page) {
  await page.locator("#quickSettings").click();
  await page.locator("#tab-storage").click();
}
const list = (page) => page.locator("#backupList");
/** Each backup is folded. Its actions show once it is open. */
async function unfold(page, count) {
  const rows = list(page).locator("details");
  await expect(rows).toHaveCount(count);
  for (const row of await rows.all())
    if (!(await row.evaluate((el) => el.open)))
      await row.locator("summary").click();
}
const files = (desk) =>
  fs
    .readdirSync(desk.at("../app/Backups"))
    .filter((name) => name.endsWith(".docgit"));

test("a backup is restored, and one whose file is gone leaves the list", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await storage(page);
  await unfold(page, 2);
  const restore = list(page).getByRole("button", { name: /^Restore as a new/ });
  await expect(restore).toHaveCount(2);
  // The newest comes first, also when it is not the largest.
  const book = desk.at("../app/backups.json");
  const kept = JSON.parse(fs.readFileSync(book, "utf8"));
  kept.copies.forEach((copy, at) => {
    copy.time -= at ? 0 : 7200;
    copy.size = at ? 1000 : 9e6;
  });
  fs.writeFileSync(book, JSON.stringify(kept));
  await page.keyboard.press("Escape");
  await storage(page);
  await unfold(page, 2);
  await expect(list(page).locator("small").first()).toHaveText("1 kB");
  await restore.last().click();
  await expect(page.locator("#storedNote")).toHaveText(
    "Restored as a separate project.",
  );
  await expect(restore).toHaveCount(2);
  await expect(list(page).locator("summary").last()).toBeFocused();
  await expect(page.locator("#projectList button")).toHaveCount(2);

  for (const name of files(desk))
    fs.rmSync(join(desk.at("../app/Backups"), name));
  await page.keyboard.press("Escape");
  await useFrench(page);
  await storage(page);
  await unfold(page, 2);
  const remove = list(page).getByRole("button", { name: /^Retirer de la/ });
  await expect(remove).toHaveCount(2);
  await remove.first().click();
  await expect(list(page).locator("details")).toHaveCount(1);
  await expect(remove).toHaveCount(1);
  // The project of today is as it was.
  await page.keyboard.press("Escape");
  await expectText(page, "Aim\nShips sail.");
});

test("masking in a restored project names the backups that it came from", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await storage(page);
  await unfold(page, 2);
  await list(page)
    .getByRole("button", { name: /^Restore as a new/ })
    .first()
    .click();
  await expect(page.locator("#projectList button")).toHaveCount(2);
  await page.keyboard.press("Escape");
  await page
    .locator("#projectList button:not([aria-current=true])")
    .first()
    .click();
  await expectText(page, "Aim\nShips sail.");
  await expect(page.locator("#maintenance")).toBeEnabled();
  await desk.command("maintenance");
  await page.getByLabel("Exact text, at least 4 characters").fill("sail");
  await page.locator("#askOk").click();
  const erase = page.getByLabel(/Delete these backups too/);
  await expect(erase).toBeVisible();
  expect(files(desk)).toHaveLength(2);
  await erase.check();
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect.poll(() => files(desk).length).toBe(0);
});
