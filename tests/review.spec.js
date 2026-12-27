// What a person prepares and checks around a negotiation: how far a review went, the agenda, the
// columns of six positions and the screen of the room.
import { expect, test } from "@playwright/test";
import { expectText, read, useFrench, write } from "./window.js";

async function start(page) {
  await page.goto("/");
  await expect(page.locator("#newProject")).toBeEnabled();
}
async function create(page, title, body) {
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill(title);
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(body);
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#ask")).toBeHidden();
  await expectText(page, body);
}
const onBranch = (page, name) =>
  expect(page.locator("#branchList [aria-current=true]")).toHaveText(name);
const go = async (page, name) => {
  await page.locator("#branchList").getByRole("button", { name }).click();
  await onBranch(page, name);
};
async function commit(page, change, message) {
  await write(page, change(await read(page)));
  await page.locator("#commit").click();
  await page.getByLabel("What changed?").fill(message);
  await page.locator("#askOk").click();
  await expect(page.locator("#saved")).toHaveText("Saved, all committed");
}
async function branch(page, name) {
  await page.locator("#more").click();
  await page
    .locator("#moreMenu")
    .getByRole("button", { name: "New branch" })
    .click();
  await page.getByLabel("Branch name").fill(name);
  await page.getByRole("button", { name: "Create" }).click();
  await onBranch(page, name);
}

const clauses = (count, word) =>
  Array.from({ length: count }, (_, i) => `Clause ${i + 1} is ${word}.`).join(
    "\n",
  );
const bar = (page) => page.locator("#reviewBar");
const ticks = (page) => page.locator("#changed .tick");

test("a review of 200 changes goes on after a restart, and asks again only for what was edited", async ({
  page,
}) => {
  test.setTimeout(60_000);
  await start(page);
  await create(page, "Review", clauses(200, "old"));
  await commit(page, () => clauses(200, "new"), "New");
  await page.locator("#showTracks").click();
  await expect(ticks(page)).toHaveCount(200);
  // Without a mark there is nothing about a review.
  await expect(bar(page)).toBeHidden();
  await page.evaluate(() => {
    for (const tick of [...document.querySelectorAll("#changed .tick")].slice(
      0,
      99,
    ))
      tick.click();
  });
  // The hundredth with the keyboard.
  await ticks(page).nth(98).focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Space");
  await expect(ticks(page).nth(99)).toBeFocused();
  await expect(ticks(page).nth(99)).toHaveAttribute("aria-checked", "true");
  await expect(bar(page)).toContainText("100 of 200 reviewed");
  // Only marks are kept, never the text.
  const kept = await page.evaluate(() =>
    Object.keys(localStorage)
      .filter((key) => key.startsWith("docgit-review:"))
      .map((key) => localStorage[key])
      .join(),
  );
  expect(kept).toContain('"total":200');
  expect(kept).not.toContain("Clause");

  await page.reload();
  await page.locator("#projectList button").first().click();
  await expectText(page, clauses(200, "new"));
  await commit(
    page,
    () => clauses(200, "new").replace("Clause 3 is new", "Clause 3 is newer"),
    "Newer",
  );
  await page.locator("#showTracks").click();
  await expect(ticks(page)).toHaveCount(1);
  await bar(page)
    .getByRole("button", { name: "Resume the review · 100 of 200" })
    .click();
  await expect(bar(page)).toContainText("99 of 200 reviewed · 1 to read again");
  await expect(page.locator(".stale")).toHaveCount(1);
  await expect(page.locator(".reviewRow", { hasText: "newer" })).toContainText(
    "Changed since you reviewed it",
  );
  await bar(page).getByRole("button", { name: "Next to review" }).click();
  await expect(ticks(page).nth(100)).toBeFocused();
  await bar(page).getByRole("button", { name: "Only what is left" }).click();
  await expect(ticks(page)).toHaveCount(101);
  await ticks(page).first().click();
  await expect(page.locator(".stale")).toHaveCount(0);
  await expect(bar(page)).toContainText("100 of 200 reviewed");
  // A tick can be taken back, and the words are there in French too.
  await ticks(page).first().click();
  await expect(bar(page)).toContainText("99 of 200 reviewed");
  await useFrench(page);
  await expect(bar(page)).toContainText("99 sur 200 relus");
});

