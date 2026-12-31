import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import {
  keys,
  choose,
  expectText,
  paste,
  read,
  select,
  useFrench,
  write,
} from "./window.js";

const styled = new URL("../fixtures/documents/fr-styled.docx", import.meta.url)
  .pathname;
const articles = [
  "Preamble",
  "Timetable",
  "Boats leave at noon.",
  "No boat leaves on Sunday.",
  "Night boats need a licence.",
  "Payment",
  "Payment is due within 30 days.",
  "Late payment bears interest.",
];
const surface = (page) => page.locator("#writing .text");
const blocks = (page) => page.locator("#writing .text > *:not(.notes, .gone)");
const saved = (page, committed = false) =>
  expect(page.locator("#saved")).toHaveText(
    committed ? "Saved, all committed" : "Saved, not committed",
  );
const ids = (page) =>
  blocks(page).evaluateAll((all) => all.map((node) => node.dataset.id));
async function create(page, text) {
  await page.goto("/");
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill("Ferry");
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
async function open(page, file = styled) {
  await page.goto("/");
  await choose(page, page.locator("#startDocument"), file);
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
async function commit(page, message) {
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill(message);
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
}
const style = (page, name) => page.locator("#style").selectOption(name);

test("a moved and edited article is one move with one edit inside it", async ({
  page,
}) => {
  await create(page, articles.join("\n"));
  for (const i of [1, 5]) {
    await select(page, i, 0);
    await style(page, "article");
  }
  await expect(page.locator("#outline button")).toHaveText([
    "Article 1 · Timetable",
    "Article 2 · Payment",
  ]);
  await commit(page, "Articles");

  await write(page, articles.join("\n").replace("30", "45"));
  await page.locator("#outline button").last().click();
  await page.locator("#upwards").click();
  await expect(page.locator("#outline button")).toHaveText([
    "Article 1 · Payment",
    "Article 2 · Timetable",
  ]);
  await expect(page.locator("#outline [aria-current=true]")).toHaveText(
    "Article 1 · Payment",
  );
  // It cannot go higher, so the focus is on the way back.
  await expect(page.locator("#upwards")).toBeDisabled();
  await expect(page.locator("#downwards")).toBeFocused();
  // The numbers on the page follow.
  await expect(blocks(page).nth(1)).toHaveAttribute("data-n", "Article 1");
  await commit(page, "Payment first");

  await page.locator("#showTracks").click();
  await expect(page.locator("#stationTitle")).toHaveText("Payment first");
  const rows = page.locator("#changed p");
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(0)).toContainText("Payment");
  await expect(rows.nth(0)).toContainText("Moved: 3 passages moved together");
  await expect(rows.nth(1)).toHaveClass("inside");
  await expect(rows.nth(1).locator("del")).toHaveText("30");
  await expect(rows.nth(1).locator("ins")).toHaveText("45");
});

test("a Word document keeps its structure and its marks", async ({ page }) => {
  await open(page);
  const text = surface(page);
  await expect(text.locator("h3[data-numbered]")).toHaveText([
    "Horaires",
    "Tarifs",
  ]);
  await expect(text.locator("strong").first()).toHaveText("7 heures");
  await expect(text.getByRole("link", { name: "le site" })).toHaveAttribute(
    "href",
    "https://example.org/iles",
  );
  await expect(text.locator(".item[data-level='2']")).toHaveText("pliants");
  await expect(text.locator("ol.item")).toHaveAttribute("data-n", "a)");
  await expect(text.locator("blockquote")).toHaveCount(2);
  await expect(text.locator("th")).toHaveText(["Passager", "Prix"]);
  await expect(text.locator(".note em")).toHaveText("hiver");
  await expect(text.locator(".ref")).toHaveAttribute("aria-label", "1");
  await saved(page, true);
  // An edit in one place leaves the rest as it was, after a new start too.
  await select(page, 3, 0, 3, 2);
  await page.keyboard.insertText("Un");
  await saved(page);
  const html = await text.innerHTML();
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(text.locator("h3").first()).toBeVisible();
  const again = await text.innerHTML();
  const plain = (html) =>
    html.replace(/ (class|style|contenteditable|draggable)="[^"]*"/g, "");
  expect(plain(again)).toBe(plain(html));
});

test("a block keeps its identity when it is split, joined, copied or moved", async ({
  page,
}) => {
  await create(page, "One\nTwo words\nThree");
  const [one, two, three] = await ids(page);
  // Split: the first part keeps it.
  await select(page, 1, 4);
  await page.keyboard.press("Enter");
  await expectText(page, "One\nTwo \nwords\nThree");
  let now = await ids(page);
  expect([now[0], now[1], now[3]]).toEqual([one, two, three]);
  expect(new Set(now).size).toBe(4);
  // Join: the first one keeps it.
  await page.keyboard.press("Backspace");
  await expectText(page, "One\nTwo words\nThree");
  expect(await ids(page)).toEqual([one, two, three]);
  // A new line above leaves the text its own, and so does removing that line.
  await select(page, 1, 0);
  await page.keyboard.press("Enter");
  now = await ids(page);
  expect([now[0], now[2], now[3]]).toEqual([one, two, three]);
  await page.keyboard.press("Backspace");
  expect(await ids(page)).toEqual([one, two, three]);
  // Move.
  await page.keyboard.press("Alt+ArrowDown");
  await expectText(page, "One\nThree\nTwo words");
  expect(await ids(page)).toEqual([one, three, two]);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await ids(page)).toEqual([one, two, three]);
  // A copy is a new block, even when the original was cut.
  await select(page, 0, 0, 1);
  await page.keyboard.press("ControlOrMeta+c");
  await select(page, 2, undefined);
  await page.keyboard.press("Enter");
  await page.keyboard.press("ControlOrMeta+v");
  await expectText(page, "One\nTwo words\nThree\nOne\nTwo words");
  now = await ids(page);
  expect(now.slice(0, 3)).toEqual([one, two, three]);
  expect(new Set(now).size).toBe(5);
  await saved(page);
});

test("each branch keeps its own undo", async ({ page }) => {
  await create(page, "Shared");
  await write(page, "Shared on main");
  await commit(page, "Main");
  await page.locator("#more").click();
  await page.locator("#newBranch").click();
  await page.getByLabel("Branch name").fill("other");
  await page.locator("#askOk").click();
  await expect(page.locator("#branchList [aria-current=true]")).toHaveText(
    "other",
  );
  await write(page, "Only here");
  await page.locator("#branchList button", { hasText: "main" }).click();
  await expectText(page, "Shared on main");
  await surface(page).press("ControlOrMeta+z");
  await expectText(page, "Shared");
  await page.locator("#branchList button", { hasText: "other" }).click();
  await expectText(page, "Only here");
  await surface(page).press("ControlOrMeta+z");
  // Undo never reaches the text of the other branch.
  for (let i = 0; i < 5; i++) await page.keyboard.press("ControlOrMeta+z");
  await expectText(page, "Shared on main");
});

