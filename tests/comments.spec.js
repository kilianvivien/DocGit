import { test, expect } from "@playwright/test";
import { choose, expectText, select, useFrench, write } from "./window.js";

const surface = (page) => page.locator("#writing .text");
const marks = (page) => surface(page).locator("[data-thread]");
const threads = (page) => page.locator(".thread[data-thread]");
const button = (page, name) =>
  page.locator("#points").getByRole("button", { name, exact: true });
const saved = (page) =>
  expect(page.locator("#saved")).toHaveText("Saved, not committed");
const lines = [
  "Payment is due in 30 days after delivery.",
  "The price is 400 euros.",
];

async function create(page, text = lines.join("\n")) {
  await page.goto("/");
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill("Ferry");
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
async function comment(page, words, place) {
  await select(page, ...place);
  await page.locator("#comment").click();
  await expect(page.locator('[data-key="new"]')).toBeFocused();
  await page.keyboard.type(words);
  await page.keyboard.press("Control+Enter");
  await expect(page.locator('[data-key="new"]')).toHaveCount(0);
}
async function suggest(page, words, place) {
  await select(page, ...place);
  await page.keyboard.press("ControlOrMeta+Alt+m");
  await page
    .locator("#points .thread")
    .first()
    .getByRole("button", { name: "New wording" })
    .click();
  await expect(page.locator('[data-key="words"]')).toBeFocused();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(words);
  await page.keyboard.press("Control+Enter");
  await expect(page.locator('[data-key="words"]')).toHaveCount(0);
}
async function reopen(page) {
  await page.reload();
  await page.locator("#projectList button").first().click();
  await expect(surface(page)).toBeVisible();
}

test("a comment is written, answered, resolved and committed on its own", async ({
  page,
}) => {
  await create(page);
  // What is typed at once goes to the comment, never over the selected words.
  await select(page, 0, 18, 0, 25);
  await page.keyboard.press("ControlOrMeta+Alt+m");
  await page.keyboard.type("Early ");
  await expect(page.locator('[data-key="new"]')).toBeFocused();
  await expectText(page, lines.join("\n"));
  await page.keyboard.type("Working days?");
  await page.keyboard.press("Control+Enter");
  await expect(marks(page)).toHaveText("30 days");
  await expect(threads(page)).toContainText("Working days?");
  await expect(threads(page)).toContainText("Chair");
  await saved(page);

  await page.locator('[data-key^="re "]').fill("Yes, working days.");
  await button(page, "Reply").click();
  await expect(threads(page).locator(".said")).toHaveCount(2);

  await page.locator("#commit").click();
  await expect(page.locator("#ask")).toContainText("Comments updated: 1");
  await page.getByLabel("What changed?").fill("A question");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");

  await reopen(page);
  await marks(page).click();
  await expect(threads(page).locator(".said")).toHaveCount(2);
  await button(page, "Resolve").click();
  await expect(marks(page)).toHaveCount(0);
  await expect(button(page, "Closed · 1")).toBeVisible();
  await button(page, "Closed · 1").click();
  await expect(threads(page)).toContainText("Resolved");
  await expectText(page, lines.join("\n"));
});

test("a proposal changes the text only when it is accepted, and undo brings the words back", async ({
  page,
}) => {
  await create(page);
  await suggest(page, "450", [1, 13, 1, 16]);
  await expectText(page, lines.join("\n"));
  await expect(threads(page).locator("ins")).toHaveText("450");
  await button(page, "Accept").click();
  await expectText(page, lines.join("\n").replace("400", "450"));
  await expect(button(page, "Closed · 1")).toBeVisible();
  await surface(page).focus();
  await page.keyboard.press("ControlOrMeta+z");
  await expectText(page, lines.join("\n"));
  // The proposal waits for an answer again.
  await expect(button(page, "Open · 1")).toBeVisible();

  await threads(page).click();
  await button(page, "Decline").click();
  await expect(button(page, "Closed · 1")).toBeVisible();
  await expectText(page, lines.join("\n"));
});

test("a comment whose words are gone needs a place, and gets one by hand", async ({
  page,
}) => {
  await create(page);
  await comment(page, "Which currency?", [1, 17, 1, 22]);
  await expect(marks(page)).toHaveText("euros");
  // It follows its words when others change around them.
  await select(page, 1, 0);
  await page.keyboard.type("Today: ");
  await saved(page);
  await expect(marks(page)).toHaveText("euros");

  await select(page, 1, 0, 1);
  await page.keyboard.press("Backspace");
  await expect(threads(page)).toContainText("Choose a new place");
  await expect(marks(page)).toHaveCount(0);
  await select(page, 0, 0, 0, 7);
  await button(page, "Place on the selection").click();
  await expect(marks(page)).toHaveText("Payment");
  await expect(threads(page)).not.toContainText("Choose a new place");
  await reopen(page);
  await expect(marks(page)).toHaveText("Payment");
});

test("comments are written in French as well", async ({ page }) => {
  await create(page);
  await useFrench(page);
  await select(page, 0, 0, 0, 7);
  await page
    .locator("#format")
    .getByRole("button", { name: "Commenter" })
    .click();
  await page.locator('[data-key="new"]').fill("Quelle échéance ?");
  await button(page, "Commenter").click();
  await expect(threads(page)).toContainText("Quelle échéance ?");
  await expect(button(page, "Régler")).toBeVisible();
  await expect(button(page, "Ouverts · 1")).toBeVisible();
});

test("open comments go to Word when asked, and come back once", async ({
  page,
}, info) => {
  await create(page);
  await comment(page, "Working days?", [0, 18, 0, 25]);
  await saved(page);
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill("A question");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  const copy = async (name) => {
    await page.locator("#more").click();
    await page.locator("#exportMenu > summary").click();
    await page.locator("#exportWord").click();
    await expect(page.locator("#preflight")).toContainText("No comments");
    if (name === "with")
      await page
        .locator("#askFields")
        .getByLabel("Comments")
        .selectOption("open");
    if (name === "with")
      await expect(page.locator("#preflight")).toContainText(
        "Open comments included: 1",
      );
    const [file] = await Promise.all([
      page.waitForEvent("download"),
      page.locator("#askOk").click(),
    ]);
    await file.saveAs(info.outputPath(name + ".docx"));
    return info.outputPath(name + ".docx");
  };
  const without = await copy("without");
  const written = await copy("with");
  const about = page.locator("#content");
  await choose(page, page.locator("#importDocument"), without);
  await expect(about).not.toContainText("Comments in the file");
  await page.locator("#incomingCancel").click();
  await choose(page, page.locator("#importDocument"), written);
  await expect(about).toContainText("Comments in the file: 1");
  await expect(page.locator("#incomingChanges")).not.toHaveText("");
  await expect(page.locator("#openHint")).toBeHidden();
  await page.locator("#incomingCancel").click();

  // Another project knows nothing of it, so the file brings its comment.
  await page.goto("/");
  await choose(page, page.locator("#startDocument"), written);
  await page.getByLabel("Your name").fill("Clerk");
  await page.locator("#askOk").click();
  await expect(marks(page)).toHaveText("30 days");
});

test("export both eligible suggestions as tracked changes", async ({
  page,
}) => {
  await create(page);
  await suggest(page, "450", [1, 13, 1, 16]);
  await suggest(page, "45", [0, 18, 0, 20]);
  await saved(page);
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill("Two proposals");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  await page.locator("#askFields select").first().selectOption("suggest:all");
  await expect(page.locator("#preflight")).toContainText(
    "Open suggestions: 2 · Tracked: 2",
  );
  await expect(page.locator("#askPreview")).toContainText("400 → 450");
  await expect(page.locator("#askPreview")).toContainText("30 → 45");
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(await file.failure()).toBeNull();
  await expectText(page, lines.join("\n"));
});

test("a deleted passage can be discussed", async ({ page }) => {
  const words = [...lines, "The end."];
  await create(page, words.join("\n"));
  await write(page, lines.join("\n"));
  await saved(page);
  await page.locator("#showCompare").click();
  await button(page, "Session").click();
  await button(page, "Comment on change").click();
  await page.locator("#ask textarea").fill("Who asked for this?");
  await page.locator("#askOk").click();
  const thread = threads(page).first();
  await expect(thread).toContainText("This passage was deleted.");
  await expect(thread.locator("del")).toHaveText(words[2]);
  await expect(thread).not.toContainText("Choose a new place");
  await reopen(page);
  await button(page, "Comments").click();
  await expect(thread).toContainText("Who asked for this?");
});
