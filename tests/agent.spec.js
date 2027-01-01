// The agent beside the text, over the real desktop host and a stand-in for the agent's program.
import { readFileSync } from "node:fs";
import { expect, test } from "./desk.js";
import { choose, expectText, read, useFrench } from "./window.js";

const field = (page) => page.locator(".agentFoot textarea");
const log = (page) => page.locator(".agentLog");
const card = (page) => page.locator(".wish.open");
async function start(page, desk, text = "Aim\nShips wait.") {
  desk.choices.push(desk.at("Plan.docgit"));
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill("Plan");
  await page.getByLabel("Your name").fill("Ana");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.locator("#askOk").click();
  await expectText(page, text);
  await page.locator("#openPoints").click();
  await page.getByRole("button", { name: "Agent", exact: true }).click();
  await page.getByRole("button", { name: "Start", exact: true }).click();
  await page.getByRole("button", { name: "Continue", exact: true }).click();
  await expect(field(page)).toBeVisible();
}
async function ask(page, text) {
  await field(page).fill(text);
  await field(page).press("Enter");
}
const allow = (page) =>
  page.getByRole("button", { name: "Allow", exact: true }).click();
const still = (page) => expect(page.locator(".halt")).toHaveCount(0);

test("an agent edits, commits and compares, and each step can be undone", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await ask(
    page,
    'call docgit_replace_text {"edits":[{"passage":"@Ships","old":"wait","new":"sail"}]}',
  );
  await expect(card(page)).toContainText("Mistral Vibe wants to edit the text");
  await expect(card(page).locator("del")).toHaveText("wait");
  await expect(card(page).locator("ins")).toHaveText("sail");
  expect(await read(page)).toBe("Aim\nShips wait.");
  await allow(page);
  await expectText(page, "Aim\nShips sail.");
  await still(page);
  await page.locator("#quickUndo").click();
  await expectText(page, "Aim\nShips wait.");
  await page.locator("#quickRedo").click();
  await expectText(page, "Aim\nShips sail.");

  await page.getByLabel("What the agent may do").selectOption("edit");
  await ask(
    page,
    [
      'call docgit_commit {"message":"Ships sail"}',
      'call docgit_create_branch {"name":"other"}',
      'call docgit_insert {"passages":[{"style":"heading1","text":"Port"},{"text":"It is open."}]}',
      'call docgit_commit {"message":"Port"}',
      'call docgit_compare {"from":"main","to":"other","show":true}',
    ].join("\n"),
  );
  await still(page);
  // The history is on the page, and the conversation stays beside it.
  await expect(page.locator("#showTracks")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.locator("#changed")).toContainText("It is open.");
  await expect(log(page)).toContainText("{+It is open.+}");
  await expect(page.locator("#tracks")).toContainText("Mistral Vibe");
  await ask(
    page,
    'call docgit_switch_branch {"name":"main"}\ncall docgit_merge {"branches":["other"],"message":"Bring the port"}',
  );
  await still(page);
  await page.locator("#write").click();
  await expectText(page, "Aim\nShips sail.\nPort\nIt is open.");
  // A merge is undone like anything else.
  await expect(page.locator("#undo")).toHaveText("Undo merge");
  await page.locator("#quickUndo").click();
  // As the product defines it, the merged words stay, uncommitted.
  await expect(page.locator("#saved")).toContainText("not committed");
  await page.locator("#quickRedo").click();
  await expect(page.locator("#saved")).toContainText("all committed");
});

test("a refused, forbidden or late answer changes nothing", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  const edit = 'call docgit_insert {"passages":[{"text":"New words."}]}';
  await ask(page, edit);
  await page.getByRole("button", { name: "Refuse", exact: true }).click();
  await expect(log(page)).toContainText("did not allow this");
  await page.getByLabel("What the agent may do").selectOption("read");
  await ask(page, edit);
  await expect(log(page)).toContainText("read only, so nothing was changed");
  expect(await read(page)).toBe("Aim\nShips wait.");
  // What it reads needs no question.
  await ask(page, "call docgit_status");
  await expect(log(page)).toContainText('"branch"');
  // Deleting a branch asks, whatever was allowed before.
  await page.getByLabel("What the agent may do").selectOption("edit");
  await ask(
    page,
    'call docgit_create_branch {"name":"other"}\ncall docgit_delete_branch {"name":"main"}',
  );
  await expect(card(page)).toContainText("delete a branch");
  await expect(
    page.getByRole("button", { name: "Allow all changes" }),
  ).toHaveCount(0);
  await page.getByRole("button", { name: "Refuse", exact: true }).click();
  await still(page);
  await expect(page.locator("#branchList")).toContainText("main");
});

test("an answer after the agent has stopped waiting still counts", async ({
  desk,
  page,
}) => {
  await page.clock.install();
  await start(page, desk);
  await ask(page, 'call docgit_insert {"passages":[{"text":"New words."}]}');
  await expect(card(page)).toBeVisible();
  await page.clock.runFor(52_000);
  await expect(log(page)).toContainText("The agent stopped waiting");
  await allow(page);
  await expectText(page, "Aim\nShips wait.\nNew words.");
  await expect(log(page)).toContainText("has now allowed docgit_insert");
});

