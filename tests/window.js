/** What several tests do in the window. */
export async function useFrench(page) {
  await page.locator("#more").click();
  await page.locator("#settings").click();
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
