// What is only there to look at: the castle's looks, the ship and the scouts' steps.
import { expect, test } from "@playwright/test"

test("the castle looks different at every level", async ({ page }) => {
  // The plain map has pictures that a test can see.
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto("/")
  const looks = new Set<string>()
  for (const level of [1, 2, 3, 4, 5]) {
    await page.getByLabel("castle level").fill(`${level}`)
    await page.getByRole("button", { name: "Set castle level", exact: true }).click()
    const picture = page.locator('[data-tile="0,0"] image').last()
    await expect(picture).toHaveAttribute("href", new RegExp(`building-core-${level}`))
    looks.add((await picture.getAttribute("href")) ?? "")
  }
  expect(looks.size).toBe(5)
})

test("the river has banks, the island a beach, and buildings stand with their back to the land", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("hex-idle-performance", "yes"))
  await page.goto("/")
  await page.getByRole("button", { name: "Reveal map", exact: true }).click()
  const tile = (id: string) => page.locator(`[data-tile="${id}"]`)
  const picture = (id: string, name: string) => tile(id).locator(`image[href*="${name}"]`)
  await expect(tile("0,-10")).toBeAttached()
  const plain = await page.locator("[data-tile]").evaluateAll((tiles) =>
    tiles
      .filter((tile) => /River|Ocean/.test(tile.textContent ?? "") && !tile.querySelector('image[href*="/bank-"]'))
      .map((tile) => (/River/.test(tile.textContent ?? "") ? "river" : "ocean")),
  )
  // The pack has no beach for the ten that have land on only one side. One more
  // has only the river's mouth and shallow water next to it.
  expect(plain).toEqual(Array(11).fill("ocean"))
  // The river goes from west to east here, with land above and below.
  await expect(picture("0,3", "bank-river-1245")).toBeAttached()
  // The land is in the west of the east coast, and in the north of the southern one.
  await expect(picture("7,3", "bank-ocean-34")).toBeAttached()
  await expect(picture("-3,10", "bank-ocean-45")).toBeAttached()

  const place = async (id: string, building: string) => {
    await tile(id).dispatchEvent("click")
    await page.getByLabel("Building", { exact: true }).selectOption(building)
    await page.getByRole("button", { name: `Place on ${id}`, exact: true }).click()
  }
  await place("0,3", "harbour")
  await expect(picture("0,3", "building-harbour-0")).toBeAttached()
  await place("7,3", "harbour")
  await expect(picture("7,3", "building-harbour-1")).toBeAttached()
  await place("-1,3", "watermill")
  await expect(picture("-1,3", "building-watermill-0")).toBeAttached()
  await place("1,3", "bridge")
  await expect(picture("1,3", "building-bridge-1")).toBeAttached()
})

test("the browser understands the program that moves the water", async ({ page }) => {
  // Without it the water only stands still, and nothing else says so.
  const problems: string[] = []
  page.on("console", (line) => {
    if (/shader/i.test(line.text())) problems.push(line.text())
  })
  await page.goto("/")
  await page.getByRole("button", { name: "Reveal map", exact: true }).click()
  await expect(page.locator(".map canvas")).toBeVisible()
  // The number of pictures per second shows up after the first ones.
  await expect(page.getByText(/^[1-9]\d* fps$/)).toBeVisible()
  expect(problems).toEqual([])
})

test("an old browser gets the map that stands still", async ({ page }) => {
  await page.addInitScript(() => {
    for (const canvas of [HTMLCanvasElement, OffscreenCanvas]) {
      const real = canvas.prototype.getContext as (this: unknown, ...all: unknown[]) => unknown
      Object.assign(canvas.prototype, {
        getContext(this: unknown, kind: string, ...rest: unknown[]) {
          return kind === "webgl2" ? null : real.call(this, kind, ...rest)
        },
      })
    }
  })
  await page.goto("/")
  await expect(page.locator('[data-tile="0,0"]')).toBeAttached()
  await expect(page.getByText("This browser can't draw the moving map")).toBeVisible()
})