test("what was typed since the last commit is marked without being asked", async ({
  page,
}) => {
  await create(page, "First\nSecond passage\nThird");
  const changed = page.locator("#writing .changed");
  await expect(changed).toHaveCount(0);
  await write(page, "First\nSecond long passage");
  await expect(changed).toHaveText(["Second long passage"]);
  // The words are shown only when the person wants them.
  await expect(page.locator("#writing :is(ins, del)")).toHaveCount(0);
  await page.locator("#tracked").click();
  await expect(page.locator("#writing ins")).toHaveText("long ");
  await expect(page.locator("#writing del")).toHaveText("Third");
  // Marks are not part of the text.
  expect(await read(page)).toBe("First\nSecond long passage");
  await write(page, "First\nSecond longer passage");
  await expect(page.locator("#writing ins")).toHaveText("longer ");
  await commit(page, "Edited");
  await expect(changed).toHaveCount(0);
  await expect(page.locator("#writing :is(ins, del)")).toHaveCount(0);
});

test("styles, marks, links and lists come from the toolbar and the keyboard", async ({
  page,
}) => {
  await create(page, "Rules\nBring a coat\nSee the site");
  const text = surface(page);
  await select(page, 0, 0);
  await page.keyboard.press("ControlOrMeta+Alt+1");
  await expect(text.locator("h2")).toHaveText("Rules");
  await expect(page.locator("#style")).toHaveValue("heading1");
  await select(page, 1, 0, 1, 5);
  await page.keyboard.press("ControlOrMeta+b");
  await expect(text.locator("strong")).toHaveText("Bring");
  await expect(page.locator("#strong")).toHaveAttribute("aria-pressed", "true");
  await style(page, "bullet");
  await page.keyboard.press(keys.lineEnd);
  await page.keyboard.press("Enter");
  await page.keyboard.type("and a hat");
  await page.keyboard.press("Tab");
  await expect(text.locator("ul[data-level='2']")).toHaveText("and a hat");
  await page.keyboard.press("Shift+Tab");
  await expect(text.locator("ul[data-level='1']")).toHaveCount(2);
  // An empty item ends the list.
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.type("After");
  await expect(text.locator("p", { hasText: "After" })).toBeVisible();
  // Outside a list and a table, Tab leaves the text.
  await page.keyboard.press("Tab");
  await expect(text).not.toBeFocused();

  await select(page, 4, 8, 4, 12);
  await page.keyboard.press("ControlOrMeta+k");
  const address = page.getByLabel("Address");
  await address.fill("javascript:alert(1)");
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).not.toBeEmpty();
  await address.fill("example.org");
  await page.locator("#askOk").click();
  const link = text.getByRole("link", { name: "site" });
  await expect(link).toHaveAttribute("href", "https://example.org");
  await expect(text).toBeFocused();
  await saved(page);
  await page.locator("#commit").click();
  const preview = page.locator("#askPreview");
  await expect(preview).toContainText("Text → Heading 1");
  await expect(preview).toContainText("Text → Bulleted list");
  await expect(preview).toContainText("Added: Bold · Bring");
  await expect(preview).toContainText("Added: Link (https://example.org)");
});

test("tables and footnotes are made, edited and removed", async ({ page }) => {
  await create(page, "Fares");
  const text = surface(page);
  await select(page, 0, undefined);
  const menu = async (name) => {
    const kind = name === "Insert a table" ? "insert" : "table";
    await page.locator(`#${kind}Tools`).click();
    await page.locator(`#${kind}Menu`).getByRole("button", { name }).click();
  };
  await menu("Insert a table");
  await expect(text.locator("tr")).toHaveCount(3);
  await page.keyboard.type("Adult");
  await page.keyboard.press("Tab");
  await page.keyboard.type("12");
  await expect(text.locator("th")).toHaveText(["Adult", "12"]);
  await menu("Add a column to the right");
  await menu("Add a row below");
  await expect(text.locator("tr")).toHaveCount(4);
  await expect(text.locator("tr").first().locator("th")).toHaveCount(3);
  // Pasted blocks stay in one cell.
  await paste(page, { "text/plain": "a\nb" });
  await expect(text.locator("tr")).toHaveCount(4);
  await expect(text.locator("th").nth(1).locator("p")).toHaveCount(2);
  await saved(page);
  await menu("Delete the row");
  await expect(text.locator("tr")).toHaveCount(3);

  // A footnote opens where it is written, and Enter goes back.
  await select(page, 0, undefined);
  await page.locator("#note").click();
  await page.keyboard.type("Children pay half.");
  await expect(text.locator(".note")).toHaveText("Children pay half.");
  await page.keyboard.press("Enter");
  await page.keyboard.type("!");
  await expect(blocks(page).first()).toHaveText("Fares!");
  await saved(page);
  // The text of a footnote goes with its sign, and comes back with it.
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await expect(text.locator(".note")).toHaveCount(0);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(text.locator(".note")).toHaveText("Children pay half.");
  await saved(page);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(text.locator(".note")).toHaveText("Children pay half.");
});

test("a page from the web or Word is pasted with its structure and nothing else", async ({
  page,
}) => {
  const requests = [];
  await create(page, "Start");
  page.on("request", (r) => requests.push(r.url()));
  await select(page, 0, undefined);
  await page.keyboard.press("Enter");
  await paste(page, {
    "text/html": `<h1 id="x" onclick="alert(1)">Title</h1>
      <p style="color:red">Some <b>bold</b> <a href="javascript:alert(1)">bad</a>
      <a href="https://example.org/a">good</a><img src="https://example.org/p.png"></p>
      <ul><li><p>one</p><ol><li>inner</li></ol></li></ul>
      <table><tr><td colspan="2"><p>a</p><p>b</p></td></tr><tr><td>c</td><td>d</td></tr></table>
      <script>alert(1)</script>`,
  });
  const text = surface(page);
  await expect(text.locator("h2")).toHaveText("Title");
  await expect(text.locator("strong")).toHaveText("bold");
  await expect(text.locator("a")).toHaveText("good");
  await expect(text.locator(".item")).toHaveText(["one", "inner"]);
  await expect(text.locator("ol.item")).toHaveAttribute("data-level", "2");
  await expect(text.locator("td")).toHaveCount(4);
  await expect(text.locator("[style*=color], [onclick], img")).toHaveCount(0);
  await expect(page.locator("#notice")).toContainText("Pictures");
  await saved(page);
  expect(requests).toEqual([]);
});

