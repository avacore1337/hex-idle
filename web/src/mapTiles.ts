// What the map shows, whoever draws it.
import { computed } from "vue"
import { TILT } from "../art/frame.mjs"
import { check, choices, claims, planningCore, preview, selected, showPictures, shrine, tutorial, view } from "./game"
import { pictures } from "./pictures"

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

/** Whether the core or a tile that it doesn't reach is selected. */
export const showReach = computed(() => {
  // Every action replaces this, and only actions change the answer.
  void shrine.value
  if (selected.value === "0,0") return true
  const result = check({ type: "claim", tile: selected.value })
  return "Err" in result && result.Err.type === "too_far"
})

export const reach = computed(() => around(view.value.core.claim_distance))

/** What the next level of the core would reach, while the player considers it. */
const nextDistance = computed(() => {
  void shrine.value
  if (!planningCore.value || selected.value !== "0,0") return null
  return preview({ type: "upgrade", tile: "0,0" })?.after.claim_distance ?? null
})
export const nextReach = computed(() =>
  nextDistance.value === null ? null : around(nextDistance.value),
)

/** The land that the next level would open up. */
const opening = computed(() => {
  const found = new Set<string>()
  if (nextDistance.value === null) return found
  const next = view.value.core.level + 1
  for (const tile of Object.keys(view.value.tiles)) {
    const result = check({ type: "claim", tile })
    if ("Err" in result && result.Err.type === "too_far" && result.Err.core_level <= next) {
      found.add(tile)
    }
  }
  return found
})

/** A line around all land up to this far from the core. */
function around(limit: number): string {
  const away = (q: number, r: number) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r))
  const points = corners(SIZE).map((corner) => corner.split(",").map(Number))
  let path = ""
  for (let q = -limit; q <= limit; q++) {
    for (let r = -limit; r <= limit; r++) {
      if (away(q, r) !== limit) continue
      const [x, y] = [WIDTH * (q + r / 2), 1.5 * SIZE * r]
      const at = ([dx = 0, dy = 0]: number[] = []) => `${(x + dx).toFixed(2)} ${(y + dy).toFixed(2)}`
      SIDES.forEach(([dq, dr], side) => {
        if (away(q + dq, r + dr) > limit) path += `M${at(points[side])}L${at(points[(side + 1) % 6])}`
      })
    }
  }
  return path
}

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
      const name = core ? "Core" : building && choices.buildings[building.building]
      // A harbour stands on water that nobody owns, and has no levels.
      const level = core ? view.value.core.level : tile.owned ? building?.level : undefined
      const images = showPictures.value
        ? pictures(tile.terrain, core ? "core" : building?.building)
        : null
      return {
        id,
        ...tile,
        r,
        x: WIDTH * (q + r / 2),
        y: 1.5 * SIZE * r * squash.value,
        state: tile.owned || building ? "owned" : claim ? "claimable" : claim === false ? "reachable" : "far",
        images,
        level,
        opening: opening.value.has(id),
        wanted: wanted.value.has(id),
        border: tile.owned ? border(q, r) : "",
        // The name is only needed if there is no picture.
        lines: [
          images ? null : name,
          level && (images ? `${level}` : `level ${level}`),
          building?.boost ? `+${building.boost}%` : null,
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
