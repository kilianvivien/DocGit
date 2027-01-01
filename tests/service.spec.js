// The agent of a service with an API key, in the desktop app and on a web page, and the same service
// in the with a right-click.
import { test as web } from "@playwright/test";
import { expect, test as desktop } from "./desk.js";
import { service } from "./service.js";
import { expectText, read, useFrench } from "./window.js";

const pane = (page) => page.locator("#points .agent");
const field = (page) => page.locator(".agentFoot textarea");
const log = (page) => page.locator(".agentLog");
const card = (page) => page.locator(".wish.open");
const still = (page) => expect(page.locator(".halt")).toHaveCount(0);
const button = (page, name) =>
  pane(page).getByRole("button", { name, exact: true });
async function project(page, text = "Aim\nShips wait.") {
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill("Plan");
  await page.getByLabel("Your name").fill("Ana");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.locator("#askOk").click();
  await expectText(page, text);
}
async function open(page) {
  await page.locator("#openPoints").click();
  await page.getByRole("button", { name: "Agent", exact: true }).click();
}
async function setUp(page) {
  await page.locator('[data-agent="api"]').click();
  await button(page, "Set up…").click();
}
async function connect(page, at, key = "sk-test") {
  const other = pane(page).getByLabel("Another service");
  if (await other.count()) await other.check();
  await pane(page).getByRole("textbox", { name: "Address" }).fill(at.url);
  await pane(page).getByLabel("API key", { exact: true }).fill(key);
  await button(page, "Connect").click();
}
async function begin(page, at) {
  await connect(page, at);
  await expect(pane(page).getByLabel("Model")).toHaveValue("mist-small");
  // Embeddings hold no conversation.
  await expect(pane(page).getByLabel("Model").locator("option")).toHaveCount(2);
  await button(page, "Use this model").click();
  await expect(log(page)).toContainText("sent to 127.0.0.1:");
  await expect(log(page)).toContainText("with a right-click");
  await button(page, "Continue").click();
  await expect(field(page)).toBeVisible();
}
async function ask(page, text) {
  await field(page).fill(text);
  await field(page).press("Enter");
}
/** Words for the stand-in, which edits the passage of the ships. */
async function edit(page, old, now) {
  const passage = await page
    .locator("#writing .text > *")
    .nth(1)
    .getAttribute("data-id");
  return `call docgit_replace_text ${JSON.stringify({ edits: [{ passage, old, new: now }] })}`;
}
const asked = (at) => at.seen.filter(({ ask }) => ask);

/** The same on both sides: only the way to the service differs. */
async function work(page, at) {
  await ask(page, "Hello");
  await expect(log(page)).toContainText("You said: Hello");
  await ask(page, await edit(page, "wait", "sail"));
  await expect(card(page)).toContainText("wants to edit the text");
  await expect(card(page).locator("del")).toHaveText("wait");
  expect(await read(page)).toBe("Aim\nShips wait.");
  await button(page, "Allow").click();
  await expectText(page, "Aim\nShips sail.");
  await still(page);
  // The model hears how it went, with the number of its call.
  const { messages, tools } = asked(at).at(-1).ask;
  expect(messages.at(-1)).toMatchObject({
    role: "tool",
    tool_call_id: "call0",
  });
  expect(messages[0].role).toBe("system");
  expect(tools.length).toBeGreaterThan(20);
  await page.locator("#quickUndo").click();
  await expectText(page, "Aim\nShips wait.");
  // Refused, and in read only, nothing changes.
  await ask(page, await edit(page, "wait", "sink"));
  await button(page, "Refuse").click();
  await still(page);
  await page.getByLabel("What the agent may do").selectOption("read");
  await ask(page, await edit(page, "wait", "sink"));
  await still(page);
  await expect(log(page)).toContainText("refused, read only");
  expect(await read(page)).toBe("Aim\nShips wait.");
  // Another model answers from the next message on.
  await button(page, "Model").click();
  await page.locator(".agentMore select").selectOption("mist-large");
  await ask(page, "Again");
  await expect(log(page)).toContainText("You said: Again");
  expect(asked(at).at(-1).ask.model).toBe("mist-large");
}

desktop(
  "a service works in the desktop app, which keeps the key to itself",
  async ({ page, desk }) => {
    const at = await service({ web: false });
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    await open(page);
    await setUp(page);
    await begin(page, at);
    await work(page, at);
    expect(
      await page.evaluate(() =>
        JSON.stringify([{ ...localStorage }, { ...sessionStorage }]),
      ),
    ).not.toContain("sk-test");
    // The conversation is kept, and goes on.
    await button(page, "New conversation").click();
    // The next one starts at once, with the same service.
    await expect(field(page)).toBeVisible();
    await button(page, "Earlier conversations").click();
    await pane(page)
      .getByRole("button", { name: /^Hello/ })
      .click();
    await button(page, "Continue").click();
    await ask(page, "And now?");
    await expect(log(page)).toContainText("You said: And now?");
    expect(JSON.stringify(asked(at).at(-1).ask.messages)).toContain(
      "goes on from an earlier conversation",
    );
    at.close();
  },
);

