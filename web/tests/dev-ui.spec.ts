import { readFileSync } from "node:fs"
import { expect, type Page, test } from "@playwright/test"
import { start } from "../start.mjs"

const tile = (page: Page, id: string) => page.locator(`[data-tile="${id}"]`)
const stock = (page: Page, name: string) => page.locator(`[data-resource="${name}"] .stock`)
const slowed = (page: Page, name: string) => page.locator(`[data-resource="${name}"] .slowed`)
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true })
const hash = (page: Page) => page.locator("dt:text-is('Hash') + dd")

async function startPreset(page: Page, name: string) {
  await button(page, "Pause").click()
  await page.getByLabel("Preset").selectOption(name)
  await page.getByRole("group", { name: "Presets" }).getByRole("button").click()
}

const rescueCard = (page: Page) => page.getByRole("region", { name: "Your rescued game" })

/** From the save, as the dev menu shows it. */
async function relicsAndUpgrades(page: Page) {
  await button(page, "Save JSON").click()
  const { relics, upgrades, spent } = JSON.parse(await page.getByLabel("Save or replay").inputValue()).meta
  return { relics, upgrades, spent } as {
    relics: number
    upgrades: Record<string, number>
    spent: { relics: number; gold: string }
  }
}

/** By id, because names change and two upgrades can have the same one. */
async function setUpgrade(page: Page, id: string) {
  await page.getByLabel("Upgrade", { exact: true }).selectOption({ value: id })
  await button(page, "Set upgrade").click()
}

/** So that a ship can come. Leaves the core selected. */
async function placeHarbour(page: Page) {
  await button(page, "Reveal map").click()
  await tile(page, "0,3").click()
  await page.getByLabel("Building", { exact: true }).selectOption("Harbour")
  await page.getByLabel("level", { exact: true }).fill("1")
  await button(page, "Place on 0,3").click()
  await tile(page, "0,0").click()
}

/** Beside the plus in the middle, where a second click would buy the land. */
async function selectOnly(page: Page, id: string) {
  const box = await tile(page, id).locator("polygon").last().boundingBox()
  if (!box) throw new Error(`there is no tile ${id}`)
  await page.mouse.click(box.x + box.width * 0.85, box.y + box.height / 2)
}

/** Turns something on or off in the settings, and closes them. */
async function toggleSetting(page: Page, name: string) {
  const box = page.getByRole("dialog", { name: "Settings" })
  await button(page, "Settings").click()
  await box.getByLabel(name).click()
  await box.getByRole("button", { name: "Close" }).click()
  await expect(box).toHaveCount(0)
}

/** Far enough to see the whole shrine. */
async function zoomOut(page: Page) {
  const shrine = page.getByRole("region", { name: "Shrine" })
  for (let i = 0; i < 4; i++) await shrine.getByRole("button", { name: "Zoom out" }).click()
}

test.beforeEach(async ({ page }) => {
  page.on("pageerror", (error) => {
    throw error
  })
  // Its tiles are elements that a test can find, and it is fast without a graphics card.
  await page.addInitScript(() => {
    if (!localStorage.getItem("hex-idle-performance")) localStorage.setItem("hex-idle-performance", "yes")
  })
  await page.goto("/")
  await button(page, "Pause").click()
})

test("a branch opens with its preset once", async ({ page }) => {
  const scouts = page.getByRole("region", { name: "Scouts" })
  await expect(scouts).toHaveCount(0)
  let preset = "many_scouts"
  await page.route("**/src/start.ts*", (route) =>
    route.fulfill({
      contentType: "text/javascript",
      body: `export const start = ${JSON.stringify({ branch: "some-branch", preset })}`,
    }),
  )
  // Also in the place of a stored game.
  await page.reload()
  await expect(scouts).toBeVisible()
  await expect(page.getByLabel("Preset")).toHaveValue("many_scouts")
  // After that, it's a game like any other.
  await startPreset(page, "fresh_start")
  await expect(scouts).toHaveCount(0)
  await page.reload()
  await expect(button(page, "Pause")).toBeVisible()
  await expect(scouts).toHaveCount(0)
  // Until the branch gets another start. One that doesn't exist changes nothing.
  preset = "no_such_preset"
  await page.reload()
  await expect(page.locator("body")).toContainText("there is no preset called `no_such_preset`")
  await expect(scouts).toHaveCount(0)
  preset = "first_scout"
  await page.reload()
  await expect(scouts).toBeVisible()
})

test("the start of the branch exists", async ({ page }) => {
  await page.getByLabel("Preset").selectOption(start.preset)
})

test("a player can claim, build and upgrade", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await tile(page, "-1,1").click()
  const claim = page.getByRole("listitem").filter({ has: button(page, "Claim") })
  const price = claim.locator("[data-amount]")
  await expect(price).toHaveText([/160\.0 \/ 55\.00/, /160\.0 \/ 55\.00/])
  await expect(price.first()).not.toHaveClass(/short/)
  await button(page, "Claim").click()
  await expect(tile(page, "-1,1")).toHaveClass(/owned/)
  await selectOnly(page, "-1,0")
  await button(page, "Claim").click()
  await expect(tile(page, "-1,0")).toHaveClass(/owned/)

  // Two claims and a lumberjack are nearly all there is to start with.
  await selectOnly(page, "1,-1")
  await button(page, "Lumberjack").click()
  await expect(tile(page, "1,-1")).toContainText("Lumberjack")
  await selectOnly(page, "-1,1")
  await expect(button(page, "Lumberjack")).toBeDisabled()
  const lumberjack = page.getByRole("listitem").filter({ hasText: "Lumberjack" })
  await expect(lumberjack.locator("[data-amount]").first()).toHaveClass(/short/)
  await lumberjack.getByText("Skip until affordable").click()
  await expect(page.locator("dt:text-is('Tick') + dd")).not.toHaveText("0")
  await button(page, "Lumberjack").click()
  await expect(tile(page, "-1,1")).toContainText("Lumberjack")
  await button(page, "Skip until affordable").click()
  await button(page, "Upgrade").click()
  await expect(tile(page, "-1,1")).toContainText("level 2")
  await expect(page.locator("dt:text-is('Cheated') + dd")).toHaveText("no")
})

test("several levels can be bought at once", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await tile(page, "1,0").click()
  const several = page.getByRole("button", { name: /^Buy \d+ levels$/ })
  await expect(several).toHaveText("Buy 2 levels")
  await expect(several).toBeDisabled()
  await button(page, "3× cap").click()
  await expect(several).toBeEnabled()
  const levels = Number((await several.textContent())?.match(/\d+/)?.[0])
  expect(levels).toBeGreaterThan(2)
  await several.click()
  await expect(tile(page, "1,0")).toContainText(`level ${1 + levels}`)
  await expect(button(page, "Upgrade")).toBeDisabled()
})

test("a double click on the plus buys land, and one click only selects it", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await button(page, "1× cap").click()
  const place = await tile(page, "-1,1").locator(".ground").boundingBox()
  if (!place) throw new Error("the tile isn't there")
  const middle = { x: place.x + place.width / 2, y: place.y + place.height / 2 }
  const price = page.locator(".plus-price")
  await page.mouse.move(middle.x + 30, middle.y)
  await expect(price).toHaveCount(0)
  await page.mouse.click(middle.x + 30, middle.y)
  await expect(button(page, "Claim")).toBeVisible()
  await page.mouse.move(middle.x + 2, middle.y)
  await expect(price).toContainText("timber")
  // The price shows up also when you can afford it while the mouse is still.
  await page.evaluate(() => {
    const press = (name: string) =>
      [...document.querySelectorAll("button")].find((it) => it.textContent?.trim() === name)?.click()
    press("0× cap")
    setTimeout(() => press("1× cap"), 500)
  })
  await expect(price).toHaveCount(0)
  await expect(price).toContainText("timber")
  await page.mouse.click(middle.x + 2, middle.y)
  await page.waitForTimeout(600)
  await page.mouse.click(middle.x + 2, middle.y)
  await expect(tile(page, "-1,1")).toHaveClass(/claimable selected/)
  await page.waitForTimeout(600)
  await page.mouse.dblclick(middle.x + 2, middle.y)
  await expect(tile(page, "-1,1")).toHaveClass(/owned/)
  await expect(price).toHaveCount(0)
})

test("the tutorial leads the way", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const card = page.getByRole("region", { name: "Tutorial" })
  const pointed = page.locator(".overlay .wanted")
  await expect(card).toContainText("Timber first")
  await expect(card).toContainText("Step 1 of 17")
  await expect(pointed).toHaveCount(1)

  await tile(page, "1,-1").click()
  await expect(button(page, "Lumberjack")).toHaveClass(/wanted/)
  await button(page, "Lumberjack").click()
  await expect(card).toContainText("Then stone")
  // The step survives a reload.
  await page.reload()
  await expect(card).toContainText("Then stone")

  // The text can be closed, also after a reload, and opened again.
  await button(page, "Close").click()
  await expect(card).not.toContainText("quarry")
  expect((await card.boundingBox())?.height).toBeLessThan(36)
  await page.reload()
  await expect(card).toContainText("Then stone")
  await expect(card).not.toContainText("quarry")
  await expect(pointed).toHaveCount(1)
  await button(page, "Open").click()
  await expect(card).toContainText("quarry")

  // It can be skipped, and what you do still counts.
  await button(page, "Skip tutorial").click()
  await expect(card).toHaveCount(0)
  await expect(pointed).toHaveCount(0)
  await button(page, "Skip until affordable").click()
  await tile(page, "0,-1").click()
  await button(page, "2× cap").click()
  await button(page, "Quarry").click()
  await toggleSetting(page, "Tutorial")

  // A hint comes first, and can be clicked away.
  await expect(card).toContainText("Your store is full")
  await button(page, "Got it").click()
  await expect(card).toContainText("Room for more")
})

test("the tutorial goes on at the shrine", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const card = page.getByRole("region", { name: "Tutorial" })
  await page.getByLabel("Tutorial step").selectOption("Set sail")
  await button(page, "Go to step").click()
  await expect(card).toContainText("Set sail")
  await page.getByLabel("castle level").fill("5")
  await button(page, "Set castle level").click()
  await placeHarbour(page)
  await button(page, "Got it").click()
  const sail = page.getByRole("button", { name: /^Set sail/ })
  await expect(sail).toHaveClass(/wanted/)
  await sail.click()
  await button(page, "Yes, set sail").click()
  await expect(card).toContainText("The shrine")
  // This run gave just 3 relics, so one of them has to wait.
  for (const upgrade of ["blessing", "lumber_mill", "masons_yard"]) {
    await page.locator(`[data-upgrade="${upgrade}"]`).click()
  }
  await expect(card).toContainText("And again")
  await button(page, "Next island").click()
  // Only a hint is left, about the first of those.
  await expect(card).toContainText("Good neighbours")
  await button(page, "Got it").click()
  await expect(card).toHaveCount(0)
})

