/** What several tests do in the window. */
export async function useFrench(page) {
  await page.locator("#more").click();
  await page.locator("#settings").click();
  await page.locator("#french").click();
  await page.keyboard.press("Escape");
}
export async function openTexts(page) {
  await page.goto("/");
  await page.locator("#compareTexts").click();
  await page.locator("#list button").first().click();
}
