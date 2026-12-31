import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import * as fs from "node:fs";
import { test as desktop } from "./desk.js";
import { expectText, useFrench, write } from "./window.js";

const text = "Aim\nShips wait.";
async function create(page, title) {
  await page.locator("#newProject:visible, #startNew:visible").first().click();
  await page.getByLabel("Title").fill(title);
  await page.getByLabel("Your name").fill("Chair");
  await page.getByLabel("Text", { exact: true }).fill(text);
  await page.getByRole("button", { name: "Create" }).click();
  await expect(page.locator("#ask")).toBeHidden();
  await expectText(page, text);
}
async function openStorage(page) {
  await page.locator("#quickSettings").click();
  await page.locator("#tab-storage").click();
}
const line = (page, name) =>
  page.locator("#storedList details").filter({ hasText: name });
const act = (page, project, name) =>
  line(page, project).getByRole("button", { name, exact: true }).click();
async function unfold(page, name) {
  await line(page, name).locator("summary").click();
}

test("storage lists each project, and leaves the one on the page alone", async ({
  page,
}) => {
  await page.goto("/");
  await create(page, "Ferry");
  await create(page, "Harbour");
  await openStorage(page);
  await expect(page.locator("#storage")).toContainText("Storage used");
  await expect(page.locator("#storedList details")).toHaveCount(2);
  await expect(page.locator("#storedList details[open]")).toHaveCount(0);
  await expect(line(page, "Harbour").locator("small")).toHaveText(
    /^Open now · \d+ kB$/,
  );
  await expect(line(page, "Ferry").locator("small")).toHaveText(/^\d+ kB$/);
  await page.keyboard.press("Escape");

  // Typed just now and not saved yet: another project is copied and deleted meanwhile.
  await write(page, "Aim\nShips sail.");
  await openStorage(page);
  await unfold(page, "Ferry");
  const [file] = await Promise.all([
    page.waitForEvent("download"),
    act(page, "Ferry", "Download project"),
  ]);
  expect(file.suggestedFilename()).toBe("Ferry.docgit");
  expect(
    readFileSync(await file.path())
      .subarray(0, 15)
      .toString(),
  ).toBe("SQLite format 3");
  await expect(page.locator("#storedNote")).toHaveText("Copy saved");

  await act(page, "Ferry", "Delete project…");
  await expect(page.locator("#askTitle")).toHaveText("Delete “Ferry”?");
  await page.locator("#askCancel").click();
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#preferences")).toBeVisible();
  await expect(
    line(page, "Ferry").getByRole("button", { name: "Delete project…" }),
  ).toBeFocused();
  await expect(page.locator("#storedList details")).toHaveCount(2);

  await act(page, "Ferry", "Delete project…");
  await page.locator("#askOk").click();
  await expect(page.locator("#storedNote")).toHaveText("Project deleted");
  await expect(page.locator("#storedList details")).toHaveCount(1);
  await expect(page.locator("#tab-storage")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#projectTitle")).toHaveText("Harbour");
  await expectText(page, "Aim\nShips sail.");
  await expect(page.locator("#saved")).toHaveText("Saved, not committed");
  await page.reload();
  await expect(page.locator("#projectList button")).toHaveText(["Harbour"]);
  await page.locator("#projectList button").click();
  await expectText(page, "Aim\nShips sail.");
});

test("storage opens a project or its maintenance, and deletes the open one", async ({
  page,
}) => {
  await page.goto("/");
  await create(page, "Ferry");
  await create(page, "Harbour");
  await write(page, "Aim\nShips sail.");
  await openStorage(page);
  await unfold(page, "Ferry");
  await act(page, "Ferry", "Project maintenance…");
  await expect(page.locator("#preferences")).toBeHidden();
  await expect(page.locator("#projectTitle")).toHaveText("Ferry");
  await expect(page.locator("#askTitle")).toHaveText("Project maintenance");
  await page.keyboard.press("Escape");
  await openStorage(page);
  await unfold(page, "Harbour");
  await act(page, "Harbour", "Open");
  await expect(page.locator("#projectTitle")).toHaveText("Harbour");
  await expectText(page, "Aim\nShips sail.");
  await openStorage(page);
  await line(page, "Harbour")
    .getByRole("button", { name: "Delete project…" })
    .click();
  await page.locator("#askOk").click();
  await expect(page.locator("#storedList details")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(page.locator("#start")).toBeVisible();
});

test("storage names a damaged project and can still remove it", async ({
  page,
}) => {
  await page.goto("/");
  await create(page, "Ferry");
  await page.goto("/style.css");
  await page.evaluate(async () => {
    const root = await navigator.storage.getDirectory();
    const folder = await (
      await root.getDirectoryHandle("docgit")
    ).getDirectoryHandle(".opaque");
    for await (const file of folder.values()) {
      if ((await file.getFile()).size <= 8192) continue;
      const out = await file.createWritable({ keepExistingData: true });
      // The first bytes of the database itself.
      await out.write({ type: "write", position: 4096, data: "x".repeat(100) });
      await out.close();
    }
  });
  await page.goto("/");
  await create(page, "Harbour");
  await openStorage(page);
  const broken = line(page, "Unreadable project");
  await expect(broken).toContainText("Size unknown");
  await unfold(page, "Unreadable project");
  await expect(broken).toContainText("damaged");
  await expect(broken.getByRole("button")).toHaveText([
    "Download project",
    "Delete project…",
  ]);
  await act(page, "Unreadable project", "Delete project…");
  await page.locator("#askOk").click();
  await expect(page.locator("#storedList details")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expectText(page, text);
});

test("storage says when the browser refuses it", async ({ page }) => {
  await page.addInitScript(() => {
    navigator.storage.estimate = () => Promise.reject(new Error("denied"));
  });
  await page.route("**/*.wasm", (route) => route.abort());
  await page.goto("/");
  await expect(page.locator("#projectsNote")).toContainText("cannot save");
  await openStorage(page);
  await expect(page.locator("#storedNote")).toContainText("cannot save");
  await expect(page.locator("#storedList details")).toHaveCount(0);
});

test("appearance and exports keep their choices, in French and with the keyboard", async ({
  page,
}) => {
  await page.goto("/");
  await create(page, "Ferry");
  await useFrench(page);
  await page.locator("#quickSettings").click();
  await page.locator("#tab-look").click();
  await page.getByRole("button", { name: "Agrandir" }).last().press("Enter");
  await expect(page.locator("#magnifyReset")).toHaveText(/^110\s%$/);
  await expect(page.locator("#zoomReset")).toHaveText(/^110\s%$/);
  await page.getByLabel("Réduire les animations").press("Space");
  await expect(page.locator("html")).toHaveAttribute("data-still", "");
  await expect(page.locator("#preferences")).toHaveCSS(
    "transition-property",
    "none",
  );
  await page.locator("#tab-documents").click();
  await page.getByLabel("Copies en texte").selectOption("txt");
  await page.getByLabel("Texte brut", { exact: true }).press("Space");
  await page.keyboard.press("Escape");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-still", "");
  await page.locator("#projectList button").click();
  await page.locator("#more").click();
  await page.locator("#exportMenu > summary").click();
  await page.locator("#exportText").click();
  await expect(page.locator("#askFields select")).toHaveValue("txt");
  await expect(page.locator("#preflight input")).toBeChecked();
  // What the dialog changes shows in the settings too.
  await page.locator("#preflight input").uncheck();
  await page.keyboard.press("Escape");
  await openStorage(page);
  await expect(line(page, "Ferry").locator("small")).toHaveText(
    /^Ouvert · \d+\sko$/,
  );
  await page.locator("#tab-documents").click();
  await expect(
    page.getByLabel("Texte brut", { exact: true }),
  ).not.toBeChecked();
});

test("motion follows the system first, and an old name choice still counts", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() =>
    localStorage.setItem("docgit-versionNames", "on"),
  );
  await page.goto("/");
  await page.locator("#quickSettings").click();
  await page.locator("#tab-look").click();
  await expect(page.locator("#motion")).toBeDisabled();
  await expect(page.locator("#motion")).toBeChecked();
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(page.locator("#motion")).toBeEnabled();
  await expect(page.locator("#motion")).not.toBeChecked();
  await page.locator("#tab-documents").click();
  await expect(page.getByLabel("PDF", { exact: true })).toBeChecked();
});

desktop(
  "storage tells a file moved to the Trash from one that leaves the list",
  async ({ desk, page }) => {
    for (const name of ["Ferry", "Harbour", "Treaty"]) {
      desk.choices.push(desk.at(name + ".docgit"));
      await create(page, name);
    }
    fs.renameSync(desk.at("Harbour.docgit"), desk.at("away.docgit"));
    await write(page, "Aim\nShips sail.");
    // The list learns of the missing file when it is read again.
    await page.locator("#projectList button").first().click();
    await expect(page.locator("#projectTitle")).toHaveText("Ferry");
    await page.locator("#projectList button").last().click();
    await expect(page.locator("#projectTitle")).toHaveText("Treaty");
    await openStorage(page);
    await expect(page.locator("#storage")).toContainText(
      "files on your computer",
    );
    await expect(line(page, "Harbour")).toContainText("Size unknown");
    await unfold(page, "Harbour");
    await expect(line(page, "Harbour").getByRole("button")).toHaveText([
      "Remove from the list…",
    ]);
    await act(page, "Harbour", "Remove from the list…");
    await page.locator("#askOk").click();
    await expect(page.locator("#storedList details")).toHaveCount(2);

    // Cancelled in the window of the system.
    await unfold(page, "Ferry");
    await act(page, "Ferry", "Save a copy of the project…");
    await expect.poll(() => desk.asked.at(-1)?.kind).toBe("save");
    await expect(page.locator("#storedNote")).toHaveText("");
    desk.choices.push(desk.at("copy.docgit"));
    await act(page, "Ferry", "Save a copy of the project…");
    await expect(page.locator("#storedNote")).toHaveText("Copy saved");
    expect(fs.existsSync(desk.at("copy.docgit"))).toBe(true);

    await act(page, "Ferry", "Delete project…");
    await expect(page.locator("#askHint")).toContainText("Trash");
    await page.locator("#askOk").click();
    await expect(page.locator("#storedList details")).toHaveCount(1);
    expect(fs.existsSync(desk.at("Ferry.docgit"))).toBe(false);

    // The last words are in the file before it leaves the list.
    await page.keyboard.press("Escape");
    await write(page, "Aim\nShips turn.");
    await openStorage(page);
    await unfold(page, "Treaty");
    await act(page, "Treaty", "Remove from the list…");
    await expect(page.locator("#askHint")).toContainText(
      "stay on your computer",
    );
    await page.locator("#askOk").click();
    await expect(page.locator("#storedNote")).toContainText("still there");
    await page.keyboard.press("Escape");
    await expect(page.locator("#start")).toBeVisible();
    expect(fs.existsSync(desk.at("Treaty.docgit"))).toBe(true);
    desk.choices.push(desk.at("Treaty.docgit"));
    await page.locator("#startOpen").click();
    await expectText(page, "Aim\nShips turn.");
  },
);

desktop(
  "storage can restore a separate project and disable backups",
  async ({ page, desk }) => {
    desk.choices.push(desk.at("Ferry.docgit"));
    await create(page, "Ferry");
    await openStorage(page);
    const root = page.locator("#backupList");
    await expect(root).toContainText("deleted text");
    await root.getByText("Turn off backups").click();
    await expect(root).toContainText("Turn on backups");
    await root.locator("summary").click();
    await root.getByText("Restore as a new project").click();
    await expect(page.locator("#storedList details")).toHaveCount(2);
    expect(fs.existsSync(desk.at("Ferry (Restored).docgit"))).toBe(true);
    await page.keyboard.press("Escape");
    await expectText(page, text);
  },
);
