import { expect, type Page, test } from "@playwright/test"

const tile = (page: Page, id: string) => page.locator(`[data-tile="${id}"]`)
const stock = (page: Page, name: string) => page.locator(`[data-resource="${name}"] td`).first()
const share = (page: Page, name: string) => page.locator(`[data-resource="${name}"] td`).last()
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true })
const hash = (page: Page) => page.locator("dt:text-is('Hash') + dd")

async function startPreset(page: Page, name: string) {
  await button(page, "Pause").click()
  await page.getByLabel("Preset").selectOption(name)
  await page.getByRole("group", { name: "Presets" }).getByRole("button").click()
}

test.beforeEach(async ({ page }) => {
  page.on("pageerror", (error) => {
    throw error
  })
  await page.goto("/")
  await button(page, "Pause").click()
})

test("a player can claim, build and upgrade", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await tile(page, "1,-1").click()
  await expect(button(page, "Claim")).toBeDisabled()
  await expect(page.getByText("Missing 10 timber, 5 stone.")).toBeVisible()

  await button(page, "Skip until affordable").click()
  await expect(page.locator("dt:text-is('Tick') + dd")).toHaveText("100")
  await button(page, "Claim").click()
  await expect(tile(page, "1,-1")).toHaveClass(/owned/)

  const lumberjack = page.getByRole("listitem").filter({ hasText: "Lumberjack" })
  await lumberjack.getByText("Skip until affordable").click()
  await button(page, "Lumberjack").click()
  await expect(tile(page, "1,-1")).toContainText("Lumberjack")
  await button(page, "Skip until affordable").click()
  await button(page, "Upgrade").click()
  await expect(tile(page, "1,-1")).toContainText("level 2")
  await expect(page.locator("dt:text-is('Cheated') + dd")).toHaveText("no")
})

test("time runs at the chosen speed and stops when paused", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const tick = page.locator("dt:text-is('Tick') + dd")
  await button(page, "+1 min").click()
  await expect(tick).toHaveText("600")
  await button(page, "100×").click()
  await expect.poll(async () => Number(await tick.textContent())).toBeGreaterThan(1000)
  await button(page, "Pause").click()
  const stopped = await tick.textContent()
  await page.waitForTimeout(400)
  await expect(tick).toHaveText(stopped ?? "")
})

test("soft cap presets show the promised income", async ({ page }) => {
  for (const [preset, expected] of [
    ["at_cap", "100%"],
    ["at_2x_cap", "25%"],
    ["at_3x_cap", "0%"],
  ] as const) {
    await startPreset(page, preset)
    await expect(share(page, "timber")).toHaveText(expected)
    await expect(share(page, "stone")).toHaveText(expected)
  }
})

test("in the stuck preset, only destroying helps", async ({ page }) => {
  await startPreset(page, "stuck")
  const owned = await page.locator(".tile.owned").evaluateAll((tiles) =>
    tiles.map((tile) => tile.getAttribute("data-tile") ?? ""),
  )
  expect(owned).toHaveLength(12)
  for (const id of owned.filter((id) => id !== "0,0")) {
    await tile(page, id).click()
    await button(page, "Skip until affordable").click()
    await expect(page.getByRole("status")).toContainText("Waiting won't help")
  }
  await expect(page.locator(".tile.claimable")).toHaveCount(0)

  await tile(page, "-1,0").click()
  await button(page, "Destroy").click()
  await button(page, "Warehouse").click()
  await expect(tile(page, "-1,0")).toContainText("Warehouse")
})

test("cheats", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await button(page, "Reveal map").click()
  await expect(page.locator(".tile")).toHaveCount(61)
  await button(page, "2× cap").click()
  await expect(stock(page, "metal")).toHaveText("200")

  await tile(page, "3,0").click()
  await page.getByLabel("level").fill("3")
  await button(page, "Place on 3,0").click()
  await expect(tile(page, "3,0")).toContainText("level 3")

  await page.getByLabel("Free purchases").check()
  await button(page, "0× cap").click()
  await button(page, "Upgrade").click()
  await expect(tile(page, "3,0")).toContainText("level 4")
  await expect(stock(page, "metal")).toHaveText("0")
  await expect(page.locator("dt:text-is('Cheated') + dd")).toHaveText("yes")
})

test("saves, JSON and replays bring back the same state", async ({ page }) => {
  await startPreset(page, "before_metal")
  await button(page, "+1 h").click()
  const before = (await hash(page).textContent()) ?? ""
  const box = page.getByLabel("Save or replay")

  for (const [show, load] of [
    ["Save text", "Load save"],
    ["Save JSON", "Load save"],
    ["Replay", "Play replay"],
  ] as const) {
    await button(page, show).click()
    const text = await box.inputValue()
    await startPreset(page, "fresh_start")
    await expect(hash(page)).not.toHaveText(before)
    await box.fill(text)
    await button(page, load).click()
    await expect(hash(page)).toHaveText(before)
  }

  await box.fill("nonsense")
  await button(page, "Load save").click()
  await expect(page.getByRole("status")).toContainText("isn't a complete save")
  await expect(hash(page)).toHaveText(before)

  await button(page, "Export preset").click()
  await expect(box).toHaveValue(/\[new_preset\.buildings/)
})

test("an invalid number in a cheat is explained", async ({ page }) => {
  await page.getByLabel("metal").fill("1,000")
  await button(page, "Set").click()
  await expect(page.getByRole("status")).not.toBeEmpty()
})

test("a replay that ends differently gives a warning", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await button(page, "Replay").click()
  const box = page.getByLabel("Save or replay")
  const replay = JSON.parse(await box.inputValue())
  await box.fill(JSON.stringify({ ...replay, state_hash: "0000000000000000" }))
  await button(page, "Play replay").click()
  await expect(page.getByRole("status")).toContainText("ended differently")
})

test("a stored game that can't be loaded is kept until you play", async ({ page }) => {
  const stored = () => page.evaluate(() => localStorage.getItem("hex-idle-dev"))
  // Runs before the page's own code, after the old page has stored its game.
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("broken")) localStorage.setItem("hex-idle-dev", "broken")
    sessionStorage.setItem("broken", "yes")
  })
  await page.reload()
  await expect(page.getByRole("status")).toContainText("can't be loaded")
  await page.reload()
  expect(await stored()).toBe("broken")
  await startPreset(page, "fresh_start")
  expect(await stored()).toContain("map_id")
})

test("the game survives a reload", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await expect(tile(page, "1,0")).toContainText("Warehouse")
  await page.reload()
  await expect(tile(page, "1,0")).toContainText("Warehouse")
})
