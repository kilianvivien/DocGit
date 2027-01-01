import { test as base, expect } from "@playwright/test";
import { choose, read, select, useFrench } from "./window.js";

import { once } from "node:events";
import { serve } from "./serve.js";

// WebKit on macOS can share OPFS across temporary profiles. Give each
// context its own origin as well, including the backup recovery context.
async function freshContext(browser) {
  const server = serve().listen(0, "127.0.0.1");
  await once(server, "listening");
  const baseURL = "http://127.0.0.1:" + server.address().port;
  try {
    const context =
      browser.browserType().name() === "webkit"
        ? await browser.browserType().launchPersistentContext("", { baseURL })
        : await browser.newContext({ baseURL });
    context.once("close", () => server.close());
    return context;
  } catch (error) {
    server.close();
    throw error;
  }
}
const test = base.extend({
  context: async ({ browser }, use) => {
    const context = await freshContext(browser);
    try {
      await use(context);
    } finally {
      await context.close();
    }
  },
});

const start = async (page, fr = false) => {
  page.setDefaultTimeout(15000);
  page.on("pageerror", (e) => console.error(e.message));
  page.on("console", (m) => {
    if (m.type() === "error") console.error(m.text());
  });
  await page.goto("/");
  await expect(page.locator("#river")).toBeEnabled({ timeout: 15000 });
  if (fr) await useFrench(page);
};
const click = (page, text) =>
  page
    .locator("#points")
    .getByRole("button", { name: text, exact: true })
    .click();
const finish = async (page, fr) => {
  await click(page, fr ? "Valider sur main" : "Commit to main");
  await expect(page.locator(".pointDocument")).toHaveCount(0);
};
for (const fr of [false, true]) {
  const locale = fr ? "fr" : "en";
  test(
    locale +
      " negotiates a deadline, reopens with an open point and resets safely",
    async ({ page }) => {
      test.setTimeout(60000);
      await start(page, fr);
      await expect(page.locator("#publicOnly")).toContainText(
        fr ? "fictifs" : "fictional",
      );
      // Said once. The dialogs do not repeat it.
      await page.locator("#startNew").click();
      await expect(page.locator("#ask")).toBeVisible();
      await expect(page.locator("#ask")).not.toContainText(
        /prototype|fictifs|fictional/i,
      );
      await page.keyboard.press("Escape");
      await page.locator("#river").click();
      await expect(page.locator("#projectTitle")).toContainText("Marel");
      await expect(page.locator("#orientation")).toBeVisible();
      await page.locator("#dismissGuide").click();
      await page.locator("#showCompare").click();
      const sheet = page.locator("#points");
      // The table has every passage, with what each delegation changed.
      const table = sheet.locator("section.board");
      const line = table.locator(".line", { hasText: fr ? "jours" : "days" });
      await expect(line.locator("ins")).toHaveText(["60", "45"]);
      // The agreement itself is recorded in Points.
      await page.locator("#write").click();
      await page.locator("#openPoints").click();
      const rows = sheet.locator(".pointRow");
      await expect(rows).toHaveCount(3);
      const deadline = rows.filter({ hasText: fr ? "jours" : "days" });
      await deadline.locator("summary").click();
      const terms = fr
        ? "Les résultats seront publiés sous 45 jours calendaires."
        : "Publish the results within 45 calendar days.";
      await deadline
        .getByLabel(fr ? "Nouvelle formulation" : "New wording")
        .fill(terms);
      await click(page, fr ? "Proposer" : "Propose");
      await finish(page, fr);
      await deadline.locator("summary").click();
      await click(page, fr ? "Enregistrer l’accord" : "Record agreement");
      await finish(page, fr);
      await page.locator("#showCompare").click();
      await click(page, "Session");
      await click(page, fr ? "Clore la séance" : "Close session");
      await finish(page, fr);
      await page.reload();
      await page.locator("#projectList button").click();
      await expect(page.locator("#writing")).toContainText(terms);
      await expect(page.locator("#orientation")).toBeHidden();
      // The pane is open again, as it was left.
      await expect(sheet.locator(".pointRow")).toHaveCount(3);
      await sheet.locator(".filter summary").click();
      await sheet.locator("select").first().selectOption("open");
      await expect(sheet.locator(".pointRow")).toHaveCount(1);
      await page.keyboard.press("Escape");
      await page.locator("#more").click();
      await page.locator("#resetSample").click();
      await page.locator("#askOk").click();
      await expect(page.locator("#projectList button")).toHaveCount(2);
      await expect(page.locator("#projectTitle")).toContainText("(2)");
      await expect(page.locator("#writing")).not.toContainText(terms);
      await page.locator('#projectList button[aria-current="false"]').click();
      await expect(page.locator("#writing")).toContainText(terms);
    },
  );
  test(
    locale +
      " assembles three contributions in order and identifies the sources",
    async ({ page }) => {
      test.setTimeout(60000);
      await start(page, fr);
      await page.locator("#plan").click();
      await expect(page.locator("#branchList button")).toHaveCount(4);
      await page.locator("#openPoints").click();
      const sheet = page.locator("#points");
      const sources = fr
        ? ["Mobilité", "Logement", "Nature"]
        : ["Transport", "Housing", "Nature"];
      for (const [number, selected] of [
        ["800", sources.slice(0, 2)],
        ["300", sources.slice(2)],
      ]) {
        // The rest of a row holds hashes, which can have the same digits.
        const row = sheet
          .locator(".pointRow")
          .filter({ has: page.locator("summary", { hasText: number }) });
        await row.locator("summary").click();
        for (const name of selected)
          await row.getByRole("button", { name, exact: true }).click();
        await click(page, fr ? "Proposer" : "Propose");
        await finish(page, fr);
        await row.locator("summary").click();
        await click(page, fr ? "Approuver" : "Approve");
        await finish(page, fr);
        await row.locator("summary").click();
        for (const name of selected)
          await expect(row.locator(".pointDecision")).toContainText(name);
      }
      await page.keyboard.press("Escape");
      expect(await read(page)).toMatch(/six[\s\S]+800[\s\S]+300/);
    },
  );
}