test("the tutorial and golden edges say what to buy first", async ({ page }) => {
  await startPreset(page, "first_shrine")
  const card = page.getByRole("region", { name: "Tutorial" })
  const golden = page.locator("[data-recommended]")
  const wanted = page.locator(".node.wanted")
  await expect(card).toContainText("The shrine")
  await expect(golden).toHaveCount(1)
  // Nothing about the way to the next island yet.
  await expect(page.locator(".node")).toHaveCount(1)
  await page.locator('[data-upgrade="blessing"]').hover()
  await expect(page.getByRole("tooltip")).toContainText("Recommended")
  await page.locator('[data-upgrade="blessing"]').click()

  await expect(page.locator('[data-upgrade="bridge"]')).toBeVisible()
  await expect(page.locator('[data-upgrade="sea_chart"]')).toHaveCount(0)
  await expect(card).toContainText("0 of 3")
  await expect(golden).toHaveCount(3)
  await expect(wanted).toHaveCount(3)
  await page.locator('[data-upgrade="smelter"]').click()
  await expect(card).toContainText("1 of 3")
  await expect(golden).toHaveCount(2)
  await expect(wanted).toHaveCount(2)

  // The card never covers the upgrades.
  const shrine = await page.getByRole("region", { name: "Shrine" }).boundingBox()
  const beside = await card.boundingBox()
  expect(beside?.x).toBeGreaterThanOrEqual((shrine?.x ?? 0) + (shrine?.width ?? 0))

  // Without relics it says how to go on, and the edges stay for the next visit.
  await page.getByRole("spinbutton", { name: "relics" }).fill("0")
  await button(page, "Set relics").click()
  await expect(card).toContainText("And again")
  await expect(golden).toHaveCount(2)
  await expect(button(page, "Next island")).toHaveClass(/wanted/)

  // The last step has one button, and hints still come after it.
  await expect(card.getByRole("button")).toHaveText(["Finish"])
  await button(page, "Finish").click()
  await expect(card).toHaveCount(0)
  await button(page, "Next island").click()
  await button(page, "2× cap").click()
  await expect(card).toContainText("Hint")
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

test("time passing leaves the dev panel's controls alone", async ({ page }) => {
  // Or open dropdowns flicker.
  await page.evaluate(() => {
    const observer = new MutationObserver((changes) => {
      for (const { target } of changes) {
        const element = target instanceof Element ? target : target.parentElement
        if (element?.closest("select, button, input")) document.body.dataset.touched = "yes"
      }
    })
    const panel = document.querySelector("aside")
    if (!panel) throw new Error("there is no dev panel")
    observer.observe(panel, { subtree: true, childList: true, attributes: true, characterData: true })
  })
  const tick = page.locator("dt:text-is('Tick') + dd")
  const before = Number(await tick.textContent())
  await button(page, "+1 min").click()
  await expect(tick).toHaveText(String(before + 600))
  await expect(page.locator("body")).not.toHaveAttribute("data-touched")
})

test("presets along the game come first, in order, and those for testing apart", async ({ page }) => {
  const group = (label: string) => page.getByLabel("Preset").locator(`optgroup[label="${label}"] option`)
  const steps = await group("Steps of the game").allTextContents()
  expect(steps.slice(0, 2)).toEqual(["fresh_start", "first_warehouse"])
  expect(steps.at(-1)).toBe("before_winning")
  await expect(group("For testing").filter({ hasText: "cap" })).toHaveCount(3)
})

test("soft cap presets show the promised income", async ({ page }) => {
  for (const [preset, expected] of [
    ["at_cap", "100%"],
    ["at_2x_cap", "25%"],
    ["at_3x_cap", "0%"],
  ] as const) {
    await startPreset(page, preset)
    for (const name of ["timber", "stone"]) {
      await stock(page, name).hover()
      await expect(page.getByRole("tooltip")).toContainText(`${expected} of normal`)
      await expect(slowed(page, name)).toBeVisible({ visible: preset !== "at_cap" })
    }
  }
})

test("each resource has its own cap", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await expect(stock(page, "timber")).toContainText("/ 995.0")
  await expect(stock(page, "stone")).toContainText("/ 930.0")
  await expect(stock(page, "metal")).toContainText("/ 930.0")
})

test("in the stuck preset, only destroying helps", async ({ page }) => {
  await startPreset(page, "stuck")
  const owned = await page.locator(".tile.owned").evaluateAll((tiles) =>
    tiles.map((tile) => tile.getAttribute("data-tile") ?? ""),
  )
  expect(owned).toHaveLength(19)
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

test("a price that doesn't fit in the store says so", async ({ page }) => {
  await startPreset(page, "stuck")
  await tile(page, "-1,0").click()
  const stone = page.locator('.tile-panel [data-amount="stone"]').first()
  const details = page.getByRole("tooltip")
  await stone.hover()
  await expect(details).toContainText(/Above 3× cap of [\d.K]+:\s+income stops\. Build warehouses\./)
  await expect(details).toBeInViewport({ ratio: 1 })

  await startPreset(page, "first_warehouse")
  await tile(page, "0,0").click()
  await stone.hover()
  await expect(details).toContainText("Above cap of 930.0: income slows down. Build warehouses.")
  // Whoever has enough doesn't need to know.
  await expect(stone.locator(".too-big")).toBeVisible()
  await button(page, "3× cap").click()
  await expect(stone.locator(".too-big")).toHaveCount(0)
})

test("a tooltip low in the side panel opens upwards, and nothing moves", async ({ page }) => {
  await startPreset(page, "stuck")
  await tile(page, "-1,0").click()
  const last = page.locator(".tile-panel .info").last()
  const side = page.locator(".side")
  const line = await last.boundingBox()
  if (!line) throw new Error("no price is marked")
  // The panel ends right below the line.
  await page.setViewportSize({ width: 1500, height: Math.ceil(line.y + line.height) + 20 })
  await last.scrollIntoViewIfNeeded()
  const height = await side.evaluate((panel) => panel.scrollHeight)
  const place = await last.boundingBox()
  await last.hover()
  await expect(page.getByRole("tooltip")).toBeInViewport({ ratio: 1 })
  expect(await last.boundingBox()).toEqual(place)
  expect(await side.evaluate((panel) => panel.scrollHeight)).toBe(height)
})

test("the map only moves when the player moves it", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await expect(page.locator(".tile")).toHaveCount(30)
  const place = async () => {
    const box = await tile(page, "0,0").locator(".ground").boundingBox()
    if (!box) throw new Error("the core isn't visible")
    return { x: Math.round(box.x), y: Math.round(box.y), width: Math.round(box.width) }
  }
  const before = await place()
  await button(page, "Reveal map").click()
  await expect(page.locator(".tile")).toHaveCount(331)
  expect(await place()).toEqual(before)

  // Dragging moves the map and doesn't select the tile below.
  const [x, y] = [before.x + 150, before.y + 40]
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x + 60, y + 30, { steps: 4 })
  await page.mouse.up()
  expect(await place()).toEqual({ x: before.x + 60, y: before.y + 30, width: before.width })
  await expect(tile(page, "0,0")).toHaveClass(/selected/)

  await tile(page, "2,0").click()
  await expect(tile(page, "2,0")).toHaveClass(/selected/)
  await page.mouse.wheel(0, -200)
  await expect.poll(async () => (await place()).width).toBeGreaterThan(before.width)
  await button(page, "Centre").click()
  await expect.poll(place).toEqual(before)
})

test("there is a picture for every terrain and building", async ({ page }) => {
  await startPreset(page, "everything_built")
  const maps = await page.getByLabel("Map", { exact: true }).locator("option").allTextContents()
  for (const map of [null, ...maps]) {
    if (map) {
      await page.getByRole("combobox", { name: "Map" }).selectOption(map)
      await page.getByRole("group", { name: "New game" }).getByRole("button").click()
      await button(page, "Reveal map").click()
    }
    await expect(page.locator(".ground.pictured").first()).toBeAttached()
    await expect(page.locator(".ground:not(.pictured)")).toHaveCount(0)
  }
  await page.getByLabel("Pictures on the map").uncheck()
  await expect(page.locator(".ground.pictured")).toHaveCount(0)
})

test("there is an icon for every upgrade", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const choice = page.getByLabel("Upgrade", { exact: true })
  const ids = await choice.locator("option").evaluateAll((all) => all.map((one) => (one as HTMLOptionElement).value))
  const data = readFileSync(new URL("../../data/upgrades.toml", import.meta.url), "utf8")
  expect(ids).toHaveLength(data.match(/^\[\w+\]$/gm)?.length ?? 0)
  for (const id of ids) await setUpgrade(page, id)
  await button(page, "Shrine").click()
  await expect(page.locator("[data-upgrade]")).toHaveCount(ids.length)
  await expect(page.locator("[data-upgrade] img")).toHaveCount(ids.length)
})

test("the map shows what you own and what you can buy", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const sides = async (id: string) =>
    ((await tile(page, id).locator(".border").getAttribute("d")) ?? "").split("M").length - 1
  // Every run starts with a forest, hills and plains.
  await expect(page.locator(".tile.owned")).toHaveCount(4)
  expect(await sides("0,0")).toBe(3)
  await button(page, "0× cap").click()
  await expect(page.locator(".buy")).toHaveCount(0)
  await button(page, "1× cap").click()
  await expect(page.locator(".buy")).toHaveCount(10)

  await selectOnly(page, "-1,0")
  await button(page, "Claim").click()
  // One line around all of them, and none between them.
  await expect(page.locator(".border")).toHaveCount(5)
  expect(await sides("0,0")).toBe(2)
  expect(await sides("-1,0")).toBe(4)
})

test("a tile shows only what fits, also before you own it", async ({ page }) => {
  await startPreset(page, "mid_run")
  const plans = page.getByRole("list", { name: "Can be built here" }).getByRole("listitem")
  // A rich mountain that isn't ours yet.
  await selectOnly(page, "-2,0")
  await expect(plans).toHaveText([/^Mine.*238\.1/, /^Church/, /^Quarry/, /^Warehouse/])
  await expect(page.getByText("What is built here makes 50% more metal.")).toBeVisible()
  // Hills that we own.
  await tile(page, "1,1").click()
  await expect(page.getByText("What is built here makes")).toHaveCount(0)
  await expect(plans).toHaveCount(0)
  await expect(button(page, "Quarry")).toBeEnabled()
  await expect(page.getByText("/ 238.1").first()).toBeVisible()
  await expect(button(page, "Lumberjack")).toHaveCount(0)
  await expect(page.getByText("Wrong terrain")).toHaveCount(0)
})

