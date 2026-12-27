import { expect, test } from "./desk.js";
import { expectText, select, useFrench } from "./window.js";

/** A stand-in for the Mac and its model. Everything else goes to the real host. */
async function mac(page, desk, state = "ready") {
  await page.addInitScript((state) => {
    const { post } = window.docgitHost;
    window.model = { state, answers: [], asked: [] };
    window.docgitHost.platform = "mac";
    window.docgitHost.post = (text) => {
      const message = JSON.parse(text);
      if (message.action !== "model") return post(text);
      const give = (reply) =>
        setTimeout(() =>
          docgitReceive(JSON.stringify({ id: message.id, reply })),
        );
      if (message.kind === "state") return give({ state: window.model.state });
      window.model.asked.push(message);
      if (message.kind === "stop") return give({});
      const answer = window.model.answers.shift();
      if (answer !== "never") give(answer);
    };
  }, state);
  await page.reload();
  await page.locator("#startNew").click();
  await page.getByLabel("Title").fill("Plan");
  await page.getByLabel("Your name").fill("Chair");
  await page
    .getByLabel("Text", { exact: true })
    .fill("The boats leaves at 9 with two crew.\nBring an oar.");
  desk.choices.push(desk.at("Plan.docgit"));
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#ask")).toBeHidden();
}
const next = (page, ...answers) =>
  page.evaluate((all) => window.model.answers.push(...all), answers);
const asked = (page) => page.evaluate(() => window.model.asked);
const paragraph = (page, i = 0) => page.locator("#writing .text > *").nth(i);
const menu = (page) => page.locator("#context");
const item = (page, name) =>
  menu(page).getByRole("menuitem", { name, exact: true });
const sheet = (page) => page.locator("#ask");

test("the model corrects from the menu, only after a look, and keeps the form of the words", async ({
  page,
  desk,
}) => {
  await mac(page, desk);
  await select(page, 0, 4, 0, 9);
  await page.keyboard.press("ControlOrMeta+b");
  await select(page, 0, 0);
  await paragraph(page).click({ button: "right" });
  await next(page, { text: "“The boat leaves at 9 with two crew.”" });
  await item(page, "Correct the paragraph…").click();
  await expect(sheet(page).locator("del")).toHaveText("boats");
  await expect(sheet(page).locator("ins")).toHaveText("boat");
  await expect(sheet(page)).toContainText("It can be wrong");
  // Nothing is in the text yet.
  await expectText(page, "The boats leaves at 9 with two crew.\nBring an oar.");
  await page.keyboard.press("Enter");
  await expect(sheet(page)).toBeHidden();
  await expectText(page, "The boat leaves at 9 with two crew.\nBring an oar.");
  await expect(paragraph(page).locator("strong")).toHaveText("boat");
  await page.keyboard.press("ControlOrMeta+z");
  await expectText(page, "The boats leaves at 9 with two crew.\nBring an oar.");
  expect((await asked(page))[0]).toMatchObject({
    kind: "correct",
    text: "The boats leaves at 9 with two crew.",
  });
});

test("a rephrased selection warns of other numbers, and can be asked again", async ({
  page,
  desk,
}) => {
  await mac(page, desk);
  await select(page, 0, 0, 0, 36);
  await paragraph(page).click({ button: "right" });
  await next(
    page,
    { text: "Boats leave at 10 with two crew." },
    { error: "modelRefused" },
    { text: "Three crew sail the boats at 9." },
    { text: "Two crew sail the boats at 9." },
  );
  await item(page, "Rephrase…").click();
  await expect(sheet(page)).toContainText("Numbers are not the same");
  const again = sheet(page).getByRole("button", { name: "Try again" });
  await again.click();
  await expect(sheet(page)).toContainText("declined to work on this passage");
  await expect(
    sheet(page).getByRole("button", { name: "Replace" }),
  ).toBeDisabled();
  await again.click();
  // Also when it is written in words.
  await expect(sheet(page).locator("ins").first()).toContainText("Three");
  await expect(sheet(page)).toContainText("Numbers are not the same");
  await again.click();
  await expect(sheet(page).locator("ins").first()).toContainText("Two");
  await expect(sheet(page)).not.toContainText("Numbers are not the same");
  await sheet(page).getByRole("button", { name: "Replace" }).click();
  await expectText(page, "Two crew sail the boats at 9.\nBring an oar.");
  expect((await asked(page)).slice(0, 3).map((a) => a.again)).toEqual([
    false,
    true,
    true,
  ]);
});

test("a word is explained in French, and a closed answer is stopped", async ({
  page,
  desk,
}) => {
  await mac(page, desk);
  await useFrench(page);
  await select(page, 1, 10);
  await paragraph(page, 1).click({
    button: "right",
    position: { x: 80, y: 8 },
  });
  await next(page, "never", { text: "Une rame." });
  await item(page, "Définir…").click();
  await expect(sheet(page)).toContainText("travaille sur ce Mac");
  await page.keyboard.press("Escape");
  await expect.poll(async () => (await asked(page)).at(-1).kind).toBe("stop");
  await select(page, 1, 11);
  await page.keyboard.press("Control+Shift+p");
  await page.keyboard.type("Définir");
  await page.keyboard.press("Enter");
  await expect(sheet(page)).toContainText("Une rame.");
  await expect(sheet(page).locator("#askTitle")).toHaveText(
    "«\u00a0oar\u00a0»",
  );
  await expect(sheet(page).locator("#askOk")).toBeHidden();
  expect((await asked(page)).at(-1)).toMatchObject({
    kind: "define",
    text: "oar",
    around: "Bring an oar.",
  });
});

test("without the model the menu stays as it was, and the commands say how to turn it on", async ({
  page,
  desk,
}) => {
  await mac(page, desk, "off");
  await paragraph(page).click({ button: "right" });
  await expect(menu(page)).toBeVisible();
  await expect(item(page, "Correct the paragraph…")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+Shift+p");
  await page.keyboard.type("Rephrase");
  await page.keyboard.press("Enter");
  await expect(page.locator("body")).toContainText(
    "Turn on Apple Intelligence",
  );
  await expect(sheet(page)).toBeHidden();
  expect(await asked(page)).toEqual([]);
});