test("a point opens with one click after another one was open", async ({
  page,
}) => {
  await page.goto("/");
  await page.locator("#plan").click();
  await expect(page.locator("#branchList button")).toHaveCount(4);
  await page.locator("#openPoints").click();
  const card = (text) =>
    page.locator("#points .pointRow > details").filter({
      has: page.locator("summary", { hasText: text }),
    });
  // The row that loses the focus must keep its height, or the click lands elsewhere.
  for (const text of ["300", "800", "300"]) {
    await card(text).locator("summary").first().click();
    await expect(card(text)).toHaveAttribute("open", "");
  }
});

test("no outgoing requests during document processing, intact recovery in empty storage", async ({
  page,
  context,
  browser,
}, info) => {
  test.setTimeout(60000);
  await start(page);
  // An unanswered request for persistent storage must not block editing.
  await page.evaluate(() => {
    navigator.storage.persist = () => new Promise(() => {});
  });
  await context.setOffline(true);
  let leaked = false;
  const inspect = (message) => {
    if (/fictional-17|Synthetic clause 17|Test writer/i.test(message))
      leaked = true;
  };
  context.on("console", (message) => inspect(message.text()));
  context.on("weberror", (event) => inspect(event.error().message));
  const traffic = [];
  context.on("request", (r) => {
    if (/^https?:/.test(r.url()))
      traffic.push([r.method(), new URL(r.url()).pathname]);
  });
  page.on("websocket", () => traffic.push(["websocket"]));
  await choose(page, page.locator("#startDocument"), {
    name: "fictional-17.md",
    mimeType: "text/markdown",
    buffer: Buffer.from("# Fictional plan\n\nSynthetic clause 17"),
  });
  await page.getByLabel("Your name").fill("Test writer");
  await page.locator("#askOk").click();
  await expect(page.locator("#writing")).toContainText("Synthetic clause 17");
  await select(page, 1, undefined);
  await page.keyboard.insertText(" revised");
  await page.locator("#commit").click();
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toContainText("all committed");
  const [backup] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#backup").click(),
  ]);
  const path = info.outputPath("saved.docgit");
  await backup.saveAs(path);
  await page.locator("#showTracks").click();
  await expect(page.locator("#stations button")).toHaveCount(3);
  expect(traffic).toEqual([]);
  expect(leaked).toBe(false);
  await page.close();
  const clean = await freshContext(browser);
  try {
    const recovery = await clean.newPage();
    await start(recovery);
    await expect(recovery.locator("#projectList button")).toHaveCount(0);
    await choose(
      recovery,
      recovery.locator("#openProject:visible, #startOpen:visible").first(),
      path,
    );
    await expect(recovery.locator("#writing")).toContainText(
      "Synthetic clause 17 revised",
    );
    await recovery.locator("#showTracks").click();
    await expect(recovery.locator("#stations button")).toHaveCount(3);
  } finally {
    await clean.close();
  }
});
test("oversize documents fail before reading bytes", async ({ page }) => {
  await start(page);
  await page.evaluate(() => {
    window.reads = 0;
    File.prototype.arrayBuffer = async () => {
      window.reads++;
      throw new Error("unexpected read");
    };
  });
  for (const [name, limit, notice] of [
    ["too-big.md", 2, "Markdown"],
    ["too-big.docx", 20, "20 MB"],
  ]) {
    await page.evaluate(
      ([name, limit]) => {
        const transfer = new DataTransfer();
        transfer.items.add(
          new File([new Uint8Array(limit * 2 ** 20 + 1)], name),
        );
        window.dispatchEvent(
          new DragEvent("drop", {
            dataTransfer: transfer,
            bubbles: true,
            cancelable: true,
          }),
        );
      },
      [name, limit],
    );
    await expect(page.locator("#projectsNote")).toContainText(notice);
  }
  expect(await page.evaluate(() => window.reads)).toBe(0);
  await expect(page.locator("#projectList button")).toHaveCount(0);
});