for (const late of [false, true])
  test(
    "a changed passage needs a fresh approval, late = " + late,
    async ({ page, desk }) => {
      if (late) await page.clock.install();
      await start(page, desk);
      await ask(page, 'call docgit_delete {"passages":["@Ships"]}');
      await expect(card(page).locator("del")).toHaveText("Ships wait.");
      if (late) await page.clock.runFor(52000);
      await page.locator("#writing .text p").last().click();
      await page.keyboard.press("End");
      await page.keyboard.type(" Revised");
      await allow(page);
      await expect(card(page)).toContainText("Read this request again");
      await expect(card(page).locator("del")).toHaveText("Ships wait. Revised");
      await expectText(page, "Aim\nShips wait. Revised");
      await allow(page);
      await expectText(page, "Aim");
    },
  );

test("tools of the agent itself always ask, whatever their title says", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await page.getByLabel("What the agent may do").selectOption("edit");
  await ask(page, "own rm -rf /");
  await expect(card(page)).toContainText("wants to use its own tool");
  await expect(card(page)).toContainText("rm -rf /");
  await page.getByRole("button", { name: "Refuse", exact: true }).click();
  await expect(log(page)).toContainText("[own] no");
});

test("suggestions and comments of the agent are signed, and can be undone", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await page.getByLabel("What the agent may do").selectOption("edit");
  await ask(
    page,
    [
      'call docgit_suggest {"suggestions":[{"passage":"@Ships","old":"wait","new":"sail","why":"Shorter."}]}',
      'call docgit_comment {"passage":"@Aim","text":"Which aim?"}',
      'call docgit_comment {"passage":"@Aim","words":"nowhere","text":"Lost"}',
    ].join("\n"),
  );
  await expect(log(page)).toContainText("[docgit_comment] failed");
  await still(page);
  await page.getByRole("button", { name: "Comments", exact: true }).click();
  await expect(page.locator(".thread")).toHaveCount(2);
  await expect(page.locator(".thread").first()).toContainText(
    "Mistral Vibe (for Ana)",
  );
  // The person still signs with their own name.
  expect(await page.evaluate(() => localStorage.getItem("docgit-name"))).toBe(
    "Ana",
  );
  await page.locator("#quickUndo").click();
  await expect(page.locator(".thread")).toHaveCount(1);
  await page.locator("#quickRedo").click();
  await expect(page.locator(".thread")).toHaveCount(2);
});

test("a conversation is stopped, queued, kept, continued and deleted", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await ask(
    page,
    "say **Bold** <img src=x onerror=alert(1)> [here](javascript:alert)\nwait",
  );
  await expect(log(page).locator(".answer strong")).toHaveText("Bold");
  await expect(log(page).locator("img, a")).toHaveCount(0);
  await page.locator(".halt").click();
  await expect(log(page)).toContainText("Stopped.");
  await page.getByRole("button", { name: "New conversation" }).click();
  await page.getByRole("button", { name: "Earlier conversations" }).click();
  await page.locator(".pastRow").click();
  await expect(field(page)).toBeHidden();
  await page.getByRole("button", { name: "Continue", exact: true }).click();
  await ask(page, "context");
  await expect(log(page)).toContainText("goes on from an earlier conversation");
  await expect(log(page)).toContainText(
    "Person: say **Bold**".replaceAll("*", ""),
  );
  await ask(page, "end");
  await expect(log(page)).toContainText("The agent has stopped");
  await page.getByRole("button", { name: "Earlier conversations" }).click();
  await expect(page.locator(".pastRow")).toHaveCount(1);
  await page.getByRole("button", { name: "Delete all" }).click();
  await page.getByRole("button", { name: "Delete them all?" }).click();
  await expect(log(page)).toContainText("No earlier conversation");
});

test("the model is chosen, and the selection goes along", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await page.getByRole("button", { name: "Model", exact: true }).click();
  await page.locator(".agentMore select").selectOption("large");
  await page
    .locator("#writing .text")
    .getByText("wait")
    .dblclick({ position: { x: 60, y: 10 } });
  await expect(page.locator(".chip")).toContainText("wait");
  await ask(page, "context");
  await expect(log(page)).toContainText("selected in the passages");
  await expect(page.locator(".you blockquote")).toHaveText(/wait/);
});

