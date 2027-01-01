// The page of the desktop app over the real desktop host, with the windows and dialogs of the
// system played by the test. The shells for each system stay thin enough to check by hand.
import { expect, test } from "./desk.js";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  choose,
  expectText,
  read,
  select,
  useFrench,
  write,
} from "./window.js";

async function create(page, desk, title, text, path) {
  desk.choices.push(path);
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill(title);
  await page.getByLabel("Your name").fill("Ana");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.locator("#askOk").click();
}

test("projects are files, and nothing is stored in the browser", async ({
  page,
  desk,
}) => {
  await create(page, desk, "Treaty", "One\nTwo", undefined);
  // Without a place there is no project, and the text is still in the sheet.
  await expect(page.locator("#ask")).toBeVisible();
  await expect(page.locator("#askFeedback")).toBeEmpty();
  const path = desk.at("Treaty.docgit");
  desk.choices.push(path);
  await page.locator("#askOk").click();
  await expectText(page, "One\nTwo");
  expect(desk.asked.at(-1)).toEqual({ kind: "save", name: "Treaty.docgit" });
  await write(page, "One\nTwo and more");
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await expect.poll(() => desk.chrome.commands.commit.on).toBe(true);
  expect(desk.chrome.title).toBe("Treaty");
  // Without the shift key, the text starts a new page.
  await page.keyboard.press("ControlOrMeta+Shift+Enter");
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
  await page.locator("#showTracks").click();
  await expect(page.locator("#stations li")).toHaveCount(3);

  const copy = desk.at("copy.docgit");
  desk.choices.push(copy);
  await desk.command("download");
  await expect.poll(() => fs.existsSync(copy)).toBe(true);
  desk.choices.push(desk.at("out.docx"));
  await desk.command("exportWord");
  await page.locator("#askOk").click();
  await expect.poll(() => fs.existsSync(desk.at("out.docx"))).toBe(true);
  // The same in the look of another file.
  desk.choices.push(desk.at("look.docx"));
  await desk.command("exportWord");
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    page.getByRole("button", { name: "Use the look of a Word file…" }).click(),
  ]);
  await chooser.setFiles(
    new URL("../fixtures/documents/en-mixed.docx", import.meta.url).pathname,
  );
  await expect(page.locator("#preflight")).toContainText(
    "With the look of the chosen file",
  );
  await page.locator("#askOk").click();
  await expect.poll(() => fs.existsSync(desk.at("look.docx"))).toBe(true);
  expect(
    await page.evaluate(async () => {
      const root = await navigator.storage.getDirectory();
      const names = [];
      for await (const name of root.keys()) names.push(name);
      return names;
    }),
  ).toEqual([]);

  // Closing waits for the last words.
  await page.locator("#write").click();
  await page.locator("#writing .text").focus();
  await page.keyboard.type("Z");
  await desk.give({ close: true });
  await expect
    .poll(() => desk.told.at(-1))
    .toEqual({
      action: "closed",
      ok: true,
    });
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");

  await page.locator("#more").click();
  await page.locator("#deleteProject").click();
  await expect(page.locator("#askHint")).toContainText("Trash");
  await page.locator("#askOk").click();
  await expect(page.locator("#start")).toBeVisible();
  expect(fs.existsSync(path)).toBe(false);
});

test("a project of the web prototype opens with the same commits", async ({
  page,
  desk,
  browser,
  baseURL,
}) => {
  const web = await browser.newPage({ baseURL });
  await web.goto("/");
  await web.locator("#river").click();
  await expect(web.locator("#projectTitle")).toHaveText(
    "River Marel agreement",
  );
  const [download] = await Promise.all([
    web.waitForEvent("download"),
    web.locator("#backup").click(),
  ]);
  const path = desk.at("river.docgit");
  await download.saveAs(path);
  const ids = async (page) => {
    await page.locator("#showTracks").click();
    await page.locator("#from").waitFor();
    return page
      .locator("#from option")
      .evaluateAll((all) => all.map((option) => option.value));
  };
  desk.choices.push(path);
  await page.locator("#startOpen").click();
  await expect(page.locator("#projectTitle")).toHaveText(
    "River Marel agreement",
  );
  const [there, here] = [await ids(web), await ids(page)];
  expect(here.length).toBeGreaterThan(6);
  expect(here).toEqual(there);
  await web.close();
});