test("keyboard help lists both language editions and preserves a sample across a language switch", async ({
  page,
}) => {
  await start(page);
  await page.locator("#quickGuide").press("Enter");
  await page.locator("#guide-steps").press("Enter");
  const lessons = page.locator(".school nav");
  await expect(lessons.locator("button")).toHaveCount(11);
  await expect(lessons).toContainText("Bring a copy back");
  await page.locator("#guide-words").press("Enter");
  const help = page.locator(".handbookPart.words");
  await expect(help).toBeVisible();
  await expect(help).toContainText("up to 20 MB");
  await expect(help).toContainText("Working copy");
  await page.keyboard.press("Escape");
  await page.locator("#plan").press("Enter");
  await expect(page.locator("#writing")).toContainText("solar power");
  const original = await read(page);
  await useFrench(page);
  await page.locator("#quickGuide").press("Enter");
  await expect(lessons).toContainText("Recevoir une copie");
  await expect(help).toContainText("Copie de travail");
  await expect(help).toContainText("jusqu’à 20 Mo");
  await page.keyboard.press("Escape");
  expect(await read(page)).toBe(original);
});

test("a new deployment waits for the writer", async ({ page }) => {
  await page.route("**/version.txt", (route) =>
    route.fulfill({ body: "b".repeat(64) }),
  );
  await start(page);
  await expect(page.locator("#upgrade")).toContainText("new version");
  await useFrench(page);
  await expect(page.locator("#upgrade")).toContainText("nouvelle version");
  await page.locator("#upgrade").getByText("Plus tard").click();
  await page.evaluate(() =>
    document.dispatchEvent(new Event("visibilitychange")),
  );
  await expect(page.locator("#upgrade")).toHaveCount(0);
});
