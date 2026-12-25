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

test("local comparison preserves drafts and exposes unmatched originals without sending text", async ({
  page,
}) => {
  await page.goto("/");
  const open = page.getByRole("button", { name: "Compare texts" });
  await expect(open).toBeEnabled();
  const requests = [];
  page.on("request", (r) =>
    requests.push([r.method(), new URL(r.url()).pathname]),
  );
  await open.click();
  const original =
    "Each Party shall respond within 30 days.\nOld appendix\nDuplicate\nDuplicate";
  const revision =
    "Each Party shall respond within 45 days.\nDuplicate\n<b>Été</b>";
  await page.getByLabel("Original text").fill(original);
  await page.getByLabel("Returned text").fill(revision);
  await page.locator("#compare").press("Enter");
  await expect(page.locator("#editor")).toBeHidden();
  await expect(page.locator("article del")).toHaveText("30");
  await expect(page.locator("article ins")).toHaveText(["45", "<b>Été</b>"]);
  await expect(page.locator("article small")).toContainText("Review required");
  await expect(page.locator("#unmatched li")).toHaveText([
    "Old appendix",
    "Duplicate",
    "Duplicate",
  ]);
  await page.locator("#before").click();
  await expect(page.locator("#unmatched")).toBeHidden();
  await expect(page.locator("article p")).toHaveText(original.split("\n"));
  await page.locator("#language").click();
  await page.locator("#after").click();
  await expect(page.locator("article p")).toHaveText(revision.split("\n"));
  await page.locator("#list button").first().click();
  await page.getByRole("button", { name: "Ma comparaison" }).click();
  await expect(page.locator("article p")).toHaveText(revision.split("\n"));
  await page.locator("#paste").click();
  await expect(page.getByLabel("Texte original")).toHaveValue(original);
  await page.getByLabel("Texte original").fill("discard me");
  await page.keyboard.press("Escape");
  await page.locator("#paste").click();
  await expect(page.getByLabel("Texte original")).toHaveValue(original);
  expect(requests).toEqual([["GET", "/worker.js"]]);
  await page.reload();
  await expect(page.locator("#paste")).toBeEnabled();
  await expect(page.locator("#personal")).toBeHidden();
});

test("French input errors preserve drafts and allow correction", async ({
  page,
}) => {
  await page.goto("/");
  await page.locator("#language").click();
  await page.locator("#paste").click();
  await page.locator("#compare").click();
  await expect(page.locator("#feedback")).toContainText("Saisissez");
  const source = page.getByLabel("Texte original");
  const returned = page.getByLabel("Texte reçu");
  await source.fill("é".repeat(513));
  await returned.fill("Les paiements sont dus sous quinze jours.");
  await page.locator("#compare").click();
  await expect(page.locator("#feedback")).toContainText("512");
  await expect(source).toHaveValue("é".repeat(513));
  await source.fill("Les paiements sont dus sous trente jours.");
  await page.locator("#compare").click();
  await expect(page.locator("#editor")).toBeHidden();
  await expect(page.locator("article ins")).toHaveText("quinze");
});