test("the settings hold the agent, in French and with the keyboard", async ({
  desk,
  page,
}) => {
  await useFrench(page);
  await page.locator("#quickSettings").click();
  await page.locator("#tab-general").focus();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowDown");
  await expect(page.locator("#tab-agent")).toBeFocused();
  await expect(page.locator("#agentSettings")).toContainText(
    "service dont vous utilisez la clé",
  );
  const vibe = page.locator('.agentList [data-agent="vibe"]');
  await expect(vibe).toContainText("Installé");
  await expect(page.locator('.agentList [data-agent="agy"]')).toContainText(
    "Non installé",
  );
  // A file that is no program is not taken.
  await vibe.locator("summary").click();
  desk.choices = ["/etc/hostname"];
  await vibe.getByRole("button", { name: "Choisir le programme…" }).click();
  await expect(vibe).toContainText("n’a pas pu démarrer");
  await page.locator("#agentAccess").selectOption("read");
  await page.locator("#agentUse").uncheck();
  await page.keyboard.press("Escape");
  desk.choices.push(desk.at("Plan.docgit"));
  await page.locator("#startNew").click();
  await page.getByLabel("Titre", { exact: true }).fill("Plan");
  await page.getByLabel("Votre nom").fill("Ana");
  await page.locator("#askOk").click();
  await page.locator("#openPoints").click();
  await expect(page.locator(".tab")).toHaveCount(3);
  await page.locator("#quickSettings").click();
  await page.locator("#tab-agent").click();
  await page.locator("#agentUse").check();
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Agent", exact: true }).click();
  await page.getByRole("button", { name: "Commencer" }).click();
  await expect(log(page)).toContainText("Avant d’utiliser Mistral Vibe");
  await page.getByRole("button", { name: "Continuer" }).click();
  await expect(page.getByLabel("Ce que l’agent peut faire")).toHaveValue(
    "read",
  );
});

test("an agent settles a point only after the person agrees", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await page.getByLabel("What the agent may do").selectOption("edit");
  const change = (to) =>
    `call docgit_replace_text {"edits":[{"passage":"@Ships","old":"wait","new":"${to}"}]}\ncall docgit_commit {"message":"${to}"}`;
  await ask(
    page,
    `call docgit_create_branch {"name":"other"}\n${change("sail")}\ncall docgit_switch_branch {"name":"main"}\n${change("sink")}\ncall docgit_merge {"branches":["other"],"message":"Merge"}`,
  );
  await still(page);
  await expect(page.locator('.tab[data-view="points"] .count')).toHaveText("1");
  // The tabs are icons, in one low row, and still have their names.
  await expect(
    page.getByRole("button", { name: "Points", exact: true }),
  ).toBeVisible();
  const row = await page.locator(".reviewNav").boundingBox();
  expect(row.height).toBeLessThan(44);
  const point =
    'call docgit_decide_point {"point":"@Ships","action":"propose","wording":"Ships sail at dawn."}';
  await ask(page, point);
  await expect(card(page)).toContainText("decide a point");
  await expect(card(page)).toContainText("Ships sail at dawn.");
  await allow(page);
  await expectText(page, "Aim\nShips sail at dawn.");
  await still(page);
  await ask(page, "call docgit_undo");
  await expectText(page, "Aim\nShips wait.");
});

test("an agent reads and edits a text of 30,000 words to its end", async ({
  desk,
  page,
}) => {
  test.setTimeout(90_000);
  const names = "harbour ferry tide crew ticket winter port quay storm fare";
  const some = names.split(" ");
  const lines = [];
  for (let section = 0; section < 100; section++) {
    const n = String(section).padStart(2, "0");
    lines.push(`Section ${n}`);
    for (let part = 0; part < 10; part++) {
      const words = Array.from(
        { length: 28 },
        (_, i) => some[(section * 7 + part * 3 + i * i) % some.length],
      );
      lines.push(`Clause${n}${part} ${words.join(" ")} end.`);
    }
  }
  const text = lines.join("\n");
  expect(text.split(/\s+/).length).toBeGreaterThanOrEqual(30_000);
  await start(page, desk, text);
  await page.getByLabel("What the agent may do").selectOption("edit");

  // Every part is small, and together they are the whole text, each passage once.
  await ask(page, "all docgit_read {}");
  await expect(log(page)).toContainText(
    /\[docgit_read\] 1100 items, 1100 apart, small, \d+ parts/,
  );
  await ask(page, 'all docgit_find {"words":"ferry"}');
  await expect(log(page)).toContainText(
    /\[docgit_find\] (\d{3,4}) items, \1 apart, small, \d+ parts/,
  );

  // A hundred titles become headings in one step, and give the way through the text.
  const titles = lines.filter((line) => line.startsWith("Section"));
  await ask(
    page,
    `call docgit_set_style ${JSON.stringify({
      passages: titles.map((title) => "@" + title),
      style: "heading1",
    })}`,
  );
  const headings = page.locator("#writing .text h2");
  await expect(headings).toHaveCount(100, { timeout: 30_000 });
  await still(page);
  await ask(page, 'all docgit_read {"outline":true}');
  await expect(log(page)).toContainText(
    "[docgit_read] 100 items, 100 apart, small, 1 parts",
  );
  await ask(page, 'call docgit_read {"section":"@Section 57"}');
  await expect(log(page)).toContainText("Clause579");
  await ask(page, 'call docgit_commit {"message":"Headings"}');
  await still(page);

  // The same edit in every section is one step to undo, and is compared to its end.
  const edits = titles.map((title) => ({
    passage: "@" + title.replace("Section ", "Clause") + "9",
    old: "end.",
    new: "finished. " + "More words follow here. ".repeat(20).trim(),
  }));
  await ask(page, `call docgit_replace_text ${JSON.stringify({ edits })}`);
  await expect(page.locator("#writing .text")).toContainText(
    /Clause999 .* finished\./,
    { timeout: 30_000 },
  );
  await still(page);
  await ask(page, "all docgit_changes {}");
  await expect(log(page)).toContainText(
    /\[docgit_changes\] 100 items, 100 apart, small, [2-9] parts/,
  );
  await ask(page, 'all docgit_compare {"from":"last"}');
  await expect(log(page)).toContainText("[docgit_compare] 100 items");
  await ask(
    page,
    `call docgit_comment ${JSON.stringify({ passage: "@Clause999", text: "Is this the last one?" })}`,
  );
  await ask(page, "all docgit_comments {}");
  await expect(log(page)).toContainText("[docgit_comments] 1 items");
  await still(page);
  await page.locator("#quickUndo").click();
  await page.locator("#quickUndo").click();
  await expectText(page, text);
});