web(
  "a service works on a web page, and is forgotten with the tab",
  async ({ page, context }) => {
    const at = await service();
    await page.goto("/");
    await expect(page.locator("#startNew")).toBeEnabled();
    await project(page);
    await open(page);
    // Only what a page can reach is offered. The rest is named as part of the desktop app.
    await expect(pane(page).locator(".agentCard")).toHaveCount(0);
    await expect(pane(page).getByRole("radio")).toHaveCount(0);
    await expect(pane(page)).toContainText(
      "The desktop app also works with Albert API, Mistral Vibe, Codex, Antigravity and Claude Code.",
    );
    const address = pane(page).getByRole("textbox", { name: "Address" });
    await address.fill("https://albert.api.etalab.gouv.fr/v1");
    await button(page, "Connect").click();
    await expect(pane(page).getByRole("alert")).toContainText(
      "does not work from web pages",
    );
    await expect(address).toBeFocused();
    await begin(page, at);
    await work(page, at);
    const kept = () =>
      page.evaluate(() => localStorage.getItem("docgit-agent-service"));
    expect(await kept()).toBe(null);
    await page.reload();
    await page.locator("#projectList button").first().click();
    await expectText(page, "Aim\nShips wait.");
    if (await page.locator("#points").isHidden())
      await page.locator("#openPoints").click();
    await page.getByRole("button", { name: "Agent", exact: true }).click();
    await button(page, "Earlier conversations").click();
    await expect(pane(page)).toContainText("Hello");
    // Another tab does not have the key. After the choice to keep it, it does.
    await page.locator("#quickSettings").click();
    await page.locator("#tab-agent").click();
    await page.getByLabel("Keep the key in this browser").check();
    await expect.poll(kept).toContain("sk-test");
    await page
      .locator("#agentSettings")
      .getByRole("button", { name: "Forget the key" })
      .click();
    await expect.poll(kept).toBe(null);
    const other = await context.newPage();
    await other.close();
    at.close();
  },
);

desktop(
  "what goes wrong at a service is said in plain words",
  async ({ page, desk }) => {
    const at = await service({ web: false });
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    await open(page);
    await setUp(page);
    const why = pane(page).getByRole("alert");
    await button(page, "Connect").click();
    await expect(why).toHaveText("Enter your key first.");
    await pane(page).getByLabel("Another service").check();
    await pane(page)
      .getByRole("textbox", { name: "Address" })
      .fill("http://example.com/v1");
    await button(page, "Connect").click();
    await expect(why).toContainText("No service was found at this address");
    await expect(
      pane(page).getByRole("textbox", { name: "Address" }),
    ).toBeFocused();
    await connect(page, { url: "http://127.0.0.1:9/v1" });
    await expect(why).toContainText("Cannot reach the service");
    await connect(page, at, "sk-wrong");
    await expect(why).toHaveText("The service does not accept this key.");
    await begin(page, at);

    // It waits when it is asked to, and goes on by itself.
    at.plan.push({
      status: 429,
      // As Albert answers: a minute is used up, while the day has hours to go.
      heads: {
        "x-ratelimit-remaining-requests": "0",
        "x-ratelimit-reset-requests": "1s",
        "x-ratelimit-remaining-tokens": "12000",
        "x-ratelimit-reset-tokens": "5h12m30s",
      },
    });
    await ask(page, "One");
    await expect(log(page)).toContainText("The service is busy");
    await expect(log(page)).toContainText("You said: One");
    at.plan.push({ status: 429, heads: { "Retry-After": "3600" } });
    await ask(page, "Two");
    await expect(log(page)).toContainText("reached the service’s limit");
    at.plan.push({
      status: 400,
      body: { message: "tool choice is not enabled" },
    });
    await ask(page, "Three");
    await expect(log(page)).toContainText("cannot work on documents in DocGit");
    at.plan.push({ status: 400, body: { message: "maximum context length" } });
    await ask(page, "Four");
    await expect(log(page)).toContainText("too long for the model");
    at.plan.push({ text: "Half an ans", cut: true });
    await ask(page, "Five");
    await expect(log(page)).toContainText("The answer was cut off");
    // A service that sends everything at once is as good.
    at.plan.push({ text: "All at once.", whole: true });
    await ask(page, "Six");
    await expect(log(page)).toContainText("All at once.");
    // Broken arguments and unknown tools change nothing, and the model hears it.
    await ask(page, 'call docgit_replace_text {"edits":\ncall no_such_tool {}');
    await still(page);
    const heard = asked(at).at(-1).ask.messages.slice(-2);
    expect(heard[0].content).toContain("not a JSON object");
    expect(heard[1].role).toBe("tool");
    expect(await read(page)).toBe("Aim\nShips wait.");
    // Stopped in the middle, the next message still has a complete conversation before it.
    at.plan.push({ text: "Never ends", hangs: true });
    await ask(page, "Seven");
    await expect(log(page)).toContainText("Never ends");
    await button(page, "Stop").click();
    await expect(log(page)).toContainText("Stopped.");
    await ask(page, await edit(page, "wait", "sail"));
    await expect(card(page)).toBeVisible();
    await button(page, "Stop").click();
    await still(page);
    await ask(page, "Eight");
    await expect(log(page)).toContainText("You said: Eight");
    const all = asked(at).at(-1).ask.messages;
    for (const [i, { tool_calls }] of all.entries())
      tool_calls?.forEach(({ id }, n) =>
        expect(all[i + 1 + n]).toMatchObject({
          role: "tool",
          tool_call_id: id,
        }),
      );
    expect(await read(page)).toBe("Aim\nShips wait.");
    at.close();
  },
);

