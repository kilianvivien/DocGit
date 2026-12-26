import { test, expect } from "@playwright/test";
import { useFrench } from "./window.js";

test("keyboard controls keep their place and return focus", async ({
  page,
}) => {
  await page.goto("/");
  await page.locator("#toggle").press("Enter");
  await expect(page.locator("#sidebar")).toBeHidden();
  await expect(page.locator("#toggle")).toBeFocused();
  await page.locator("#more").press("Enter");
  await page.keyboard.press("ArrowDown");
  await expect(page.locator("#openCommands")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(page.locator("#settings")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#settings")).toBeHidden();
  await expect(page.locator("#more")).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await page.locator("#french").press("Enter");
  await expect(page.locator("html")).toHaveAttribute("lang", "fr");
  await expect(page.locator("#heading")).toHaveText("Réglages");
  await page.locator("#tab-look").press("Enter");
  await page.locator("#dark").press("Space");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.keyboard.press("Escape");
  await expect(page.locator("#more")).toBeFocused();
  // Both choices last.
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "fr");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
});

test("a missing core shows a translated error", async ({ page }) => {
  await page.route("**/*.wasm", (route) => route.abort());
  await page.goto("/");
  const note = page.locator("#projectsNote");
  await expect(note).toContainText("cannot store projects");
  await expect(page.locator("#startDocument")).toBeDisabled();
  await useFrench(page);
  await expect(note).toContainText("Rechargez la page");
});