test("a menu of the system opens and closes the agent", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  const entry = () => desk.chrome.commands["points:agent"];
  await expect.poll(entry).toEqual({ on: true, pressed: true, text: "Agent" });
  await desk.command("points:agent");
  await expect(field(page)).toBeHidden();
  await expect.poll(() => entry().pressed).toBe(false);
  await desk.command("points:agent");
  await expect(field(page)).toBeFocused();
  // Another tab, then the history: the entry follows what is on screen.
  await page.getByRole("button", { name: "Points", exact: true }).click();
  await expect.poll(() => entry().pressed).toBe(false);
  await desk.command("points:columns");
  await expect(page.locator("#points")).toHaveClass(/full/);
  await desk.command("points:agent");
  await expect(field(page)).toBeFocused();
  await desk.command("points:agent");
  // Without agents, the entry is grey and does nothing.
  await page.locator("#quickSettings").click();
  await page.locator("#tab-agent").click();
  await page.locator("#agentUse").uncheck();
  await page.keyboard.press("Escape");
  await expect.poll(() => entry().on).toBe(false);
  await desk.command("points:agent");
  await expect(page.locator("#points")).toBeHidden();
});

/** The agent of the person, outside of DocGit: it knows only the command that the pane shows. */
async function outsider(page) {
  const add = page.locator(".setUp code", { hasText: "claude mcp add" });
  const command = await add.textContent();
  const [, url] = command.match(/docgit (http:\/\/127\.0\.0\.1:\d+\/mcp) /);
  const [, key] = command.match(/"Authorization: (Bearer \w+)"$/);
  let id = 0;
  const post = (method, params, authorization = key) =>
    fetch(url, {
      method: "POST",
      headers: { authorization, "content-type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params }),
    });
  const call = async (name, given = {}) => {
    const reply = await post("tools/call", { name, arguments: given });
    const { result, error } = await reply.json();
    return error ? error.message : result.content[0].text;
  };
  return { url, key, post, call };
}
/** Nothing listens any more, and a connection that was open before is told so. */
const gone = (post) =>
  post("tools/list", {}).then(
    ({ status }) => status === 404,
    () => true,
  );
async function connect(page, desk) {
  desk.choices.push(desk.at("Plan.docgit"));
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill("Plan");
  await page.getByLabel("Your name").fill("Ana");
  await page
    .getByLabel("Text", { exact: true })
    .fill("Aim\nShips wait at the pier.");
  await page.locator("#askOk").click();
  await expectText(page, "Aim\nShips wait at the pier.");
  await page.locator("#openPoints").click();
  await page.getByRole("button", { name: "Agent", exact: true }).click();
  await page.locator('[data-agent="claude"]').click();
  await page.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(log(page)).toContainText("is sent to Anthropic");
  await expect(log(page)).toContainText("DocGit cannot see or control them");
  await page.getByRole("button", { name: "Continue", exact: true }).click();
  return outsider(page);
}
const wordsOf = async (call, word) => {
  const { passages } = JSON.parse(await call("docgit_read"));
  return passages.find(({ text }) => text.includes(word)).id;
};

test("Claude Code connects from outside, and its changes are asked and signed", async ({
  desk,
  page,
}) => {
  const { post, call } = await connect(page, desk);
  await expect(field(page)).toBeHidden();
  await expect.poll(() => desk.chrome.agent).toBe("waits");
  expect((await post("initialize", {}, "Bearer wrong")).status).toBe(401);
  await expect(log(page)).toContainText("Waiting for Claude Code");
  const hello = await (
    await post("initialize", { clientInfo: { name: "claude-code" } })
  ).json();
  // Claude Code shows its model no more than this of the instructions.
  expect(hello.result.instructions.length).toBeLessThan(2000);
  await expect(log(page)).toContainText("Claude Code is connected");
  await expect.poll(() => desk.chrome.agent).toBe("here");
  expect(await call("docgit_guide", { topic: "basics" })).toContain("Passage");

  const passage = await wordsOf(call, "Ships");
  const edit = (word) =>
    call("docgit_replace_text", {
      edits: [{ passage, old: "wait", new: word }],
    });
  let said = edit("sail");
  await expect(card(page)).toContainText("Claude Code wants to edit the text");
  await expect.poll(() => desk.chrome.agent).toBe("asks");
  // From the menu bar of the Mac, which only ever opens it.
  await desk.command("points:agent:show");
  await expect(card(page)).toBeVisible();
  await page.getByRole("button", { name: "Refuse", exact: true }).click();
  expect(await said).toContain("did not allow this");
  said = edit("sail");
  await allow(page);
  await said;
  await expectText(page, "Aim\nShips sail at the pier.");

  await page.getByLabel("What the agent may do").selectOption("edit");
  await call("docgit_commit", { message: "Ships sail" });
  await call("docgit_show", { view: "tracks" });
  await expect(page.locator("#tracks")).toContainText("Claude Code");
  await page.locator("#write").click();

  await page.getByRole("button", { name: "Disconnect", exact: true }).click();
  await expect(log(page)).toContainText("can no longer reach this project");
  expect(await gone(post)).toBe(true);
  await expect.poll(() => desk.chrome.agent).toBe("");
});

test("a late answer reaches Claude Code with its next call, and a new key shuts out the old one", async ({
  desk,
  page,
}) => {
  await page.clock.install();
  const first = await connect(page, desk);
  await first.post("initialize", { clientInfo: { name: "claude-code" } });
  await page.clock.runFor(1000);
  const said = first.call("docgit_insert", {
    passages: [{ text: "New words." }],
  });
  await expect(async () => {
    await page.clock.runFor(300);
    await expect(card(page)).toBeVisible({ timeout: 200 });
  }).toPass();
  await page.clock.runFor(52_000);
  expect(await said).toContain("has not answered yet");
  await allow(page);
  await expectText(page, "Aim\nShips wait at the pier.\nNew words.");
  await page.clock.resume();
  const { news, answer } = JSON.parse(await first.call("docgit_status"));
  expect(news[0]).toContain("has now allowed docgit_insert");
  expect(answer.title).toBe("Plan");
  expect(JSON.parse(await first.call("docgit_status")).news).toBeUndefined();

  // The address stays when the person connects again, and changes only with a new key.
  await page.getByRole("button", { name: "Disconnect", exact: true }).click();
  await page.getByRole("button", { name: "Connect", exact: true }).click();
  await page.getByText("It does not find DocGit").click();
  const second = await outsider(page);
  expect([second.url, second.key]).toEqual([first.url, first.key]);
  await page.getByRole("button", { name: "Make a new key" }).click();
  await expect(log(page)).toContainText("The address has changed");
  const third = await outsider(page);
  expect(third.key).not.toBe(first.key);
  expect(await gone(first.post)).toBe(true);
  expect((await third.post("tools/list", {}, first.key)).status).toBe(401);
  expect((await third.post("tools/list", {})).status).toBe(200);
});

test("the agent that was chosen starts by itself, and a menu leads to the others", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  const tab = page.getByRole("button", { name: "Agent", exact: true });
  await page.reload();
  await page.locator("#projectList button").first().click();
  await expectText(page, "Aim\nShips wait.");
  // The pane is open as it was left. Nothing starts behind another tab.
  await expect(tab).toBeVisible();
  await expect(field(page)).toBeHidden();
  await tab.click();
  await expect(field(page)).toBeVisible();
  await ask(page, "say Ready");
  await expect(log(page).locator(".answer").last()).toContainText("Ready", {
    timeout: 30000,
  });

  // With the keyboard, to one that is not here. The default does not change for that.
  const pick = page.locator(".agentPick");
  await expect(pick).toHaveText("Mistral Vibe");
  await pick.focus();
  await page.keyboard.press("Enter");
  const menu = page.getByRole("menu", { name: "Your agent" });
  await expect(
    menu.getByRole("menuitemradio", { name: /Mistral Vibe/ }),
  ).toBeFocused();
  await expect(menu.getByRole("menuitemradio", { checked: true })).toHaveCount(
    1,
  );
  await expect(menu).toContainText("Not installed");
  await page.keyboard.press("Escape");
  await expect(pick).toBeFocused();
  await pick.click();
  await menu.getByRole("menuitemradio", { name: /Antigravity/ }).click();
  await expect(log(page)).toContainText("Run these two commands in a terminal");
  await expect(field(page)).toBeHidden();
  const usual = () =>
    page.evaluate(() => localStorage.getItem("docgit-agent-usual"));
  expect(await usual()).toBe("vibe");
  // Opened again, the default is back.
  await page.locator("#openPoints").click();
  await page.locator("#openPoints").click();
  await expect(field(page)).toBeVisible();
  await page.getByRole("button", { name: "Earlier conversations" }).click();
  await expect(page.locator(".pastRow")).toContainText("say Ready");
});

