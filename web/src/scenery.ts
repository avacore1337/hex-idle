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

/** The middle of the first cluster of a section, which shows up first. It is
 * around the upgrade that grows from another section, and at most two steps
 * from it. */
export function middle(layout: Shrine["layout"], section: string): Point {
  const all = Object.values(layout).filter((place) => place.section === section)
  const root = all.find(({ requires }) => requires.some((id) => layout[id]?.section !== section))
  if (!root) return { x: 0, y: 0 }
  const from = position(root.at)
  const near = all
    .map(({ at }) => position(at))
    .filter(({ x, y }) => Math.hypot(x - from.x, y - from.y) < 2.1)
  const sum = near.reduce((sum, { x, y }) => ({ x: sum.x + x, y: sum.y + y }), { x: 0, y: 0 })
  return { x: sum.x / near.length, y: sum.y / near.length }
}
