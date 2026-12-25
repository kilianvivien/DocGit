import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { openTexts, useFrench } from "./window.js";

const fixture = (name) =>
  JSON.parse(
    readFileSync(new URL("../fixtures/" + name + ".json", import.meta.url)),
  );
test("WebAssembly returns the same pairings and text as the native fixtures", async ({
  page,
}) => {
  await openTexts(page);
  const drafts = fixture("drafts");
  const expected = fixture("expected");
  for (const [i, draft] of drafts.entries()) {
    await page
      .locator("#list")
      .getByRole("button", { name: draft.title })
      .click();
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
  await openTexts(page);
  const article = page.locator("article");
  await expect(article).toContainText("45 working days");
  await page.locator("#toggle").press("Enter");
  await expect(page.locator("#sidebar")).toBeHidden();
  await expect(page.locator("#toggle")).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Space");
  await expect(article).not.toContainText("45 working days");
  await page.locator("#more").press("Enter");
  await page.keyboard.press("ArrowDown");
  await expect(page.locator("#settings")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#settings")).toBeHidden();
  await expect(page.locator("#more")).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await page.locator("#french").press("Enter");
  await expect(page.locator("html")).toHaveAttribute("lang", "fr");
  await expect(page.locator("#heading")).toHaveText("Réglages");
  await page.locator("#dark").press("Space");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.keyboard.press("Escape");
  await expect(page.locator("#more")).toBeFocused();
  await expect(article).toContainText("30 working days");
  // Both choices last.
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "fr");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
});

test("a missing core shows a translated error", async ({ page }) => {
  await page.route("**/*.wasm", (route) => route.abort());
  await page.goto("/");
  await expect(page.locator("#status")).toContainText("Could not load");
  await useFrench(page);
  await expect(page.locator("#status")).toContainText("Impossible");
});

test("local comparison preserves drafts and exposes unmatched originals without sending text", async ({
  page,
}) => {
  await openTexts(page);
  const open = page.getByRole("button", { name: "Compare texts" });
  await expect(open).toBeEnabled();
  await expect(page.locator("#newProject")).toBeEnabled();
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
  await useFrench(page);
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
  await page.locator("#compareTexts").click();
  await expect(page.locator("#paste")).toBeEnabled();
  await expect(page.locator("#personal")).toBeHidden();
});

test("French input errors preserve drafts and allow correction", async ({
  page,
}) => {
  await openTexts(page);
  await useFrench(page);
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

async function pasteDrafts(page, before, after) {
  await page.locator("#paste").click();
  await page.getByLabel("Original text").fill(before);
  await page.getByLabel("Returned text").fill(after);
  await page.locator("#compare").click();
  await expect(page.locator("#editor")).toBeHidden();
}

test("duplicate review is one-to-one, bilingual and reversible", async ({
  page,
}) => {
  const sample = fixture("review");
  await openTexts(page);
  await pasteDrafts(page, sample.before.join("\n"), sample.after.join("\n"));
  const open = page.locator("#reviewMatches");
  const controls = page.locator("#decisions select");
  await expect(open).toContainText("Unresolved (2)");
  await open.press("Enter");
  await expect(controls).toHaveCount(2);
  await expect(controls.first().locator("option[value='3']")).toHaveCount(0);
  await controls.first().selectOption(String(sample.choices[0]));
  await expect(controls.last().locator("option[value='2']")).toHaveJSProperty(
    "disabled",
    true,
  );
  await controls.last().selectOption(String(sample.choices[1]));
  await page.locator("#apply").press("Enter");
  await expect(open).toBeFocused();
  await expect(page.locator("article del")).toHaveText(sample.removed);
  await expect(page.locator("article ins")).toHaveText([
    sample.inserted,
    sample.after[1],
  ]);
  await expect(page.locator("#unmatched li")).toHaveCount(1);
  await useFrench(page);
  await expect(page.locator("article .resolved")).toHaveText([
    "Liée à la ligne originale 2",
    "Nouvelle ligne",
  ]);
  await page.locator("#before").click();
  await expect(page.locator("article p")).toHaveText(sample.before);
  await page.locator("#changes").click();
  await open.click();
  await controls.first().selectOption("0");
  await page.keyboard.press("Escape");
  await open.click();
  await expect(controls.first()).toHaveValue("2");
  await controls.first().selectOption("0");
  await controls.last().selectOption("0");
  await page.locator("#apply").click();
  await expect(open).toContainText("À vérifier (2)");
  await expect(page.locator("#unmatched li")).toHaveCount(2);
});

const corpus = fixture("documents/expected");
for (const [name, edits] of Object.entries(corpus.changes)) {
  test("generated comparison · " + name, async ({ page }) => {
    const read = (variant) =>
      readFileSync(
        new URL(
          "../fixtures/documents/" + name + "-" + variant + ".txt",
          import.meta.url,
        ),
        "utf8",
      );
    const original = read("original"),
      returned = read("returned");
    await openTexts(page);
    await pasteDrafts(page, original, returned);
    const needsReview = corpus.needsReview.includes(name);
    await expect(page.locator("article small")).toHaveCount(
      needsReview ? 1 : 0,
    );
    if (needsReview) {
      await page.locator("#reviewMatches").click();
      await page
        .locator("#decisions select")
        .selectOption({ label: "New line" });
      await page.locator("#apply").click();
      await expect(page.locator("#reviewDialog")).toBeHidden();
    }
    await expect(page.locator("#unmatched li")).toHaveText([
      original.split("\n")[corpus.omitted],
    ]);
    await expect(page.locator("article p del")).toHaveText(
      edits.map((e) => e[0]),
    );
    await expect(page.locator("article p ins")).toHaveText([
      ...edits.map((e) => e[1]),
      returned.split("\n")[7],
    ]);
    await page.locator("#after").click();
    await expect(page.locator("article > :not(h1)")).toHaveText(
      returned.split("\n"),
    );
  });
}

test("the browser renders the exact bilingual word groups, including whitespace", async ({
  page,
}) => {
  const cases = fixture("words");
  const documentText = (skip) =>
    cases
      .map(({ runs }) =>
        runs
          .filter(([kind]) => kind !== skip)
          .map(([, value]) => value)
          .join(""),
      )
      .join("\n");
  await openTexts(page);
  await pasteDrafts(page, documentText("ins"), documentText("del"));
  const paragraphs = page.locator("article p");
  await expect(paragraphs).toHaveCount(cases.length);
  for (const [i, example] of cases.entries()) {
    const runs = await paragraphs
      .nth(i)
      .evaluate((p) =>
        Array.from(p.children, (element) => [
          element.localName === "span" ? "same" : element.localName,
          element.textContent,
        ]),
      );
    expect.soft(runs, example.case).toEqual(example.runs);
  }
});

test("whitespace labels follow the interface language without rewriting text", async ({
  page,
}) => {
  await openTexts(page);
  await pasteDrafts(
    page,
    "Chaque année : en mars.",
    "Chaque année\u00a0: en mars.",
  );
  const deletion = page.locator("article del");
  const insertion = page.locator("article ins");
  await expect(deletion).toHaveAttribute("aria-label", "Space");
  await expect(insertion).toHaveAttribute("aria-label", "Nonbreaking space");
  await useFrench(page);
  await expect(insertion).toHaveAttribute("aria-label", "Espace insécable");
  expect(await insertion.textContent()).toBe("\u00a0");
  expect(
    await insertion.evaluate((el) => getComputedStyle(el, "::before").content),
  ).toContain("Espace insécable");
  await page.locator("#after").click();
  expect(await page.locator("article p").textContent()).toBe(
    "Chaque année\u00a0: en mars.",
  );
});