test("a new choice becomes the default, once its owner agreed", async ({
  desk,
  page,
}) => {
  await start(page, desk);
  await page.locator("#quickSettings").click();
  await page.locator("#tab-agent").click();
  const codex = page.locator('.agentList [data-agent="codex"]');
  await codex.locator("summary").click();
  desk.choices.push(new URL("agent/vibe-acp", import.meta.url).pathname);
  await codex.getByRole("button", { name: "Choose the program…" }).click();
  await expect(codex).toContainText("Installed");
  await page.keyboard.press("Escape");
  const usual = () =>
    page.evaluate(() => localStorage.getItem("docgit-agent-usual"));
  const turn = async () => {
    await page.locator(".agentPick").click();
    await page.getByRole("menuitemradio", { name: /Codex/ }).click();
    await expect(log(page)).toContainText("Before you use Codex");
  };
  await turn();
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  expect(await usual()).toBe("vibe");
  await turn();
  await page.getByRole("button", { name: "Continue", exact: true }).click();
  await expect(field(page)).toBeVisible();
  await expect(page.locator(".agentPick")).toHaveText("Codex");
  expect(await usual()).toBe("codex");
  // One that ended does not start again by itself.
  await ask(page, "end");
  await expect(log(page)).toContainText("The agent has stopped");
  await page.locator("#openPoints").click();
  await page.locator("#openPoints").click();
  await expect(log(page)).toContainText("The agent has stopped");
  await page.getByRole("button", { name: "New conversation" }).click();
  await expect(field(page)).toBeVisible();
});

