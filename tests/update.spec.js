// Updates of the desktop app over the real host, with releases on the disk that were signed by the
// script of the owner, and what the settings say about DocGit.
import { createHash, createPrivateKey } from "node:crypto";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { join } from "node:path";
import { makeKey, publicKey, signUpdate } from "../scripts/sign-update.js";
import { select } from "./window.js";
import { test, expect } from "./desk.js";

const passphrase = "only for the tests";
async function releases(folder) {
  const all = join(folder, "releases");
  const one = join(all, "v9.0.0-alpha.1");
  const app = join(folder, "installed/docgit");
  fs.mkdirSync(one, { recursive: true });
  fs.mkdirSync(join(folder, "installed"));
  fs.mkdirSync(join(folder, "packed/DocGit"), { recursive: true });
  fs.writeFileSync(app, "old");
  fs.writeFileSync(join(folder, "packed/DocGit/docgit"), "new");
  const linux = "docgit_9.0.0_amd64.deb";
  const packed = ["-C", join(folder, "packed"), "DocGit"];
  execFileSync("tar", ["-cf", join(one, linux), ...packed]);
  const names = [
    linux,
    "DocGit-mac-arm64.zip",
    "DocGit-windows-x64.zip",
    "DocGit-setup-x64.exe",
  ];
  for (const name of names.slice(1)) fs.writeFileSync(join(one, name), name);
  const sums = names.map((name) => {
    const bytes = fs.readFileSync(join(one, name));
    return `${createHash("sha256").update(bytes).digest("hex")}  ${name}\n`;
  });
  fs.writeFileSync(join(one, "SHA256SUMS.txt"), sums.join(""));
  const pem = join(folder, "key.pem");
  const known = makeKey(pem, passphrase);
  const key = createPrivateKey({ key: fs.readFileSync(pem), passphrase });
  expect(publicKey(key)).toBe(known);
  await signUpdate({
    key,
    folder: one,
    tag: "v9.0.0-alpha.1",
    date: "2027-01-05",
    notes:
      "**New since alpha 3**\n\n- **Tables** <b>split</b>\n- Faster\n\n**Nouveautés depuis l’alpha 3**\n\n- Tableaux scindés\n\nEnd",
    source: `const VERSION: &str = "9.0.0-alpha.1";\nconst KEYS: &[&str] = &["${known}"];`,
  });
  const assets = fs.readdirSync(one).map((name) => ({ name }));
  const list = [{ tag_name: "v9.0.0-alpha.1", assets }];
  fs.writeFileSync(join(all, "list.json"), JSON.stringify(list));
  return { files: "file://" + all, key: known, app };
}
const settings = async (page, tab) => {
  await page.locator("#quickSettings").click();
  await page.locator("#tab-" + tab).click();
};

