// What the map shows, whoever draws it.
import { computed } from "vue"
import { TILT } from "../art/frame.mjs"
import { choices, claimPrice, claims, hasLevels, isBlocked, marked, moving, nextLevelReaches, planningCore, preview, selected, shortly, showPictures, shrine, stepTimes, tutorial, upgradable, view } from "./game"
import { castle, looksLike, pictures } from "./pictures"

export const SIZE = 40
export const WIDTH = Math.sqrt(3) * SIZE

const corners = (radius: number) =>
  Array.from({ length: 6 }, (_, corner) => {
    const angle = (Math.PI / 180) * (60 * corner - 30)
    return `${(radius * Math.cos(angle)).toFixed(2)},${(radius * Math.sin(angle)).toFixed(2)}`
  })
export const shape = corners(SIZE).join(" ")
// Drawn inside the tile, so that neighbours don't cover it.
export const outline = corners(SIZE - 3).join(" ")

// The neighbour across each side, where side 0 is between corners 0 and 1.
const SIDES = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]] as const
const borderCorners = corners(SIZE - 1.5)

/** A line along the sides of an owned tile that face land you don't own. */
function border(q: number, r: number): string {
  return SIDES.map(([dq, dr], side) =>
    view.value.tiles[`${q + dq},${r + dr}`]?.owned
      ? ""
      : `M${borderCorners[side]}L${borderCorners[(side + 1) % 6]}`,
  ).join("")
}

/** Which of the bridge's three pictures leads from land to land here: 0 goes
 * east, 1 south-east and 2 south-west. If several do, one with grass at its ends
 * looks better than one that ends in shallow water. */
function bridgeSide(q: number, r: number, shore: number[] | null): number {
  const fits = (side: number) => {
    const [dq, dr] = SIDES[side] ?? [0, 0]
    const terrain = view.value.tiles[`${q + dq},${r + dr}`]?.terrain
    const isLand = terrain !== undefined && !isBlocked(terrain)
    return (isLand ? 10 : 0) + (shore?.includes(side) ? 1 : 0)
  }
  const banks = [0, 1, 2].map((side) => fits(side) + fits(side + 3))
  return banks.indexOf(Math.max(...banks))
}

/** Whether the core or land that costs more because of its distance is selected. */
export const showReach = computed(() =>
  marked.value === "0,0" || (marked.value !== "" && claimPrice(marked.value)?.far != null),
)

export const reach = computed(() =>
  around(view.value.core.claim_distance, new Set(view.value.watched)),
)

/** What the next level of the core would reach, while the player considers it. */
const next = computed(() => {
  void shrine.value
  if (!planningCore.value || selected.value !== "0,0") return null
  return preview({ type: "upgrade", tile: "0,0" })?.after ?? null
})
export const nextReach = computed(() =>
  next.value && around(next.value.claim_distance, new Set(next.value.watched)),
)

/** Steps from the core. */
const away = (q: number, r: number) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r))

/** The land that has its normal price only from the next level on. */
const opening = computed(() => new Set(next.value ? nextLevelReaches() : []))

/** A line around all land up to this far from the core, and what is watched. */
function around(limit: number, watched = new Set<string>()): string {
  const inside = (q: number, r: number) => away(q, r) <= limit || watched.has(`${q},${r}`)
  // As far as anything watched can be.
  const most = Math.max(limit, ...[...watched].map((id) => {
    const [q = 0, r = 0] = id.split(",").map(Number)
    return away(q, r)
  }))
  const points = corners(SIZE).map((corner) => corner.split(",").map(Number))
  let path = ""
  for (let q = -most; q <= most; q++) {
    for (let r = -most; r <= most; r++) {
      if (!inside(q, r) || away(q, r) < limit) continue
      const [x, y] = [WIDTH * (q + r / 2), 1.5 * SIZE * r]
      const at = ([dx = 0, dy = 0]: number[] = []) => `${(x + dx).toFixed(2)} ${(y + dy).toFixed(2)}`
      SIDES.forEach(([dq, dr], side) => {
        if (!inside(q + dq, r + dr)) path += `M${at(points[side])}L${at(points[(side + 1) % 6])}`
      })
    }
  }
  return path
}

