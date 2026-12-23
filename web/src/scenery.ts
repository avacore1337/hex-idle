// Where things are in the shrine. Worked out for all upgrades, also those that
// are still hidden, so that nothing moves when more show up.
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

/** Upgrades of a section this close to its first one count as its first cluster. */
const CLUSTER = 1.8

/** The middle of the first cluster of a section, which shows up first. */
export function middle(layout: Shrine["layout"], section: string): Point {
  const all = Object.values(layout)
    .filter((place) => place.section === section)
    .map(({ at }) => position(at))
    .sort((a, b) => Math.hypot(a.x, a.y) - Math.hypot(b.x, b.y))
  const first = all[0] ?? { x: 0, y: 0 }
  const near = all.filter(({ x, y }) => Math.hypot(x - first.x, y - first.y) < CLUSTER)
  const sum = near.reduce((sum, { x, y }) => ({ x: sum.x + x, y: sum.y + y }), { x: 0, y: 0 })
  return { x: sum.x / Math.max(1, near.length), y: sum.y / Math.max(1, near.length) }
}
