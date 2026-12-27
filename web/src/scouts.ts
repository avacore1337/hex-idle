// What scouts do, for the map and the panels. Where they go is worked out in the
// core.
import { computed, ref, watch } from "vue"
import { check, choices, describe, dispatch, isBlocked, moving, selectedScout, shortly, shrine, view } from "./game"
import { SIZE, WIDTH, squash, tiles } from "./mapTiles"
import type { Action, Scout } from "./types"

type Point = [number, number]

/** From the middle of a tile, one for each scout. */
const SPOTS: Point[] = [[18, 12], [-18, 12], [0, 22]]
/** The river is narrower than its tile. Not so near the middle that a click
 * would select the tile, see `scoutAt`. */
const WATER_SPOTS: Point[] = [[20, 5], [-20, 5], [8, 13]]

/** Where a scout walks and stands on a tile: next to what is in its middle, but
 * on a bridge. The same for both, so that nobody jumps when they stop. */
function spot(tile: string, scout: number): Point {
  const [q = 0, r = 0] = tile.split(",").map(Number)
  const { building, shore, terrain = "" } = view.value.tiles[tile] ?? {}
  const onBridge = building && choices.bridges.includes(building.building)
  // They swim past a harbour, but walk around a windmill in shallow water.
  const spots = shore && (!building || isBlocked(terrain)) ? WATER_SPOTS : SPOTS
  const [x, y] = (!onBridge && spots[scout % spots.length]) || [0, 0]
  return [WIDTH * (q + r / 2) + x, 1.5 * SIZE * r * squash.value + y]
}

/** The scout at a place on the map. A finger may miss it by a bit, but the
 * middle of its tile is still the tile. */
export function scoutAt({ x, y }: { x: number; y: number }): number | null {
  if (tiles.value.some((tile) => Math.hypot(tile.x - x, tile.y - y) < 7)) return null
  // Its middle is above its feet.
  const far = walkers.value.map((walker) => Math.hypot(walker.x - x, walker.y - 9 - y))
  const nearest = Math.min(...far)
  return nearest <= 16 ? far.indexOf(nearest) : null
}

/** Why it can't go to the last one you pressed. */
export const cannotMove = ref("")
// Right away, so that `startMoving` comes after it.
watch(selectedScout, () => (moving.value = false), { flush: "sync" })
watch(moving, () => (cannotMove.value = ""))

/** Pressing it again stops that. */
export function startMoving(scout: number) {
  const stop = moving.value && selectedScout.value === scout
  selectedScout.value = scout
  moving.value = !stop
}

/** Stays selected, so that you see where it goes. */
export function moveScout(tile: string) {
  const action: Action = { type: "move_scout", scout: selectedScout.value ?? 0, tile }
  const result = check(action)
  if ("Err" in result) {
    cannotMove.value = describe(result.Err)
    return
  }
  dispatch(action)
  moving.value = false
}

/** Around a scout in the water. */
export const RIPPLE = { rx: 11, ry: 4.5 }

export interface Walker {
  x: number
  y: number
  /** In degrees. 0 looks to the right, and 90 towards the viewer. */
  heading: number
  /** On a horse, `ride` hides the rest of what it does. */
  move: "walk" | "idle" | "dig" | "ride"
  /** The way that is left, from its end back to the scout. */
  way: Point[]
  carries: boolean
  /** How far it is under water: to the waist, or to the belly of the horse. */
  sunk: number
  chosen: boolean
  title: string
}

export const walkers = computed((): Walker[] => {
  const { scouts } = view.value
  if (!scouts) return []
  const rides = (shrine.value.upgrades.swift_horses?.level ?? 0) > 0
  return scouts.crew.map((scout, index) => {
    let [x, y] = spot(scout.at, index)
    let done = 0
    let angle = 30
    let move: Walker["move"] = scout.doing === "dig" ? "dig" : "idle"
    const next = scout.path[0]
    if (next && scout.next_in_ticks !== null && scout.step_ticks) {
      move = "walk"
      const [toX, toY] = spot(next, index)
      done = Math.max(0, 1 - scout.next_in_ticks / scout.step_ticks)
      angle = (Math.atan2((toY - y) / squash.value, toX - x) * 180) / Math.PI
      x += (toX - x) * done
      y += (toY - y) * done
    }
    const way = scout.path.map((tile) => spot(tile, index)).reverse()
    // The river's banks take up the rest of the way to land.
    const [here, there] = scout.swims
    const inWater = here && there ? true : here ? done < 0.25 : there && done > 0.75
    return {
      x,
      y,
      heading: angle,
      move: rides ? "ride" : move,
      way: way.length ? [...way, [x, y]] : [],
      carries: scout.bag > 0,
      sunk: !inWater ? 0 : rides ? 5 : 2,
      chosen: index === selectedScout.value,
      title: doing(scout),
    }
  })
})

/** Where a scout is going, or is. */
const goal = (scout: Scout) => scout.path.at(-1) ?? scout.at

/** Such as "Goes to the ruins". */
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
