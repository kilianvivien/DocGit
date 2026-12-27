import { expect } from "@playwright/test";

/** What several tests do in the window. */
export async function useFrench(page) {
  if (await page.locator("#quickSettings").isVisible())
    await page.locator("#quickSettings").click();
  else {
    await page.locator("#more").click();
    await page.locator("#settings").click();
  }
  await page.locator("#french").click();
  await page.keyboard.press("Escape");
}
/** Choose a file with a button that opens the system's dialog. */
export async function choose(page, button, files) {
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    button.click(),
  ]);
  await chooser.setFiles(files);
}

// A Mac moves the caret with other keys.
const mac = process.platform === "darwin";
export const keys = {
  lineStart: mac ? "Meta+ArrowLeft" : "Home",
  lineEnd: mac ? "Meta+ArrowRight" : "End",
  textStart: mac ? "Meta+ArrowUp" : "Control+Home",
  textEnd: mac ? "Meta+ArrowDown" : "Control+End",
};

const surface = (page) => page.locator("#writing .text");
/** The lines of the page, without what the page adds around them. */
export const read = (page) =>
  surface(page).evaluate((text) =>
    [...text.children]
      .filter((block) => !block.matches(".gone, .notes"))
      .map((block) => {
        const copy = block.cloneNode(true);
        // A proposal shows its new words beside those of the text.
        for (const extra of copy.querySelectorAll(".gone, ins.noted"))
          extra.remove();
        return copy.textContent;
      })
      .join("\n"),
  );
export const expectText = (page, text) =>
  expect.poll(() => read(page)).toBe(text);
/** Put the caret in a block, or select up to another place. Without an offset: at the end. */
export async function select(page, from, start, to = undefined, end) {
  if (to === undefined) [to, end] = [from, start];
  await surface(page).focus();
  // The first focus places the caret a moment later, over a selection made at once.
  await page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );
  await surface(page).evaluate(
    (text, [from, start, to, end]) => {
      const at = (i, offset) => {
        const block = text.children[i];
        const walk = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
        let last;
        for (let node; (node = walk.nextNode()); last = node) {
          if (offset !== undefined && offset <= node.length)
            return [node, offset];
          offset -= offset === undefined ? 0 : node.length;
        }
        return last ? [last, last.length] : [block, 0];
      };
      const [a, b] = [at(from, start), at(to, end)];
      getSelection().setBaseAndExtent(...a, ...b);
    },
    [from, start, to, end],
  );
  // The editor hears of a selection just after it is made.
  await page.evaluate(() => new Promise(requestAnimationFrame));
}
/** Paste, like Ctrl+V. */
export const paste = (page, data) =>
  surface(page).evaluate((text, data) => {
    const clipboardData = new DataTransfer();
    for (const [type, value] of Object.entries(data))
      clipboardData.setData(type, value);
    const options = { clipboardData, bubbles: true, cancelable: true };
    text.dispatchEvent(new ClipboardEvent("paste", options));
  }, data);
/** Edit the text in place until it is this one, a line at a time. */
export async function write(page, next) {
  const old = (await read(page)).split("\n");
  const lines = next.split("\n");
  for (const [i, line] of lines.slice(0, old.length).entries()) {
    if (line === old[i]) continue;
    await select(page, i, 0, i);
    if (line) await page.keyboard.insertText(line);
    else await page.keyboard.press("Backspace");
  }
  if (lines.length < old.length) {
    await select(page, lines.length - 1, undefined, old.length - 1);
    await page.keyboard.press("Backspace");
  }
  const more = lines.slice(old.length);
  if (more.length) await select(page, old.length - 1, undefined);
  if (more.length > 20) {
    await page.keyboard.press("Enter");
    await paste(page, { "text/plain": more.join("\n") });
  } else
    for (const line of more) {
      await page.keyboard.press("Enter");
      await page.keyboard.insertText(line);
    }
  await expectText(page, next);
}
