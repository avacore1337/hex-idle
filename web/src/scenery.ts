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

/** A tile around 0,0 that leaves a thin line between neighbours. */
export const HEXAGON = Array.from({ length: 6 }, (_, corner) => {
  const angle = (Math.PI / 180) * (60 * corner - 30)
  return `${(0.565 * Math.cos(angle)).toFixed(3)},${(0.565 * Math.sin(angle)).toFixed(3)}`
}).join(" ")

const NEIGHBOURS = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]] as const

interface Tile {
  at: string
  /** Steps to the nearest upgrade. */
  ring: number
  /** Of every neighbour in the ring before. */
  colours: string[]
  /** Whether one of the nearest upgrades is lit. */
  lit: boolean
}

/** The tiles with an upgrade and those up to `rings` steps around them, except
 * for the island in the middle. */
export function surroundings(
  upgrades: { at: string; colour: string; lit: boolean }[],
  rings: number,
): Tile[] {
  const found = new Map<string, Tile>()
  let edge: Tile[] = upgrades.map(({ at, colour, lit }) => ({ at, ring: 0, colours: [colour], lit }))
  for (let ring = 1; ring <= rings + 1; ring++) {
    for (const tile of edge) found.set(tile.at, tile)
    const next = new Map<string, Tile>()
    for (const { at, colours, lit } of edge) {
      const [q = 0, r = 0] = at.split(",").map(Number)
      for (const [dq, dr] of NEIGHBOURS) {
        const [x, y] = [q + dq, r + dr]
        const there = `${x},${y}`
        const isIsland = Math.max(Math.abs(x), Math.abs(y), Math.abs(x + y)) <= 1
        if (isIsland || found.has(there)) continue
        const tile = next.get(there) ?? { at: there, ring, colours: [], lit: false }
        tile.colours.push(mix(colours))
        tile.lit ||= lit
        next.set(there, tile)
      }
    }
    edge = [...next.values()]
  }
  return [...found.values()]
}

/** The average of colours such as `#5f9e4a`. */
export function mix(colours: string[]): string {
  const part = (from: number) => {
    const values = colours.map((colour) => parseInt(colour.slice(from, from + 2), 16))
    const average = values.reduce((sum, value) => sum + value, 0) / values.length
    return Math.round(average).toString(16).padStart(2, "0")
  }
  return `#${part(1)}${part(3)}${part(5)}`
}
