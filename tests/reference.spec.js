// The approved pages, as the browser makes and prints them. The sources and the pages are those of
// `cargo test --test reference`, which also says how to renew them.
import { expect, test } from "@playwright/test";
import { readFileSync, readdirSync } from "node:fs";

const folder = new URL("../fixtures/pages/", import.meta.url);
const bytes = (name) => readFileSync(new URL(name, folder));
const names = readdirSync(folder)
  .filter((name) => name.endsWith(".json"))
  .map((name) => name.slice(0, -5));

/**
 * How far two pictures of a page are apart, from 0 to 255: the most in any square of 6 points, and
 * on average. The squares hide how each program smooths its letters, and show a word that moved.
 */
const apart = (page, one, other) =>
  page.evaluate(
    async (files) => {
      const [a, b] = await Promise.all(
        files.map(async (file) => {
          const image = new Image();
          image.src = "data:image/png;base64," + file;
          await image.decode();
          const [w, h] = [image.width, image.height];
          const canvas = new OffscreenCanvas(w, h);
          const context = canvas.getContext("2d");
          context.drawImage(image, 0, 0);
          return { w, h, data: context.getImageData(0, 0, w, h).data };
        }),
      );
      if (Math.abs(a.w - b.w) > 1 || Math.abs(a.h - b.h) > 1)
        return { most: 255, mean: 255 };
      const [side, w, h] = [6, Math.min(a.w, b.w), Math.min(a.h, b.h)];
      let [most, sum, count] = [0, 0, 0];
      for (let y = 0; y + side <= h; y += side)
        for (let x = 0; x + side <= w; x += side)
          for (let color = 0; color < 3; color++) {
            let difference = 0;
            for (let i = 0; i < side; i++)
              for (let j = 0; j < side; j++)
                difference +=
                  a.data[((y + i) * a.w + x + j) * 4 + color] -
                  b.data[((y + i) * b.w + x + j) * 4 + color];
            difference = Math.abs(difference) / side ** 2;
            most = Math.max(most, difference);
            sum += difference;
            count++;
          }
      return { most, mean: sum / count };
    },
    [one, other].map((file) => file.toString("base64")),
  );

for (const name of names)
  test(`the pages of ${name} are those that were approved`, async ({
    page,
    browserName,
  }) => {
    const source = JSON.parse(bytes(name + ".json"));
    const approved = JSON.parse(bytes(`approved/${name}.json`));
    await page.goto("/style.css");
    const made = await page.evaluate(
      async ({ source, pictures }) => {
        const worker = new Worker("/projects-worker.js", { type: "module" });
        await new Promise((done, fail) => {
          worker.onmessage = ({ data }) => {
            if (data.status === "ready") done();
            if (data.status === "failed") fail(new Error("failed"));
          };
        });
        let count = 0;
        const send = (message) =>
          new Promise((done, fail) => {
            const id = ++count;
            worker.addEventListener("message", ({ data }) => {
              if (data.id !== id) return;
              const { error } = data.reply;
              if (error) fail(new Error(message.request.do + " " + error));
              else done(data.reply);
            });
            worker.postMessage({ ...message, id });
          });
        const stamp = {
          ...{ seed: "0".repeat(32), who: "Chair", time: 1790000000 },
        };
        const { file } = await send({
          action: "create",
          request: { ...stamp, title: source.title, text: "", message: "One" },
        });
        const run = (request, bytes) =>
          send({
            action: "run",
            file,
            request: { ...stamp, ...request },
            bytes,
          });
        for (const picture of pictures)
          await run({ do: "picture" }, Uint8Array.from(picture).buffer);
        await run({ do: "save", doc: source.blocks });
        await run({ do: "page", page: source.page });
        const pages = await run({ do: "pages" });
        const what = { format: "pdf", draft: true, branch: "main" };
        const pdf = await run({ do: "export", ...what });
        worker.terminate();
        return { pages, pdf: Array.from(new Uint8Array(pdf.bytes)) };
      },
      {
        source,
        pictures: ["logo.png", "ferry.jpg"].map((name) => [
          ...bytes("../pictures/" + name),
        ]),
      },
    );
    // The browser puts the lines where the desktop does, and writes the same PDF.
    expect(made.pages).toEqual(approved);
    expect(
      Buffer.from(made.pdf).equals(bytes(`approved/${name}.pdf`)),
      "the PDF",
    ).toBe(true);

    test.skip(browserName !== "chromium", "Pictures are approved for one.");
    await page.goto("/");
    await page.locator("#projectList button").first().click();
    await page.evaluate(() => {
      window.print = () => {
        window.proof = document.querySelector("#printPages").cloneNode(true);
      };
    });
    await page.locator("#more").click();
    await page.locator("#print").click();
    await page.locator("#askOk").click();
    await page.waitForFunction(() => !!window.proof);
    const [width, height] = [approved.width, approved.height].map(Math.round);
    await page.setViewportSize({ width, height });
    await page.emulateMedia({ media: "print" });
    await page.evaluate(() => document.body.append(window.proof));
    // A sign that DocGit has no font for depends on the computer. The app names it.
    await page.evaluate((missing) => {
      for (const text of document.querySelectorAll("#printPages text"))
        if ([...missing].some((sign) => text.textContent.includes(sign)))
          text.remove();
    }, approved.missing);
    const sheets = page.locator("#printPages > svg");
    await expect(sheets).toHaveCount(approved.pages.length);
    await page.waitForFunction(() =>
      [...document.querySelectorAll("#printPages image")].every(
        (image) => image.getBoundingClientRect().width > 0,
      ),
    );
    // The app itself reads no picture of this kind, so they are compared beside it.
    const bench = await page.context().newPage();
    for (let at = 0; at < approved.pages.length; at++) {
      const shot = await sheets.nth(at).screenshot({
        path: `test-results/${name}-${at + 1}.png`,
      });
      const was = bytes(`approved/${name}-${at + 1}.png`);
      const { most, mean } = await apart(bench, shot, was);
      expect(mean, `page ${at + 1}, on average`).toBeLessThan(3);
      expect(most, `page ${at + 1}, at the worst place`).toBeLessThan(48);
    }
  });
