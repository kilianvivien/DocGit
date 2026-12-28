import { readFileSync } from "node:fs";
import { test, expect } from "@playwright/test";
import { expectText, keys, useFrench } from "./window.js";

const text =
  "Payment\nPay within 30 days. PAY the pay office.\nThe payee is paid.";
async function create(page, body = text) {
  await page.goto("/");
  await page.locator("#startNew").click();
  await page.locator("#ask textarea").fill(body);
  await page.locator("#ask input").first().fill("Ferry");
  await page.locator("#ask input").nth(1).fill("Chair");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expectText(page, body);
}
const count = (page) => page.locator("#findCount");

test("words are found and replaced as asked, in one step to undo", async ({
  page,
}) => {
  await create(page);
  await page.locator("#writing .text").click();
  await page.keyboard.press(keys.textStart);
  await page.keyboard.press("ControlOrMeta+f");
  await page.locator("#findWords").fill("pay");
  await expect(count(page)).toHaveText("1 of 5");
  await page.getByRole("button", { name: "Whole words" }).click();
  await expect(count(page)).toHaveText("1 of 3");
  await page.getByRole("button", { name: "Capital letters" }).click();
  await expect(count(page)).toHaveText("1 of 1");
  await page.getByRole("button", { name: "Capital letters" }).click();
  await page.locator("#findReplace").click();
  await page.locator("#replaceWords").fill("$& pay");
  await page.locator("#replaceWords").dispatchEvent("keydown", {
    key: "Enter",
    isComposing: true,
  });
  await expectText(page, text);
  await page.locator("#replaceOne").click();
  await expectText(
    page,
    text.replace("Pay within", () => "$& pay within"),
  );
  await expect(count(page)).toHaveText("2 of 3");
  await page.locator("#replaceAll").click();
  await expect(count(page)).toHaveText("3 replaced");
  await page.keyboard.press("Escape");
  await expect(page.locator("#findBar")).toBeHidden();
  await page.locator("#writing .text").press("ControlOrMeta+z");
  await expectText(
    page,
    text.replace("Pay within", () => "$& pay within"),
  );
  await page.locator("#writing .text").press("ControlOrMeta+z");
  await expectText(page, text);
  // Accents and symbols are looked for as they are.
  await page.keyboard.press("ControlOrMeta+f");
  await page.locator("#findWords").fill("(");
  await expect(count(page)).toHaveText("None");
  await expect(page.locator("#replaceAll")).toBeDisabled();
});