test.describe("with a signed release", () => {
  test.use({ releases: { make: releases } });

  test("the app finds, fetches and installs a version when asked", async ({
    page,
    desk,
  }) => {
    test.skip(
      process.platform !== "linux",
      "The release here has a real package only for Linux",
    );
    const root = join(desk.at(""), "..");
    const installed = () => desk.ask({ message: { action: "update" } });
    // Nobody asked, so nothing was looked for.
    expect((await installed()).phase).toBe("");
    await settings(page, "updates");
    await page.locator("#appUpdatesNow").click();
    const card = page.locator(".newVersion");
    await expect(card).toContainText("DocGit 9.0.0-alpha.1");
    await expect(card).toContainText("5 January 2027");
    // The notes are text.
    await expect(card.locator("details p")).toHaveText(
      "• Tables <b>split</b>\n• Faster",
    );
    await card.getByRole("button", { name: "Download" }).click();
    const restart = card.getByRole("button", { name: "Restart and update" });
    await expect(restart).toBeFocused();
    await expect(card).toContainText("asks for your password");
    expect(fs.readFileSync(join(root, "installed/docgit"), "utf8")).toBe("old");
    await page.locator("#french").evaluate((b) => b.click());
    await expect(card).toContainText("Tableaux scindés");
    await expect(card).toContainText("5 janvier 2027");
    await expect(card.locator("#updateInstall")).toHaveText(
      "Redémarrer et mettre à jour",
    );
    const answers = [];
    page.on("console", (message) => answers.push(message.text()));
    await page.evaluate(() => {
      const receive = window.docgitReceive;
      window.docgitReceive = (text) => {
        if (text.includes("restart")) console.log(text);
        return receive(text);
      };
    });
    await card.locator("#updateInstall").click();
    await expect.poll(() => answers.join()).toContain('"restart":true');
  });

  test("leaving Updates cancels permission to discard drafts", async ({
    page,
    desk,
  }) => {
    test.skip(
      process.platform !== "linux",
      "The release here has a real package only for Linux",
    );
    desk.choices.push(desk.at("Notes.docgit"));
    await page.locator("#startNew").click();
    await page.getByLabel("Title", { exact: true }).fill("Notes");
    await page.getByLabel("Your name").fill("Ana");
    await page.getByLabel("Text", { exact: true }).fill("Payment terms");
    await page.locator("#askOk").click();
    await expect(page.locator("#writing .text")).toBeVisible();
    await select(page, 0, 0, 0, 7);
    await page.locator("#comment").click();
    await page.locator('[data-key="new"]').fill("Keep this draft");
    await settings(page, "updates");
    await page.locator("#appUpdatesNow").click();
    await page.locator("#updateDownload").click();
    const install = page.locator("#updateInstall");
    for (const leave of ["tab", "close"]) {
      await install.click();
      await expect(install).toHaveText("Restart anyway");
      if (leave === "tab") {
        await page.locator("#tab-general").click();
        await page.locator("#tab-updates").click();
      } else {
        await page.keyboard.press("Escape");
        await settings(page, "updates");
      }
      await expect(install).toHaveText("Restart and update");
    }
  });

  test("a notice comes only to those who want it, once for each version", async ({
    page,
    desk,
  }) => {
    await expect(page.locator("#upgrade")).toHaveCount(0);
    await settings(page, "updates");
    await page.locator("#appUpdatesAuto").check();
    await expect(page.locator("#upgrade")).toContainText("9.0.0-alpha.1");
    await page.keyboard.press("Escape");
    await page.locator("#upgradeShow").click();
    await expect(page.locator(".newVersion")).toBeVisible();
    await expect(page.locator("#upgrade")).toHaveCount(0);
    await page.reload();
    await expect(page.locator("#appUpdatesAuto")).toBeChecked();
    await settings(page, "updates");
    await expect(page.locator(".newVersion")).toBeVisible();
    await expect(page.locator("#upgrade")).toHaveCount(0);
  });

  test("a version that nobody signed is refused, in words", async ({
    page,
    desk,
  }) => {
    const file = join(
      desk.at(""),
      "../releases/v9.0.0-alpha.1/DocGit-update.json",
    );
    fs.writeFileSync(
      file,
      fs.readFileSync(file, "utf8").replace("Faster", "Slower"),
    );
    await settings(page, "updates");
    await page.locator("#appUpdatesNow").click();
    await expect(page.locator("#appUpdateStatus")).toContainText(
      "could not be verified",
    );
    await expect(page.locator(".newVersion")).toHaveCount(0);
    await expect(page.locator("#appUpdatesNow")).toBeEnabled();
  });
});

// The test host has no key, whatever is in the app.
const [, version] = /const VERSION: &str = "(.+)";/.exec(
  fs.readFileSync(new URL("../desktop/src/update.rs", import.meta.url), "utf8"),
);

test("without a key, the updates of the app stay off", async ({
  page,
  desk,
}) => {
  await settings(page, "updates");
  await expect(page.locator("#updates")).toBeHidden();
  await expect(page.locator("#appUpdatesAuto")).toBeDisabled();
  await expect(page.locator("#appUpdatesNow")).toBeDisabled();
  const hint = page.locator("#appUpdatesHint");
  await expect(hint).toContainText(`This is DocGit ${version}.`);
  await expect(hint).toContainText("Not available yet");
});

for (const fr of [false, true])
  test(`${fr ? "fr" : "en"} shows what DocGit is made with, and its licences`, async ({
    page,
  }) => {
    await page.goto("/");
    if (fr) await page.locator("#french").evaluate((b) => b.click());
    await settings(page, "updates");
    await expect(page.locator("#appUpdatesNow")).toBeDisabled();
    await page.locator("#updates").uncheck();
    await page.locator("#tab-about").click();
    await expect(page.locator("#about")).toContainText("Apache");
    await page.locator("#openCredits").click();
    const sheet = page.locator("#credits");
    await expect(sheet).toContainText("ProseMirror");
    await expect(sheet).toContainText(fr ? "Éditeur de texte" : "Text editor");
    // Condensed: a line for each licence, and no legal text until someone asks.
    const mit = sheet.locator("summary").filter({ hasText: /^MIT\d+$/ });
    await expect(mit).toBeVisible();
    expect(await sheet.locator("summary").count()).toBeLessThan(14);
    await expect(sheet).not.toContainText("WITHOUT WARRANTY");
    await mit.click();
    await expect(sheet).toContainText("prosemirror-view");
    await page.locator("#licenceOf").selectOption({
      label: await sheet
        .locator("option", { hasText: "ed25519-dalek" })
        .innerText(),
    });
    await expect(page.locator("#licenceText")).toContainText("Redistribution");
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();
    await expect(page.locator("#preferences")).toBeVisible();
    await page.reload();
    await expect(page.locator("#updates")).not.toBeChecked();
  });