for (const fr of [false, true])
  test(`${fr ? "fr" : "en"} runs a session and publishes only the preview to the room`, async ({
    page,
    desk,
  }) => {
    if (fr) await useFrench(page);
    await page.locator("#river").click();
    await expect(page.locator("#projectTitle")).toContainText("Marel");
    await desk.command("points:columns");
    const points = page.locator("#points");
    await expect(
      points.locator("section.board [data-row]").first(),
    ).toBeVisible();
    await desk.command("write");
    await page.locator("#openPoints").click();
    const card = points.locator("details:has(> .presentation)").first();
    if (await card.count()) await card.locator("summary").first().click();
    const room = fr ? "Aperçu en salle" : "Room preview";
    await points.getByRole("button", { name: room }).first().click();
    const show = fr ? "Projeter en salle" : "Show this to the room";
    await points.getByRole("button", { name: show }).first().click();
    const sent = () => desk.told.filter(({ action }) => action === "room");
    await expect.poll(() => sent().length).toBe(1);
    const [{ html, language }] = sent();
    expect(language).toBe(fr ? "fr" : "en");
    expect(html).toMatch(/^<section class="roomCopy">/);
    // Neither names, nor files, nor controls.
    expect(html).not.toMatch(/Council|Conseil|Secret|docgit|<button|<input/);
    // Beside the pane, the menus still work. Behind a sheet, none may change anything.
    expect(desk.chrome.modal).toBe(false);
    expect(desk.chrome.commands.openPoints.pressed).toBe(true);
    await desk.command("newProject");
    await expect.poll(() => desk.chrome.modal).toBe(true);
    expect(desk.chrome.commands.commit.on).toBe(false);
  });

test("an ordinary file is edited, warned about and saved", async ({
  page,
  desk,
}) => {
  const path = desk.at("terms.md");
  fs.writeFileSync(path, "# Terms\n\nPay in **30** days.\n");
  desk.choices.push(path);
  await page.locator("#startFile").click();
  await expectText(page, "Terms\nPay in 30 days.");
  await expect(page.locator("#saved")).toHaveText("Saved in terms.md");
  // Its pages are drawn with the fonts of the host, and make a PDF without a project.
  await page.locator("#asPages").click();
  await expect(page.locator("#pages .leaf")).toContainText("Terms");
  expect(
    await page.evaluate(() => document.fonts.check('11px "DocGit 1"')),
  ).toBe(true);
  desk.choices.push(desk.at("terms.pdf"));
  await page.locator("#more").click();
  // Markdown cannot keep a page setup.
  await expect(page.locator("#pageSetupOpen")).toBeHidden();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportPdf").click();
  await page.locator("#askOk").click();
  await expect
    .poll(() => fs.existsSync(desk.at("terms.pdf")) && desk.asked.at(-1).name)
    .toBe("terms.pdf");
  expect(fs.readFileSync(desk.at("terms.pdf"), "latin1")).toMatch(/^%PDF-1.7/);
  await page.locator("#asText").click();
  // No history is offered, but a project is.
  for (const id of ["commit", "projectViews", "openPoints", "branchPart"])
    await expect(page.locator("#" + id)).toBeHidden();
  await write(page, "Terms\nPay in 45 days.");
  await expect(page.locator("#saved")).toHaveText("Not yet saved in terms.md");
  await page.keyboard.press("Control+s");
  await expect(page.locator("#askTitle")).toHaveText(
    "Save changes to the file?",
  );
  expect(fs.readFileSync(path, "utf8")).toContain("30");
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toHaveText("Saved in terms.md");
  expect(fs.readFileSync(path, "utf8")).toBe(
    "# Terms\n\nPay in **45** days.\n",
  );
  expect(fs.existsSync(desk.at("terms (original).md"))).toBe(true);

  await write(page, "Terms\nPay in 60 days.");
  await expect(page.locator("#saved")).toHaveText("Not yet saved in terms.md");
  fs.writeFileSync(path, "# Theirs\n");
  await page.locator("#saveFile").click();
  await expect(page.locator("#askTitle")).toHaveText("The file has changed");
  await page.locator("#askExtra").click();
  await expectText(page, "Theirs");
  await page.getByRole("button", { name: "terms · recovered text" }).click();
  await expectText(page, "Terms\nPay in 60 days.");
});

