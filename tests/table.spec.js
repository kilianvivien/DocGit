import { test, expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { choose, expectText, read, useFrench, write } from "./window.js";

const start = [
  "Article 1 Scope",
  "This agreement covers the river.",
  "Article 2 Payment",
  "Pay within 30 days.",
  "Late payment has a cost.",
].join("\n");
const council = start.replace("30", "45").replace("\nLate payment", "\nIt");
const assembly = start.replace("30", "14") + "\nBanks are told at once.";
const file = new URL(
  "../fixtures/documents/en-ferry-original.docx",
  import.meta.url,
).pathname;

/** Its pictures of pages have no styles, so the reading has something to say. */
const orchard = new URL("../fixtures/kinds/orchard.pdf", import.meta.url)
  .pathname;

const board = (page) => page.locator("section.board");
const heads = (page) => board(page).locator(".boardHead .head strong");
const row = (page, text) => board(page).locator(".line", { hasText: text });
const last = (page, text) => row(page, text).locator('[data-part="final"]');
const press = (page, name) =>
  board(page).getByRole("button", { name, exact: true }).click();
const onBranch = (page, name) =>
  expect(page.locator("#branchList [aria-current=true]")).toHaveText(name);

async function commit(page, text, message) {
  await write(page, text);
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill(message);
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
}
async function branch(page, name, text) {
  await page
    .locator("#branchList")
    .getByRole("button", { name: "main" })
    .click();
  await onBranch(page, "main");
  await page.locator("#more").click();
  await page
    .locator("#moreMenu")
    .getByRole("button", { name: "New branch" })
    .click();
  await page.getByLabel("Branch name").fill(name);
  await page.getByRole("button", { name: "Create" }).click();
  await onBranch(page, name);
  await commit(page, text, name + " position");
}
async function open(page, branches = { council, assembly }) {
  await page.goto("/");
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill("River");
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(start);
  await page.getByRole("button", { name: "Create" }).click();
  await expectText(page, start);
  for (const [name, text] of Object.entries(branches))
    await branch(page, name, text);
  await page.locator("#showCompare").click();
  await expect(board(page).locator("[data-row]").first()).toBeVisible();
}
/** The words of a Word file. */
const wordsOf = (path) =>
  execFileSync("unzip", ["-p", path, "word/document.xml"], {
    maxBuffer: 1 << 26,
  })
    .toString()
    .replace(/<[^>]+>/g, "|");

test("every passage has a row, and choices make a final text on a new branch", async ({
  page,
}) => {
  await open(page);
  await expect(heads(page)).toHaveText([
    "main",
    "assembly",
    "council",
    "Final text",
  ]);
  const lines = board(page).locator(".line:not(.boardHead)");
  await expect(lines).toHaveCount(6);
  // A title stands once across the versions. What is the same is said in a word.
  await expect(row(page, "Article 1").locator(".band")).toHaveCount(1);
  await expect(row(page, "covers the river").locator(".quiet")).toHaveText([
    /Unchanged/,
    /Unchanged/,
  ]);
  await expect(row(page, "30 days").locator("ins")).toHaveText(["14", "45"]);
  await expect(board(page).locator(".meter")).toHaveAccessibleName(
    "0 of 3 settled",
  );
  await expect(
    board(page).getByRole("button", { name: "Commit final text" }),
  ).toBeDisabled();

  await last(page, "30 days")
    .getByRole("button", { name: "Use council" })
    .click();
  await expect(last(page, "30 days")).toContainText("45 days");
  // Words of one's own. Escape forgets them, Enter keeps them.
  const cost = last(page, "Late payment");
  await cost.locator(".write").click();
  await page.keyboard.type(" Mistake.");
  await page.keyboard.press("Escape");
  await expect(cost).not.toContainText("Mistake");
  await cost.locator(".write").click();
  await page.keyboard.type(" It is small.");
  await page.keyboard.press("Enter");
  await expect(cost.locator("ins")).toContainText("It is small");
  await expect(cost.locator(".write")).toBeFocused();
  await press(page, "Undo in the table");
  await expect(cost).not.toContainText("small");
  await press(page, "Redo in the table");
  await expect(cost).toContainText("small");
  await press(page, "To settle");
  await expect(lines).toHaveCount(2);
  await expect(lines.last()).toContainText("Banks are told");

  await press(page, "Commit final text");
  await expect(page.locator("#ask")).toContainText("1 from council");
  await expect(page.locator("#ask")).toContainText("1 written here");
  await expect(page.getByLabel("Branch name")).toHaveValue("compromise");
  await page.locator("#askOk").click();
  await onBranch(page, "compromise");
  await expect(board(page).locator(".boardHead .last")).toContainText(
    "starts from compromise",
  );
  await expect(board(page).locator(".meter")).toHaveAccessibleName(
    "2 of 3 settled",
  );
  await page.locator("#write").click();
  await expectText(
    page,
    start.replace("30", "45").replace("a cost.", "a cost. It is small."),
  );
  // The others did not change.
  await page
    .locator("#branchList")
    .getByRole("button", { name: "main" })
    .click();
  await expectText(page, start);
});

test("a column can be a commit, a branch or a file, and moves with the mouse and the keys", async ({
  page,
}) => {
  await open(page, {});
  await expect(board(page)).toContainText("Put a version beside it");
  await page.locator("#write").click();
  await commit(page, council, "Second reading");
  await page.locator("#showCompare").click();
  // One branch with a history starts with its first version as the source.
  await expect(heads(page)).toHaveText(["First version", "main", "Final text"]);
  await expect(row(page, "30 days").locator("ins")).toHaveText("45");

  const add = async (name) => {
    await press(page, "Add a column");
    await page.getByRole("searchbox").fill(name);
    await page.keyboard.press("Enter");
  };
  await add("second");
  await expect(heads(page)).toHaveCount(4);
  await press(page, "Add a column");
  await choose(
    page,
    board(page).getByRole("button", { name: "Add a file" }),
    file,
  );
  await expect(heads(page)).toHaveText([
    "First version",
    "main",
    "Second reading",
    "en-ferry-original",
    "Final text",
  ]);
  await expect(page.locator("#branchList")).toContainText("en-ferry-original");

  // With the keys, then with the mouse.
  const name = (at) => board(page).locator(".boardHead .headName").nth(at);
  await name(3).focus();
  await page.keyboard.press("Alt+ArrowLeft");
  await expect(heads(page).nth(2)).toHaveText("en-ferry-original");
  await expect(name(2)).toBeFocused();
  const from = await name(2).boundingBox();
  const to = await name(0).boundingBox();
  await page.mouse.move(from.x + 60, from.y + 12);
  await page.mouse.down();
  await page.mouse.move(to.x + 90, to.y + 14, { steps: 8 });
  await page.mouse.move(to.x + 20, to.y + 14, { steps: 4 });
  await page.mouse.up();
  await expect(heads(page)).toHaveText([
    "en-ferry-original",
    "First version",
    "main",
    "Second reading",
    "Final text",
  ]);
  // The drag opened nothing, and Escape gives one up.
  await expect(board(page).getByRole("dialog")).toHaveCount(0);
  await page.mouse.move(to.x + 60, to.y + 12);
  await page.mouse.down();
  await page.mouse.move(from.x + 90, to.y + 14, { steps: 8 });
  await expect(page.locator(".carried")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await expect(heads(page).first()).toHaveText("en-ferry-original");

  await name(0).click();
  await board(page)
    .getByRole("button", { name: "Remove", exact: true })
    .click();
  await expect(heads(page).first()).toHaveText("First version");
  // Its branch stays, and can be dragged from the list.
  const item = page
    .locator("#branchList")
    .getByRole("button", { name: "en-ferry-original" });
  await item.hover();
  await page.mouse.down();
  await page.mouse.move(700, 500, { steps: 8 });
  await expect(board(page)).toHaveClass(/receiving/);
  await page.mouse.up();
  await expect(heads(page).nth(3)).toHaveText("en-ferry-original");
  await onBranch(page, "main");

  // What was arranged comes back.
  await name(1).click();
  await board(page).getByLabel("Column name").fill("Council");
  await page.keyboard.press("Enter");
  await expect(heads(page).nth(1)).toHaveText("Council");
  await page.reload();
  await page.locator("#projectList button").first().click();
  await page.locator("#showCompare").click();
  await expect(heads(page)).toHaveText([
    "First version",
    "Council",
    "Second reading",
    "en-ferry-original",
    "Final text",
  ]);
});

test("a passage is carried to the final text or to another row, and a file is dropped", async ({
  page,
}) => {
  await open(page);
  const carry = async (from, to) => {
    await from.hover();
    const grip = await from
      .getByRole("button", { name: "Place this" })
      .boundingBox();
    await page.mouse.move(grip.x + 8, grip.y + 8);
    await page.mouse.down();
    const box = await to.boundingBox();
    await page.mouse.move(box.x + 40, box.y + 14, { steps: 8 });
    await expect(to).toHaveClass(/target/);
    await page.mouse.up();
  };
  const cell = (text, at) => row(page, text).locator("[data-part]").nth(at);
  await carry(cell("30 days", 1), last(page, "30 days"));
  await expect(last(page, "30 days")).toContainText("14 days");
  await expect(last(page, "30 days")).toHaveClass(/chosen/);
  await carry(cell("Banks are told", 1), cell("Late payment", 1));
  await expect(cell("Late payment", 1).locator("ins").first()).toBeVisible();
  // The one that stood there has a row of its own now.
  await expect(board(page).locator(".line:not(.boardHead)")).toHaveCount(6);

  const data = await page.evaluateHandle(
    (bytes) => {
      const all = new DataTransfer();
      all.items.add(new File([new Uint8Array(bytes)], "Mandate 2.docx"));
      return all;
    },
    [...readFileSync(file)],
  );
  await board(page).dispatchEvent("dragenter", { dataTransfer: data });
  await expect(board(page)).toHaveClass(/receiving/);
  await board(page).dispatchEvent("drop", { dataTransfer: data });
  await expect(board(page)).not.toHaveClass(/receiving/);
  await expect(heads(page).nth(3)).toHaveText("Mandate 2");
  await expect(page.locator("#branchList")).toContainText("Mandate-2");
});

test("the final text can be a commit of the same branch, and undoing it brings the choices back", async ({
  page,
}) => {
  await open(page, { council });
  await last(page, "30 days")
    .getByRole("button", { name: "Use council" })
    .click();
  await press(page, "Commit final text");
  await page.getByLabel("Where to commit").selectOption("own");
  await expect(page.getByLabel("Branch name")).toBeHidden();
  await page.locator("#askOk").click();
  await onBranch(page, "main");
  // The column keeps the version that was compared.
  await expect(heads(page).first()).toHaveText("main");
  await expect(row(page, "Article 2").first()).toBeVisible();
  await expect(row(page, "45 days")).toContainText("30");
  await page.locator("#write").click();
  await expectText(page, start.replace("30", "45"));
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  await page.locator("#showCompare").click();
  await expect(last(page, "45 days")).not.toHaveClass(/chosen/);
  await page.locator("#quickUndo").click();
  await expect(last(page, "45 days")).toHaveClass(/chosen/);
  await expect(heads(page).first()).toHaveText("main");
  await expect(
    board(page).getByRole("button", { name: "Commit final text" }),
  ).toBeEnabled();
  await page.locator("#write").click();
  await expectText(page, start);
});

test("the keys alone fill the final text", async ({ page }) => {
  await open(page);
  const part = (text, at) => row(page, text).locator("[data-part]").nth(at);
  await part("30 days", 0).focus();
  await page.keyboard.press("ArrowRight");
  await expect(part("30 days", 1)).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(last(page, "30 days")).toContainText("14 days");
  await part("30 days", 1).focus();
  await page.keyboard.press("ArrowDown");
  await expect(part("Late payment", 1)).toBeFocused();
  // The same passage again takes the choice back.
  await part("30 days", 1).focus();
  await page.keyboard.press("Enter");
  await expect(last(page, "30 days")).not.toHaveClass(/chosen/);
  await row(page, "30 days").getByRole("button", { name: "Status" }).click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(row(page, "30 days").locator(".state")).toContainText(
    "To discuss",
  );
});

test("the table is exported as it is shown, in French and with the marks of the EU", async ({
  page,
}) => {
  await open(page, { council });
  await useFrench(page);
  await page.locator("#quickSettings").click();
  await page.locator("#tab-documents").click();
  await page.locator("#marking").selectOption("eu");
  await page.keyboard.press("Escape");
  await expect(heads(page)).toHaveText(["main", "council", "Texte final"]);
  await expect(row(page, "30 days").locator("ins").first()).toHaveCSS(
    "font-style",
    "italic",
  );
  await press(page, "Articles");
  await press(page, "Différences");
  await expect(board(page).locator(".line:not(.boardHead)")).toHaveCount(1);
  const save = async (name) => {
    await press(page, "Exporter le tableau");
    const [copy] = await Promise.all([
      page.waitForEvent("download"),
      board(page).getByRole("menuitem", { name }).click(),
    ]);
    return copy;
  };
  const word = await save("Tableau Word");
  expect(word.suggestedFilename()).toBe("River - Tableau.docx");
  const words = wordsOf(await word.path());
  expect(words).toMatch(/Texte final/);
  expect(words).toMatch(/Article 2 Payment/);
  expect(words).not.toMatch(/covers the river/);
  const pdf = await save("Tableau PDF");
  expect(
    readFileSync(await pdf.path())
      .subarray(0, 5)
      .toString(),
  ).toBe("%PDF-");
  await page.reload();
  expect(
    await page.evaluate(() => document.documentElement.dataset.marking),
  ).toBe("eu");
});

test("a long text opens at the article that is asked for", async ({ page }) => {
  await page.goto("/");
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill("Long");
  await page.getByLabel("Your name").fill("Chair");
  const words = "The operator tells every passenger about the change. ";
  const lines = Array.from({ length: 90 }, (_, i) => [
    `Article ${i + 1} Rule`,
    `1. Case ${i}. ` + words.repeat(1 + (i % 6)),
    `2. Case ${i}. ` + words,
  ]).flat();
  await page.getByLabel("Text", { exact: true }).fill(lines.join("\n"));
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#showCompare").click();
  await board(page)
    .getByLabel("Go to an article")
    .selectOption({ label: "Article 60 Rule" });
  const head = board(page).locator(".boardHead");
  const asked = row(page, "Article 60 Rule");
  await expect
    .poll(async () => {
      const [a, b] = [await head.boundingBox(), await asked.boundingBox()];
      return Math.abs(b.y - a.y - a.height);
    })
    .toBeLessThan(2);
});

test("a version of Tracks goes to the table, and a file says what it lost", async ({
  page,
}) => {
  await open(page, { council });
  await page.locator("#showTracks").click();
  await page
    .locator("#stations button", { hasText: "First version" })
    .first()
    .click();
  await page.locator("#inTable").click();
  await expect(heads(page)).toHaveText([
    "main",
    "council",
    "First version",
    "Final text",
  ]);
  // Asked for again, it is shown and not added twice.
  await page.locator("#showTracks").click();
  await page.locator("#inTable").click();
  await expect(board(page).locator(".spoken")).toContainText(
    "in the table already",
  );
  await expect(heads(page)).toHaveCount(4);

  await press(page, "Add a column");
  await choose(
    page,
    board(page).getByRole("button", { name: "Add a file" }),
    orchard,
  );
  const notes = board(page).locator(".boardNotes");
  await expect(notes).toContainText("The original file is kept");
  await notes.getByRole("button", { name: "Close" }).click();
  await expect(notes).toBeHidden();
  // It can be read again beside the name of the column.
  await board(page).locator(".boardHead .headName").nth(3).click();
  await expect(board(page).locator(".boardPanel .hint").first()).toBeVisible();
});