test("scouts and the ship have a picture for every moment", async ({ page }) => {
  await page.goto("/")
  const found = await page.evaluate(async () => {
    const path = "/src/pictures.ts"
    const { SCOUT_SHEET, SHIP_SHEET, scoutFrame, shipFrame } = (await import(path)) as typeof import("../src/pictures")
    // A sheet that was made for other numbers would show half scouts.
    const cell = async ({ url, columns, rows }: typeof SCOUT_SHEET) => {
      const sheet = new Image()
      sheet.src = url
      await sheet.decode()
      return [sheet.width / columns, sheet.height / rows]
    }
    const shown = (frame: (degrees: number, time: number) => number) => {
      const frames = new Set<number>()
      for (let degrees = -180; degrees <= 180; degrees += 2.5) {
        for (let time = 0; time < 5; time += 0.02) frames.add(frame(degrees, time))
      }
      return [Math.min(...frames), Math.max(...frames), frames.size]
    }
    const moves = ["walk", "idle", "dig", "ride"] as const
    return {
      cells: [await cell(SCOUT_SHEET), await cell(SHIP_SHEET)],
      frames: [SCOUT_SHEET.frames, SHIP_SHEET.frames],
      scout: moves.map((move) => shown((degrees, time) => scoutFrame(move, degrees, time))),
      ship: shown(shipFrame),
    }
  })
  expect(found.cells).toEqual([[128, 128], [189, 189]])
  expect(found.frames).toEqual([184, 48])
  // The first one, the last one, and how many.
  expect(found.scout).toEqual([[0, 143, 144], [144, 151, 8], [152, 167, 16], [168, 183, 16]])
  expect(found.ship).toEqual([0, 47, 48])
})

test("the ship sails out over open water and comes back", async ({ page }) => {
  await page.goto("/")
  const trips = await page.evaluate(async () => {
    // Only the page can load this path, so it isn't written as an import.
    const path = "/src/voyage.ts"
    const { Voyage, findCourse } = (await import(path)) as typeof import("../src/voyage")
    type Places = Parameters<typeof findCourse>[0]
    const place = (id: string, terrain: string, building = "") => {
      const [q = 0, r = 0] = id.split(",").map(Number)
      return { id, x: 70 * (q + r / 2), y: 50 * r, terrain, building: building ? { building } : null }
    }
    const river = (building: string) =>
      [
        place("0,0", "river", "harbour"),
        place("1,0", "river"),
        place("1,1", "river"),
        place("1,2", "river", building),
        place("1,3", "ocean"),
        place("-1,0", "plains"),
        place("-2,0", "ocean"),
      ] as unknown as Places
    return ["", "bridge"].map((building) => {
      const course = findCourse(river(building), () => 0.99)
      if (!course) return null
      const voyage = new Voyage(course, 0.8)
      const poses: { x: number; y: number; heading: number; alpha: number }[] = []
      for (let pose = voyage.step(0.1); pose && poses.length < 6000; pose = voyage.step(0.1)) poses.push(pose)
      const [first, last] = [poses[0], poses.at(-1)]
      const turns = poses.slice(1).map(({ heading }, i) => {
        const change = Math.abs(heading - (poses[i]?.heading ?? 0)) % 360
        return Math.min(change, 360 - change)
      })
      return {
        way: course.map(({ id }) => id),
        seconds: poses.length / 10,
        apart: first && last ? Math.hypot(first.x - last.x, first.y - last.y) : null,
        sharpest: Math.max(...turns.filter((_, i) => (poses[i + 1]?.alpha ?? 0) > 0.1)),
        around: turns.filter((turn) => turn > 170).length,
      }
    })
  })
  expect(trips[0]?.way).toEqual(["0,0", "1,0", "1,1", "1,2", "1,3"])
  // It doesn't fit under the bridge.
  expect(trips[1]?.way).toEqual(["0,0", "1,0", "1,1"])
  for (const trip of trips) {
    expect(trip?.apart).toBeLessThan(2)
    expect(trip?.seconds).toBeGreaterThan(20)
    expect(trip?.seconds).toBeLessThan(120)
    // Without a jerk, because it turns around once while nobody can see it.
    expect(trip?.sharpest).toBeLessThan(10)
    expect(trip?.around).toBe(1)
  }
})