/** Where the arrow is on a building that you can upgrade, and its shape. */
export const ARROW = { x: 21, y: -13, path: "M-3.6 1.6L0 -2.2L3.6 1.6" }

/** Where the number of loose relics is on ruins. */
export const LOOSE = { x: -20, y: -13 }

/** How long a tile takes a scout, in its middle. */
export const TIME = { x: -20, y: -4, width: 40, height: 14, land: "#ffffff", water: "#7cc7ff" }
/** In ruins there are two times, as wide as each other: for walking there, and
 * below that for digging out a relic. The numbers end at the same place. */
export const WALK = { ...TIME, x: -32, width: 64, end: 29 }
export const DIG = { ...WALK, y: 11, color: "#9fe8ff" }
/** Pictures are taller than wide, and have air around what they show. */
export const WALKER = { x: -32, y: -10.5, width: 17, height: 28.6 }
export const SHOVEL = { x: -34, y: 4, width: 16, height: 26.9 }

// Leaves some ground visible when everything is built on.
export const BUILDING_SIZE = 0.87

// The pictures look at the ground from an angle, which makes it less high.
export const squash = computed(() => (showPictures.value ? Math.sin((TILT * Math.PI) / 180) : 1))

/** Where the tutorial points to. */
const wanted = computed(() => new Set(tutorial.value.on ? tutorial.value.step?.tiles : []))

export const tiles = computed(() =>
  Object.entries(view.value.tiles)
    .map(([id, tile]) => {
      const [q = 0, r = 0] = id.split(",").map(Number)
      const claim = claims.value.get(id)
      const { building } = tile
      const core = id === "0,0"
      const name = core ? "Castle" : building && choices.buildings[building.building]
      const level = core ? view.value.core.level : hasLevels(building) ? building?.level : undefined
      const bridge = building && choices.bridges.includes(building.building)
      const turned = { shore: tile.shore, way: bridge ? bridgeSide(q, r, tile.shore) : undefined }
      const looks = core ? castle(view.value.core.level) : building?.building
      const terrain = looksLike(tile.terrain)
      const images = showPictures.value ? pictures(terrain, looks, turned) : null
      const step = stepTimes.value[id]
      return {
        id,
        ...tile,
        terrain,
        r,
        x: WIDTH * (q + r / 2),
        y: 1.5 * SIZE * r * squash.value,
        state: tile.owned || building ? "owned" : claim ? "claimable" : claim === false ? "reachable" : "far",
        images,
        level,
        // While you choose where a scout goes, only that matters.
        time: step
          ? { text: shortly(step.ticks), swims: step.swims, dig: step.dig_ticks && shortly(step.dig_ticks) }
          : null,
        buyable: claim === true && !moving.value,
        upgradable: upgradable.value.has(id) && !moving.value,
        opening: opening.value.has(id),
        wanted: wanted.value.has(id),
        border: tile.owned ? border(q, r) : "",
        // The name is only needed if there is no picture.
        lines: moving.value ? [] : [
          images ? null : name,
          level && (images ? `${level}` : `level ${level}`),
          building?.boost ? `+${building.boost}%` : null,
          building?.adds ? `all +${building.adds}%` : null,
        ].filter((line) => line),
        title: [
          `${id}: ${choices.terrain[tile.terrain]}`,
          level ? `${name} level ${level}` : name,
        ]
          .filter((part) => part)
          .join(", "),
      }
    })
    // From back to front, because tall things reach over the tile behind.
    .sort((a, b) => a.r - b.r || a.x - b.x),
)

export type MapTile = (typeof tiles.value)[number]