test("a changed project file keeps both versions and says so", async ({
  page,
  desk,
}) => {
  const path = desk.at("Plan.docgit");
  await create(page, desk, "Plan", "One\nTwo", path);
  await expectText(page, "One\nTwo");
  const other = desk.at("other");
  desk.choices.push(other);
  await desk.command("download");
  await expect.poll(() => fs.existsSync(other)).toBe(true);
  fs.renameSync(other, path);
  await write(page, "One\nOurs");
  await expect(page.locator("#notice")).toContainText("Plan (DocGit).docgit");
  await expect(page.locator("#projectList button")).toHaveCount(2);
  await page.locator("#projectList button").nth(1).click();
  await expectText(page, "One\nTwo");
  await expect(page.locator("#notice")).toBeHidden();
  await page.locator("#projectList button").first().click();
  await expectText(page, "One\nOurs");

  // The other file can join this one, and only this one changes.
  const bytes = fs.readFileSync(path);
  desk.choices.push(undefined, path);
  await page.locator("#more").click();
  await page.locator("#joinCopy").click();
  await expect(page.locator("#ask")).toBeHidden();
  await page.locator("#more").click();
  await page.locator("#joinCopy").click();
  expect(desk.asked.at(-1)).toEqual({ kind: "open", name: "docgit" });
  await expect(page.locator("#askHint")).toContainText("already have");
  await page.locator("#askCancel").click();
  expect(fs.readFileSync(path).equals(bytes)).toBe(true);
});

test("a file in the watched folder is offered, not imported", async ({
  page,
  desk,
}) => {
  await create(page, desk, "Plan", "One\nTwo", desk.at("Plan.docgit"));
  await expectText(page, "One\nTwo");
  const folder = desk.at("inbox");
  fs.mkdirSync(folder);
  desk.choices.push(folder);
  await desk.command("watchFolder");
  await expect(page.locator("#notice")).toContainText("inbox");
  fs.writeFileSync(join(folder, "Council.md"), "One\n\nTwo and three\n");
  await desk.look();
  await expect(page.locator("#arrivals")).toBeHidden();
  await desk.look();
  await expect(page.locator("#arrivalsText")).toContainText("Council.md");
  await desk.command("reviewArrivals");
  await expect(page.locator("#incomingFile")).toHaveText("Council.md");
  await page.locator("#incomingCancel").click();
  await expect(page.locator("#arrivals")).toBeHidden();
  expect(await read(page)).toBe("One\nTwo");
  // The dialog of the page still works beside it.
  await choose(
    page,
    page.locator("#importDocument"),
    join(folder, "Council.md"),
  );
  await expect(page.locator("#incoming")).toBeVisible();
});

test("on a Mac, no dialog goes under the toolbar", async ({ page, desk }) => {
  await page.locator("#river").click();
  await expect(page.locator("#projectTitle")).toContainText("Marel");
  await page.evaluate(() => (document.documentElement.dataset.host = "mac"));
  // The buttons of a dialog stand on one line, in the longer language too.
  await desk.command("french");
  await desk.command("exportWord");
  await expect(page.locator("#askExtra")).toBeVisible();
  const line = await page
    .locator("#ask form > button")
    .evaluateAll((all) =>
      all.map((one) => one.offsetTop + one.offsetHeight / 2),
    );
  expect(Math.max(...line) - Math.min(...line)).toBeLessThan(2);
  await page.keyboard.press("Escape");
  // With tabs, the toolbar grows.
  for (const top of [52, 88]) {
    await desk.give({ top });
    for (const [command, dialog] of [
      ["exportWord", "#ask"],
      ["guide", "#handbook"],
    ]) {
      await desk.command(command);
      const sheet = page.locator(dialog + "[open]");
      await expect(sheet).toBeVisible();
      await expect(sheet).toHaveCSS("transform", "none");
      const box = await sheet.boundingBox();
      expect(box.y).toBeGreaterThanOrEqual(top);
      expect(box.y + box.height).toBeLessThanOrEqual(
        page.viewportSize().height,
      );
      await page.keyboard.press("Escape");
      await expect(sheet).toHaveCount(0);
    }
  }
});

test("the fonts of the computer are offered, kept by name and drawn as they are", async ({
  page,
  desk,
}) => {
  await create(page, desk, "Ferry", "Boats leave.", desk.at("ferry.docgit"));
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#font option[value=Arial]")).toBeAttached();
  const names = await page
    .locator("#font option")
    .evaluateAll((all) => all.map((option) => option.value).filter(Boolean));
  expect(names).toEqual(expect.arrayContaining(["Arial", "Times New Roman"]));
  // A font that DocGit does not bring itself.
  const own = names.find((name) =>
    /DejaVu Sans$|^Helvetica$|^Verdana$/.test(name),
  );
  test.skip(!own, "this computer has none of the fonts looked for");
  await select(page, 0, 0, 0, 12);
  await page.locator("#font").selectOption(own);
  await expect(page.locator("#writing [data-font]")).toHaveText("Boats leave.");
  await page.locator("#asPages").click();
  const line = page.locator("#pages .leaf text").first();
  await expect(line).toContainText("Boats");
  const off = await line.evaluate((text) => {
    const wanted = Number(text.getAttribute("textLength"));
    text.removeAttribute("textLength");
    return Math.abs(text.getComputedTextLength() - wanted);
  });
  expect(off).toBeLessThan(1);
});

