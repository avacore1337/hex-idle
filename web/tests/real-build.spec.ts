import { expect, test } from "@playwright/test"
import { realPort } from "../playwright.config"

// The build that players get. All other tests need the dev menu.
const real = `http://localhost:${realPort}`

test("the real game can be played, and has no dev menu", async ({ page }) => {
  const errors: string[] = []
  page.on("pageerror", (error) => errors.push(error.message))
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto(real)
  await page.locator('[data-tile="1,-1"]').click()
  const panel = page.getByRole("region", { name: "Selected tile" })
  await panel.getByRole("listitem").filter({ hasText: "Lumberjack" }).getByRole("button").first().click()
  await expect(panel).toContainText("Lumberjack level 1")
  await page.locator('[data-resource="timber"]').hover()
  await expect(page.locator('[data-resource="timber"]')).toContainText("/s")

  await expect(page.getByRole("button", { name: /dev menu/ })).toHaveCount(0)
  await expect(page.getByText("Skip until affordable")).toHaveCount(0)
  await expect(page.locator("aside")).toHaveCount(0)
  expect(errors).toEqual([])
})

test("the real game goes on with a saved game from a dev build, even with cheats", async ({ page, context }) => {
  await page.goto("/")
  await page.getByRole("button", { name: "Pause", exact: true }).click()
  await page.getByLabel("castle level").fill("3")
  await page.getByRole("button", { name: "Set castle level" }).click()
  await page.getByRole("button", { name: "Save JSON" }).click()
  const save = await page.getByLabel("Save or replay").inputValue()

  const player = await context.newPage()
  await player.addInitScript((save) => {
    localStorage.setItem("hex-idle-performance", "yes")
    localStorage.setItem("hex-idle-dev", save)
  }, save)
  await player.goto(real)
  await expect(player.locator('[data-tile="0,0"]')).toContainText("level 3")
  await expect(player.getByRole("region", { name: "Your rescued game" })).toHaveCount(0)
})
