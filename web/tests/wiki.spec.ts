import { expect, test } from "@playwright/test"

test("the wiki shows today's prices, and those of older versions", async ({ page }) => {
  const errors: string[] = []
  page.on("pageerror", (error) => errors.push(error.message))
  await page.goto("/wiki.html")
  const lumberjack = page.locator('[data-building="lumberjack"]')
  // The newest version may be the same as now.
  await page.getByLabel("Compare with").selectOption("2026-12-24 before ticket 14")
  // A row for each level, with its price in each resource. No exact prices, so
  // that a balance round doesn't break this.
  const levels = lumberjack.locator("table").first()
  await expect(levels.locator("thead")).toContainText(/Level.*timber.*stone.*food.*Makes timber\/s/)
  await expect(levels.locator("tbody tr")).toHaveCount(10)
  await expect(levels.locator("tbody tr").first()).toContainText(/\d+ was \d+/)
  // A renamed upgrade is still the same one, and new ones have a mark.
  await expect(page.locator('[data-upgrade="core_warehouse"]')).toContainText("The castle is also a warehouse")
  // Only ruins that are on a map.
  await expect(page.getByText("3 tiles from the castle")).toBeVisible()
  await expect(page.getByText("1 tiles from the castle")).toHaveCount(0)

  await page.getByLabel("Only what changed").check()
  await expect(page.locator('[data-upgrade="supplies"]')).toBeVisible()
  await expect(page.locator('[data-upgrade="more_timber"]')).toHaveCount(0)
  await page.getByLabel("Compare with").selectOption("2026-12-25 before ticket 17")
  await expect(lumberjack).toBeVisible()
  await expect(page.locator('[data-building="harbour"]')).toHaveCount(0)

  await page.getByLabel("Compare with").selectOption("")
  await expect(page.locator('[data-upgrade="blessing"]')).toBeVisible()
  await expect(page.getByText(/\bwas\b/)).toHaveCount(0)

  // The chart can be read without a mouse.
  const chart = page.locator(".chart")
  await page.getByRole("link", { name: "Shrine" }).focus()
  await page.keyboard.press("Tab")
  await page.keyboard.press("ArrowRight")
  await expect(chart.locator(".tip")).toContainText("number 2")
  expect(errors).toEqual([])
})

test("the wiki leaves the game alone, and works on a phone", async ({ browser, baseURL }) => {
  const phone = await browser.newContext({ baseURL, viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
  const page = await phone.newPage()
  await page.goto("/wiki.html")
  // What you tap stays.
  const chart = page.locator(".chart")
  await chart.locator("svg").tap()
  await expect(chart.locator(".tip")).toContainText(/number \d/)
  await page.waitForTimeout(100)
  await expect(chart.locator(".tip")).toContainText(/number \d/)
  await expect(page.locator('[data-building="church"]')).toBeVisible()
  expect(await page.evaluate(() => Object.keys(localStorage))).toEqual([])
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(390)
})
