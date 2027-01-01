// The documents beside the text: in a browser, over the desktop host, with Apple's model played by
// the test, and with an agent.
import { test as web } from "@playwright/test";
import { expect, test as desktop } from "./desk.js";
import { copyFileSync, readFileSync } from "node:fs";
import { basename } from "node:path";
import { choose, expectText, useFrench } from "./window.js";

const sheet = (page) => page.locator("#sources");
const rows = (page) => sheet(page).locator(".source");
const press = (page, name) =>
  sheet(page).getByRole("button", { name, exact: true }).click();
/** Small files made here, with those of the fixtures. */
const given = (files) =>
  files.map((one) =>
    typeof one === "string"
      ? { name: basename(one), mimeType: "", buffer: readFileSync(one) }
      : one,
  );
const add = (page, files) =>
  choose(
    page,
    sheet(page).getByRole("button", { name: "Add documents…" }),
    given(files),
  );
const file = (name, text) => ({
  name,
  mimeType: "text/plain",
  buffer: Buffer.from(text),
});
const rules = file(
  "rules.md",
  "# Règlement\n\nPréambule.\n\n## Délais\n\nLe paiement a lieu sous trente jours.\n",
);
const note = file("town.txt", "The council met in Lisbon.");
async function project(page) {
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill("Plan");
  await page.getByLabel("Your name").fill("Ana");
  await page.getByLabel("Text", { exact: true }).fill("Aim\nShips wait.");
  await page.locator("#askOk").click();
  await expectText(page, "Aim\nShips wait.");
}
async function open(page) {
  await page.locator("#projectList button").first().click({ button: "right" });
  await page
    .locator("#context")
    .getByRole("menuitem", { name: /^Project context/ })
    .click();
  await expect(sheet(page)).toBeVisible();
}

web(
  "documents are added, searched, read and removed, and stay after a reload",
  async ({ page }) => {
    await page.goto("/");
    await project(page);
    await open(page);
    await expect(sheet(page)).toContainText("Or drop them here");
    await expect(
      sheet(page).getByRole("button", { name: "Add documents…" }),
    ).toBeFocused();
    await add(page, [
      rules,
      note,
      "fixtures/kinds/orchard.pdf",
      file("same.md", rules.buffer.toString()),
      file("photo.docx", "no"),
    ]);
    await expect(rows(page)).toHaveCount(3);
    await expect(sheet(page)).toContainText("3 documents added.");
    await expect(sheet(page)).toContainText("same.md: This text is already in");
    await expect(sheet(page)).toContainText("photo.docx: DocGit cannot read");
    // What a conversion lost is seen without a click.
    const pdf = rows(page).filter({ hasText: "orchard.pdf" });
    await expect(pdf.locator(".warn")).toHaveText("Check the conversion");
    await expect(sheet(page)).toContainText("Some documents lost content");
    await pdf.locator("summary").click();
    await expect(pdf).toContainText("What the conversion left out or changed");
    await expect(pdf).toContainText("DocGit has to guess the paragraphs");

    const search = sheet(page).getByLabel("Search the documents");
    await search.fill("delai paiements");
    const found = sheet(page).locator(".sourceFound");
    await expect(found.first()).toContainText("Règlement › Délais · line 5");
    await found.first().click();
    await expect(sheet(page).locator("mark")).toHaveText("## Délais");
    await press(page, "All documents");
    await expect(found.first()).toBeFocused();
    await search.fill("zebra");
    await expect(sheet(page)).toContainText("No passage has these words.");
    await search.fill("");
    await expect(rows(page)).toHaveCount(3);

    const town = rows(page).filter({ hasText: "town.txt" });
    await town.locator("summary").click();
    await town.getByRole("button", { name: "Remove", exact: true }).click();
    await expect(rows(page)).toHaveCount(2);
    await press(page, "Undo");
    await expect(rows(page)).toHaveCount(3);
    await page.keyboard.press("Escape");
    await expect(sheet(page)).toBeHidden();
    // The text and its versions have not changed.
    await expectText(page, "Aim\nShips wait.");
    await expect(page.locator("#saved")).toContainText("all committed");

    await page.reload();
    await page.locator("#projectList button").first().click();
    await expectText(page, "Aim\nShips wait.");
    await page.locator("#more").click();
    await page.getByRole("button", { name: "Project context (3)…" }).click();
    await expect(rows(page)).toHaveCount(3);
  },
);

web(
  "the keys undo what was typed, and leave the context alone",
  async ({ page }) => {
    await page.goto("/");
    await project(page);
    await page.locator("#writing .text > *").nth(1).click();
    await page.keyboard.press("End");
    await page.keyboard.type(" Yes");
    await open(page);
    await add(page, [note]);
    await expect(rows(page)).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expectText(page, "Aim\nShips wait. Yes");
    await page.locator("#writing .text > *").nth(1).click();
    await page.keyboard.press("ControlOrMeta+z");
    await expectText(page, "Aim\nShips wait.");
    await page.keyboard.press("ControlOrMeta+z");
    await expect(page.locator("#undo")).toHaveText(
      "Undo change to the context",
    );
    await open(page);
    await expect(rows(page)).toHaveCount(1);
  },
);

