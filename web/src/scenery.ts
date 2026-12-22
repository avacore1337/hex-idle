// Where scenery stands in the shrine. It is worked out once for all upgrades,
// also those that are still hidden, so that nothing moves when more show up.
import type { Shrine } from "./types"

export interface Point {
  x: number
  y: number
}

/** Distances are in steps between neighbours on the hex grid. */
export function position(at: string): Point {
  const [q = 0, r = 0] = at.split(",").map(Number)
  return { x: q + r / 2, y: (r * Math.sqrt(3)) / 2 }
}

/** How far a point is from a line. */
function distance(point: Point, from: Point, to: Point): number {
  const [dx, dy] = [to.x - from.x, to.y - from.y]
  const along = ((point.x - from.x) * dx + (point.y - from.y) * dy) / (dx * dx + dy * dy)
  const part = Math.min(1, Math.max(0, along))
  return Math.hypot(from.x + dx * part - point.x, from.y + dy * part - point.y)
}

/** Around an upgrade: its six neighbours, and between them. */
const AROUND = Array.from({ length: 12 }, (_, index) => {
  const turn = (index < 6 ? index * 2 : index * 2 - 11) * (Math.PI / 6)
  return { x: Math.cos(turn), y: Math.sin(turn) }
})

export interface Spot extends Point {
  /** 1 where there is enough room. */
  size: number
}

/** A place beside each upgrade, by id. */
export function spots(layout: Shrine["layout"]): Map<string, Spot> {
  const all = Object.entries(layout).map(([id, { at, requires }]) => ({
    id,
    here: position(at),
    from: requires.flatMap((parent) => layout[parent] ? [position(layout[parent].at)] : []),
  }))
  const lines = all.flatMap(({ here, from }) => from.map((start) => [start, here] as const))
  const found = new Map<string, Spot>()
  all.forEach(({ id, here }, index) => {
    let best: Spot = { ...here, size: 0 }
    // Starts in another direction for each, or it would look like a pattern.
    for (let turn = 0; turn < 12 && best.size < 1; turn++) {
      const step = AROUND[turn < 6 ? (index + turn) % 6 : turn]!
      const spot = { x: here.x + step.x, y: here.y + step.y }
      const others = [...all.map((other) => other.here), ...found.values()]
      const room = Math.min(
        1,
        ...others.map((other) => Math.hypot(other.x - spot.x, other.y - spot.y) / 0.9),
        ...lines.map(([start, end]) => distance(spot, start, end) / 0.42),
      )
      if (room > best.size) best = { ...spot, size: room }
    }
    found.set(id, { ...best, size: Math.max(0.6, best.size) })
  })
  return found
}