test("a default agent that is gone is said, and none takes its place", async ({
  desk,
  page,
}) => {
  await page.evaluate(() => {
    localStorage.setItem("docgit-agent-usual", "agy");
    localStorage.setItem("docgit-agent-agreed", "agy,vibe");
  });
  desk.choices.push(desk.at("Plan.docgit"));
  await page.locator("#startNew").click();
  await page.getByLabel("Title", { exact: true }).fill("Plan");
  await page.getByLabel("Your name").fill("Ana");
  await page.locator("#askOk").click();
  await page.locator("#openPoints").click();
  await page.getByRole("button", { name: "Agent", exact: true }).click();
  await expect(log(page)).toContainText(
    "cannot find Antigravity, your default agent",
  );
  await expect(field(page)).toBeHidden();
  await page.locator('.agentCard[data-agent="vibe"]').click();
  await page.getByRole("button", { name: "Start", exact: true }).click();
  await expect(field(page)).toBeVisible();
});

test("replacement drafts group dependent changes and undo the selection once", async ({
  page,
  desk,
}) => {
  await start(page, desk, "Aim\nShips wait.\nBoats sail.");
  const edits = [
    { passage: "@Ships", old: "wait", new: "move" },
    { passage: "@Ships", old: "move", new: "leave" },
    { passage: "@Boats", old: "sail", new: "wait" },
    { passage: "@Aim", old: "Aim", new: "Plan" },
  ];
  await ask(page, "call docgit_replace_text " + JSON.stringify({ edits }));
  const box = page.locator(".proposals").last();
  await expect(box.locator("input")).toHaveCount(3);
  await still(page);
  await expectText(page, "Aim\nShips wait.\nBoats sail.");
  await ask(page, "call docgit_read");
  await expect(log(page).locator(".answer").last()).toContainText(
    "Ships leave.",
  );
  await box.locator("input").nth(1).uncheck();
  await box.getByText("Apply selected").click();
  await expectText(page, "Plan\nShips leave.\nBoats sail.");
  await page.locator("#quickUndo").click();
  await expectText(page, "Aim\nShips wait.\nBoats sail.");
});

test("briefing checks a quote against its committed passage", async ({
  page,
  desk,
}) => {
  await start(page, desk);
  const statements = ["Ships wait.", "Ships sail."].map((quote) => ({
    statement: "A claim",
    passage: "@Ships",
    version: "last",
    quote,
  }));
  await ask(page, "call docgit_briefing " + JSON.stringify({ statements }));
  await expect(log(page).locator("blockquote")).toHaveText("Ships wait.");
  await expect(log(page)).toContainText("Unverified source");
  await expectText(page, "Aim\nShips wait.");
});

for (const mixed of [false, true])
  test(
    "twenty " +
      (mixed ? "mixed edits" : "replacements") +
      " survive a resumed conversation, with five refusals and two changed passages",
    async ({ page, desk }) => {
      const lines = Array.from(
        { length: 20 },
        (_, i) => "Item " + (100 + i) + " waits.",
      );
      await start(page, desk, lines.join("\n"));
      const edits = lines.slice(0, mixed ? 12 : 20).map((line) => ({
        passage: "@" + line,
        old: "waits",
        new: "moves",
      }));
      await ask(
        page,
        [
          "call docgit_replace_text " + JSON.stringify({ edits }),
          ...(mixed
            ? [
                "call docgit_set_style " +
                  JSON.stringify({
                    passages: lines.slice(12, 14).map((l) => "@" + l),
                    style: "heading1",
                  }),
                "call docgit_insert " +
                  JSON.stringify({
                    after: "@" + lines[14],
                    passages: [{ text: "Added." }],
                  }),
                "call docgit_delete " +
                  JSON.stringify({
                    passages: lines.slice(15).map((l) => "@" + l),
                  }),
              ]
            : []),
        ].join("\n"),
      );
      const box = page.locator(".proposals").last();
      await expect(box.locator("input")).toHaveCount(20, { timeout: 30000 });
      await still(page);
      for (const i of [1, 3]) {
        await page.locator("#writing .text p").nth(i).click();
        await page.keyboard.press("End");
        await page.keyboard.type(" Revised");
        lines[i] += " Revised";
      }
      await expect(page.locator("#saved")).toHaveText("Saved, not committed");
      await page.reload();
      await page.locator("#projectList button").first().click();
      await expectText(page, lines.join("\n"));
      await page.getByRole("button", { name: "Agent", exact: true }).click();
      await expect(field(page)).toBeVisible();
      await page.getByRole("button", { name: "Earlier conversations" }).click();
      await page.locator(".pastRow").click();
      await page.getByRole("button", { name: "Continue", exact: true }).click();
      await expect(box.locator("input")).toHaveCount(20);
      for (let i = 15; i < 20; i++) await box.locator("input").nth(i).uncheck();
      await box.getByText("Apply selected").click();
      await expect(
        box.getByText("Passage changed. Review it again."),
      ).toHaveCount(2);
      await expectText(page, lines.join("\n"));
      await box.getByText("Apply selected").click();
      await expectText(
        page,
        lines
          .map((l, i) =>
            i < (mixed ? 12 : 15)
              ? l.replace("waits", "moves")
              : i === 14
                ? l + "\nAdded."
                : l,
          )
          .join("\n"),
      );
      await expect(page.locator("#writing .text h2")).toHaveCount(
        mixed ? 2 : 0,
      );
      // A click while the change is being saved is ignored.
      await expect(page.locator("#saved")).toContainText("Saved");
      await page.locator("#quickUndo").click();
      await expectText(page, lines.join("\n"));
    },
  );