desktop(
  "the context follows the file, in French, with a new version of a document",
  async ({ desk, page }) => {
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    await useFrench(page);
    await page.locator("#more").click();
    await page.getByRole("button", { name: "Contexte du projet…" }).click();
    const button = sheet(page).getByRole("button", {
      name: "Ajouter des documents…",
    });
    await choose(page, button, given([rules, "fixtures/kinds/orchard.csv"]));
    await expect(rows(page)).toHaveCount(2);
    const one = rows(page).filter({ hasText: "rules.md" });
    await one.locator("summary").click();
    await choose(
      page,
      one.getByRole("button", {
        name: "Remplacer rules.md par un autre fichier",
      }),
      [file("rules-2.md", "# Règlement 2\n\nSous dix jours.")],
    );
    await expect(sheet(page)).toContainText("Document remplacé.");
    await expect(rows(page)).toHaveCount(2);
    await expect(sheet(page)).toContainText("rules-2.md");
    await expect(sheet(page)).toContainText("Mo sur 16");
    await page.keyboard.press("Escape");
    // The file that somebody else gets has it.
    copyFileSync(desk.at("Plan.docgit"), desk.at("Sent.docgit"));
    desk.choices.push(desk.at("Sent.docgit"));
    await page.locator("#openProject").click();
    await expect.poll(() => desk.choices.length).toBe(0);
    await expect(page.locator("#projectList button")).toHaveCount(2);
    await page.locator("#more").click();
    await page.getByRole("button", { name: "Contexte du projet (2)…" }).click();
    await expect(sheet(page)).toContainText("rules-2.md");
  },
);

/** A stand-in for the Mac and its model. Everything else goes to the real host. */
async function mac(page, answers) {
  await page.addInitScript((answers) => {
    const { post } = window.docgitHost;
    window.asked = [];
    window.docgitHost.platform = "mac";
    window.docgitHost.post = (text) => {
      const message = JSON.parse(text);
      if (message.action !== "model") return post(text);
      const give = (reply) =>
        setTimeout(() =>
          docgitReceive(JSON.stringify({ id: message.id, reply })),
        );
      if (message.kind === "state") return give({ state: "ready" });
      if (message.kind === "stop") return give({});
      window.asked.push(message);
      const answer = answers.shift();
      if (answer !== "never") give(answer);
    };
  }, answers);
  await page.reload();
}

desktop(
  "Apple's model builds the index on this Mac, and says what it could not do",
  async ({ desk, page }) => {
    await mac(page, [
      { text: "Les délais de paiement.\n\nMots-clés : paiement, délai" },
      { error: "modelRefused" },
      "never",
    ]);
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    await open(page);
    await add(page, [rules, note]);
    await expect(sheet(page)).toContainText("No document is in the index yet.");
    await press(page, "Build on this Mac");
    await expect(sheet(page)).toContainText("could not summarise one document");
    const one = rows(page).filter({ hasText: "rules.md" });
    await one.locator("summary").click();
    await expect(one).toContainText("Les délais de paiement.");
    await expect(one.locator(".sourceWords span")).toHaveText([
      "paiement",
      "délai",
    ]);
    await expect(one).toContainText("Check it before you rely on it.");
    await expect(sheet(page)).toContainText(
      "1 of 2 documents needs a summary.",
    );
    const asked = await page.evaluate(() => window.asked);
    expect(asked[0]).toMatchObject({ kind: "describe", language: "French" });
    expect(asked[1].text).toContain("Lisbon");
    // It can be stopped, and closing stops it too.
    await press(page, "Build on this Mac");
    await expect(sheet(page)).toContainText("Reading town.txt (1 of 1)…");
    await press(page, "Stop");
    await expect(sheet(page)).toContainText("Stopped.");
  },
);

desktop(
  "an agent searches the context, reads it and writes the index",
  async ({ desk, page }) => {
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    await open(page);
    await add(page, [rules]);
    // Nobody chose an agent yet.
    await expect(sheet(page)).toContainText("choose an agent beside the text");
    await page.keyboard.press("Escape");
    await page.locator("#openPoints").click();
    await page.getByRole("button", { name: "Agent", exact: true }).click();
    await page.getByRole("button", { name: "Start", exact: true }).click();
    await expect(page.locator(".agentLog")).toContainText("context documents");
    await page.getByRole("button", { name: "Continue", exact: true }).click();
    const field = page.locator(".agentFoot textarea");
    const log = page.locator(".agentLog");
    const ask = async (text) => {
      await field.fill(text);
      await field.press("Enter");
    };
    await ask("call docgit_context");
    await expect(log).toContainText('"not_in_the_index":true');
    await ask('call docgit_context_find {"words":"paiements"}');
    await expect(log).toContainText("trente jours");
    await ask('call docgit_context_read {"document":"rules.md","line":5}');
    await expect(log).toContainText('"from":5');
    const said = await log.locator(".answer").last().textContent();
    const [, version] = /"version":"([0-9a-f]+)"/.exec(said);
    const write = (version) =>
      "call docgit_context_index " +
      JSON.stringify({
        entries: [{ document: "rules.md", version, summary: "Payment rules." }],
      });
    // The person sees the summary first.
    await ask(write(version));
    const card = page.locator(".wish.open");
    await expect(card).toContainText("write the index of the context");
    await expect(card).toContainText("Payment rules.");
    await page.getByRole("button", { name: "Allow", exact: true }).click();
    await expect(log).toContainText('"still_to_index":[]');
    await page.getByLabel("What the agent may do").selectOption("edit");
    await ask(write("0"));
    await expect(log).toContainText("The project has changed meanwhile.");
    await ask('call docgit_context_read {"document":"none"}');
    await expect(log).toContainText("There is no context document");
    await open(page);
    await expect(sheet(page)).toContainText("Every document is in the index.");
    await rows(page).locator("summary").click();
    await expect(sheet(page)).toContainText("Summary by Mistral Vibe");
    // A newer document has to be read again, and the agent is asked from here.
    await add(page, [note]);
    await press(page, "Ask Mistral Vibe");
    await expect(page.locator(".you").last()).toContainText("Build the index");
  },
);
