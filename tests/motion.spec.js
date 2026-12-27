import { test, expect } from "@playwright/test";

/** Every movement that starts, by what it moves. The clip of the introduction is left out. */
const watch = (page) =>
  page.addInitScript(() => {
    window.moved = [];
    const start = Element.prototype.animate;
    Element.prototype.animate = function (frames, options) {
      if (!this.closest(".clip"))
        window.moved.push(
          (this.id || this.localName) + (options?.pseudoElement ?? ""),
        );
      return start.call(this, frames, options);
    };
  });
const moved = (page) => page.evaluate(() => window.moved?.splice(0));
async function sample(page) {
  await page.goto("/");
  await expect(page.locator("#startNew")).toBeEnabled();
  await page.locator("#river").click();
  await expect(page.locator("#projectTitle")).toContainText("Marel");
  await moved(page);
}

test("the chosen view is marked at once, and its mark travels", async ({
  page,
}) => {
  await watch(page);
  await sample(page);
  await page.locator("#showTracks").click();
  await expect(page.locator("#showTracks")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.locator("#rail svg")).toBeVisible();
  await expect.poll(() => moved(page)).toContain("showTracks::before");
  // Drawn again for the same history, the map stays as it is.
  await page.locator("#rail svg").evaluate((svg) => (svg.dataset.same = "yes"));
  await page.locator("#stations button").first().click();
  await expect(page.locator("#stations button").first()).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.locator("#rail svg")).toHaveAttribute("data-same", "yes");
  expect(await moved(page)).not.toContain("svg");
  // Opened again, the lines run again.
  await page.locator("#write").click();
  await expect(page.locator("#rail svg")).toHaveCount(0);
  await page.locator("#showTracks").click();
  await expect(page.locator("#rail svg")).toBeVisible();
  await expect.poll(() => moved(page)).toContain("svg");
});

test("without motion the same screens appear in place", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await watch(page);
  await sample(page);
  await page.locator("#showTracks").click();
  await expect(page.locator("#stations button").last()).toBeVisible();
  await page.locator("#stations button").first().click();
  await page.locator("#showCompare").click();
  await page.locator(".tab[data-view=session]").click();
  await expect(page.locator(".standing > span")).toHaveText([
    "Open · 2",
    "Provisionally agreed · 1",
  ]);
  expect(await moved(page)).toEqual([]);
});

test("a commit says so for a moment, and moves nothing on the page", async ({
  page,
}) => {
  await sample(page);
  const text = page.locator("#writing .text");
  await text.locator("p").first().click();
  await page.keyboard.type("New. ");
  await expect(page.locator("#saved")).toContainText("not committed");
  const before = await text.boundingBox();
  await page.locator("#commit").click();
  await page.getByLabel("Your name").fill("Mara");
  await page.locator("#askOk").click();
  const notice = page.locator("#notice");
  await expect(notice).toHaveText("Changes committed.");
  await expect(notice).toHaveCSS("position", "absolute");
  expect((await text.boundingBox()).y).toBe(before.y);
  await expect(notice).toBeHidden({ timeout: 8000 });
  await expect(page.locator("#saved")).toContainText("all committed");
});

test("the list of commands shows icons and shortcuts", async ({ page }) => {
  await sample(page);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type("bold");
  const row = page.locator("#commandList [role=option]").first();
  await expect(row.locator("span").first()).toHaveText("Bold");
  await expect(row.locator("kbd")).toHaveText(/B$/);
  await page.locator("#commandWords").fill("rename branch");
  await expect(row.locator("svg")).toBeVisible();
  await expect(row.locator("kbd")).toHaveCount(0);
});

test("the menu of the right button stays in the window and marks one action", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1000, height: 420 });
  await sample(page);
  const menu = page.locator("#context");
  await page
    .locator("#writing .text p")
    .last()
    .click({ button: "right", position: { x: 60, y: 4 } });
  await expect(menu).toBeVisible();
  await expect
    .poll(() => menu.evaluate((one) => one.getAnimations().length))
    .toBe(0);
  const box = await menu.boundingBox();
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.y + box.height).toBeLessThanOrEqual(420);
  // Every action has its icon, and none is chosen before the person does.
  expect(await menu.locator("button:not(:has(svg))").count()).toBe(0);
  await expect(menu.locator("button:focus")).toHaveCount(0);
  await menu.getByRole("menuitem", { name: "Paste", exact: true }).hover();
  await page.keyboard.press("ArrowDown");
  await expect(menu.locator("button:focus")).toHaveText(/Comment…/);
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await expect(page.locator(".context")).toHaveCount(0);

  await page.locator("#branchList button").first().click({ button: "right" });
  await expect(
    menu.getByRole("menuitem", { name: "Delete branch" }),
  ).toHaveClass(/danger/);
});