test("every command is found by name, in both languages", async ({ page }) => {
  await create(page);
  await page.keyboard.press("Control+Shift+P");
  const list = page.locator("#commandList [role=option]");
  await page.keyboard.type("page set");
  await expect(list).toHaveText(["Page setup…"]);
  await page
    .locator("#commandWords")
    .dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(page.locator("#commands")).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(page.locator("#commands")).toBeHidden();
  await expect(page.locator("dialog[open]")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await useFrench(page);
  await page.keyboard.press("F1");
  // Without its accent.
  await page.keyboard.type("reglages");
  await expect(list.first()).toHaveText(/Réglages/);
  await page.locator("#commandWords").fill("zzz");
  await expect(list).toHaveCount(0);
  await expect(page.locator("#commandNone")).not.toBeEmpty();
  await page.keyboard.press("Escape");
  await expect(page.locator("#commands")).toBeHidden();
});

test("focus mode leaves only the page, and the words are counted", async ({
  page,
}) => {
  await create(page);
  await expect(page.locator("#wordCount")).toHaveText("13 words");
  await page.locator("#more").click();
  await page.locator("#focusMode").click();
  for (const id of ["#sidebar", "#toggle", "#commit", "#zoom"])
    await expect(page.locator(id)).toBeHidden();
  // The page is in the middle of the window.
  const paper = await page.locator("#project .paper").boundingBox();
  const { width } = page.viewportSize();
  expect(Math.abs(paper.x + paper.width / 2 - width / 2)).toBeLessThan(9);
  // The tools are there, and leave while somebody types.
  const tools = page.locator("#format");
  await expect(tools).toHaveCSS("opacity", "1");
  await page.keyboard.press(keys.textEnd);
  await page.keyboard.insertText(" Now");
  await expect(page.locator("#writing .text")).toContainText("paid. Now");
  await expect(tools).toHaveCSS("opacity", "0");
  await page.mouse.move(300, 300);
  await page.mouse.move(340, 340);
  await expect(tools).toHaveCSS("opacity", "1");
  await expect(page.locator("#focusCount")).toHaveText("14 words");
  // A comment has its pane here too, and Escape closes that first.
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+Alt+m");
  await expect(page.locator('[data-key="new"]')).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#points")).toBeHidden();
  await expect(page.locator("#sidebar")).toBeHidden();
  await page.keyboard.press("Escape");
  await expect(page.locator("#sidebar")).toBeVisible();
  await expect(page.locator("#wordCount")).toContainText("14 words");
});

test("shortcuts change the view, the style and the panes", async ({ page }) => {
  await create(page);
  const mac = process.platform === "darwin";
  const view = (n) => page.keyboard.press(`${mac ? "Control" : "Alt"}+${n}`);
  await view(2);
  await expect(page.locator("#tracks")).toBeVisible();
  await view(1);
  await expect(page.locator("#writing")).toBeVisible();
  await view(5);
  await expect(page.locator('.tab[data-view="comments"]')).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await view(5);
  await expect(page.locator("#points")).toBeHidden();
  await view(0);
  await expect(page.locator("#sidebar")).toBeHidden();
  await view(0);
  await page.locator("#writing .text p").first().click();
  await page.keyboard.press("ControlOrMeta+Shift+Digit8");
  await expect(page.locator("#style")).toHaveValue("bullet");
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+Shift+x");
  await expect(page.locator("#writing .text s").first()).toBeVisible();
  await page.keyboard.press("ControlOrMeta+Shift+f");
  await expect(page.locator("#window")).toHaveClass(/focus/);
  await page.keyboard.press("ControlOrMeta+Shift+f");
  await expect(page.locator("#window")).not.toHaveClass(/focus/);
  await page.keyboard.press("ControlOrMeta+Shift+Enter");
  await expect(page.locator("#ask")).toBeVisible();
  // A sheet is answered first.
  await page.keyboard.press("ControlOrMeta+/");
  await expect(page.locator("#handbook")).toBeHidden();
  await page.keyboard.press("Escape");
  await page.keyboard.press("ControlOrMeta+/");
  await expect(page.locator("#guidePart-keys")).toBeVisible();
  await expect(page.locator("#guidePart-keys")).toContainText("Focus mode");
});

test("one empty version is only invited to compare", async ({ page }) => {
  await page.goto("/");
  await page.locator("#startNew").click();
  await page.getByLabel("Title").fill("Empty");
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  await page.locator("#showCompare").click();
  const invite = page.locator(".boardInvite");
  await expect(invite).toBeVisible();
  await expect(page.locator(".boardNone")).toHaveCount(0);
  const [box, add] = [
    await invite.boundingBox(),
    await invite.getByRole("button").boundingBox(),
  ];
  expect(add.x).toBeGreaterThan(box.x + 8);
  expect(add.x + add.width).toBeLessThan(box.x + box.width - 8);
});

test("a text copy says what it leaves out", async ({ page }) => {
  await create(page);
  await page.locator("#writing .text p").first().click();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+b");
  await page.locator("#commit").click();
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportText").click();
  await page
    .locator("#ask select")
    .first()
    .selectOption({ label: "Plain text (.txt)" });
  await expect(page.locator("#ask")).toContainText(
    /not keep|leaves out|without/i,
  );
  await expect(page.locator("#preflight")).toContainText(/TXT · [a-f0-9]{10}/);
  await expect(page.locator("#askOk")).toHaveText("Export with omissions");
  await page.locator("#preflight input").check();
  await page.locator("#askFields select").selectOption("md");
  await expect(page.locator("#preflight input")).not.toBeChecked();
  await page.locator("#askFields select").selectOption("txt");
  await expect(page.locator("#preflight input")).toBeChecked();
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#askOk").click(),
  ]);
  expect(file.suggestedFilename()).toMatch(/[0-9a-f]{12}\.txt$/);
  expect(readFileSync(await file.path(), "utf8")).toContain(
    "Pay within 30 days.",
  );
});