test("a review keeps its filters, and a branch of the same start has its own", async ({
  page,
}) => {
  await start(page);
  await create(page, "Filters", "Fee 10 €\nDue 2026-03-10\nEnd");
  await branch(page, "other");
  await commit(page, () => "Fee 12 €\nDue 2026-04-10\nEnd", "Other");
  await page.locator("#showTracks").click();
  await page.getByLabel("Check figures").selectOption("amount");
  await ticks(page).click();
  await expect(bar(page)).toContainText("1 of 2 reviewed");
  await page.reload();
  await page.locator("#projectList button").first().click();
  // It opens on main, where the review of the other branch waits.
  await page.locator("#showTracks").click();
  await bar(page)
    .getByRole("button", { name: "Resume the review · 1 of 2" })
    .click();
  await expect(page.getByLabel("Check figures")).toHaveValue("amount");
  await expect(ticks(page)).toHaveCount(1);
  // Nothing in the filter is left, so all changes come back to show the next one.
  await bar(page).getByRole("button", { name: "Next to review" }).click();
  await expect(ticks(page)).toHaveCount(2);
  await expect(ticks(page).nth(1)).toBeFocused();
  await page.locator("#write").click();
  await go(page, "main");
  await expectText(page, "Fee 10 €\nDue 2026-03-10\nEnd");
  await commit(page, () => "Fee 15 €\nDue 2026-03-10\nEnd", "Main");
  await page.locator("#showTracks").click();
  // Tracks still shows the other branch, so choose the newest version of this one.
  const to = page.locator("#to");
  await to.selectOption(
    await to
      .locator("option", { hasText: "Main · main" })
      .getAttribute("value"),
  );
  await expect(ticks(page)).toHaveCount(1);
  await expect(ticks(page)).toHaveAttribute("aria-checked", "false");
  await expect(page.locator(".stale")).toHaveCount(0);
  await expect(bar(page)).toContainText("Resume the review · 1 of 2");
});

const pane = (page) => page.locator("#points");
const press = (page, name) =>
  pane(page).getByRole("button", { name, exact: true }).click();
/** Several branches that change passages, all taken in as points on main. */
async function negotiation(page, title, start, offers) {
  await create(page, title, start);
  for (const [name, change] of offers) {
    await branch(page, name);
    await commit(page, change, name);
    await go(page, "main");
  }
  await takeIn(page, offers);
}
async function takeIn(page, offers) {
  if (await pane(page).isHidden()) await page.locator("#openPoints").click();
  await expect(pane(page).locator(".reviewDesk")).toBeVisible();
  const intake = pane(page).locator("summary", {
    hasText: "Add positions from other branches",
  });
  if (!(await intake.evaluate((s) => s.parentElement.open)))
    await intake.click();
  for (const [name] of offers) await press(page, name);
  await press(page, "Take in positions");
  await finish(page);
}
async function finish(page) {
  await press(page, "Commit to main");
  await expect(pane(page).locator(".pointDocument")).toHaveCount(0);
}
const agendaOf = (page) =>
  pane(page)
    .locator(".agendaGroup")
    .evaluateAll((groups) =>
      groups.map((group) => [
        group.querySelector("header input")?.value ??
          group.querySelector("h4").textContent,
        [...group.querySelectorAll(".pointCard > small")].map((s) =>
          s.textContent.replace("№ ", ""),
        ),
      ]),
    );

test("an agenda keeps its order, topics and reasons after the project is opened again", async ({
  page,
}) => {
  test.setTimeout(80_000);
  await start(page);
  await negotiation(page, "Agenda", clauses(6, "old"), [
    ["offer", () => clauses(6, "new")],
  ]);
  await page.locator("#showCompare").click();
  await press(page, "Session");
  const row = (n) =>
    pane(page).locator(".pointRow", {
      has: page.getByText(`№ ${n}`, { exact: true }),
    });
  const numbers = (await agendaOf(page))[0][1];
  expect(numbers).toHaveLength(6);
  const [a, b, c, d, e, f] = numbers;
  // With the keyboard: the button stays under the finger.
  const down = row(a).getByRole("button", { name: "Move the point down" });
  await down.focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await expect(down).toBeFocused();
  expect((await agendaOf(page))[0][1]).toEqual([b, c, a, d, e, f]);
  // Two points make a topic of their own, which goes first.
  await row(e).getByLabel("Topic of the point").selectOption("New topic…");
  await page.keyboard.type("Money");
  await page.keyboard.press("Enter");
  await row(f).getByLabel("Topic of the point").selectOption("Money");
  await pane(page)
    .locator(".agendaGroup", { has: page.getByText(`№ ${f}`, { exact: true }) })
    .getByRole("button", { name: "Move the topic up" })
    .click();
  const [money, other] = await agendaOf(page);
  expect(money).toEqual(["Money", [e, f]]);
  expect(other[1]).toEqual([b, c, a, d]);

  const settle = async (n, ...steps) => {
    const card = row(n).locator(".pointCard");
    if (!(await card.evaluate((el) => el.open)))
      await card.locator("summary").click();
    for (const step of steps) await step(card);
    await finish(page);
  };
  const named = (name) => (card) =>
    card.getByRole("button", { name, exact: true }).click();
  await settle(c, named("Add a reason or condition"), async (card) => {
    await card.getByLabel("Reason").fill("The bank answers in May");
    await named("Park")(card);
  });
  for (const n of [b, e]) {
    await settle(n, named("offer"), named("Propose"));
    await settle(n, named("Record agreement"));
  }
  const after = [
    ["Money", [f]],
    [other[0], [a, d]],
    ["Carried forward", [c]],
    ["Settled", [e, b]],
  ];
  expect(await agendaOf(page)).toEqual(after);
  await page.reload();
  await page.locator("#projectList button").first().click();
  await page.locator("#showCompare").click();
  await press(page, "Session");
  await expect(pane(page).locator(".agendaGroup")).toHaveCount(4);
  expect(await agendaOf(page)).toEqual(after);
  await expect(pane(page).locator(".agendaReason")).toHaveText(
    "Reason · The bank answers in May",
  );
  await expect(pane(page).locator(".standing")).toContainText("Parked · 1");
  // Another name of the branch changes nothing.
  await page.locator("#more").click();
  await page.locator("#renameBranch").click();
  await page.getByLabel("Branch name").fill("final");
  await page.locator("#askOk").click();
  await onBranch(page, "final");
  await page.locator("#showCompare").click();
  await press(page, "Session");
  await expect.poll(() => agendaOf(page)).toEqual(after);
});