test("upgrades that are missing are greyed out with their name", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const plan = (name: string) =>
    page
      .getByRole("list", { name: "Can be built here" })
      .getByRole("listitem")
      .filter({ hasText: new RegExp(`^${name}`) })
  await tile(page, "-1,0").click()
  await expect(plan("Warehouse")).not.toHaveClass(/locked/)
  await expect(plan("Church")).not.toHaveClass(/locked/)
  await expect(plan("Smelter")).toHaveClass(/locked/)
  await setUpgrade(page, "smelter")
  await expect(plan("Smelter")).not.toHaveClass(/locked/)
  await selectOnly(page, "-1,1")
  await expect(plan("Farm")).toContainText("Needs “Cleared meadows”")
})

test("setting sail, buying upgrades and starting again", async ({ page }) => {
  await startPreset(page, "before_sailing")
  const relics = page.getByRole("region", { name: "Relics" })
  const shrine = page.getByRole("region", { name: "Shrine" })
  await expect(relics.locator(".total")).toHaveText(/0 relics\s*\+13 this run/)
  await expect(relics.locator("dl")).toHaveCount(0)
  await relics.locator(".total").hover()
  const upgrade = (id: string) => page.locator(`[data-upgrade="${id}"]`)
  // Levels 3 and 2: 6 + 3. And 200 faith is worth 20 + 30 + 45 + 67.5.
  await expect(relics.locator("dd")).toContainText([
    "+0",
    "+9",
    "+0",
    "+4 for 200.0",
    "+13",
    "0.060 faith",
    "37.50 / 101.3",
    "0d 00h 17m 43s",
  ])

  await expect(relics.locator("dt")).toContainText(["Castle level 2", "2 churches", "0 ruins"])

  // Looking is always possible, buying isn't.
  await button(page, "Shrine").click()
  await expect(upgrade("more_stone")).toHaveClass(/expensive/)
  // The test tool waits for elements that say they are disabled.
  await upgrade("more_stone").click({ force: true })
  await expect(upgrade("more_stone")).toContainText("0/5")
  await button(page, "Back to the map").click()
  await expect(shrine).toHaveCount(0)

  await button(page, "Set sail for +13").click()
  await button(page, "Not yet").click()
  await button(page, "Set sail for +13").click()
  await button(page, "Yes, set sail").click()
  // A ship brings them, and the counter counts them.
  await expect(page.locator(".flight .relic")).toHaveCount(13)
  await expect(shrine).toContainText("13 relics to spend")
  await expect(page.locator(".flight")).toHaveCount(0)
  await button(page, "+1 h").click()
  await expect(page.locator("dt:text-is('Tick') + dd")).toHaveText("0")

  // Upgrades hide behind the one they grow from.
  await expect(upgrade("rich_quarry")).toHaveCount(0)
  await expect(upgrade("more_stone")).toHaveClass(/affordable/)
  await upgrade("more_stone").click()
  await expect(page.getByRole("tooltip")).toContainText("+25% → +50% stone")
  await upgrade("more_stone").click()
  await upgrade("rich_quarry").click()
  await expect(upgrade("rich_quarry")).toHaveClass(/complete/)
  await upgrade("more_stone").click()
  await expect(upgrade("steady_stone")).toHaveClass(/expensive/)
  await upgrade("steady_stone").click({ force: true })
  await expect(upgrade("steady_stone")).toContainText("0/5")
  await expect(shrine).toContainText(/5 relics\s+to spend/)
  const summary = page.getByRole("region", { name: "Bonuses" })
  await expect(summary).toContainText("+125% stone")
  await expect(summary).toContainText("Quarry on rich mountain")

  // Each section shows what it is about. Storage and scouts grow from land.
  await expect(page.locator("[data-symbol]")).toHaveCount(6)
  await expect(page.locator('[data-symbol="storage"]')).toHaveCount(0)
  // The ground covers the empty tiles too.
  const tiles = await page.locator(".ground-tile").count()
  expect(tiles).toBeGreaterThan(3 * (await page.locator("[data-upgrade]").count()))
  await expect(page.locator('[data-upgrade="blessing"] img')).toHaveAttribute("src", /shrine-2/)

  // Being between runs survives a reload.
  await page.reload()
  await expect(page.locator(".flight")).toHaveCount(0)
  await expect(shrine).toContainText(/5 relics\s+to spend/)
  await button(page, "Next island").click()
  await expect(shrine).toHaveCount(0)
  await expect(page.locator(".tile.owned")).toHaveCount(4)
  await expect(relics.locator(".total strong")).toHaveText("5")
  await page.locator(".bonuses").hover()
  await expect(summary).toContainText("+125% stone")
})

test("relics arrive also when the shrine is already open", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await button(page, "Shrine").click()
  await button(page, "Set sail for +13").click()
  await button(page, "Yes, set sail").click()
  await expect(page.locator(".flight .relic")).toHaveCount(13)
  // Buying something doesn't wait for them.
  await page.locator('[data-upgrade="more_stone"]').click()
  await expect(page.locator(".flight")).toHaveCount(0)
  await expect(page.getByRole("region", { name: "Shrine" })).toContainText("12 relics to spend")
})

test("nothing in the shrine moves when more upgrades show up", async ({ page }) => {
  await startPreset(page, "later_run")
  await expect(tile(page, "0,0")).toBeVisible()
  await button(page, "Shrine").click()
  // The map would only distract.
  await expect(tile(page, "0,0")).toBeHidden()
  const places = () =>
    page
      .locator("[data-symbol]")
      .evaluateAll((all) => all.map((symbol) => ["data-symbol", "style"].map((name) => symbol.getAttribute(name))))
  const before = await places()
  expect(before.length).toBeGreaterThan(5)
  await setUpgrade(page, "cheaper_churches")
  await expect(page.locator('[data-upgrade="cheaper_churches"]')).toHaveClass(/owned/)
  expect(await places()).toEqual(expect.arrayContaining(before))
})

test("the first run ends once it is worth 3 relics, and the middle comes first", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const relics = page.getByRole("region", { name: "Relics" })
  const sail = page.getByRole("button", { name: /^Set sail/ })
  await expect(sail).toHaveCount(0)
  await expect(relics).toContainText("A ship comes once this run is worth 3 relics.")
  await page.getByLabel("castle level").fill("5")
  await button(page, "Set castle level").click()
  await expect(relics).toContainText("The ship needs a harbour.")
  await placeHarbour(page)
  await sail.click()
  await button(page, "Yes, set sail").click()

  // Only the one in the middle, with a line to each of four sections and to the
  // first goal.
  const upgrade = (id: string) => page.locator(`[data-upgrade="${id}"]`)
  await expect(page.locator("[data-upgrade]")).toHaveCount(1)
  await expect(page.locator(".hint")).toHaveCount(5)
  await upgrade("blessing").click()
  await expect(page.locator("[data-upgrade]")).toHaveCount(6)
  await expect(page.getByRole("region", { name: "Bonuses" })).toContainText("+50% income of everything")
  // A section starts with the building that boosts it.
  await expect(upgrade("more_stone")).toHaveCount(0)
  await upgrade("masons_yard").click()
  await upgrade("more_stone").click()
  await expect(page.getByRole("tooltip")).toContainText("Better chisels")
  // One you own lights up under the mouse too.
  const background = () =>
    upgrade("more_stone").locator("span").evaluate((span) => getComputedStyle(span).background)
  const lit = await background()
  await upgrade("supplies").hover()
  expect(await background()).not.toBe(lit)
  // Nothing grows from the last one of a section.
  await zoomOut(page)
  await setUpgrade(page, "steady_stone")
  await upgrade("forest_quarry").hover()
  await expect(page.getByRole("tooltip")).toContainText("Mossy boulders")
  await expect(page.getByRole("tooltip")).not.toContainText("Leads to more upgrades")
  await upgrade("supplies").hover()
  await expect(page.getByRole("tooltip")).toContainText("Leads to more upgrades")
})

test("only the harbour sets sail, and not a watermill on the river", async ({ page }) => {
  await startPreset(page, "before_sailing")
  const panel = page.getByRole("region", { name: "Selected tile" })
  await placeHarbour(page)
  await tile(page, "0,3").click()
  await expect(panel.getByRole("button", { name: "Set sail" })).toBeVisible()
  await tile(page, "-1,3").click()
  await page.getByLabel("Building", { exact: true }).selectOption("Watermill")
  await button(page, "Place on -1,3").click()
  await expect(panel).toContainText("Watermill level 1")
  await expect(panel.getByRole("button", { name: "Set sail" })).toHaveCount(0)
})

test("buildings show what they would change", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  const option = (name: string) => page.getByRole("listitem").filter({ hasText: name })
  const change = (name: string, label: string) =>
    option(name).locator(`[data-change="${label}"]`)
  // A lumberjack at level 1, next to the core.
  await tile(page, "1,-1").click()
  await expect(change("Upgrade", "timber/s")).toContainText("2.000 → 4.000")
  await expect(change("Upgrade", "timber cap")).toContainText("995.0 → 1.131K")
  await expect(change("Destroy", "timber/s")).toContainText("2.000 → 1.000")

  // Before you own the land. The mill counts the lumberjack beside it.
  await setUpgrade(page, "lumber_mill")
  await tile(page, "0,-1").click()
  await expect(change("Quarry", "stone/s")).toContainText("1.000 → 2.000")
  await tile(page, "2,-2").click()
  await expect(change("Lumber mill", "timber/s")).toContainText("2.000 → 2.100")
  await expect(change("Church", "relics")).toContainText("0 → 1")
  await expect(option("Lumber mill")).toContainText("+10% per level")
  await setUpgrade(page, "better_mills")
  await expect(option("Lumber mill")).toContainText("+15% per level")
})