test("find goes through the text and leaves the caret there", async ({
  page,
}) => {
  await create(page, "Été doux\nun été\nhiver");
  await select(page, 0, 0);
  await page.keyboard.press("ControlOrMeta+f");
  await expect(page.locator("#findWords")).toBeFocused();
  await page.keyboard.type("ÉTÉ");
  await expect(page.locator("#findCount")).toHaveText("1 of 2");
  await page.keyboard.press("Enter");
  await expect(page.locator("#findCount")).toHaveText("2 of 2");
  await expect(page.locator(".hit.now")).toHaveText("été");
  await page.keyboard.press("Enter");
  await expect(page.locator("#findCount")).toHaveText("1 of 2");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.press("Escape");
  await expect(page.locator("#findBar")).toBeHidden();
  await expect(page.locator(".hit")).toHaveCount(0);
  await page.keyboard.type("printemps");
  await expectText(page, "Été doux\nun printemps\nhiver");
});

test("the tools speak French, work with arrows, and leave on a bare page", async ({
  page,
}) => {
  await open(page);
  await useFrench(page);
  const bar = page.getByRole("toolbar", { name: "Mise en forme" });
  await expect(bar).toBeVisible();
  await expect(page.locator("#outlineTitle")).toHaveText("Plan");
  await page.locator("#style").focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("combobox", { name: "Police" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("combobox", { name: "Taille" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("button", { name: "Gras" })).toBeFocused();
  for (let i = 0; i < 5; i++) await page.keyboard.press("ArrowLeft");
  await expect(bar.getByRole("button", { name: "Rechercher" })).toBeFocused();
  // The outline leads to its article.
  await page.locator("#outline button", { hasText: "Tarifs" }).click();
  await expect(surface(page)).toBeFocused();
  await expect(page.locator("#outline [aria-current=true]")).toHaveText(
    "Article 2 · Tarifs",
  );
  await page.locator("#toggle").click();
  await expect(bar).toBeHidden();
  await page.getByRole("button", { name: "Outils de mise en forme" }).click();
  await expect(bar).toBeVisible();
});

test("nothing moves for a person who asked for less motion", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await create(page, articles.join("\n"));
  await select(page, 0, 0);
  await page.keyboard.press("Alt+ArrowDown");
  await page.locator("#toggle").click();
  await page.locator("#more").click();
  // The clip of the guide waits, paused, until someone plays it.
  const running = () =>
    document.getAnimations().filter((one) => one.playState !== "paused").length;
  expect(await page.evaluate(running)).toBe(0);
});

test("size, colour, alignment and a new page are kept, listed and undone", async ({
  page,
}) => {
  await create(page, "One two\nThree four\nFive");
  await select(page, 0, 0, 0, 3);
  await page.locator("#size").selectOption("36");
  await page.locator("#inkTools").click();
  await page.getByRole("button", { name: "Text colour: Red" }).click();
  await expect(page.locator("#inkMenu")).not.toHaveAttribute("open", "");
  await page.locator("#inkTools").click();
  await page.getByRole("button", { name: "Highlight: Yellow" }).click();
  await select(page, 0, 4, 0, 7);
  await page.locator("#moreTools").click();
  await page.locator("#textTools").click();
  await page.locator("#super").click();
  await page.locator("#moreTools").click();
  await page.locator("#textTools").click();
  await page.locator("#sub").click();
  await select(page, 1, 0);
  await page.locator("#layoutTools").click();
  await page.locator("#center").click();
  await page.keyboard.press("ControlOrMeta+Enter");
  await saved(page);

  const looks = async () => {
    const [first, second] = [blocks(page).nth(0), blocks(page).nth(1)];
    await expect(first.locator("[data-size='36']")).toHaveText("One");
    await expect(first.locator("[data-highlight='yellow']")).toHaveText("One");
    await expect(first.locator("[data-color='#b3261e']")).toHaveCSS(
      "color",
      "rgb(179, 38, 30)",
    );
    // One takes the place of the other.
    await expect(first.locator("sub")).toHaveText("two");
    await expect(first.locator("sup")).toHaveCount(0);
    await expect(second).toHaveCSS("text-align", "center");
    await expect(second).toHaveAttribute("data-page", "");
  };
  await looks();
  await page.reload();
  await page.locator("#projectList button").click();
  await looks();

  // A split keeps the alignment, and the page starts once.
  await select(page, 1, 5);
  await page.keyboard.press("Enter");
  await expect(blocks(page).nth(2)).toHaveCSS("text-align", "center");
  await expect(page.locator("#writing [data-page]")).toHaveCount(1);
  await page.keyboard.press("Backspace");
  await select(page, 1, 0);
  await expect(page.locator("#newPage")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await page.keyboard.press("Backspace");
  await expect(page.locator("#writing [data-page]")).toHaveCount(0);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(page.locator("#writing [data-page]")).toHaveCount(1);

  await page.locator("#commit").click();
  const listed = page.locator("#askPreview");
  await expect(listed).toContainText("Centre");
  await expect(listed).toContainText("Start on a new page");
  await expect(listed).toContainText("Added: Size (18 pt) · One");
  await expect(listed).toContainText("Added: Text colour (Red) · One");
  await expect(listed).toContainText("Added: Highlight (Yellow) · One");
  await page.keyboard.press("Escape");

  await select(page, 0, 0, 0, 7);
  await page.locator("#moreTools").click();
  await page.locator("#textTools").click();
  await page.locator("#plain").click();
  await expect(blocks(page).nth(0).locator("*")).toHaveCount(0);
});

test("zoom changes the page on screen and never the document", async ({
  page,
}) => {
  await create(page, "One");
  const size = () =>
    blocks(page)
      .first()
      .evaluate((node) => parseFloat(getComputedStyle(node).fontSize));
  const before = await size();
  await page.locator("#zoomIn").click();
  await page.locator("#zoomIn").click();
  await expect(page.locator("#zoomReset")).toHaveText("125%");
  expect(await size()).toBeCloseTo(before * 1.25, 1);
  await saved(page, true);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(page.locator("#zoomReset")).toHaveText("125%");
  await page.locator("#zoomReset").click();
  expect(await size()).toBe(before);
  for (let i = 0; i < 5; i++) await page.locator("#zoomIn").click();
  await expect(page.locator("#zoomIn")).toBeDisabled();
  await expect(page.locator("#zoomReset")).toHaveText("200%");
});

test("the button for GitHub names its page in both languages", async ({
  page,
}) => {
  await page.goto("/");
  const link = page.getByRole("link", { name: "DocGit on GitHub" });
  await expect(link).toHaveAttribute(
    "href",
    "https://github.com/kilianvivien/DocGit",
  );
  await useFrench(page);
  await expect(
    page.getByRole("link", { name: "DocGit sur GitHub" }),
  ).toBeVisible();
});

test("a document has pages, a header and page numbers, and becomes a PDF", async ({
  page,
}, info) => {
  await create(
    page,
    "Boats leave at noon.\n\n" + "A long line of text. ".repeat(900),
  );
  await page.locator("#more").click();
  await page.locator("#pageSetupOpen").click();
  const dialog = page.locator("#pageSetup");
  await expect(dialog.locator("#setupPreview svg")).toHaveCount(2);
  await dialog.getByLabel("Header, left").fill("Ferry rules");
  await dialog.locator("#addNumber").click();
  await expect(dialog.getByLabel("Footer, centre")).toHaveValue(
    "{page} / {pages}",
  );
  // Margins that leave no room are refused before anything is saved.
  await dialog.getByLabel("Margins (cm), Left").fill("25");
  await expect(page.locator("#setupFeedback")).toContainText("no room");
  await expect(page.locator("#setupOk")).toBeDisabled();
  await dialog.getByLabel("Margins (cm), Left").fill("3,5");
  await expect(page.locator("#setupOk")).toBeEnabled();
  await page.locator("#setupOk").click();
  await expect(dialog).toBeHidden();
  await expect(page.locator("#saved")).toContainText("not committed");

  await page.locator("#asPages").click();
  const leaves = page.locator("#pages .leaf");
  await expect(leaves.nth(2)).toBeAttached();
  const count = await leaves.count();
  expect(count).toBeGreaterThan(2);
  await expect(leaves.first()).toContainText("Ferry rules");
  await expect(leaves.first()).toContainText(`1 / ${count}`);
  await expect(page.locator("#writing")).toBeHidden();
  await expect(page.locator("#format")).toBeHidden();
  // Each line is as long as the core measured it.
  const off = await leaves.first().evaluate((leaf) =>
    [...leaf.querySelectorAll("text")].map((text) => {
      const wanted = Number(text.getAttribute("textLength"));
      text.removeAttribute("textLength");
      return Math.abs(text.getComputedTextLength() - wanted);
    }),
  );
  expect(Math.max(...off)).toBeLessThan(1);
  await page.locator("#asPairs").click();
  const [a, b] = [
    await leaves.nth(0).boundingBox(),
    await leaves.nth(1).boundingBox(),
  ];
  expect(b.y).toBe(a.y);
  expect(b.x).toBeGreaterThan(a.x + a.width);

  // A passage leads back to its text.
  await leaves.first().getByText("Boats leave").dblclick();
  await expect(surface(page)).toBeVisible();
  await expect(page.locator(".pointed")).toHaveText("Boats leave at noon.");

  await page.locator("#commit").click();
  await expect(page.locator("#askPreview")).toHaveText(
    "Page setup · Margins, Header, Footer",
  );
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportPdf").click();
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(file.suggestedFilename()).toBe("Ferry.pdf");
  await file.saveAs(info.outputPath("ferry.pdf"));
  const bytes = readFileSync(info.outputPath("ferry.pdf")).toString("latin1");
  expect(bytes.startsWith("%PDF-1.7")).toBe(true);
  expect(bytes.match(/\/Type\/Page\//g)).toHaveLength(count);

  expect(bytes.match(/\/StructParents /g)).toHaveLength(count);
  // An old version has the pages it had.
  await page.locator("#showTracks").click();
  await page.locator("#stations button").first().click();
  await page.locator("#read").click();
  await page.locator("#asPages").click();
  await expect(leaves.first()).toContainText("Boats leave");
  await expect(leaves.first()).not.toContainText("Ferry rules");
});

test("a contract has clauses, contents, spacing, fonts and joined cells, also in Word", async ({
  page,
}, info) => {
  const lines = [
    "Supply contract",
    "Purpose",
    "The seller supplies boats.",
    "It includes:",
    "the hull;",
    "the sails.",
    "Payment",
    "Within 30 days.",
    "Last words",
  ];
  await create(page, lines.join("\n"));
  const kinds = {
    0: "heading1",
    1: "article",
    2: "clause",
    3: "clause",
    4: "letter",
    5: "letter",
    6: "article",
    7: "clause",
  };
  for (const [i, name] of Object.entries(kinds)) {
    await select(page, Number(i), 0);
    await style(page, name);
  }
  for (const i of [4, 5]) {
    await select(page, i, 0);
    await page.keyboard.press("Tab");
  }
  const labels = () =>
    blocks(page).evaluateAll((all) =>
      all.map((node) => node.dataset.n).filter(Boolean),
    );
  const wanted = ["Article 1", "1.1", "1.2", "a)", "b)", "Article 2", "2.1"];
  expect(await labels()).toEqual(wanted);

  // The contents follow the headings, and lead to them.
  await select(page, 0, 0);
  await page.locator("#insertTools").click();
  await page.locator("#contents").click();
  const contents = surface(page).locator("nav.contents a");
  await expect(contents).toHaveText([
    "Supply contract",
    /Article 1.*Purpose/,
    /Article 2.*Payment/,
  ]);

  // Space, indentation and fonts of a paragraph.
  await select(page, 9, 0, 9, 4);
  await page.locator("#font").selectOption("Arial");
  await page.locator("#layoutTools").click();
  await page.locator("#indent").click();
  await page.locator("#layoutTools").click();
  await page.getByLabel("Line spacing").selectOption("480");
  await page.getByLabel("Space below").selectOption("240");
  const last = blocks(page).nth(9);
  await expect(last).toHaveCSS("padding-left", /[1-9]/);
  await expect(last.locator("[data-font]")).toHaveText("Last");
  const { lineHeight, fontSize } = await last.evaluate((node) => {
    const { lineHeight, fontSize } = getComputedStyle(node);
    return {
      lineHeight: parseFloat(lineHeight),
      fontSize: parseFloat(fontSize),
    };
  });
  expect(lineHeight / fontSize).toBeCloseTo(2.4, 1);
  await page.keyboard.press("Escape");

  // A signature block, and a table with joined cells.
  await page.locator("#insertTools").click();
  await page.locator("#signatures").click();
  await expect(surface(page).locator("table[data-bare] td")).toHaveCount(8);
  await select(page, 0, 0);
  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  const table = surface(page).locator("table").first();
  await expect(table.locator("th")).toHaveCount(2);
  for (const [i, words] of ["Lot", "Price"].entries()) {
    await table.locator("th").nth(i).click();
    await page.keyboard.type(words);
  }
  await table.locator("th").first().click();
  await page.keyboard.down("Shift");
  await table.locator("th").last().click();
  await page.keyboard.up("Shift");
  await page.locator("#tableTools").click();
  await page.locator("#join").click();
  await expect(table.locator("th")).toHaveCount(1);
  await expect(table.locator("th")).toHaveAttribute("colspan", "2");
  await expect(table.locator("th")).toHaveText("LotPrice");
  await saved(page);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(table.locator("th")).toHaveAttribute("colspan", "2");
  expect((await labels()).slice(-7)).toEqual(wanted);

  // The core counts as the page does.
  await page.locator("#asPages").click();
  const leaf = page.locator("#pages .leaf").first();
  await expect(leaf).toContainText("1.2");
  const texts = await leaf.locator("text").allTextContents();
  for (const label of ["1.1", "1.2", "a)", "b)", "2.1"])
    expect(texts).toContain(label);
  await page.locator("#asText").click();

  // To Word and back, nothing is lost and nothing is reported.
  await commit(page, "Contract");
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  const copy = info.outputPath("contract.docx");
  await file.saveAs(copy);
  const before = await surface(page).innerHTML();
  await page.goto("/");
  await choose(page, page.locator("#startDocument"), copy);
  await expect(page.locator("#ask")).toBeVisible();
  await expect(page.locator("#ask")).not.toContainText("numbered lists");
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  const plain = (html) =>
    html.replace(/ (data-id|data-to|class|aria-label)="[^"]*"/g, "");
  expect(plain(await surface(page).innerHTML())).toBe(plain(before));
});

const logo = new URL("../fixtures/pictures/logo.png", import.meta.url).pathname;
const ferry = new URL("../fixtures/pictures/ferry.jpg", import.meta.url)
  .pathname;
test("pictures are put in, described, resized, compared and carried by Word", async ({
  page,
}, info) => {
  await create(page, "Before\nAfter");
  await select(page, 0, 0);
  await page.locator("#insertTools").click();
  await choose(page, page.locator("#image"), logo);
  const figures = surface(page).locator("figure");
  const drawn = (figure) =>
    expect
      .poll(() => figure.locator("img").evaluate((image) => image.naturalWidth))
      .toBeGreaterThan(0);
  await expect(figures).toHaveCount(1);
  await drawn(figures);
  await expect(blocks(page).nth(1)).toHaveJSProperty("tagName", "FIGURE");

  // The words for those who cannot see it, and an exact width.
  await figures.locator("img").dblclick();
  await expect(page.getByLabel("Width (cm)")).toHaveValue("6.35");
  await page.getByLabel("Description").fill("The emblem of the ferry");
  await page.getByLabel("Width (cm)").fill("wide");
  await page.locator("#askOk").click();
  await expect(page.locator("#askFeedback")).toContainText("centimetres");
  await page.getByLabel("Width (cm)").fill("3");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(figures.locator("img")).toHaveAttribute(
    "alt",
    "The emblem of the ferry",
  );
  const small = await figures.boundingBox();
  // The corner changes its size, and undo takes it back.
  const grip = await figures.locator("i").boundingBox();
  await page.mouse.move(grip.x + 5, grip.y + 5);
  await page.mouse.down();
  await page.mouse.move(grip.x + 105, grip.y + 30, { steps: 4 });
  await page.mouse.up();
  await expect
    .poll(async () => Math.round((await figures.boundingBox()).width))
    .toBe(Math.round(small.width + 100));
  await page.keyboard.press("ControlOrMeta+z");
  await expect
    .poll(async () => Math.round((await figures.boundingBox()).width))
    .toBe(Math.round(small.width));
  await page.locator("#layoutTools").click();
  await page.locator("#center").click();
  await expect(figures).toHaveAttribute("data-align", "center");
  await saved(page);
  await commit(page, "The emblem");

  // A pasted picture comes after the block with the caret, and one that is none says so.
  const give = (bytes, type) =>
    surface(page).evaluate(
      (text, [bytes, type]) => {
        const data = new DataTransfer();
        data.items.add(new File([new Uint8Array(bytes)], "a", { type }));
        text.dispatchEvent(
          new ClipboardEvent("paste", { clipboardData: data, bubbles: true }),
        );
      },
      [[...bytes], type],
    );
  await select(page, 2, 0);
  await give(Buffer.from("no picture"), "image/png");
  await expect(page.locator("#notice")).toContainText("cannot be read");
  await give(readFileSync(ferry), "image/jpeg");
  await expect(figures).toHaveCount(2);
  await drawn(figures.last());
  await saved(page);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(figures).toHaveCount(2);
  await drawn(figures.first());

  await page.locator("#commit").click();
  await expect(page.locator("#askPreview")).toContainText("Image");
  await page.getByLabel("What changed?").fill("The ferry");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();

  // On the page, in the PDF and in Word.
  await page.locator("#asPages").click();
  await expect(page.locator("#pages .leaf image")).toHaveCount(2);
  await expect(
    page.getByRole("img", { name: "The emblem of the ferry" }),
  ).toHaveAttribute("href", /^blob:/);
  await page.locator("#asText").click();
  const take = async (button, name) => {
    await page.locator("#more").click();
    await page.locator("#exportMenu > summary").click();
    await page.locator(button).click();
    const [file] = await Promise.all([
      page.waitForEvent("download"),
      page.locator("#askOk").click(),
    ]);
    await file.saveAs(info.outputPath(name));
    return info.outputPath(name);
  };
  const pdf = readFileSync(await take("#exportPdf", "a.pdf"));
  expect(pdf.includes(readFileSync(ferry))).toBe(true);
  const copy = await take("#exportWord", "a.docx");
  await page.goto("/");
  await choose(page, page.locator("#startDocument"), copy);
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(figures).toHaveCount(2);
  await drawn(figures.last());
  await expect(figures.first()).toHaveAttribute("data-align", "center");
});

test("cells, headers and footers hold pictures", async ({ page }, info) => {
  await create(page, "Before\nAfter");
  await select(page, 0, 0);
  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  await page.keyboard.type("Emblem");
  await page.locator("#insertTools").click();
  await choose(page, page.locator("#image"), logo);
  const cells = surface(page).locator("td, th");
  const figures = cells.first().locator("figure");
  await expect(figures).toHaveCount(1);
  await expect(surface(page).locator("> figure")).toHaveCount(0);
  await expect
    .poll(() => figures.locator("img").evaluate((image) => image.naturalWidth))
    .toBeGreaterThan(0);
  // It fits its cell, and the words stay below it and can still be written.
  const [cell, picture] = [
    await cells.first().boundingBox(),
    await figures.boundingBox(),
  ];
  expect(picture.width).toBeLessThan(cell.width);
  await page.keyboard.press(keys.lineEnd);
  await page.keyboard.type(" of the ferry");
  await expect(cells.first().locator("p")).toHaveText("Emblem of the ferry");
  await expect(figures).toHaveCount(1);

  // A second one, then each has its own options.
  await page.locator("#insertTools").click();
  await choose(page, page.locator("#image"), ferry);
  await expect(figures).toHaveCount(2);
  await figures.last().locator("img").dblclick();
  await page.getByLabel("Description").fill("A ferry at sea");
  await page.getByLabel("Width (cm)").fill("2");
  await page.locator("#askOk").click();
  await expect(figures.last().locator("img")).toHaveAttribute(
    "alt",
    "A ferry at sea",
  );
  await figures.first().hover();
  await figures.first().locator("button").click();
  await page.locator("#askExtra").click();
  await expect(figures).toHaveCount(1);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(figures).toHaveCount(2);
  await page.keyboard.press("ControlOrMeta+y");
  await expect(figures).toHaveCount(1);
  await saved(page);
  await commit(page, "A table");

  // Without a mouse, the menu of the text leads to them.
  await cells.first().locator("p").click();
  await cells.first().locator("p").click({ button: "right" });
  await page.getByText("Image options · A ferry at sea…").click();
  await page.getByLabel("Width (cm)").fill("3");
  await page.locator("#askOk").click();
  await saved(page);
  await page.locator("#commit").click();
  await expect(page.locator("#askPreview")).toContainText("Images: 1 → 1");
  await page.locator("#askCancel").click();

  // A logo at the head of the pages.
  await page.locator("#more").click();
  await page.locator("#pageSetupOpen").click();
  const dialog = page.locator("#pageSetup");
  await dialog.getByLabel("Header, centre").fill("Ferry rules");
  await choose(
    page,
    dialog.getByRole("button", { name: "Add an image, Header (left)" }),
    logo,
  );
  const width = dialog.getByLabel("Width of the image (cm), Header (left)");
  await expect(width).toHaveValue("3");
  await width.fill("2");
  await expect(dialog.locator("#setupPreview svg image")).toHaveCount(2);
  await dialog.screenshot({ path: info.outputPath("setup.png") });
  await page.locator("#setupOk").click();
  await expect(dialog).toBeHidden();
  await commit(page, "A logo");
  await page.locator("#more").click();
  await page.locator("#pageSetupOpen").click();
  await expect(width).toHaveValue("2");
  await dialog
    .getByRole("button", { name: "Remove the image, Header (left)" })
    .click();
  await expect(dialog.locator("#setupPreview svg image")).toHaveCount(1);
  await page.locator("#setupCancel").click();
  await page.screenshot({ path: info.outputPath("cell.png") });

  await page.reload();
  await page.locator("#projectList button").click();
  await expect(figures).toHaveCount(1);
  await page.locator("#asPages").click();
  await expect(page.locator("#pages .leaf image")).toHaveCount(2);
  await expect(
    page.getByRole("img", { name: "A ferry at sea" }),
  ).toHaveAttribute("href", /^blob:/);
  await page.locator("#asText").click();
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  const copy = info.outputPath("a.docx");
  await file.saveAs(copy);
  await page.goto("/");
  await choose(page, page.locator("#startDocument"), copy);
  await expect(page.locator("#ask")).not.toContainText("not read");
  await page.getByLabel("Your name").fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(figures).toHaveCount(1);
  await page.locator("#asPages").click();
  await expect(page.locator("#pages .leaf image")).toHaveCount(2);
});

const shown = (page) =>
  page
    .locator("#format")
    .evaluate((bar) =>
      [...bar.children].filter((tool) => !tool.hidden).map((tool) => tool.id),
    );

test("the tools stay on one line, and the others are behind the last button", async ({
  page,
}) => {
  await create(page, "One two\nThree");
  await select(page, 0, 0, 0, 3);
  await expect.poll(() => shown(page)).toContain("font");
  // The tools of a table come with the table.
  expect(await shown(page)).not.toContain("tableMenu");
  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  await expect.poll(() => shown(page)).toContain("tableMenu");
  await select(page, 0, 0, 0, 3);
  await expect.poll(() => shown(page)).not.toContain("tableMenu");

  let fewer = (await shown(page)).length;
  for (const width of [1280, 1000, 390]) {
    await page.setViewportSize({ width, height: 800 });
    if (width === 390) {
      // The bar leaves a small screen until it is asked for.
      await expect(page.locator("#format")).toBeHidden();
      await page.locator("#formatOpen").click();
    }
    await expect
      .poll(() =>
        page.locator("#format").evaluate((bar) => {
          const room = bar.parentElement.clientWidth;
          return bar.offsetHeight < 45 && bar.scrollWidth <= room;
        }),
      )
      .toBe(true);
    await expect
      .poll(async () => (await shown(page)).length)
      .toBeLessThanOrEqual(fewer);
    fewer = (await shown(page)).length;
  }
  // The pane takes room from them too.
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.locator("#openPoints").click();
  await expect(page.locator("#points")).toBeVisible();
  await expect
    .poll(async () => {
      const bar = await page.locator("#format").boundingBox();
      const pane = await page.locator("#points").boundingBox();
      const side = await page.locator("#sidebar").boundingBox();
      return bar.x >= side.x + side.width && bar.x + bar.width <= pane.x;
    })
    .toBe(true);
  await expect(page.locator("#points")).toContainText("One version so far");
  await page.locator("#openPoints").click();
  await page.setViewportSize({ width: 390, height: 800 });
  await expect
    .poll(async () => (await shown(page)).length)
    .toBeLessThanOrEqual(fewer);
  // Everything is still there, and the keyboard reaches it.
  await page.locator("#moreTools").focus();
  await page.keyboard.press("Enter");
  const panel = page.locator("#overflow > div");
  await expect(panel.locator("#strike")).toBeVisible();
  await panel.locator("#font").focus();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowRight");
  await expect(panel.locator("#strike")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(blocks(page).first().locator("s")).toHaveText("One");
  await page.locator("#moreTools").focus();
  if (!(await panel.isVisible())) await page.keyboard.press("Enter");
  await panel.locator("#textTools").click();
  await expect(panel.locator("#code")).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("Escape");
  await expect(panel.locator("#code")).toBeHidden();
  await expect(panel).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(page.locator("#moreTools")).toBeFocused();
});

test("the right button in the text offers what fits the place", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await create(page, "One two\nThree");
  const menu = page.locator("#context");
  const item = (name) => menu.getByRole("menuitem", { name, exact: true });
  const line = (i) => surface(page).locator("p").nth(i);
  const right = (i, x = 12) =>
    line(i).click({ button: "right", position: { x, y: 10 } });

  // Inside what is selected, the selection stays. Elsewhere the caret goes there.
  await select(page, 0, 0, 0, 3);
  await page.locator("#strong").click();
  await right(0);
  await item("Copy").click();
  await select(page, 1, undefined);
  await right(1, 500);
  await expect(item("Copy")).toBeDisabled();
  await item("Paste").click();
  await expectText(page, "One two\nThreeOne");
  await expect(line(1).locator("strong")).toHaveText("One");
  await select(page, 0, 0, 0, 4);
  await right(0);
  await item("Cut").click();
  await expectText(page, "two\nThreeOne");
  await expect(item("Add a row below")).toHaveCount(0);

  // By keyboard, it comes at the caret, and Escape gives the text back.
  await select(page, 0, 0);
  await page.keyboard.press("Shift+F10");
  if (!(await menu.count()))
    await surface(page).evaluate((text) =>
      text.dispatchEvent(
        new MouseEvent("contextmenu", { bubbles: true, cancelable: true }),
      ),
    );
  await expect(item("Paste")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await page.keyboard.type("At ");
  await expectText(page, "At two\nThreeOne");

  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  const table = surface(page).locator("table");
  await table.locator("td").first().click({ button: "right" });
  await item("Add a row below").click();
  await expect(table.locator("tr")).toHaveCount(4);
  await table.locator("td").first().click({ button: "right" });
  await item("Delete the table").click();
  await expect(table).toHaveCount(0);

  await select(page, 0, 3, 0, 6);
  await right(0, 30);
  await item("Suggest new wording…").click();
  await expect(page.locator('[data-key="words"]')).toBeFocused();
  await expect(page.locator('[data-key="words"]')).toHaveValue("two");
});

test("the name in the settings signs what comes next", async ({ page }) => {
  await create(page, "One");
  await page.locator("#quickSettings").click();
  await expect(page.locator("#myName")).toHaveValue("Chair");
  await page.locator("#myName").fill("Secretary");
  await page.keyboard.press("Tab");
  await expect(page.locator("#keys")).toContainText("Footnote");
  await page.keyboard.press("Escape");
  await write(page, "One two");
  await saved(page);
  await page.locator("#commit").click();
  await expect(page.getByLabel("Your name")).toHaveValue("Secretary");
});

test("column widths survive reopening and printing includes the working text", async ({
  page,
}) => {
  await create(page, "Fares");
  await select(page, 0, undefined);
  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  await page.keyboard.type("Adult");
  await page.locator("#tableTools").click();
  await page.locator("#wider").click();
  const widths = () =>
    surface(page)
      .locator("th")
      .evaluateAll((cells) =>
        cells.map((c) => c.getBoundingClientRect().width),
      );
  const [first, second] = await widths();
  expect(first).toBeGreaterThan(second);
  await saved(page);
  await page.reload();
  await page.locator("#projectList button").first().click();
  await expect(surface(page).locator("th")).toHaveCount(2);
  expect(await widths()).toEqual([first, second]);
  await page.evaluate(() => {
    window.print = () => {
      window.paper = getComputedStyle(
        document.querySelector("#printPages"),
      ).page;
      window.printed = document.querySelector("#printPages")?.textContent;
    };
  });
  await page.locator("#more").click();
  await page.locator("#print").click();
  await page.locator("#askOk").click();
  await expect
    .poll(() => page.evaluate(() => window.printed))
    .toContain("Adult");
  expect(await page.evaluate(() => window.paper)).toBe("a4Tall");
  await expect(page.locator("#printPages")).toHaveCount(0);
});

test("export names and update preferences persist on this device", async ({
  page,
}) => {
  await create(page, "Fares");
  await page.locator("#quickSettings").click();
  await page.locator("#tab-documents").click();
  await page.getByLabel("Word", { exact: true }).check();
  await page.locator("#tab-updates").click();
  await page.locator("#updates").uncheck();
  await page.keyboard.press("Escape");
  let checks = 0;
  await page.route("**/version.txt", (route) => {
    checks++;
    return route.fulfill({ body: "b".repeat(64) });
  });
  await page.reload();
  await page.locator("#projectList button").first().click();
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportWord").click();
  const [copy] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(copy.suggestedFilename()).toMatch(/^Ferry [0-9a-f]{12}\.docx$/);
  expect(checks).toBe(0);
});

test("margin reflow can be compared without a text decision", async ({
  page,
}) => {
  await create(page, "Boats leave at noon. ".repeat(600));
  await page.locator("#more").click();
  await page.locator("#pageSetupOpen").click();
  await page.getByLabel("Margins (cm), Left").fill("5");
  await page.locator("#setupOk").click();
  await page.locator("#commit").click();
  await expect(page.locator("#askPreview")).toHaveText("Page setup · Margins");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#showTracks").click();
  await page.locator("#stations button").nth(1).click();
  await expect(page.locator("#changed")).toHaveText("Page setup · Margins");
  await page.locator("#comparePages").click();
  const dialog = page.locator("#pageComparison");
  await expect(dialog).toContainText("Layout only");
  await expect(dialog.locator(".proof svg")).toHaveCount(2);
  await expect(dialog.locator(".proof g rect").first()).toBeVisible();
  await expect(dialog.locator(".thumbnails svg").first()).toBeVisible();
  await dialog.getByRole("button", { name: "Page 2", exact: true }).click();
  await expect(dialog.locator("output")).toContainText("Page 2");
  await dialog.getByRole("button", { name: "Overlay" }).click();
  await dialog.getByRole("slider").press("ArrowRight");
  await expect(dialog.locator(".proof > div").last()).toHaveCSS(
    "opacity",
    "0.51",
  );
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
});

test("French page comparison distinguishes a wording edit", async ({
  page,
}) => {
  await create(page, "Départ à midi.");
  await write(page, "Départ à quinze heures.");
  await useFrench(page);
  await page.locator("#showTracks").click();
  await page.locator("#stations button").last().click();
  await page.getByRole("button", { name: "Comparer les pages" }).click();
  const dialog = page.locator("#pageComparison");
  await expect(dialog).toContainText("différences visuelles");
  await expect(dialog.locator(".proof svg").first()).toContainText("midi");
  await expect(dialog.locator(".proof svg").last()).toContainText("quinze");
  await dialog.getByRole("button", { name: "Fermer" }).click();
});

test("Chromium prints the selected landscape paper with the preview page count", async ({
  page,
  browserName,
}) => {
  test.skip(browserName !== "chromium");
  await create(page, "Arrivée prévue à midi. ".repeat(600));
  await page.locator("#more").click();
  await page.locator("#pageSetupOpen").click();
  await page.locator("#paper").selectOption("letter");
  await page.locator("#landscape").click();
  await page.locator("#setupOk").click();
  await page.evaluate(() => {
    window.print = () => {
      window.proof = document.querySelector("#printPages").cloneNode(true);
    };
  });
  await page.locator("#more").click();
  await page.locator("#print").click();
  await page.locator("#askOk").click();
  await page.waitForFunction(() => !!window.proof);
  const count = await page.evaluate(() => {
    document.body.append(window.proof);
    return window.proof.children.length;
  });
  expect(count).toBeGreaterThan(1);
  const bytes = (await page.pdf({ preferCSSPageSize: true })).toString(
    "latin1",
  );
  expect(bytes).toMatch(/\/MediaBox\s*\[0 0 792 612\]/);
  expect(bytes.match(/\/Type\s*\/Page\b/g)).toHaveLength(count);
});

test("a cell holds paragraphs and lists", async ({ page }) => {
  await create(page, "Fares");
  await select(page, 0, undefined);
  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  const cell = surface(page).locator("th").first();
  const lines = cell.locator("p");
  await page.keyboard.type("Fares");
  await page.keyboard.press("Enter");
  await expect(page.locator("#style")).toBeEnabled();
  await style(page, "number");
  await page.keyboard.type("Adult");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Child");
  await expect(lines).toHaveText(["Fares", "Adult", "Child"]);
  await expect(lines.nth(1)).toHaveAttribute("data-n", "1.");
  await expect(lines.nth(2)).toHaveAttribute("data-n", "2.");
  // A line break stays in its paragraph, and an empty line ends the list.
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("under 12");
  await expect(lines).toHaveCount(3);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await expect(lines).toHaveCount(4);
  await expect(lines.last()).not.toHaveAttribute("data-item");
  await page.keyboard.type("Taxes in");
  // Going back over the start of a line joins it, and never leaves the cell.
  await page.keyboard.press(keys.lineStart);
  await page.keyboard.press("Backspace");
  await expect(lines).toHaveCount(3);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(lines).toHaveCount(4);
  await select(page, 1, 0);
  await page.keyboard.press("Backspace");
  await expect(lines).toHaveCount(4);
  await expect(blocks(page)).toHaveCount(3);

  // The level, and the place of one line alone.
  await select(page, 1, 7);
  await page.locator("#layoutTools").click();
  await page.locator("#indent").click();
  await expect(lines.nth(1)).toHaveAttribute("data-item", "number2");
  await page.locator("#layoutTools").click();
  await page.locator("#right").click();
  await expect(lines.nth(1)).toHaveAttribute("data-align", "end");
  await expect(lines.nth(0)).not.toHaveAttribute("data-align");
  await page.locator("#layoutTools").click();
  await page.locator("#outdent").click();
  await saved(page);
  await commit(page, "A list");
  await select(page, 1, 0);
  await style(page, "bullet");
  await page.locator("#commit").click();
  await expect(page.locator("#askPreview")).toContainText(
    "Text → Bulleted list",
  );
  await page.locator("#askCancel").click();
  await saved(page);
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(lines).toHaveCount(4);
  await expect(lines.nth(0)).toHaveAttribute("data-item", "bullet1");
  await expect(lines.nth(1)).toHaveAttribute("data-align", "end");
  await expect(lines.nth(2).locator("br")).toHaveCount(1);
});

test("a cell has a colour, lines and a place for its words", async ({
  page,
}) => {
  await create(page, "Fares");
  await select(page, 0, undefined);
  await page.locator("#insertTools").click();
  await page.locator("#newTable").click();
  await page.keyboard.type("Adult");
  const cells = surface(page).locator("th, td");
  const [first, second] = [cells.nth(0), cells.nth(1)];
  const line = (cell, side) =>
    cell.evaluate((c, s) => getComputedStyle(c)[`border${s}Style`], side);
  await page.locator("#tableTools").click();
  await page.getByRole("button", { name: "Cell colour: Blue" }).click();
  await expect(first).toHaveAttribute("data-fill", "#255da0");
  await expect(first).toHaveCSS("color", "rgb(255, 255, 255)");
  await expect(first).toHaveCSS("background-color", "rgb(37, 93, 160)");
  // The sides stay in reach, and a line between two cells belongs to both.
  await page.locator("#tableTools").click();
  await page.getByRole("button", { name: "Line on the right" }).click();
  await expect(page.locator("#tableMenu")).toHaveAttribute("open", "");
  await expect(page.locator("#lineRight")).toHaveAttribute(
    "aria-pressed",
    "false",
  );
  await expect(first).toHaveAttribute("data-edges", "tbl");
  await expect(second).toHaveAttribute("data-edges", "trb");
  expect(await line(first, "Right")).toBe("dashed");
  expect(await line(first, "Bottom")).toBe("solid");
  await page.locator("#lineRight").click();
  await expect(first).not.toHaveAttribute("data-edges");
  await expect(second).not.toHaveAttribute("data-edges");
  await page.locator("#lineNone").click();
  await page.locator("#lineBottom").click();
  await expect(first).toHaveAttribute("data-edges", "b");
  await page.getByRole("button", { name: "In the middle" }).click();
  await expect(first).toHaveCSS("vertical-align", "middle");
  await page.keyboard.press("Escape");
  await saved(page);
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill("Colours");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  // The whole table at once, and back.
  await cells.first().click();
  await page.locator("#tableTools").click();
  await page.locator("#tableLines").click();
  await expect(first).not.toHaveAttribute("data-edges");
  await page.locator("#tableTools").click();
  await page.getByRole("button", { name: "Cell colour: None" }).click();
  await page.locator("#commit").click();
  await expect(page.locator("#askPreview")).toContainText("Cell colour: None");
  await page.locator("#askCancel").click();
  await page.keyboard.press("ControlOrMeta+z");
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(first).toHaveAttribute("data-stand", "middle");

  await useFrench(page);
  await cells.first().click();
  await page.locator("#tableTools").click();
  await expect(page.locator("#fillsTitle")).toHaveText("Couleur de la cellule");
  await expect(
    page.getByRole("button", { name: "Trait à gauche" }),
  ).toBeVisible();
});

test("capitals and small capitals keep the letters that were typed", async ({
  page,
}) => {
  await create(page, "The Council");
  const text = surface(page);
  const press = async (id) => {
    await page.locator("#moreTools").click();
    await page.locator("#textTools").click();
    await page.locator("#" + id).click();
  };
  await select(page, 0, 4, 0, 11);
  await press("caps");
  await expect(text.locator("[data-caps]")).toHaveCSS(
    "text-transform",
    "uppercase",
  );
  await expectText(page, "The Council");
  // One takes the place of the other.
  await press("smallcaps");
  await expect(text.locator("[data-caps]")).toHaveCount(0);
  await expect(text.locator("[data-smallcaps]")).toHaveText("Council");
  await saved(page);
  await commit(page, "Capitals");
  await page.locator("#showTracks").click();
  await expect(page.locator("#changed")).toContainText(
    "Added: Small capitals · Council",
  );
  await page.locator("#write").click();
  await page.reload();
  await page.locator("#projectList button").click();
  await expect(text.locator("[data-smallcaps]")).toHaveText("Council");
});