test("a compromise enters the comparison table only with permission", async ({
  page,
  desk,
}) => {
  await start(page, desk);
  await ask(
    page,
    'call docgit_propose_row {"row":"first-row","text":"Purpose","reason":"Clarify the heading"}',
  );
  await expect(card(page)).toContainText("Clarify the heading");
  await allow(page);
  await expect(log(page)).toContainText('"chosen":true');
  await still(page);
  await expectText(page, "Aim\nShips wait.");
  await page.locator("#showCompare").click();
  await expect(
    page.locator("section.board .final").filter({ hasText: "Purpose" }),
  ).toHaveCount(1);
});

test("a mixed draft keeps new IDs, dependencies, and a single undo", async ({
  page,
  desk,
}) => {
  const original = "Aim\nShips wait.\nBoats sail.\nEnd.";
  await start(page, desk, original);
  await ask(
    page,
    [
      'call docgit_insert {"draft":true,"after":"@Ships","passages":[{"text":"Port open."}]}',
      'call docgit_replace_text {"edits":[{"passage":"@Port","old":"open","new":"closed"}]}',
      'call docgit_set_style {"passages":["@Port"],"style":"heading1"}',
      'call docgit_format {"formats":[{"passage":"@Port","mark":"strong","words":"closed"}]}',
      'call docgit_move {"passage":"@Boats","before":"@Aim"}',
      'call docgit_delete {"passages":["@End"]}',
      "call docgit_read",
    ].join("\n"),
  );
  const box = page.locator(".proposals").last();
  await expect(box.locator("input")).toHaveCount(3);
  await still(page);
  await expectText(page, original);
  await expect(log(page).locator(".answer").last()).toContainText(
    "Port closed.",
  );
  await box.locator("input").last().uncheck();
  await box.getByText("Apply selected").click();
  await expectText(page, "Boats sail.\nAim\nShips wait.\nPort closed.\nEnd.");
  await expect(page.locator("#writing .text strong")).toContainText("closed");
  // A click while the change is being saved is ignored.
  await expect(page.locator("#saved")).toContainText("Saved");
  await page.locator("#quickUndo").click();
  await expectText(page, original);
});

test("a draft table can be resized, filled and discarded without changing the page", async ({
  page,
  desk,
}) => {
  await start(page, desk);
  await ask(
    page,
    [
      'call docgit_insert {"draft":true,"passages":[{"style":"table","rows":[["Cost","Date"],["20","May"]]}]}',
      'call docgit_edit_table {"cell":"first-cell","action":"add_column"}',
      'call docgit_replace_text {"edits":[{"passage":"first-cell","old":"Cost","new":"Price"}]}',
      "call docgit_read",
    ].join("\n"),
  );
  const box = page.locator(".proposals").last();
  await expect(box).toContainText("Price | | Date");
  await expect(box.locator("input")).toHaveCount(1);
  await still(page);
  await expect(log(page).locator(".answer").last()).toContainText("Price");
  await box.getByText("Discard all").click();
  await expectText(page, "Aim\nShips wait.");
  await expect(page.locator("#writing table")).toHaveCount(0);
});

