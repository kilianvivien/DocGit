import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";

const fixture = (name) =>
  JSON.parse(
    readFileSync(new URL("../fixtures/" + name + ".json", import.meta.url)),
  );
test("WebAssembly returns the same pairings and text as the native fixtures", async ({
  page,
}) => {
  await page.goto("/");
  const drafts = fixture("drafts");
  const expected = fixture("expected");
  for (const [i, draft] of drafts.entries()) {
    await page.getByRole("button", { name: draft.title }).click();
    const rows = page.locator("article > :not(h1)");
    await expect(rows).toHaveCount(draft.after.length);
    for (const [j, from] of expected[i].entries()) {
      const row = rows.nth(j);
      if (from === "review") await expect(row.locator("small")).toBeVisible();
      else {
        const [before, after] = await row.evaluate((block) =>
          ["ins", "del"].map((tag) => {
            const copy = block.cloneNode(true);
            copy.querySelectorAll(tag).forEach((n) => n.remove());
            return copy.textContent;
          }),
        );
        expect(before).toBe(from === "added" ? "" : draft.before[from]);
        expect(after).toBe(draft.after[j]);
      }
    }
  }
});

test("keyboard controls preserve the document and return focus", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.locator("article")).toContainText("45 working days");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.locator("aside")).toBeHidden();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Space");
  await expect(page.locator("article")).not.toContainText("45 working days");
  await page.locator("#language").press("Enter");
  await expect(page.locator("html")).toHaveAttribute("lang", "fr");
  await expect(page.locator("article")).toContainText("30 working days");
  await page.getByRole("button", { name: "Réglages" }).press("Enter");
  await page.keyboard.press("Space");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.keyboard.press("Escape");
  await expect(page.locator("#settings")).toBeFocused();
});

test("a missing core shows a translated error", async ({ page }) => {
  await page.route("**/*.wasm", (route) => route.abort());
  await page.goto("/");
  await expect(page.getByRole("status")).toContainText("Could not load");
  await page.locator("#language").click();
  await expect(page.getByRole("status")).toContainText("Impossible");
});