test("changes are listed by kind, and a branch starts from the chosen ones", async ({
  page,
}) => {
  await create(page);
  const lines = page.locator("#writing .text > *");
  await lines.nth(1).click();
  await page.keyboard.press(keys.lineEnd);
  await page.keyboard.type(" At once.");
  await lines.nth(2).click();
  await page.keyboard.press(keys.lineEnd);
  await page.keyboard.type(" In full.");
  await lines.nth(0).dblclick();
  await page.keyboard.press("ControlOrMeta+b");
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill("Edits");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();

  await page.locator("#showTracks").click();
  const listed = page.locator("#changed p");
  await expect(listed).toHaveCount(3);
  const wording = page.getByRole("button", { name: "Wording · 2" });
  await wording.click();
  await expect(listed).toHaveCount(1);
  await expect(wording).toBeFocused();
  await page.getByRole("button", { name: "Show all (2 hidden)" }).click();
  await expect(listed).toHaveCount(3);
  // What is hidden on the list is still offered when a branch is made.
  await wording.click();
  await page.locator("#fromReview").click();
  const boxes = page.locator("#ask input[type=checkbox]");
  await expect(boxes).toHaveCount(3);
  await boxes.nth(2).uncheck();
  await page.getByLabel("Branch name").fill("Chosen");
  await page.getByLabel("What changed?").fill("Only some");
  await page.locator("#askOk").click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#write").click();
  await expectText(
    page,
    "Payment\nPay within 30 days. PAY the pay office. At once.\nThe payee is paid.",
  );
  await expect(page.locator("#writing strong")).toHaveText("Payment");
});

test("the list in Tracks is narrowed to a person, to comments and to spaces", async ({
  page,
}) => {
  await create(page, text + "\nThe last line.");
  const lines = page.locator("#writing .text > *");
  const type = async (at, words) => {
    await lines.nth(at).click();
    await page.keyboard.press(keys.lineEnd);
    await page.keyboard.type(words);
  };
  const commit = async (who) => {
    await page.locator("#commit").click();
    await page.getByLabel("Your name").fill(who);
    await page.locator("#askOk").click();
    await expect(page.locator("#ask")).toBeHidden();
  };
  await type(1, " At once.");
  await commit("Ana");
  await type(2, " In full.");
  // Two spaces where there was one.
  await lines.nth(3).click();
  await page.keyboard.press(keys.lineStart);
  for (let i = 0; i < 4; i++) await page.keyboard.press("ArrowRight");
  await page.keyboard.type(" ");
  await commit("Bo");
  await lines.nth(2).dblclick({ position: { x: 5, y: 8 } });
  await page.keyboard.press("ControlOrMeta+Alt+m");
  await page
    .locator("#threads textarea, .thread textarea")
    .first()
    .fill("Why?");
  await page.keyboard.press("Control+Enter");

  await page.locator("#showTracks").click();
  await page.locator("#from").selectOption({ index: 3 });
  await page.locator("#to").selectOption({ index: 0 });
  const listed = page.locator("#changed p");
  await expect(listed).toHaveCount(3);
  const person = page.getByLabel("Edited by");
  await person.focus();
  await person.selectOption({ label: "Ana · 1" });
  await expect(listed).toHaveCount(1);
  await expect(listed).toContainText("At once.");
  await expect(person).toBeFocused();
  await person.selectOption({ label: "Bo · 2" });
  await expect(listed).toHaveCount(2);
  await page.getByRole("button", { name: "Spaces · 1" }).click();
  await expect(listed).toHaveCount(1);
  await expect(listed).toContainText("In full.");
  await page.getByRole("button", { name: "Show all (2 hidden)" }).click();
  await expect(listed).toHaveCount(3);
  const talked = page.getByRole("button", { name: "With comments · 1" });
  await talked.press("Enter");
  await expect(listed).toHaveCount(1);
  await expect(listed).toContainText("In full.");
  // Filters that leave nothing say so.
  await person.focus();
  await person.selectOption({ label: "Ana · 1" });
  await expect(listed).toHaveText("The filters hide every change.");
  await page.screenshot({ path: "test-results/filters.png" });
  await useFrench(page);
  await expect(listed).toHaveText(
    "Les filtres masquent toutes les modifications.",
  );
  await page
    .getByRole("button", { name: "Tout afficher (3 masquées)" })
    .click();
  await expect(listed).toHaveCount(3);
  await expect(page.getByLabel("Modifié par")).toBeVisible();
});

test("the tabs of the pane keep their width when the agent is left", async ({
  page,
}) => {
  await create(page);
  if (await page.locator("#points").isHidden())
    await page.locator("#openPoints").click();
  await page.locator('.tab[data-view="agent"]').click();
  const widths = await page.locator(".reviewNav").evaluate(async (nav) => {
    const all = [nav.offsetWidth];
    nav.querySelector('[data-view="points"]').click();
    const end = performance.now() + 300;
    while (performance.now() < end) {
      await new Promise(requestAnimationFrame);
      all.push(nav.offsetWidth);
    }
    return all;
  });
  expect(new Set(widths).size).toBe(1);
});