test("five proposed rows stay separate from the final text and detect a stale choice", async ({
  page,
  desk,
}) => {
  test.setTimeout(90000);
  await start(page, desk, "Start\nApples\nBananas\nCherries\nDates");
  await page.getByLabel("What the agent may do").selectOption("edit");
  await ask(
    page,
    [
      'call docgit_create_branch {"name":"North"}',
      'call docgit_replace_text {"edits":[{"passage":"@Apples","old":"Apples","new":"Pears"}]}',
      'call docgit_commit {"message":"North"}',
      'call docgit_create_branch {"name":"South"}',
      'call docgit_replace_text {"edits":[{"passage":"@Dates","old":"Dates","new":"Plums"}]}',
      'call docgit_commit {"message":"South"}',
      "say Ready",
    ].join("\n"),
  );
  await expect(log(page).locator(".answer").last()).toContainText("Ready", {
    timeout: 30000,
  });
  await still(page);
  await page.getByLabel("What the agent may do").selectOption("ask");
  await ask(
    page,
    Array.from(
      { length: 5 },
      (_, i) =>
        "call docgit_propose_row " +
        JSON.stringify({
          draft: true,
          row: "row-" + i,
          text: "Choice " + i,
          reason: "Reason " + i,
        }),
    ).join("\n"),
  );
  const box = page.locator(".proposals").last();
  await expect(log(page)).toContainText('"rows":5', { timeout: 15000 });
  await still(page);
  await expect(box.locator("input")).toHaveCount(5);
  await page.locator("#showCompare").click();
  const board = page.locator("section.board");
  await expect(board.locator(".rowProposal")).toHaveCount(5);
  await expect(board.locator(".final.chosen")).toHaveCount(0);
  const cell = board.locator(".final .write").last();
  await cell.click();
  await page.keyboard.type(" revised");
  await page.keyboard.press("Enter");
  await expect(board.locator(".final.chosen")).toHaveCount(1);
  await board.getByText("Review proposals").first().click();
  await box.getByText("Apply selected").click();
  await expect(box.getByText("Passage changed. Review it again.")).toHaveCount(
    1,
  );
  await box.locator("input").last().uncheck();
  await box.getByText("Apply selected").click();
  await expect(box).toContainText("Applied selection");
  await page.locator("#showCompare").click();
  await expect(board.locator(".rowProposal")).toHaveCount(0);
  await expect(board.locator(".final.chosen")).toHaveCount(5);
  await board.getByRole("button", { name: "Undo in the table" }).click();
  await expect(board.locator(".final.chosen")).toHaveCount(1);
});

for (const french of [false, true])
  test(
    "ten briefing sources open their committed passages and save as text, French = " +
      french,
    async ({ page, desk }) => {
      test.setTimeout(90000);
      const lines = Array.from(
        { length: 10 },
        (_, i) =>
          (french ? "Article " : "Clause ") +
          (100 + i) +
          " — " +
          (i === 5 ? "€ 75 → € 57" : "€ " + (100 + i)),
      );
      await start(page, desk, lines.join("\n"));
      if (french) await useFrench(page);
      const statements = lines.map((quote, i) => ({
        statement: (french ? "Montant " : "Amount ") + i,
        passage: "@" + quote,
        quote,
        version: "last",
      }));
      await ask(page, "call docgit_briefing " + JSON.stringify({ statements }));
      const report = log(page)
        .locator(".answer")
        .filter({ has: page.locator("blockquote") });
      await expect(report.locator("blockquote")).toHaveCount(10);
      await still(page);
      const dest = desk.at("report.txt");
      desk.choices.push(dest);
      await report
        .getByText(french ? "Enregistrer le compte rendu…" : "Save briefing…")
        .click();
      await expect
        .poll(() => {
          try {
            return readFileSync(dest, "utf8");
          } catch {
            return "";
          }
        })
        .toContain("€ 75 → € 57");
      for (const [i, line] of lines.entries()) {
        await report.locator("blockquote + button").nth(i).click();
        await expect(page.locator("#version .foundPassage")).toContainText(
          line,
        );
      }
    },
  );

test("an invited outside agent suggests placements but cannot overwrite a manual choice", async ({
  page,
  desk,
}) => {
  test.setTimeout(90000);
  const { call, post } = await connect(page, desk);
  await post("initialize", { clientInfo: { name: "claude-code" } });
  await expect(log(page)).toContainText("Claude Code is connected");
  const contribution = (args = {}) => call("docgit_contribution", args);
  await choose(page, page.locator("#importDocument"), {
    name: "north.md",
    mimeType: "text/markdown",
    buffer: Buffer.from("New ferry.\n\nShips wait at the pier."),
  });
  await page.locator("#importKind").selectOption("chapter");
  await expect(page.locator("#placeAgent")).toBeVisible();
  expect(await contribution()).toContain("no matching invitation");
  await page.locator("#placeAgent").click();
  await expect(page.locator("#placeOutside")).toContainText("Claude Code");
  const { token, rows, end } = JSON.parse(await contribution());
  expect(rows).toHaveLength(2);
  const placements = [
    { index: 0, slot: end, reason: "New proposal" },
    { index: 1, slot: -1, reason: "Already in the plan" },
  ];
  expect(JSON.parse(await contribution({ token, placements }))).toEqual({
    placed: 2,
    committed: false,
  });
  const places = page.locator("#incomingList select");
  await expect(places.last()).toHaveValue("omit");
  await places.last().selectOption("0");
  expect(await contribution({ token, placements })).toContain(
    "no matching invitation",
  );
  await expect(places.last()).toHaveValue("0");
  await expect(page.locator("#incomingList")).not.toContainText(
    "Already in the plan",
  );
  await page.locator("#incomingCancel").click();
  expect(await contribution()).toContain("no matching invitation");
  await expectText(page, "Aim\nShips wait at the pier.");
});
