// The page over the real desktop host, with the windows and dialogs of the system played by the
// test.
import { test as base, expect } from "@playwright/test";
import { spawn, spawnSync } from "node:child_process";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

export { expect };
const made = new URL("../target/debug/examples/bridge", import.meta.url)
  .pathname;
/**
 * Built by each worker that needs it, and copied for it alone. Cargo replaces the file at each
 * build, and a Mac kills a program whose file is replaced while it starts.
 */
async function build(copy) {
  const args = ["build", "--locked", "-p", "docgit-desktop", "--example"];
  const built = spawnSync("cargo", [...args, "bridge"], { encoding: "utf8" });
  if (built.status) throw new Error(built.stderr);
  // Another worker may be replacing it right now.
  for (let tries = 20; ; tries--)
    try {
      return fs.copyFileSync(made, copy, fs.constants.COPYFILE_FICLONE);
    } catch (error) {
      if (error.code !== "ENOENT" || !tries) throw error;
      await new Promise((done) => setTimeout(done, 100));
    }
}

export const test = base.extend({
  built: [
    async ({}, use) => {
      const folder = fs.mkdtempSync(join(tmpdir(), "docgit-host-"));
      const bridge = join(folder, "bridge");
      await build(bridge);
      await use(bridge);
      fs.rmSync(folder, { recursive: true });
    },
    { scope: "worker" },
  ],
  /** Prepares new versions of the app, and answers where they are. */
  releases: [undefined, { option: true }],
  desk: async ({ page, built, releases }, use) => {
    const folder = fs.mkdtempSync(join(tmpdir(), "docgit-page-"));
    fs.mkdirSync(join(folder, "files"));
    // The stand-in for an agent is the only one that the host finds.
    const agent = fileURLToPath(new URL("agent", import.meta.url));
    const node = dirname(process.execPath);
    const env = {
      ...process.env,
      HOME: folder,
      PATH: [agent, node].join(delimiter),
      DOCGIT_RELEASES: JSON.stringify((await releases?.make(folder)) ?? {}),
    };
    const host = spawn(built, [join(folder, "app")], { env });
    const answers = [];
    createInterface({ input: host.stdout }).on("line", (line) =>
      answers.shift()(JSON.parse(line)),
    );
    const ask = (message) =>
      new Promise((done) => {
        answers.push(done);
        host.stdin.write(JSON.stringify(message) + "\n");
      });
    const give = (message) =>
      page.evaluate((text) => docgitReceive(text), JSON.stringify(message));
    const desk = {
      at: (name) => join(folder, "files", name),
      /** What the person picks next. Nothing: they cancel. */
      choices: [],
      asked: [],
      told: [],
      chrome: {},
      ask,
      give,
      command: (command) => give({ command }),
      async look() {
        const arrived = await ask({ do: "arrivals" });
        if (arrived.length) await give({ arrived });
      },
    };
    await page.exposeFunction("docgitPost", async (text) => {
      const message = JSON.parse(text);
      if (!message.id) {
        if (message.action === "chrome") desk.chrome = message;
        else desk.told.push(message);
        return;
      }
      let reply = await ask({ message });
      if (reply.ask) {
        desk.asked.push(reply.ask);
        let path = desk.choices.shift();
        if (reply.ask.kind === "trash") {
          fs.renameSync(reply.ask.path, join(folder, "trash"));
          reply = await ask({ message });
        } else if (path) reply = await ask({ message, path });
        else reply = { error: "cancelled" };
      }
      await give({ id: message.id, reply });
    });
    await page.addInitScript(() => {
      window.docgitHost = {
        platform: "linux",
        post: (text) => void docgitPost(text),
      };
    });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto("/");
    await expect(page.locator("#startNew")).toBeEnabled();
    await use(desk);
    expect(errors).toEqual([]);
    await page.close();
    host.kill();
    fs.rmSync(folder, { recursive: true });
  },
});