test.describe("on a small touch screen", () => {
  test.use({ hasTouch: true, viewport: { width: 1366, height: 650 } })

  test("two taps on the plus buy land, and one only selects it", async ({ page }) => {
    await startPreset(page, "first_warehouse")
    await button(page, "1× cap").click()
    const place = await tile(page, "-1,1").locator(".ground").boundingBox()
    if (!place) throw new Error("the tile isn't there")
    const [x, y] = [place.x + place.width / 2, place.y + place.height / 2]
    await page.touchscreen.tap(x, y)
    await expect(button(page, "Claim")).toBeVisible()
    // Too late for a double tap.
    await page.waitForTimeout(700)
    await page.touchscreen.tap(x, y)
    await expect(tile(page, "-1,1")).not.toHaveClass(/owned/)
    await page.touchscreen.tap(x, y)
    await expect(tile(page, "-1,1")).toHaveClass(/owned/)
  })

  test("the first tap shows an upgrade and the second one buys it", async ({ page }) => {
    await startPreset(page, "before_sailing")
    await button(page, "Set sail for +13").click()
    await button(page, "Yes, set sail").click()
    const upgrade = (id: string) => page.locator(`[data-upgrade="${id}"]`)
    const details = page.getByRole("tooltip")
    await upgrade("more_stone").tap()
    await expect(details).toContainText("Better chisels")
    await expect(upgrade("more_stone")).toContainText("0/5")
    await upgrade("supplies").tap()
    await expect(details).toContainText("Supplies")
    await expect(upgrade("supplies")).toContainText("0/3")
    await upgrade("supplies").tap()
    await expect(upgrade("supplies")).toContainText("1/3")
    await expect(upgrade("more_stone")).toContainText("0/5")

    // The whole button works, also its lower edge.
    const start = button(page, "Next island")
    const height = (await start.boundingBox())?.height ?? 0
    await start.click({ position: { x: 20, y: height - 3 } })
    await expect(page.getByRole("region", { name: "Shrine" })).toHaveCount(0)
  })
})

test("every resource has an icon next to its name", async ({ page }) => {
  await startPreset(page, "before_sailing")
  const rows = page.locator(".resource")
  // The four resources, and faith.
  await expect(rows).toHaveCount(5)
  for (const row of await rows.all()) {
    await expect(row.locator(".item img")).toBeVisible()
    const name = await row.locator(".item").boundingBox()
    const numbers = await row.locator(".stock").boundingBox()
    expect(name!.x + name!.width).toBeLessThanOrEqual(numbers!.x)
    // One line, so the icon isn't above the name.
    expect((await row.boundingBox())?.height).toBeLessThan(32)
    expect(await row.evaluate((all) => all.scrollWidth - all.clientWidth)).toBeLessThanOrEqual(0)
  }
})

test("land beyond the core's reach costs more, until its level goes up", async ({ page }) => {
  await startPreset(page, "before_sailing")
  const panel = page.getByRole("region", { name: "Selected tile" })
  await button(page, "Reveal map").click()
  await selectOnly(page, "3,0")
  await button(page, "Claim").click()
  // A red line shows the reach, but not while looking at land within it.
  const reach = page.locator(".reach:not(.next)")
  await expect(reach).toHaveCount(0)
  await selectOnly(page, "4,0")
  await expect(reach).toBeVisible()
  await expect(panel).toContainText("1 tile beyond the castle's reach, so it costs 2.5 times as much.")
  await selectOnly(page, "0,5")
  await expect(panel).toContainText("2 tiles beyond the castle's reach, so it costs 6.25 times as much.")

  await tile(page, "0,0").click()
  await expect(panel).toContainText("Level 2 of 5")
  // The mouse on the upgrade shows what it opens up, also when it's too expensive.
  const opening = page.locator(".tile.opening")
  await expect(opening).toHaveCount(0)
  await page.getByLabel("timber").fill("100")
  await button(page, "Set").click()
  await expect(button(page, "Upgrade")).toBeDisabled()
  await panel.getByRole("listitem").hover()
  await expect(page.locator(".reach.next")).toBeVisible()
  await expect(tile(page, "0,4")).toHaveClass(/opening/)
  await expect(tile(page, "0,5")).not.toHaveClass(/opening/)
  // The river and the mountains aren't land.
  await expect(tile(page, "1,3")).not.toHaveClass(/opening/)
  await expect(tile(page, "0,-4")).not.toHaveClass(/opening/)
  for (const name of ["timber", "stone", "metal", "food"]) {
    await page.getByLabel(name).fill("20000")
  }
  await button(page, "Set").click()
  await expect(opening).toHaveCount(0)
  const change = (label: string) => panel.locator(`[data-change="${label}"]`)
  await expect(change("claim distance")).toContainText("3 → 4")
  await expect(change("relics")).toContainText("9 → 10")
  const width = async () => (await reach.boundingBox())?.width ?? 0
  const before = await width()
  await button(page, "Upgrade").click()
  await expect(tile(page, "0,0")).toContainText("Castle level 3")
  // It grows from 7 to 9 tiles across.
  await expect.poll(async () => (await width()) / before).toBeCloseTo(9 / 7, 1)
  await selectOnly(page, "4,0")
  await expect(button(page, "Claim")).toBeEnabled()
  await expect(panel).not.toContainText("beyond the castle's reach")

  await page.getByLabel("castle level").fill("5")
  await button(page, "Set castle level").click()
  await expect(button(page, "Set sail for +16")).toBeVisible()
  await tile(page, "0,0").click()
  await expect(panel).toContainText("Level 5 of 5")
  await expect(button(page, "Upgrade")).toHaveCount(0)
})

test("ruins are claimed for relics and become plains", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await selectOnly(page, "2,-3")
  const panel = page.getByRole("region", { name: "Selected tile" })
  const relics = panel.locator('[data-change="relics"]')
  await expect(page.getByRole("heading", { name: "Ruins", exact: true })).toBeVisible()
  // Before owning the land, too.
  await expect(relics).toContainText("9 → 10")
  await button(page, "Claim").click()
  await expect(button(page, "Set sail for +13")).toBeVisible()

  await expect(panel.locator('[data-amount="metal"]')).toContainText("/ 800.0")
  await expect(relics).toContainText("9 → 10")
  await button(page, "Claim ruins").click()
  await expect(button(page, "Set sail for +14")).toBeVisible()
  await expect(page.getByRole("heading", { name: "Plains" })).toBeVisible()
  await expect(button(page, "Church")).toBeVisible()
  await expect(button(page, "Claim ruins")).toHaveCount(0)
})

test("a building on claimed ruins is better", async ({ page }) => {
  await startPreset(page, "on_ruins")
  const panel = page.getByRole("region", { name: "Selected tile" })
  const room = panel.getByRole("listitem").filter({ hasText: "Warehouse" }).locator('[data-change="stone cap"]')
  await selectOnly(page, "2,-2")
  await expect(room).toContainText("51.00K → 51.60K")
  await expect(panel).toContainText("Each lumberjack next to it makes +10% per level")
  await expect(panel).not.toContainText("Claimed ruins")
  await selectOnly(page, "2,-3")
  await expect(panel).toContainText("Claimed ruins: +30% for most buildings.")
  await expect(room).toContainText("51.00K → 51.78K")
  await expect(panel).toContainText("Each lumberjack next to it makes +13% per level")
  await button(page, "Warehouse").click()
  await expect(panel).toContainText("Warehouse level 1 · Claimed ruins: +30%")
  await expect(stock(page, "stone")).toContainText("/ 51.78K")
  // Those that aren't claimed yet say so too.
  await tile(page, "-2,4").click()
  await expect(panel).toContainText("Most buildings are 30% better there.")
})

test("ruins farther away give more relics, most of all behind the river and the mountains", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await button(page, "Reveal map").click()
  await button(page, "Zoom out").click()
  await page.getByLabel("castle level").fill("5")
  await button(page, "Set castle level").click()
  const relics = page.getByRole("region", { name: "Selected tile" }).locator('[data-change="relics"]')
  for (const [id, change] of [
    ["2,-3", "12 → 13"],
    ["2,2", "12 → 14"],
    ["-2,4", "12 → 17"],
    ["5,-6", "12 → 20"],
  ] as const) {
    await tile(page, id).click()
    await expect(relics).toContainText(change)
  }
})

test("cheats", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await button(page, "Reveal map").click()
  await expect(page.locator(".tile")).toHaveCount(331)
  await button(page, "2× cap").click()
  await expect(stock(page, "metal")).toContainText("660.0 / 330.0")

  await tile(page, "3,0").click()
  await page.getByLabel("level", { exact: true }).fill("3")
  await button(page, "Place on 3,0").click()
  await expect(tile(page, "3,0")).toContainText("level 3")

  await page.getByLabel("Free purchases").check()
  await button(page, "0× cap").click()
  await button(page, "Upgrade").click()
  await expect(tile(page, "3,0")).toContainText("level 4")
  await expect(stock(page, "metal")).toContainText("0.000 /")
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
  await expect(rescueCard(page)).toContainText("Your island starts over")
  await page.reload()
  await expect(rescueCard(page)).toContainText("Your island starts over")
  expect(await stored()).toBe("broken")
  await startPreset(page, "fresh_start")
  await expect(rescueCard(page)).toHaveCount(0)
  expect(await stored()).toContain("map_id")
  // Playing replaces it, but not the copy.
  expect(await page.evaluate(() => localStorage.getItem("hex-idle-dev-broken"))).toBe("broken")
})

test("a broken run costs only the run", async ({ page }) => {
  await startPreset(page, "later_run")
  await button(page, "+1 h").click()
  const before = await relicsAndUpgrades(page)
  await button(page, "The run").click()
  const card = rescueCard(page)
  await expect(card).toContainText("Your island starts over")
  await expect(card).toContainText("It starts with everything the old island had produced")
  await expect(card).toContainText("timber +")
  expect(await relicsAndUpgrades(page)).toEqual(before)

  // It stays until it is read, also after playing on.
  await button(page, "+1 h").click()
  await tile(page, "-1,1").click()
  await button(page, "Claim").click()
  await page.reload()
  await expect(card).toContainText("Your island starts over")
  await expect(tile(page, "-1,1")).toHaveClass(/owned/)
  await button(page, "Copy the old game as text").click()
  await expect(page.getByLabel("The old game")).not.toHaveValue("")
  await button(page, "Continue").click()
  await expect(card).toHaveCount(0)
  await page.reload()
  await expect(card).toHaveCount(0)
  await expect(tile(page, "-1,1")).toHaveClass(/owned/)
})

for (const what of ["The shrine", "The whole save"]) {
  test(`all relics come back: ${what}`, async ({ page }) => {
    await startPreset(page, "at_the_peaks")
    await button(page, "+1 h").click()
    const { relics, spent } = await relicsAndUpgrades(page)
    await button(page, what).click()
    const card = rescueCard(page)
    await expect(card).toContainText("Your relics are back")
    await expect(card).toContainText(`relics ${relics + spent.relics}`)
    await button(page, "Continue").click()
    const after = await relicsAndUpgrades(page)
    expect(after.relics).toBe(relics + spent.relics)
    expect(after.upgrades).toEqual({})

    // The next run has what the old one had produced.
    await button(page, "Next island").click()
    await expect(stock(page, "timber")).toContainText("K")
  })
}

