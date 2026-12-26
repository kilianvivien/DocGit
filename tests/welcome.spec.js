import { test, expect } from "@playwright/test";
import { choose, useFrench } from "./window.js";

const steps = (page) => page.locator("#tourSteps button");

test("the introduction plays once, stops and can be read at any step", async ({
  page,
}) => {
  await page.goto("/");
  await expect(steps(page)).toHaveText([
    "Write",
    "Receive",
    "Compare",
    "Settle",
  ]);
  await expect(page.locator("#tour")).toHaveClass("playing");
  await expect(steps(page).nth(1)).toHaveAttribute("aria-current", "step", {
    timeout: 8000,
  });
  // Choosing a step stops the scene there.
  await steps(page).nth(2).press("Enter");
  await expect(page.locator("#tour")).not.toHaveClass("playing");
  await expect(page.locator("#tourText")).toContainText("Every difference");
  await expect(page.locator(".choices .transport")).toHaveCSS("opacity", "1");
  await steps(page).nth(3).click();
  await expect(page.locator("#tourAgreed")).toHaveCSS("opacity", "1");
  await expect(page.locator(".choices .own")).toHaveCSS("opacity", "0");
  await page
    .getByRole("button", { name: "Play the introduction" })
    .press("Enter");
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
  await expect(page.locator("#tourPlay")).toBeHidden();
  await expect(page.locator("#tour")).not.toHaveClass("playing");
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
  expect(
    await page
      .locator("#start")
      .evaluate((node) => node.scrollWidth - node.clientWidth),
  ).toBe(0);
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
  await expect(page.locator("#incoming")).toBeVisible();
  await expect(page.locator("#incomingList ins").first()).toBeVisible();
  await expect(page.locator("#projectTitle")).toHaveText("en-ferry-original");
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
  await page.locator("#compareFiles").click();
  const rows = page.locator(".twoFiles button");
  const file = (name) => `fixtures/documents/${name}`;
  await choose(page, rows.nth(0), file("en-ferry-original.docx"));
  await choose(page, rows.nth(1), file("en-ferry-returned.docx"));
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  await expect(page.locator("#incoming")).toBeVisible();
  await expect(page.locator("#working")).toHaveText("Working…");
  await page.locator("#incomingCancel").click();
  await expect(page.locator("#incoming")).toBeHidden();
  await expect(page.locator("#working")).toBeHidden();
  // The project keeps the earlier file alone.
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  await expect(page.locator("#branchList button")).toHaveCount(1);
});
