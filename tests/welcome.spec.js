import { test, expect } from "@playwright/test";
import { useFrench } from "./window.js";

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