test("a broken lifeline does no harm, and is made again", async ({ page }) => {
  await startPreset(page, "later_run")
  const before = await relicsAndUpgrades(page)
  const lifeline = () => page.evaluate(() => localStorage.getItem("hex-idle-dev-lifeline"))
  await Promise.all([page.waitForEvent("load"), button(page, "Only the lifeline").click()])
  expect(await lifeline()).toBe("broken")
  await expect(rescueCard(page)).toHaveCount(0)
  expect(await relicsAndUpgrades(page)).toEqual(before)
  // The page stores the game every few seconds, and also when it is hidden.
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")))
  expect(await lifeline()).toContain("relics")
})

test("when everything is broken, it says so and keeps the text", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await button(page, "End run").click()
  await button(page, "Next island").click()
  await button(page, "Everything").click()
  const card = rescueCard(page)
  await expect(card).toContainText("Nothing in it could be saved")
  await button(page, "Copy the old game as text").click()
  await expect(page.getByLabel("The old game")).not.toHaveValue("")
  // There is still the copy from the last time they set sail.
  await button(page, "Go back to when you last set sail").click()
  await expect(card).toHaveCount(0)
  expect((await relicsAndUpgrades(page)).relics).toBeGreaterThan(0)
})

test("a new game doesn't replace the copy that the card offers", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await button(page, "End run").click()
  await button(page, "Next island").click()
  const copy = () => page.evaluate(() => localStorage.getItem("hex-idle-dev-sailed"))
  const before = await copy()
  await button(page, "Everything").click()
  await expect(rescueCard(page)).toBeVisible()
  await button(page, "End run").click()
  await expect(page.getByRole("region", { name: "Shrine" })).toBeVisible()
  expect(await copy()).toBe(before)
})

test("a full browser storage costs copies, but not the game", async ({ page }) => {
  // More than half of the room, so there is none for a second one.
  const size = 3_000_000
  await page.addInitScript((size) => {
    if (!sessionStorage.getItem("broken")) localStorage.setItem("hex-idle-dev", "x".repeat(size))
    sessionStorage.setItem("broken", "yes")
  }, size)
  await page.reload()
  const length = (key: string) => page.evaluate((key) => localStorage.getItem(key)?.length ?? 0, key)
  await expect(rescueCard(page)).toBeVisible()
  expect(await length("hex-idle-dev-broken")).toBe(0)
  await button(page, "Continue").click()
  expect(await length("hex-idle-dev-broken")).toBe(size)
  expect(await length("hex-idle-dev")).toBeGreaterThan(1000)

  // Something else takes all the room that is left.
  await page.evaluate(() => {
    for (let size = 4_000_000; size >= 1; size = Math.floor(size / 2)) {
      try {
        localStorage.setItem(`other-${size}`, "x".repeat(size))
      } catch {
        // It doesn't fit, so try a smaller one.
      }
    }
  })
  await startPreset(page, "everything_built")
  expect(await length("hex-idle-dev-broken")).toBe(0)
  await page.reload()
  await expect(tile(page, "1,0")).toHaveClass(/owned/)
  await expect(page.locator("dt:text-is('Cheated') + dd")).toHaveText("yes")
})

test("a pasted save from another version keeps its upgrades", async ({ page }) => {
  await startPreset(page, "later_run")
  const { upgrades } = await relicsAndUpgrades(page)
  await button(page, "Save JSON").click()
  const box = page.getByLabel("Save or replay")
  const save = JSON.parse(await box.inputValue())
  await startPreset(page, "fresh_start")
  const newer = JSON.stringify({ ...save, version: 99 })
  // The settings say so before they replace anything.
  await button(page, "Settings").click()
  const settings = page.getByRole("dialog", { name: "Settings" })
  await settings.getByLabel("Your game as text").fill(newer)
  await settings.getByRole("button", { name: "Load this text" }).click()
  await expect(settings).toContainText("only a part of that game can be read")
  await settings.getByRole("button", { name: "No" }).click()
  await settings.getByRole("button", { name: "Close" }).click()
  await expect(rescueCard(page)).toHaveCount(0)

  await box.fill(newer)
  await button(page, "Load save").click()
  await expect(rescueCard(page)).toContainText("Your island starts over")
  await expect(rescueCard(page)).toContainText("a newer version")
  expect((await relicsAndUpgrades(page)).upgrades).toEqual(upgrades)
  // The player still has the text, so there is no copy.
  await expect(button(page, "Copy the old game as text")).toHaveCount(0)
})

test("a refund on purpose gives all relics back", async ({ page }) => {
  await startPreset(page, "later_run")
  const { relics, spent } = await relicsAndUpgrades(page)
  await button(page, "Refund all upgrades").click()
  await expect(rescueCard(page)).toContainText("The shrine has changed")
  expect((await relicsAndUpgrades(page)).relics).toBe(relics + spent.relics)
})

test("only the newest tab plays and stores the game", async ({ page, context }) => {
  const notice = (tab: Page) => tab.getByRole("heading", { name: "open in another tab" })
  const stored = () => page.evaluate(() => localStorage.getItem("hex-idle-dev"))
  const tick = (tab: Page) => tab.locator("dt:text-is('Tick') + dd")
  await startPreset(page, "first_warehouse")
  // Skipped time is stored at once, so the next tab has it too.
  await button(page, "+1 day").click()

  const second = await context.newPage()
  await second.goto("/")
  await expect(notice(page)).toBeVisible()
  await button(second, "Pause").click()
  await expect.poll(async () => Number(await tick(second).textContent())).toBeGreaterThanOrEqual(864_000)
  await startPreset(second, "mid_run")
  const playing = await stored()
  // Closing or reloading the old tab stores nothing, and it can take over.
  await button(page, "Play here instead").click()
  await expect(notice(second)).toBeVisible()
  await expect(notice(page)).toHaveCount(0)
  await expect(tile(page, "2,-1")).toContainText("Mine")
  expect(JSON.parse((await stored()) ?? "").run.owned).toEqual(JSON.parse(playing ?? "").run.owned)

  // Longer than the time between two stores.
  await button(page, "Pause").click()
  await startPreset(page, "first_warehouse")
  await page.waitForTimeout(5500)
  expect(JSON.parse((await stored()) ?? "").run.owned).toHaveLength(4)
})

test("a preview of a branch leaves the main game alone", async ({ page, context }) => {
  const stored = (tab: Page) => tab.evaluate(() => ({ ...localStorage }) as Record<string, string>)
  const tick = (tab: Page) => tab.locator("dt:text-is('Tick') + dd")
  await startPreset(page, "first_warehouse")
  await button(page, "+1 day").click()
  await page.evaluate(() => dispatchEvent(new Event("pagehide")))
  const main = await stored(page)
  expect(main["hex-idle-dev"]).toContain("map_id")

  const preview = await context.newPage()
  await preview.goto("/preview/some/branch/")
  await button(preview, "Pause").click()
  // It starts its own game, and this doesn't stop the main one.
  expect(Number(await tick(preview).textContent())).toBeLessThan(1000)
  await startPreset(preview, "mid_run")
  await toggleSetting(preview, "Performance mode")
  await button(preview, "Hide dev menu").click()
  await preview.reload()
  await expect(tile(preview, "2,-1")).toContainText("Mine")

  const all = await stored(preview)
  const own = Object.keys(all).filter((key) => key.startsWith("preview/some/branch:"))
  expect(own).toContain("preview/some/branch:hex-idle-dev")
  for (const key of own) delete all[key]
  expect(all).toEqual(main)
  await expect(page.getByRole("heading", { name: "open in another tab" })).toHaveCount(0)
})

test("the game is stored when its tab is hidden", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  const saved = () =>
    page.evaluate(() => JSON.parse(localStorage.getItem("hex-idle-dev") ?? "").run.tick as number)
  await button(page, "1000×").click()
  await expect.poll(async () => Number(await page.locator("dt:text-is('Tick') + dd").textContent())).toBeGreaterThan(2000)
  // Playwright's tabs never count as hidden, so only the event is real.
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")))
  expect(await saved()).toBeGreaterThan(2000)
})

test("the game catches up after time away", async ({ page }) => {
  const tick = async () => Number(await page.locator("dt:text-is('Tick') + dd").textContent())
  const news = page.getByRole("region", { name: "While you were away" })
  const hours = 36_000
  /** As if the page was closed this long ago. */
  const closedFor = async (time: number) => {
    // Another page of the same site, so that the game doesn't store anything.
    await page.goto("/package.json")
    await page.evaluate((time) => {
      const played = Number(localStorage.getItem("hex-idle-dev-time"))
      if (played > 0) localStorage.setItem("hex-idle-dev-time", String(played - time))
      const seen = JSON.parse(localStorage.getItem("hex-idle-dev-seen") ?? "null")
      if (seen) localStorage.setItem("hex-idle-dev-seen", JSON.stringify({ ...seen, at: seen.at - time }))
    }, time)
    await page.goto("/")
  }
  await startPreset(page, "first_warehouse")
  // Paused, so no time passes.
  await closedFor(8 * 3_600_000)
  await expect(page.locator('[data-resource="timber"]')).toBeVisible()
  expect(await tick()).toBeLessThan(200)
  await expect(news).toHaveCount(0)

  await button(page, "1×").click()
  await closedFor(8 * 3_600_000)
  await expect(news).toContainText("0d 08h 00m")
  await expect(news).toContainText("timber +")
  await expect(news).toContainText("Above the cap")
  expect(await tick()).toBeGreaterThanOrEqual(8 * hours)
  await button(page, "Continue").click()
  await expect(news).toHaveCount(0)

  // A reload is no news, and the time counts only once.
  await page.reload()
  expect(await tick()).toBeLessThan(8 * hours + 600)
  await expect(news).toHaveCount(0)

  // The computer sleeps while the page is open. A short break after it doesn't
  // replace news that wasn't read, and neither does a reload.
  await page.clock.install()
  await page.reload()
  await page.clock.fastForward("03:00:00")
  await expect(news).toContainText("0d 03h 00m")
  await page.clock.fastForward("00:02:00")
  await expect(news).toContainText("0d 03h 02m")
  await page.reload()
  await expect(news).toContainText("0d 03h 02m")
  expect(await tick()).toBeGreaterThanOrEqual(11 * hours)
})