test("identical positions share a column with their names, and part when one changes", async ({
  page,
}) => {
  test.setTimeout(80_000);
  const start30 = "Terms\nPay within 30 days.\nEnd";
  const offers = ["A", "B", "C"].map((name) => [
    name,
    () => start30.replace("30", "45"),
  ]);
  await start(page);
  await negotiation(page, "Offers", start30, offers);
  await page.locator("#showCompare").click();
  await press(page, "Table");
  const heads = pane(page).locator("thead th");
  await expect(heads).toHaveText([
    "Starting version",
    "A, B, C3 identical",
    "Compromise",
  ]);
  await press(page, "Changes");
  await expect(pane(page).locator(".pointRow h4")).toHaveText([
    "● A, B, C3 identical",
  ]);
  await page.locator("#write").click();
  await go(page, "B");
  await commit(page, () => start30.replace("30", "60"), "B moves");
  await go(page, "main");
  await takeIn(page, [["B"]]);
  await page.locator("#showCompare").click();
  await press(page, "Table");
  await expect(heads).toHaveText([
    "Starting version",
    "A, C2 identical",
    "B",
    "Compromise",
  ]);
  const cells = pane(page).locator("tbody tr[data-point] td");
  await expect(cells.nth(1)).toContainText("45");
  await expect(cells.nth(2)).toContainText("60");
  await press(page, "Changes");
  await expect(pane(page).locator(".pointRow h4")).toHaveText([
    "● A, C2 identical",
    "◆ B",
  ]);
  // The order and the pinned column come back, also in French.
  await press(page, "Table");
  await press(page, "Group identical positions");
  await expect(heads).toHaveCount(5);
  await pane(page).locator(".filter summary").click();
  await press(page, "Keep in view C");
  await expect(heads).toHaveText([
    "C",
    "Starting version",
    "A",
    "B",
    "Compromise",
  ]);
  await press(page, "Move right A");
  await page.reload();
  await page.locator("#projectList button").first().click();
  await useFrench(page);
  await page.locator("#showCompare").click();
  await press(page, "Tableau");
  await expect(heads).toHaveText([
    "A, C2 identiques".replace("A, C", "C, A"),
    "Version de départ",
    "B",
    "Compromis",
  ]);
});

test("the room is emptied with a shortcut, and shows words again only when they are published", async ({
  page,
}) => {
  await start(page);
  await negotiation(page, "Room", "Terms\nPay within 30 days.", [
    ["offer", () => "Terms\nPay within 45 days."],
  ]);
  const card = pane(page).locator(".pointCard");
  if (!(await card.evaluate((el) => el.open)))
    await card.locator("summary").click();
  await press(page, "Room preview");
  const words = card.getByLabel("Public wording");
  await words.fill("Approved words");
  const popup = async () =>
    (
      await Promise.all([
        page.waitForEvent("popup"),
        press(page, "Show this to the room"),
      ])
    )[0];
  let room = await popup();
  await expect(room.locator("body")).toContainText("Approved words");
  // Also while a private wording is being typed.
  await card.getByLabel("New wording").fill("Private compromise");
  await page.keyboard.press("Control+Alt+KeyB");
  await expect(room.locator("body")).toBeEmpty();
  await expect(card.getByLabel("New wording")).toHaveValue(
    "Private compromise",
  );
  // The screen is lost while something is on it.
  await press(page, "Show this to the room");
  await expect(room.locator("body")).toContainText("Approved words");
  await room.close();
  await words.fill("Next approved words");
  room = await popup();
  await expect(room.locator("body")).toContainText("Next approved words");
  await expect(room.locator("body")).not.toContainText("Private");
});
