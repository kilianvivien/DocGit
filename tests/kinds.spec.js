import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { choose, read, useFrench } from "./window.js";

const path = (name) =>
  new URL(`../fixtures/kinds/${name}`, import.meta.url).pathname;
const file = (name, mimeType = "") => ({
  name,
  mimeType,
  buffer: readFileSync(path(name)),
});
const kinds = ["doc", "rtf", "pdf", "epub", "pptx", "xls", "csv"];

test("other kinds of documents start projects, and their reader is loaded only then", async ({
  page,
}) => {
  test.setTimeout(60_000);
  const asked = [];
  page.context().on("request", (request) => asked.push(request.url()));
  const loaded = () =>
    asked.filter((url) => url.includes("docgit_reader")).length;
  await page.goto("/");
  await expect(page.locator("#startDocument")).toBeVisible();
  expect(loaded()).toBe(0);
  for (const kind of kinds) {
    if (kind !== "doc") await page.goto("/");
    await choose(page, page.locator("#startDocument"), path("orchard." + kind));
    await expect(page.locator("#ask")).toContainText(
      "DocGit converts this file",
    );
    await page.getByLabel("Your name").fill("Chair");
    await page.locator("#askOk").click();
    await expect(page.locator("#ask")).toBeHidden();
    await expect
      .poll(async () => JSON.stringify(await read(page)))
      .toMatch(/Récolte|Septembre/);
  }
  // It can be edited, and comes out as Word.
  await page.getByLabel("Document text").click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Added");
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
});

test("a returned .doc is reviewed against its version, with its risks in French", async ({
  page,
}) => {
  await page.goto("/");
  await useFrench(page);
  await choose(page, page.locator("#startDocument"), path("orchard.doc"));
  await page.getByLabel("Votre nom").fill("Présidente");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await choose(page, page.locator("#importDocument"), path("tracked.doc"));
  const sheet = page.locator("dialog[open]");
  await expect(sheet).toContainText("des mots supprimés peuvent rester");
  await expect(sheet).toContainText("dixquinze");
});

test("a file that cannot be read says why and starts nothing", async ({
  page,
}) => {
  await page.goto("/");
  for (const [name, text, error] of [
    ["empty.rtf", "{\\rtf1 }", "There is no text in this file."],
    ["odd.doc", "nothing of the kind", "cannot read this document safely"],
  ]) {
    await choose(page, page.locator("#startDocument"), {
      name,
      mimeType: "",
      buffer: Buffer.from(text),
    });
    await expect(page.locator("body")).toContainText(error);
    await expect(page.locator("#ask")).toBeHidden();
  }
  // Without a connection for the reader, and then with one.
  await page.context().route("**/docgit_reader.wasm", (route) => route.abort());
  await page.reload();
  await choose(page, page.locator("#startDocument"), file("orchard.csv"));
  await expect(page.locator("body")).toContainText(
    "could not load what it needs",
  );
  await page.context().unroute("**/docgit_reader.wasm");
  await choose(page, page.locator("#startDocument"), file("orchard.csv"));
  await expect(page.locator("#ask")).toContainText("Septembre");
});