test("without Pixi there is still a map", async ({ page }) => {
  await page.route("**/PixiMap.vue*", (route) => route.abort())
  await toggleSetting(page, "Performance mode")
  await expect(page.getByRole("status")).toContainText("couldn't be downloaded")
  await expect(tile(page, "0,0")).toBeVisible()
  await button(page, "Settings").click()
  await expect(page.getByLabel("Performance mode")).toBeDisabled()
  // Only until the next visit.
  await page.unroute("**/PixiMap.vue*")
  await page.reload()
  await expect(page.locator('.canvas[data-ready="true"]')).toBeVisible({ timeout: 10_000 })
})

test("tabs that open together still get the latest game", async ({ page, context }) => {
  await startPreset(page, "first_warehouse")
  await button(page, "+1 day").click()
  const tabs = await Promise.all([context.newPage(), context.newPage(), context.newPage()])
  await Promise.all(tabs.map((tab) => tab.goto("/")))
  const main = (tab: Page) => tab.getByRole("main")
  const playing = async () => {
    const found = []
    for (const tab of [page, ...tabs]) if (await main(tab).count()) found.push(tab)
    return found
  }
  await expect.poll(async () => (await playing()).length).toBe(1)
  const [newest] = await playing()
  const tick = newest!.locator("dt:text-is('Tick') + dd")
  await expect.poll(async () => Number(await tick.textContent())).toBeGreaterThanOrEqual(864_000)
})

test("the preview of a core level goes away with its button", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await page.getByLabel("castle level").fill("4")
  await button(page, "Set castle level").click()
  await page.getByLabel("Free purchases").check()
  await button(page, "Upgrade").click()
  await expect(button(page, "Upgrade")).toHaveCount(0)
  await button(page, "Set castle level").click()
  await expect(button(page, "Upgrade")).toBeVisible()
  await expect(page.locator(".reach")).toHaveCount(1)
})

test("the bar ends where the map ends, and the settings are in the corner", async ({ page }) => {
  for (const width of [1200, 1400, 1920]) {
    await page.setViewportSize({ width, height: 800 })
    const box = async (part: string) => (await page.locator(part).boundingBox()) ?? { x: -1, y: -1, width: 0 }
    const bar = await box(".top")
    expect(bar.x + bar.width).toBeCloseTo((await box(".side")).x, 0)
    const settings = await button(page, "Settings").boundingBox()
    expect((settings?.x ?? 0) + (settings?.width ?? 0)).toBeGreaterThan(width - 20)
    expect((await button(page, "Shrine").boundingBox())?.x).toBeGreaterThan(bar.x + bar.width)
    await page.locator(".bonuses").hover()
    await expect(page.getByRole("tooltip")).toBeInViewport({ ratio: 1 })
  }
})

test("a narrow window has room for everything", async ({ page }) => {
  await page.setViewportSize({ width: 1000, height: 800 })
  await button(page, "Hide dev menu").click()
  const side = await page.locator(".side").boundingBox()
  expect(side?.width).toBeGreaterThan(900)
  for (const width of [720, 768, 900]) {
    await page.setViewportSize({ width, height: 800 })
    await page.locator('[data-resource="faith"]').hover()
    await expect(page.getByRole("tooltip")).toBeVisible()
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width)
    // The buttons at the end don't cover the relics.
    const relics = await page.getByRole("region", { name: "Relics" }).boundingBox()
    const shrine = await button(page, "Shrine").boundingBox()
    expect((relics?.x ?? 0) + (relics?.width ?? width)).toBeLessThan(shrine?.x ?? 0)
  }
})

test("a double click on the harbour's button doesn't end the run", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 })
  await startPreset(page, "before_sailing")
  await button(page, "Hide dev menu").click()
  await tile(page, "-1,3").click()
  // In the same place, where the question opens now.
  const box = await button(page, "Set sail").boundingBox()
  if (!box) throw new Error("the harbour has no button")
  const bar = await page.locator(".top").boundingBox()
  await page.mouse.dblclick(box.x + box.width / 2, box.y + box.height / 2)
  await expect(button(page, "Yes, set sail")).toBeVisible()
  expect(await page.locator(".top").boundingBox()).toEqual(bar)
  await button(page, "Yes, set sail").click()
  await expect(page.getByRole("region", { name: "Shrine" })).toBeVisible()
})

test("on a phone, the tutorial and locked buildings take little room", async ({ browser }) => {
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
  const page = await phone.newPage()
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto("/")
  await startPreset(page, "fresh_start")
  const card = page.getByRole("region", { name: "Tutorial" })
  await expect(card).toContainText("Timber first")
  // It was 157, more than half of the map that is in sight.
  expect((await card.boundingBox())?.height).toBeLessThan(95)

  await tile(page, "0,-1").tap()
  const line = (name: string) => page.locator(".tile-panel li").filter({ has: button(page, name) })
  await expect(line("Quarry")).toContainText("stone/s")
  await expect(line("Mason's yard")).toContainText("Needs “Mason's yard”")
  await expect(line("Mason's yard").locator(".changes")).toBeHidden()

  // Closed, it is one line, and the next step opens by itself.
  await button(page, "Close").tap()
  expect((await card.boundingBox())?.height).toBeLessThan(40)
  await tile(page, "1,-1").tap()
  await button(page, "Lumberjack").tap()
  await expect(card).toContainText("Then stone")
  await expect(button(page, "Close")).toBeVisible()

  // A new game starts with the text open.
  await startPreset(page, "fresh_start")
  await button(page, "Close").tap()
  await startPreset(page, "fresh_start")
  await expect(card).toContainText("Select the forest")
})

test("on a phone, details at the shrine and in boxes can be read", async ({ browser }) => {
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
  const page = await phone.newPage()
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto("/")
  await startPreset(page, "first_warehouse")
  const details = page.getByRole("tooltip")
  await page.locator(".relics .info").tap()
  const level = details.locator("dt").first()
  await expect(level).toHaveText("Castle level 1")
  expect(await level.evaluate((text) => text.scrollWidth - text.clientWidth)).toBe(0)
  await details.tap()

  // During the tutorial, nothing lies over the middle of the shrine.
  const card = page.getByRole("region", { name: "Tutorial" })
  await expect(card).toBeVisible()
  await button(page, "Shrine").tap()
  await expect(card).toHaveCount(0)
  await page.evaluate(() => scrollTo(0, 0))
  const middle = await page.locator('[data-upgrade="blessing"]').boundingBox()
  if (!middle) throw new Error("the middle isn't there")
  await page.touchscreen.tap(middle.x + middle.width / 2, middle.y + middle.height / 2)
  await expect(details).toContainText("Blessing")
  const box = await details.boundingBox()
  expect(box?.x).toBeGreaterThanOrEqual(0)
  expect((box?.x ?? 0) + (box?.width ?? 999)).toBeLessThanOrEqual(390)
  await phone.close()
})

test("on a phone, what you select is right below the map", async ({ browser }) => {
  const phone = await browser.newContext({ viewport: { width: 400, height: 800 }, hasTouch: true, isMobile: true })
  const page = await phone.newPage()
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto("/")
  await startPreset(page, "at_2x_cap")
  await button(page, "Hide dev menu").click()
  await page.evaluate(() => scrollTo(0, 0))
  const box = async (name: string) => (await page.getByRole("region", { name }).boundingBox()) ?? { y: -1, height: 0 }
  const map = await page.locator(".stage").boundingBox()
  if (!map) throw new Error("there is no map")
  expect((await box("Resources")).y).toBe(0)
  expect((await box("Selected tile")).y).toBeCloseTo(map.y + map.height, 0)
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(400)

  // A tap opens a box, and a tap elsewhere closes it.
  await stock(page, "timber").tap()
  await expect(page.getByRole("tooltip")).toContainText("25% of normal")
  await tile(page, "1,0").tap()
  await expect(page.getByRole("tooltip")).toHaveCount(0)
  await tile(page, "0,-1").tap()
  await expect(page.getByRole("region", { name: "Selected tile" })).toContainText("Quarry level 1")

  // A box covers buttons, and a tap on it only closes it.
  const relics = page.getByRole("region", { name: "Relics" })
  await relics.locator(".total").tap()
  await page.getByRole("tooltip").tap()
  await expect(page.getByRole("tooltip")).toHaveCount(0)
  await expect(page.getByRole("region", { name: "Shrine" })).toHaveCount(0)
  // This one is near the end of the page, and comes into sight.
  await page.locator(".bonuses").tap()
  await expect(page.getByRole("tooltip")).toBeInViewport({ ratio: 0.95 })
  await page.getByRole("tooltip").tap()
  await page.evaluate(() => scrollTo(0, 0))

  // Two fingers that move apart zoom in, and select nothing.
  const wide = async () => (await tile(page, "0,0").boundingBox())?.width ?? 0
  const before = await wide()
  const touch = await phone.newCDPSession(page)
  const middle = { x: map.x + map.width / 2, y: map.y + map.height / 2 }
  const fingers = (type: string, apart: number) =>
    touch.send("Input.dispatchTouchEvent", {
      type: type as "touchStart",
      touchPoints: type === "touchEnd" ? [] : [-apart, apart].map((x, id) => ({ x: middle.x + x, y: middle.y, id })),
    })
  await fingers("touchStart", 40)
  await fingers("touchMove", 60)
  await fingers("touchMove", 80)
  await fingers("touchEnd", 0)
  await expect.poll(async () => (await wide()) / before).toBeCloseTo(2, 1)
  await expect(page.getByRole("region", { name: "Selected tile" })).toContainText("Quarry level 1")
  await phone.close()
})

test("an old tab that wakes from sleep changes nothing", async ({ page, context }) => {
  // It doesn't hear that the other one took over.
  await page.addInitScript(() => {
    addEventListener("storage", (event) => event.stopImmediatePropagation())
  })
  await page.reload()
  await startPreset(page, "first_warehouse")
  const second = await context.newPage()
  await second.goto("/")
  await startPreset(second, "mid_run")

  await tile(page, "1,0").click()
  await button(page, "Destroy").click()
  await expect(page.getByRole("heading", { name: "open in another tab" })).toBeVisible()
  await expect(tile(second, "2,-1")).toContainText("Mine")
  await second.reload()
  await expect(tile(second, "2,-1")).toContainText("Mine")
})

test("the dev menu can be hidden", async ({ page }) => {
  const panel = page.getByLabel("Dev panel")
  await expect(panel).toBeVisible()
  await button(page, "Hide dev menu").click()
  await expect(panel).toBeHidden()
  await page.reload()
  await expect(panel).toBeHidden()
  await button(page, "Show dev menu").click()
  await expect(panel).toBeVisible()
  await page.getByLabel("metal").fill("78")
  await button(page, "Hide dev menu").click()
  await button(page, "Show dev menu").click()
  await expect(page.getByLabel("metal")).toHaveValue("78")
})

