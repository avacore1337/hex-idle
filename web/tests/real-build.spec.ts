import { readFile } from "node:fs/promises"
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

test("players can take their game along as text, load it, and start all over", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto(real)
  const settings = page.getByRole("dialog", { name: "Settings" })
  const click = (name: string) => settings.getByRole("button", { name }).click()
  const open = () => page.getByRole("button", { name: "Settings" }).click()
  const text = settings.getByLabel("Your game as text")
  const forest = page.locator('[data-tile="1,-1"]')
  await forest.click()
  const panel = page.getByRole("region", { name: "Selected tile" })
  await panel.getByRole("listitem").filter({ hasText: "Lumberjack" }).getByRole("button").first().click()
  await expect(forest).toContainText("Lumberjack")

  await open()
  const [file] = await Promise.all([page.waitForEvent("download"), click("Download save")])
  expect(file.suggestedFilename()).toMatch(/^hex-idle-\d{4}-\d\d-\d\d\.txt$/)
  const save = await readFile(await file.path(), "utf8")
  expect(save).toMatch(/^[A-Za-z0-9+/]{100,}=*$/)
  await click("Copy save")
  expect(await text.inputValue()).toMatch(/^[A-Za-z0-9+/]{100,}=*$/)

  // It asks first.
  await click("Start all over")
  await click("No")
  await expect(forest).toContainText("Lumberjack")
  await click("Start all over")
  await click("Yes, start over")
  await expect(settings).toHaveCount(0)
  await expect(forest).not.toContainText("Lumberjack")

  await open()
  await text.fill("nonsense")
  await click("Load this text")
  await expect(settings).toContainText("this isn't a complete save text")
  await expect(settings.getByRole("button", { name: "Yes, load it" })).toHaveCount(0)
  await text.fill(save)
  await click("Load this text")
  await click("Yes, load it")
  await expect(settings).toHaveCount(0)
  await expect(forest).toContainText("Lumberjack")

  await open()
  await expect(settings.getByRole("link", { name: "All prices and numbers" })).toHaveAttribute("href", "./wiki.html")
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