test("a picture is kept in the project file and shown again", async ({
  page,
  desk,
}) => {
  await create(page, desk, "Ferry", "Boats leave.", desk.at("ferry.docgit"));
  await expect(page.locator("#ask")).toBeHidden();
  await select(page, 0, 0);
  await page.locator("#insertTools").click();
  await choose(
    page,
    page.locator("#image"),
    new URL("../fixtures/pictures/logo.png", import.meta.url).pathname,
  );
  const picture = page.locator("#writing figure img");
  const drawn = () =>
    expect
      .poll(() => picture.evaluate((image) => image.naturalWidth))
      .toBeGreaterThan(0);
  await drawn();
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await page.reload();
  await page.locator("#projectList button").first().click();
  await drawn();
});

test("Ctrl+P prints the working text through the desktop page", async ({
  page,
  desk,
}) => {
  await create(page, desk, "Draft", "First wording", desk.at("Draft.docgit"));
  await expectText(page, "First wording");
  await write(page, "Latest wording");
  await page.evaluate(() => {
    window.print = () => {
      window.printed = document.querySelector("#printPages")?.textContent;
    };
  });
  await page.keyboard.press("Control+p");
  await expect(page.locator("#askTitle")).toContainText("Print");
  await page.locator("#askOk").click();
  await expect
    .poll(() => page.evaluate(() => window.printed))
    .toContain("Latest wording");
  await expect(page.locator("#printPages")).toHaveCount(0);
});

test("desktop history search jumps to the same committed wording as the web app", async ({
  page,
  desk,
}) => {
  await create(
    page,
    desk,
    "Agreement",
    "Price 30 €\nDelivery",
    desk.at("Agreement.docgit"),
  );
  await expectText(page, "Price 30 €\nDelivery");
  await write(page, "Price 45 €\nDelivery");
  await page.locator("#commit").click();
  await page.locator("#askOk").click();
  await page.locator("#showTracks").click();
  await page.locator("#exploreHistory").click();
  const dlg = page.locator("#explore");
  await dlg.getByRole("searchbox").fill("price 30");
  await dlg.locator("form button").click();
  await dlg.getByRole("button", { name: /^First ·/ }).click();
  await expect(page.locator("#version .foundPassage")).toHaveText("Price 30 €");
  await page.locator("#returnStation").click();
  await page.locator("#write").click();
  await expectText(page, "Price 45 €\nDelivery");
});

for (const fr of [false, true])
  test(`the app says nothing of a browser or a prototype, french = ${fr}`, async ({
    page,
    desk,
  }) => {
    if (fr) await useFrench(page);
    const web = /prototype|browser|navigateur|fictional|fictifs|preview only/i;
    const clean = async (where) =>
      expect(await page.locator("body").innerText(), where).not.toMatch(web);
    await clean("welcome");
    await expect(page.locator("#publicOnly")).toBeHidden();
    await page.locator("#startNew").click();
    await clean("new project");
    await page.keyboard.press("Escape");
    await expect(page.locator("#ask")).toBeHidden();
    const plan = {
      name: "plan.md",
      mimeType: "text/markdown",
      buffer: Buffer.from("# Plan\n\nText"),
    };
    await page.evaluate(
      ([name, text]) => {
        const data = new DataTransfer();
        data.items.add(new File([text], name, { type: "text/markdown" }));
        dispatchEvent(
          new DragEvent("drop", { dataTransfer: data, cancelable: true }),
        );
      },
      [plan.name, "# Plan\n\nText"],
    );
    await expect(page.locator("#ask input").first()).toHaveValue("plan");
    await clean("a document");
    await page.keyboard.press("Escape");
    await expect(page.locator("#ask")).toBeHidden();
    await page.locator("#river").click();
    await expect(page.locator("#projectTitle")).toContainText("Marel");
    await clean("a project");
    // The dialogs of the menus.
    for (const id of ["examples", "resetSample", "compareFiles"]) {
      const there = await page.locator("#" + id).count();
      if (!there) continue;
      await page.locator("#" + id).evaluate((button) => button.click());
      await expect(page.locator("#ask")).toBeVisible();
      await clean(id);
      await page.keyboard.press("Escape");
      await expect(page.locator("#ask")).toBeHidden();
    }
  });