test("the game survives a reload", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await expect(tile(page, "1,0")).toContainText("Warehouse")
  await page.reload()
  await expect(tile(page, "1,0")).toContainText("Warehouse")
})

test("the three goals show up one at a time, and open after spending relics", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await page.getByRole("spinbutton", { name: "relics" }).fill("50")
  await button(page, "Set relics").click()
  await button(page, "Shrine").click()
  const chart = page.locator('[data-upgrade="sea_chart"]')
  await expect(page.locator(".node")).toHaveCount(1)
  const bridge = page.locator('[data-upgrade="bridge"]')
  const pass = page.locator('[data-upgrade="mountain_pass"]')
  // Nobody has to look for them.
  const waits = async (goal: typeof bridge, spent: string) => {
    await expect(goal).toBeInViewport({ ratio: 1 })
    await expect(goal).toHaveClass(/blocked/)
    await expect(goal).toHaveText(spent)
  }
  await setUpgrade(page, "blessing")
  await waits(bridge, "1/30")
  await expect(pass).toHaveCount(0)
  await setUpgrade(page, "bridge")
  await waits(pass, "16/80")
  await expect(chart).toHaveCount(0)
  await setUpgrade(page, "mountain_pass")
  await waits(chart, "56/180")
  await chart.hover()
  const details = page.getByRole("tooltip")
  await expect(details).toContainText("Wins the game")
  await expect(details).toContainText("Needs 180 relics spent on other upgrades. So far: 56")
  await expect(details).toContainText("80 relics")
})

test("the Sea chart wins the game, which goes on", async ({ page }) => {
  await startPreset(page, "before_winning")
  const shrine = page.getByRole("region", { name: "Shrine" })
  await expect(shrine).not.toContainText("You have won")
  await page.locator('[data-upgrade="sea_chart"]').click()
  await expect(shrine).toContainText("You have won, after 13 runs")
  const popup = page.getByRole("dialog", { name: "You have won" })
  await expect(popup).toContainText("after 13 runs")
  await expect(popup).toContainText("the end of the game for now")
  await button(page, "Continue").click()
  await expect(popup).toHaveCount(0)
  await button(page, "Show again").click()
  await expect(popup).toBeVisible()
  await page.keyboard.press("Escape")
  await expect(popup).toHaveCount(0)
  await button(page, "Next island").click()
  await expect(tile(page, "0,0")).toBeVisible()
})

test("taking back all upgrades returns their relics, for something else", async ({ page }) => {
  await startPreset(page, "before_winning")
  const shrine = page.getByRole("region", { name: "Shrine" })
  const upgrades = page.locator("[data-upgrade]")
  const middle = page.locator('[data-upgrade="blessing"]')
  const tree = page.locator(".tree")
  const place = await tree.boundingBox()
  const take = button(page, "Reset upgrades")
  const { relics, spent } = await relicsAndUpgrades(page)
  const all = relics + spent.relics

  await take.click()
  await expect(shrine).toContainText(`Reset upgrades? This gives back all relics (${spent.relics}).`)
  expect(await tree.boundingBox()).toEqual(place)
  await button(page, "No").click()
  await expect(shrine).toContainText(`${relics} relics to spend`)
  await take.click()
  await button(page, "Yes").click()
  await expect(shrine).toContainText(`${all} relics to spend`)
  await expect(upgrades).toHaveCount(1)
  await expect(take).toBeHidden()
  await expect(button(page, "Yes")).toBeHidden()
  expect(await tree.boundingBox()).toEqual(place)

  await middle.click()
  await page.locator('[data-upgrade="supplies"]').click()
  await expect(take).toBeVisible()
  expect((await relicsAndUpgrades(page)).upgrades).toEqual({ blessing: 1, supplies: 1 })
  // Only between runs.
  await button(page, "Next island").click()
  await button(page, "Shrine").click()
  await expect(shrine).toBeVisible()
  await expect(take).toHaveCount(0)
})

test("a scout explores, and fetches relics when it is sent", async ({ page }) => {
  await startPreset(page, "first_scout")
  const scouts = page.getByRole("region", { name: "Scouts" })
  await expect(scouts).toContainText("Explores")
  await expect(page.locator(".scout")).toHaveCount(1)
  await expect(button(page, "Send to all known ruins")).toBeDisabled()
  const before = await page.locator("[data-tile]").count()
  await button(page, "+1 h").click()
  expect(await page.locator("[data-tile]").count()).toBeGreaterThan(before)

  // Somewhere on the map are ruins with loose relics.
  const ruins = page.locator(".overlay:has(.loose)")
  await button(page, "Reveal map").click()
  await expect(ruins.first()).toBeAttached()
  await selectOnly(page, "-2,0")
  await button(page, "Send a scout").click()
  await expect(scouts).toContainText("A scout has the order to go here")
  await button(page, "Take back the order").click()
  await expect(scouts).toContainText(/There in about \d+m|Brings 1 relic home/)

  await button(page, "Send to all known ruins").click()
  await expect(scouts).toContainText("3 / 3 orders waiting")
  const relics = page.getByRole("region", { name: "Relics" })
  await relics.locator(".total").hover()
  const fetched = relics.locator("dt:text-is('Scouts') + dd")
  const count = Number((await fetched.textContent())?.match(/\+(\d+)/)?.[1])
  await button(page, "Hurry scouts").click()
  await relics.locator(".total").hover()
  await expect(fetched).toContainText(`+${count + 1},`)
})

test("scouts can be told to wait for orders", async ({ page }) => {
  await startPreset(page, "first_scout")
  const scouts = page.getByRole("region", { name: "Scouts" })
  const auto = scouts.getByRole("checkbox")
  await expect(auto).toBeChecked()
  await auto.uncheck()
  await button(page, "+1 h").click()
  await expect(scouts).toContainText("Waits for an order")
  await page.reload()
  await expect(auto).not.toBeChecked()
  await auto.check()
  await expect(scouts).toContainText(/Explores|Goes to the ruins/)
})

test("a click on a scout selects it", async ({ page }) => {
  await startPreset(page, "first_scout")
  const card = page.getByRole("region", { name: "Selected scout" })
  const panel = page.getByRole("region", { name: "Selected tile" })
  // Away from the castle.
  for (let i = 0; i < 3; i++) await button(page, "+1 min").click()
  // Its picture is only a part of a large one, so a click on that would miss.
  await page.locator(".map").scrollIntoViewIfNeeded()
  const feet = await page.locator(".scout g").first().evaluate((scout) => {
    const { d, e, f } = (scout as SVGGElement).getScreenCTM() as DOMMatrix
    return { x: e, y: f, zoom: d }
  })
  await page.mouse.click(feet.x, feet.y - 9 * feet.zoom)
  await expect(card).toContainText("Explores")
  await expect(card).toContainText(/there in \d+m \d\ds/)
  await expect(panel).toHaveCount(0)
  await expect(page.locator(".scout ellipse")).toHaveCount(1)
  await expect(page.locator(".tile.selected")).toHaveCount(0)

  // The next tile is where it goes, and it stays selected.
  await card.getByRole("button", { name: "Move" }).click()
  await expect(card).toContainText("Now press the tile")
  // Each tile says how long it takes, longer away from your land, and nothing
  // that is in the way of that.
  const times = page.locator(".time text")
  await expect(times.filter({ hasText: "2m 00s" })).toHaveCount(4)
  await expect(times.filter({ hasText: "2m 48s" }).first()).toBeAttached()
  await expect(page.locator(".buy")).toHaveCount(0)
  await button(page, "Reveal map").click()
  // Ruins with loose relics stand out, and say how long digging takes.
  await expect(page.locator(".dig text", { hasText: "10m" }).first()).toBeAttached()
  await tile(page, "0,-4").click({ force: true })
  await expect(card).toContainText("No scout can get there. Press another tile.")
  await tile(page, "1,-1").click({ force: true })
  await expect(card).toContainText("Goes where you said")
  await expect(card).not.toContainText("Now press the tile")
  await expect(times).toHaveCount(0)
  await page.keyboard.press("Escape")

  // Without that, any tile takes its place. The list has the same button.
  const other = tile(page, "-2,1")
  await other.click({ force: true })
  await expect(card).toHaveCount(0)
  const move = page.getByRole("region", { name: "Scouts" }).getByRole("button", { name: "Move" })
  await move.click()
  await expect(card).toContainText("Now press the tile")
  await page.keyboard.press("Escape")
  await expect(card).not.toContainText("Now press the tile")
  await other.click({ force: true })
  await expect(card).toHaveCount(0)
  await expect(page.locator(".scout ellipse")).toHaveCount(0)
})

test("without scouts, nothing is said about them", async ({ page }) => {
  await startPreset(page, "mid_run")
  await expect(page.getByRole("region", { name: "Scouts" })).toHaveCount(0)
  await expect(button(page, "Send a scout")).toHaveCount(0)
})

test("a mountain pass crosses the bare mountains", async ({ page }) => {
  await startPreset(page, "at_the_peaks")
  const panel = page.getByRole("region", { name: "Selected tile" })
  await selectOnly(page, "0,-4")
  await expect(panel).toContainText("Only a mountain pass leads to the land behind")
  await button(page, "Claim").click()
  // The mountain alone leads nowhere.
  await selectOnly(page, "0,-5")
  await expect(button(page, "Claim")).toBeDisabled()
  await tile(page, "0,-4").click()
  await button(page, "3× cap").click()
  await button(page, "Mountain pass").click()
  await expect(panel).toContainText("You can claim the land next to it")
  await selectOnly(page, "0,-5")
  await expect(button(page, "Claim")).toBeEnabled()
})

test("the shrine says what a new building does", async ({ page }) => {
  await startPreset(page, "later_run")
  await setUpgrade(page, "more_food")
  await button(page, "Shrine").click()
  await zoomOut(page)
  const details = page.getByRole("tooltip")
  await page.locator('[data-upgrade="tavern"]').hover()
  await expect(details).toContainText("Unlocks the tavern")
  await expect(details).toContainText("Each lumberjack, quarry, mine and farm next to it makes +6% per level")
  await expect(details).toContainText("Stands on plains and fields")
  await expect(details).not.toContainText("gold")
  await page.locator('[data-upgrade="town_hall"]').hover()
  await expect(details).toContainText("+2% to all income per level, for each different type of building next to it")
  await page.locator('[data-upgrade="core_warehouse"]').hover()
  await expect(details).toContainText("The castle is also a warehouse, with room for about what its level costs")
  // Also the land that upgrades have opened.
  const windmill = page.locator('[data-upgrade="windmill"]')
  await windmill.hover()
  await expect(details).toContainText("Stands on plains")
  await expect(details).not.toContainText("Stands on plains and fields")
  for (const id of ["windmill", "field_windmill"]) await setUpgrade(page, id)
  await windmill.hover()
  await expect(details).toContainText("Stands on plains and fields")
})

