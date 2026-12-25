// What scouts do, for the map and the panels. Where they go is worked out in the
// core.
import { computed } from "vue"
import { choices, shortly, shrine, view } from "./game"
import { SIZE, WIDTH, squash } from "./mapTiles"
import type { Scout } from "./types"

type Point = [number, number]

/** The middle of a tile on the map. */
function middle(tile: string): Point {
  const [q = 0, r = 0] = tile.split(",").map(Number)
  return [WIDTH * (q + r / 2), 1.5 * SIZE * r * squash.value]
}

export interface Walker {
  x: number
  y: number
  /** In degrees. 0 looks to the right, and 90 towards the viewer. `null` on foot. */
  heading: number | null
  /** The way that is left, from its end back to the scout. */
  way: Point[]
  carries: boolean
  title: string
}

export const walkers = computed((): Walker[] => {
  const { scouts } = view.value
  if (!scouts) return []
  const rides = (shrine.value.upgrades.swift_horses?.level ?? 0) > 0
  // Those that stay on the same tile stand next to each other.
  const standing = new Map<string, number>()
  return scouts.crew.map((scout) => {
    let [x, y] = middle(scout.at)
    let angle = 30
    const next = scout.path[0]
    if (next && scout.next_in_ticks !== null) {
      const [toX, toY] = middle(next)
      const done = Math.max(0, 1 - scout.next_in_ticks / scouts.step_ticks)
      angle = (Math.atan2((toY - y) / squash.value, toX - x) * 180) / Math.PI
      x += (toX - x) * done
      y += (toY - y) * done
    } else {
      const before = standing.get(scout.at) ?? 0
      standing.set(scout.at, before + 1)
      x += 18 - 14 * before
      y += 12
    }
    const way = scout.path.map(middle).reverse()
    return {
      x,
      y,
      heading: rides ? angle : null,
      way: way.length ? [...way, [x, y]] : [],
      carries: scout.bag > 0,
      title: doing(scout),
    }
  })
})

/** Where a scout is going, or is. */
export const goal = (scout: Scout) => scout.path.at(-1) ?? scout.at

/** Such as "Goes to the temple". */
export function doing(scout: Scout): string {
  const terrain = view.value.tiles[goal(scout)]?.terrain ?? ""
  const place = (choices.terrain[terrain] ?? "").toLowerCase()
  switch (scout.doing) {
    case "idle":
      return "Waits for an order"
    case "explore":
      return "Explores"
    case "go":
      return "Goes where you said"
    case "fetch":
      return `Goes to the ${place}`
    case "dig":
      return `Digs in the ${place}`
    case "carry":
      return `Brings ${scout.bag} ${scout.bag === 1 ? "relic" : "relics"} home`
  }
}

/** How long it still takes for that. */
export const left = (scout: Scout) => (scout.done_in_ticks === null ? "" : shortly(scout.done_in_ticks))