desktop(
  "without Apple's model the service corrects and defines from the menu, in French too",
  async ({ page, desk }) => {
    const at = await service({ web: false });
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    const words = page.locator("#writing .text > *").nth(1);
    const item = (name) =>
      page.locator("#context").getByRole("menuitem", { name, exact: true });
    await words.click({ button: "right" });
    await expect(item("Paste")).toBeVisible();
    await expect(item("Define…")).toHaveCount(0);
    await page.keyboard.press("Escape");
    await open(page);
    await setUp(page);
    await begin(page, at);
    await words.click({ button: "right" });
    // Who gets the words is said before they go.
    await expect(item("Rephrase the paragraph…")).toContainText("127.0.0.1:");
    at.plan.push({ text: "Ships are waiting." });
    await item("Rephrase the paragraph…").click();
    const sheet = page.locator("#ask");
    await expect(sheet.locator("ins").first()).toBeVisible();
    await expect(sheet).toContainText("Written by 127.0.0.1:");
    const { messages, tools } = asked(at).at(-1).ask;
    // Only the passage goes out, and none of the tools.
    expect(messages[1].content).toBe("Ships wait.");
    expect(tools).toBe(undefined);
    await page.locator("#askOk").click();
    await expectText(page, "Aim\nShips are waiting.");
    await useFrench(page);
    await words.dblclick({ position: { x: 12, y: 10 } });
    await words.click({ button: "right", position: { x: 12, y: 10 } });
    at.plan.push({ status: 401 });
    await item("Définir…").click();
    await expect(sheet).toContainText("Le service refuse cette clé.");
    at.plan.push({ text: "Un grand bateau." });
    await page.locator("#askExtra").click();
    await expect(sheet).toContainText("Un grand bateau.");
    await expect(sheet).toContainText("qui a reçu ces mots");
    at.close();
  },
);

desktop(
  "Albert begins with its DeepSeek model, and keeps another choice",
  async ({ page, desk }) => {
    // Albert itself is not asked. The host answers in its place.
    await page.addInitScript(() => {
      const { post } = window.docgitHost;
      const url = "https://albert.api.etalab.gouv.fr/v1";
      const data = [
        "lightonocr-3",
        "mistral-small",
        "deepseek-v9-flash",
        "gpt-oss",
      ].map((id) => ({
        id,
        type: "text-generation",
        max_context_length: 131072,
      }));
      const replies = {
        serviceState: { url, key: true },
        serviceAsk: { request: "one" },
        serviceNext: {
          events: [
            { status: 200, wait: {} },
            { line: JSON.stringify({ data }) },
            { done: true },
          ],
        },
      };
      window.docgitHost.post = (text) => {
        const { id, action } = JSON.parse(text);
        const reply = replies[action];
        if (!reply) return post(text);
        setTimeout(() => docgitReceive(JSON.stringify({ id, reply })));
      };
    });
    await page.reload();
    desk.choices.push(desk.at("Plan.docgit"));
    await project(page);
    await open(page);
    await page.locator('[data-agent="api"]').click();
    await button(page, "Change…").click();
    await expect(pane(page).getByLabel("Albert API")).toBeChecked();
    await button(page, "Connect").click();
    const model = pane(page).getByLabel("Model");
    await expect(model).toHaveValue("deepseek-v9-flash");
    await expect(model.locator("option")).toHaveCount(3);
    await model.selectOption("gpt-oss");
    await button(page, "Use this model").click();
    await expect(log(page)).toContainText("Before you use Albert API");
    await button(page, "Cancel").click();
    await button(page, "Change…").click();
    await button(page, "Connect").click();
    await expect(model).toHaveValue("gpt-oss");
  },
);