test("faith has a line of its own, also before the first church", async ({ page }) => {
  await startPreset(page, "fresh_start")
  const faith = page.locator('[data-resource="faith"]')
  await expect(faith.locator(".stock")).toHaveText("0.000 / 20.00")
  await faith.hover()
  await expect(faith).toContainText("needs a church")
  await startPreset(page, "before_sailing")
  await expect(faith.locator(".stock")).toHaveText("37.50 / 101.3")
})

test("the shrine can be dragged and zoomed without buying anything", async ({ page }) => {
  await startPreset(page, "before_sailing")
  await button(page, "Set sail for +13").click()
  await button(page, "Yes, set sail").click()
  const upgrade = page.locator('[data-upgrade="more_stone"]')
  const box = async () => (await upgrade.boundingBox())!
  // It grows into view.
  await upgrade.evaluate((node) => Promise.all(node.getAnimations().map((a) => a.finished)))
  const before = await box()
  const [x, y] = [before.x + before.width / 2, before.y + before.height / 2]
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x + 60, y + 40, { steps: 4 })
  await page.mouse.up()
  await expect.poll(async () => Math.round((await box()).x - before.x)).toBe(60)
  expect(Math.round((await box()).y - before.y)).toBe(40)
  await expect(upgrade).toContainText("0/5")
  await page.mouse.wheel(0, 300)
  await expect.poll(async () => (await box()).width).toBeLessThan(before.width)
  await page.getByRole("region", { name: "Shrine" }).getByRole("button", { name: "Centre" }).click()
  await expect.poll(async () => Math.round((await box()).x)).toBe(Math.round(before.x))
})

test("a harbour stands on the river, and the ship leaves from there", async ({ page }) => {
  await startPreset(page, "mid_run")
  // The first run may end with the fewest relics.
  await page.getByLabel("runs so far").fill("0")
  await button(page, "Set runs").click()
  await button(page, "3× cap").click()
  await page.getByLabel("castle level").fill("5")
  await button(page, "Set castle level").click()
  const panel = page.getByRole("region", { name: "Selected tile" })
  await tile(page, "-1,3").click()
  await expect(panel).toContainText("River")
  await expect(panel).toContainText("You need a harbour to set sail")
  // Clicking the plus may have claimed it already.
  const claim = panel.getByRole("button", { name: "Claim", exact: true })
  if (await claim.count()) await claim.click()
  await button(page, "Harbour").click()
  await expect(panel).toContainText("-1,3 · Harbour")
  await expect(tile(page, "-1,3").locator("title")).toHaveText(/Harbour$/)
  // The water next to it has no room for another.
  await tile(page, "-2,3").click()
  if (await claim.count()) await claim.click()
  await expect(panel).toContainText("You already have one.")
  await tile(page, "-1,3").click()
  await panel.getByRole("button", { name: "Set sail" }).click()
  await expect(page.locator(".ask")).toContainText("End this run for 3 relics?")
})

test("a bridge opens the land across the river", async ({ page }) => {
  await startPreset(page, "at_the_river")
  const panel = page.getByRole("region", { name: "Selected tile" })
  await selectOnly(page, "-3,4")
  await expect(button(page, "Claim")).toBeDisabled()
  await selectOnly(page, "-2,3")
  await button(page, "Claim").click()
  // The water alone leads nowhere.
  await selectOnly(page, "-3,4")
  await expect(button(page, "Claim")).toBeDisabled()
  await tile(page, "-2,3").click()
  await button(page, "Bridge").click()
  await expect(panel).toContainText("You can claim the land next to it, also on the other side")
  // Only a harbour sends you home.
  await expect(panel.getByRole("button", { name: "Set sail" })).toHaveCount(0)
  await selectOnly(page, "-3,4")
  await button(page, "Claim").click()
  await tile(page, "-2,3").click()
  await button(page, "Destroy").click()
  await tile(page, "-3,4").click()
  await expect(button(page, "Warehouse")).toBeEnabled()
})

test("land can be given back, but not if that cuts off other land", async ({ page }) => {
  await startPreset(page, "at_the_river")
  const panel = page.getByRole("region", { name: "Selected tile" })
  const surrender = panel.getByRole("button", { name: "Surrender" })
  await selectOnly(page, "3,-1")
  await button(page, "Claim").click()
  await expect(surrender).toBeEnabled()
  await surrender.click()
  await expect(button(page, "Claim")).toBeVisible()
  // The only way to the forest beyond it, once it is empty.
  await selectOnly(page, "2,0")
  await expect(surrender).toHaveCount(0)
  await button(page, "Destroy").click()
  await expect(surrender).toBeEnabled()
  await selectOnly(page, "3,0")
  await button(page, "Claim").click()
  await tile(page, "2,0").click()
  await expect(surrender).toBeDisabled()
  await expect(panel).toContainText("Some of your land would be cut off.")
})

test("a town hall and a tavern say what they do", async ({ page }) => {
  await startPreset(page, "town")
  const panel = page.getByRole("region", { name: "Selected tile" })
  await tile(page, "-1,0").click()
  await expect(panel).toContainText("+20% to all income")
  await tile(page, "1,0").click()
  await expect(panel).toContainText("Tavern level 1")
  await tile(page, "0,1").click()
  await button(page, "Destroy").click()
  // The empty field offers a tavern, but gold comes much later.
  await expect(panel).toContainText("Each lumberjack, quarry, mine and farm")
  await expect(panel).not.toContainText("gold")
})

test("gold isn't mentioned", async ({ page }) => {
  await startPreset(page, "fresh_start")
  await expect(page.locator('[data-resource="timber"]')).toBeVisible()
  await expect(page.locator('[data-resource="gold"]')).toHaveCount(0)
})

/** Leaves performance mode. Also gives a list that fills with the page's errors. */
async function openPixiMap(page: Page) {
  const problems: string[] = []
  page.on("pageerror", (error) => problems.push(error.message))
  page.on("console", (line) => line.type() === "error" && problems.push(line.text()))
  // Without a graphics card, a large picture takes long.
  await page.setViewportSize({ width: 1150, height: 420 })
  await startPreset(page, "at_the_peaks")
  await toggleSetting(page, "Performance mode")
  const map = page.locator('.canvas[data-ready="true"]')
  await expect(map.locator("canvas")).toBeVisible()
  await expect(page.locator("[data-tile]")).toHaveCount(0)
  return { map, problems }
}

test("the moving map can be clicked and fills its space", async ({ page }) => {
  const { map, problems } = await openPixiMap(page)

  // The tile to the right of the core, which is in the middle.
  const box = await map.boundingBox()
  if (!box) throw new Error("the map has no size")
  const wide = Math.sqrt(3) * 40 * 1.25
  const middle = { x: box.width / 2, y: box.height / 2 }
  await map.click({ position: { x: middle.x + wide, y: middle.y } })
  await expect(page.locator(".side")).toContainText("1,0")
  await map.click({ position: { x: middle.x + wide / 2, y: middle.y - 61 } })
  await expect(page.locator(".side")).toContainText("1,-1")

  // It fills the space that hiding the menu leaves.
  const width = () => map.locator("canvas").evaluate((canvas) => canvas.clientWidth)
  const before = await width()
  await button(page, "Hide dev menu").click()
  await expect.poll(width).toBeGreaterThan(before)
  await button(page, "Show dev menu").click()
  await expect.poll(width).toBe(before)
  expect(problems).toEqual([])
})

test("the map moves, unless effects are off or performance mode is on", async ({ page }) => {
  const { map, problems } = await openPixiMap(page)
  // Without effects it only draws when something changes.
  await button(page, "Pause").click()
  await toggleSetting(page, "Effects on the map")
  await expect(page.locator(".fps")).toHaveText("0 fps")
  // The browser may throw the picture away. Then it is drawn again.
  const picture = await map.locator("canvas").screenshot()
  await map.locator("canvas").evaluate(async (canvas: HTMLCanvasElement) => {
    const lose = canvas.getContext("webgl2")?.getExtension("WEBGL_lose_context")
    if (!lose) throw new Error("this browser can't test it")
    const lost = new Promise((done) => canvas.addEventListener("webglcontextlost", done))
    lose.loseContext()
    await lost
    // Not possible before everyone has heard that it is lost.
    await new Promise((done) => setTimeout(done, 100))
    lose.restoreContext()
  })
  await expect.poll(async () => picture.equals(await map.locator("canvas").screenshot())).toBe(true)
  await page.reload()
  await expect(map).toBeVisible()
  await button(page, "Settings").click()
  await expect(page.getByLabel("Effects on the map")).not.toBeChecked()
  await page.getByLabel("Performance mode").click()
  await page.keyboard.press("Escape")
  await expect(page.locator('[data-tile="0,0"]')).toBeVisible()
  expect(problems).toEqual([])
})

test("an arrow marks the buildings that can be upgraded now", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  await button(page, "0× cap").click()
  await expect(page.locator(".upgradable")).toHaveCount(0)
  await button(page, "2× cap").click()
  // The castle too.
  await expect(page.locator(".upgradable")).toHaveCount(3)
})

test("a harbour waits for castle level 3, and the castle says so", async ({ page }) => {
  await startPreset(page, "mid_run")
  await button(page, "Reveal map").click()
  const panel = page.getByRole("region", { name: "Selected tile" })
  await selectOnly(page, "-1,3")
  await expect(panel).toContainText("Needs castle level 3.")
  await tile(page, "0,0").click()
  await expect(panel).toContainText("Allows the harbour")
})

test("the resource box tells when the store is full", async ({ page }) => {
  await startPreset(page, "first_warehouse")
  const timber = page.locator('[data-resource="timber"]')
  const value = (label: string) => timber.locator(`dt:text-is("${label}") + dd`)
  await button(page, "0× cap").click()
  await timber.hover()
  await expect(value("Full in")).toContainText(/\d+m/)
  await expect(value("2× in")).toContainText(/\d+m/)
  await button(page, "1× cap").click()
  await timber.hover()
  await expect(value("Full in")).toHaveText("now")
  await expect(value("2× in")).toContainText(/\d+m/)
})
