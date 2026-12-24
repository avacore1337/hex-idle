import { expect, test } from "@playwright/test"

test("the wiki shows today's prices, and those of older versions", async ({ page }) => {
  const errors: string[] = []
  page.on("pageerror", (error) => errors.push(error.message))
  await page.goto("/wiki.html")
  const lumberjack = page.locator('[data-building="lumberjack"]')
  // The newest version may be the same as now.
  await page.getByLabel("Compare with").selectOption("2026-12-24 before ticket 14")
  // No exact prices, so that a balance round doesn't break this.
  await expect(lumberjack.locator("dd").first()).toContainText(/\d timber.*\d stone.*was \d+ timber, \d+ stone/)
  // One line for now and one for before.
  await expect(lumberjack.locator("path")).toHaveCount(2)
  await lumberjack.getByText("All levels").click()
  await expect(lumberjack.locator("tbody tr")).toHaveCount(10)
  // A renamed upgrade is still the same one, and new ones have a mark.
  await expect(page.locator('[data-upgrade="core_warehouse"]')).toContainText("The castle is also a warehouse")

  await page.getByLabel("Only what changed").check()
  await expect(page.locator('[data-upgrade="supplies"]')).toBeVisible()
  await expect(page.locator('[data-upgrade="blessing"]')).toHaveCount(0)

  await page.getByLabel("Compare with").selectOption("")
  await expect(page.locator('[data-upgrade="blessing"]')).toBeVisible()
  await expect(lumberjack.locator("path")).toHaveCount(1)
  await expect(page.getByText(/\bwas\b/)).toHaveCount(0)
  for (const what of ["total", "copies", "gives", "pays_back"]) {
    await page.getByLabel("Charts show").selectOption(what)
    await expect(lumberjack.locator("path")).toHaveCount(1)
  }

  // The values can be read without a mouse.
  await lumberjack.locator("summary").focus()
  await page.keyboard.press("Shift+Tab")
  await page.keyboard.press("ArrowRight")
  await expect(lumberjack.locator(".tip")).toContainText("level 2")
  expect(errors).toEqual([])
})

test("the wiki leaves the game alone, and works on a phone", async ({ browser, baseURL }) => {
  const phone = await browser.newContext({ baseURL, viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
  const page = await phone.newPage()
  await page.goto("/wiki.html")
  // What you tap stays.
  const farm = page.locator('[data-building="farm"]')
  await farm.locator("svg").tap()
  await expect(farm.locator(".tip")).toContainText(/level [5-7]/)
  await page.waitForTimeout(100)
  await expect(farm.locator(".tip")).toContainText(/level [5-7]/)
  await expect(page.locator('[data-building="church"]')).toBeVisible()
  expect(await page.evaluate(() => Object.keys(localStorage))).toEqual([])
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(390)
})
