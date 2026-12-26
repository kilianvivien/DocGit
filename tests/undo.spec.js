import { test, expect } from "@playwright/test";
import { expectText, select, useFrench } from "./window.js";

const surface = (page) => page.locator("#writing .text");
const marks = (page) => surface(page).locator("[data-thread]");
const threads = (page) => page.locator(".thread[data-thread]");
const button = (page, name) =>
  page.locator("#points").getByRole("button", { name, exact: true });
const text = "Payment is due.\nThe price is 400 euros.";
const undo = (page) => page.keyboard.press("ControlOrMeta+z");
const redo = (page) => page.keyboard.press("ControlOrMeta+Shift+z");

async function create(page) {
  await page.goto("/");
  await page.locator("#startNew").click();
  await page.getByLabel("Title").fill("Ferry");
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
async function comment(page, words) {
  await select(page, 1, 13, 1, 16);
  await page.locator("#comment").click();
  await expect(page.locator('[data-key="new"]')).toBeFocused();
  await page.keyboard.type(words);
  await page.keyboard.press("Control+Enter");
  await expect(threads(page)).toContainText(words);
}
async function commit(page, message) {
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill(message);
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
}

test("each action on a comment is undone and redone in turn with the typing", async ({
  page,
}) => {
  await create(page);
  await comment(page, "Per person?");
  await page.locator('[data-key^="re "]').fill("Per car.");
  await button(page, "Reply").click();
  await expect(threads(page).locator(".said")).toHaveCount(2);
  await button(page, "Resolve").click();
  await button(page, "Closed · 1").click();
  await threads(page).click();
  await button(page, "Delete").click();
  await button(page, "Delete it?").click();
  await expect(threads(page)).toHaveCount(0);

  // From the pane, with the keys and without a click in the text.
  await undo(page);
  await expect(button(page, "Closed · 1")).toBeVisible();
  await undo(page);
  await expect(button(page, "Open · 1")).toBeVisible();
  await expect(marks(page)).toHaveText("400");
  await button(page, "Open · 1").click();
  await marks(page).click();
  await expect(threads(page).locator(".said")).toHaveCount(2);
  await undo(page);
  await expect(threads(page).locator(".said")).toHaveCount(1);
  await undo(page);
  await expect(threads(page)).toHaveCount(0);
  await expect(marks(page)).toHaveCount(0);

  for (let i = 0; i < 4; i++) await redo(page);
  await expect(threads(page)).toHaveCount(0);
  await undo(page);
  await expect(button(page, "Closed · 1")).toBeVisible();
  // What came back is in the project, not only on the page.
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await page.reload();
  await page.locator("#projectList button").first().click();
  await page.locator("#points").getByText("Comments").first().click();
  await expect(button(page, "Closed · 1")).toBeVisible();
});

test("typing, a comment and the page setup are undone in the order they were done", async ({
  page,
}) => {
  await create(page);
  await select(page, 0, 0);
  await page.keyboard.type("First. ");
  await comment(page, "Per person?");
  await page.locator("#more").click();
  await page.locator("#pageSetupOpen").click();
  const size = page.locator("#paper");
  await expect(size).toBeVisible();
  const old = await size.inputValue();
  const other = await size
    .locator("option")
    .evaluateAll(
      (all, old) => all.map((o) => o.value).find((v) => v !== old),
      old,
    );
  await size.selectOption(other);
  await page.locator("#setupOk").click();
  await expect(page.locator("#quickUndo")).toHaveAccessibleName(
    "Undo the page setup",
  );
  await select(page, 0, 0);
  await page.keyboard.type("Then. ");
  const setup = async () => {
    await page.locator("#more").click();
    await page.locator("#pageSetupOpen").click();
    await expect(size).toBeVisible();
    const value = await size.inputValue();
    await page.keyboard.press("Escape");
    return value;
  };
  await page.locator("#quickUndo").click();
  await expectText(page, "First. " + text);
  await expect(page.locator("#quickUndo")).toHaveAccessibleName(
    "Undo the page setup",
  );
  await page.locator("#quickUndo").click();
  expect(await setup()).toBe(old);
  await expect(page.locator("#quickUndo")).toHaveAccessibleName(
    "Undo the last change to a comment",
  );
  await page.locator("#quickUndo").click();
  await expect(marks(page)).toHaveCount(0);
  await page.locator("#quickUndo").click();
  await expectText(page, text);
  for (let i = 0; i < 4; i++) await page.locator("#quickRedo").click();
  await expectText(page, "Then. First. " + text);
  await expect(marks(page)).toHaveText("400");
  expect(await setup()).toBe(other);
});

test("accepting new wording is one step to undo", async ({ page }) => {
  await create(page);
  await select(page, 1, 13, 1, 16);
  await page.locator("#comment").click();
  await button(page, "New wording").click();
  await page.locator('[data-key="words"]').fill("450");
  await page.keyboard.press("Control+Enter");
  await button(page, "Accept").click();
  await expect(button(page, "Closed · 1")).toBeVisible();
  await expectText(page, text.replace("400", "450"));
  await undo(page);
  await expectText(page, text);
  await expect(button(page, "Open · 1")).toBeVisible();
  await redo(page);
  await expectText(page, text.replace("400", "450"));
  await expect(button(page, "Closed · 1")).toBeVisible();
});

test("undo goes back through typing and commits, and the keys stop at an earlier session", async ({
  page,
}) => {
  await create(page);
  await select(page, 0, 0);
  await page.keyboard.type("One. ");
  await commit(page, "One");
  await select(page, 0, 0);
  await page.keyboard.type("Two. ");
  await undo(page);
  await expectText(page, "One. " + text);
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  await undo(page);
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await expectText(page, "One. " + text);
  await undo(page);
  await expectText(page, text);
  await redo(page);
  await redo(page);
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  await redo(page);
  await expectText(page, "Two. One. " + text);
  await undo(page);
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");

  await page.reload();
  await page.locator("#projectList button").first().click();
  await surface(page).focus();
  await undo(page);
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  // The button names the action, so it can go further back.
  await expect(page.locator("#quickUndo")).toHaveAccessibleName(
    /Project history · Undo commit/,
  );
  await page.locator("#quickUndo").click();
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
});

test("undo is named in French", async ({ page }) => {
  await create(page);
  await comment(page, "Per person?");
  await useFrench(page);
  await expect(page.locator("#quickUndo")).toHaveAccessibleName(
    "Annuler le dernier changement d’un commentaire",
  );
  await page.locator("#quickUndo").click();
  await expect(page.locator("#quickRedo")).toHaveAccessibleName(
    "Rétablir le dernier changement d’un commentaire",
  );
});
