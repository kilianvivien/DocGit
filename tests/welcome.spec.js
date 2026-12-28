import { test, expect } from "@playwright/test";
import { choose, useFrench } from "./window.js";

const clip = (page) => page.locator("#tour .clip");
const steps = (page) => clip(page).locator("li button");
const part = (page, name) => clip(page).locator(`[data-part="${name}"]`);

test("the introduction plays once, and each chapter can be played again", async ({
  page,
}) => {
  await page.goto("/");
  await expect(steps(page)).toHaveText([
    "Write",
    "Receive",
    "Compare",
    "Settle",
  ]);
  await expect(clip(page)).toHaveClass(/playing/);
  await expect(clip(page).locator("p")).toContainText("Payment is due");
  await expect(steps(page).nth(1)).toHaveAttribute("aria-current", "step", {
    timeout: 9000,
  });
  // A chapter plays and stops at its end.
  await steps(page).nth(2).press("Enter");
  await expect(clip(page).locator(".caption")).toContainText(
    "Each version has a column",
  );
  await expect(clip(page)).not.toHaveClass(/playing/, { timeout: 9000 });
  await expect(part(page, "card2")).toHaveCSS("opacity", "1");
  // From there the next one follows, and the clip stops for good.
  await page
    .getByRole("button", { name: "Play the introduction" })
    .press("Enter");
  await expect(steps(page).nth(3)).toHaveAttribute("aria-current", "step");
  await expect(clip(page)).not.toHaveClass(/playing/, { timeout: 9000 });
  await expect(part(page, "chip")).toHaveCSS("opacity", "1");
  await expect(part(page, "own")).toHaveCSS("opacity", "0");
  await page.getByRole("button", { name: "Play the introduction" }).click();
  await expect(steps(page).first()).toHaveAttribute("aria-current", "step");
  await page.getByRole("button", { name: "Pause the introduction" }).click();
  await useFrench(page);
  await expect(steps(page).first()).toHaveText("Écrire");
});

test("the introduction does not move for people who asked for that", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  await expect(steps(page).last()).toHaveAttribute("aria-current", "step");
  await expect(clip(page).locator(".clipPlay")).toBeHidden();
  await expect(clip(page)).not.toHaveClass(/playing/);
  // The chapters still show what they say.
  await steps(page).nth(2).click();
  await expect(clip(page)).not.toHaveClass(/playing/);
  await expect(part(page, "card1")).toHaveCSS("opacity", "1");
});

test("the guide has a clip of its own, and a glossary to search", async ({
  page,
}) => {
  await page.goto("/");
  await page.locator("#tourGuide").click();
  const sheet = page.locator("#handbook");
  await expect(sheet.locator(".clip")).toHaveClass(/playing/);
  await expect(clip(page)).not.toHaveClass(/playing/);
  await expect(page.locator("#guide-tour")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(sheet.locator(".clip")).not.toHaveClass(/playing/);
  await expect(sheet.locator(".lessons li")).toHaveCount(6);
  await page.keyboard.press("ArrowRight");
  await sheet.getByRole("searchbox").fill("KEYBOARDLESS");
  await expect(sheet.getByRole("status")).toBeVisible();
  await sheet.getByRole("searchbox").fill("merge");
  await expect(sheet.locator("dt:visible").first()).toBeVisible();
  await expect(sheet.locator("dt", { hasText: "Tag" })).toBeHidden();
  await page.locator("#guide-words").focus();
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(page.locator("#tourGuide")).toBeFocused();
});

test("the first screen fits a phone and leaves with the first project", async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await page.goto("/");
  await expect(page.locator("#startDocument")).toBeEnabled();
  await expect(page.locator("#quickSettings")).toBeHidden();
  await useFrench(page);
  await expect(page.locator("#tour")).toBeVisible();
  const over = (id) =>
    page.locator(id).evaluate((node) => node.scrollWidth - node.clientWidth);
  expect(await over("#start")).toBe(0);
  await page.locator("#tourGuide").click();
  for (const name of ["tour", "steps", "words"]) {
    await page.locator("#guide-" + name).click();
    expect(await over(".handbookBody")).toBe(0);
    expect(await over("#handbook")).toBe(0);
  }
  await page.keyboard.press("Escape");
  await page.locator("#river").click();
  await expect(page.locator("#start")).toBeHidden();
  await page.reload();
  await expect(page.locator("#startDocument")).toBeEnabled();
  await expect(page.locator("#tour")).toBeHidden();
});

test("two files are compared from the first screen", async ({ page }) => {
  const file = (name) => `fixtures/documents/${name}`;
  await page.goto("/");
  await page.locator("#compareFiles").click();
  await expect(page.locator("#askOk")).toBeDisabled();
  const rows = page.locator(".twoFiles button");
  await choose(page, rows.nth(0), file("en-ferry-returned.docx"));
  await choose(page, rows.nth(1), file("en-ferry-original.docx"));
  // They were chosen the wrong way round.
  await page.getByRole("button", { name: "Swap" }).click();
  await expect(page.locator(".twoFiles span").first()).toHaveText(
    "en-ferry-original.docx",
  );
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  // They stand side by side at once, without another question.
  const board = page.locator("section.board");
  await expect(board.locator(".boardHead .head strong")).toHaveText([
    "main",
    "en-ferry-returned",
    "Final text",
  ]);
  await expect(board.locator("ins").first()).toBeVisible();
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("#projectTitle")).toHaveText("en-ferry-original");
  await expect(page.locator("#branchList button")).toHaveCount(2);
});

test("a file that cannot be read makes no project", async ({ page }) => {
  await page.goto("/");
  await page.locator("#compareFiles").click();
  const rows = page.locator(".twoFiles button");
  const broken = { mimeType: "x", buffer: Buffer.from("no") };
  await choose(page, rows.nth(0), "fixtures/documents/terms.md");
  await choose(page, rows.nth(1), { name: "later.docx", ...broken });
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).not.toBeEmpty();
  await expect(page.locator("#projectList button")).toHaveCount(0);
});

test("a dialog has its own buttons after two files were compared", async ({
  page,
}) => {
  await page.goto("/");
  await page.locator("#compareFiles").click();
  await expect(page.locator("#askExtra")).toBeDisabled();
  await page.keyboard.press("Escape");
  await page.locator("#startNew").click();
  await expect(page.locator("#askExtra")).toBeEnabled();
});

test("a long comparison says so, and can be left", async ({ page }) => {
  // The first answers of the core come late, as with a very long text.
  await page.addInitScript(() => {
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...more) {
      const late = message.request?.do === "review" ? 2500 : 0;
      if (late) setTimeout(() => post.call(this, message, ...more), late);
      else post.call(this, message, ...more);
    };
  });
  await page.goto("/");
  const file = (name) => `fixtures/documents/${name}`;
  await choose(
    page,
    page.locator("#startDocument"),
    file("en-ferry-original.docx"),
  );
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await choose(
    page,
    page.locator("#importDocument"),
    file("en-ferry-returned.docx"),
  );
  await expect(page.locator("#incoming")).toBeVisible();
  await expect(page.locator("#working")).toHaveText("Working…");
  await page.locator("#incomingCancel").click();
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("#working")).toBeHidden();
  // The project keeps the earlier file alone.
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  await expect(page.locator("#branchList button")).toHaveCount(1);
});
