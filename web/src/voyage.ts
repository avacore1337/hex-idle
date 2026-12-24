// Where the ship on the map sails. It is only something to look at, so the core
// doesn't know about it.
import type { MapTile } from "./mapTiles"

type Place = Pick<MapTile, "id" | "x" | "y" | "terrain" | "building">

/** Steps away from the harbour, at most. */
const FAR = 9
/** Map units per second. A tile is about 70 wide. */
const SPEED = 13
/** Seconds to turn around, and to show up or go away. Turning step by step on the
 * spot looks bad, so the ship fades out and comes back looking the other way. */
const TURN = 3
const FADE = 2

const SIDES = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]] as const

const isOpen = ({ terrain, building }: Place) => (terrain === "river" || terrain === "ocean") && !building

/** The tiles from the harbour to somewhere far away over water that is known and
 * has no bridge. `null` if there is no room to sail. `random` gives 0 to 1. */
export function findCourse(tiles: Place[], random: () => number): Place[] | null {
  const harbour = tiles.find(({ building }) => building?.building === "harbour")
  if (!harbour) return null
  const at = new Map(tiles.map((tile) => [tile.id, tile]))
  const from = new Map<Place, Place | null>([[harbour, null]])
  let edge = [harbour]
  const rings: Place[][] = []
  while (edge.length > 0 && rings.length < FAR) {
    const next: Place[] = []
    for (const tile of edge) {
      const [q = 0, r = 0] = tile.id.split(",").map(Number)
      for (const [dq, dr] of SIDES) {
        const other = at.get(`${q + dq},${r + dr}`)
        if (!other || from.has(other) || !isOpen(other)) continue
        from.set(other, tile)
        next.push(other)
      }
    }
    if (next.length > 0) rings.push(next)
    edge = next
  }
  if (rings.length < 2) return null
  const goals = rings.slice(Math.max(1, Math.floor(rings.length * 0.6))).flat()
  const course: Place[] = []
  let tile: Place | null | undefined = goals[Math.floor(random() * goals.length)]
  for (; tile; tile = from.get(tile)) course.unshift(tile)
  return course
}

export interface Pose {
  x: number
  y: number
  /** Which way it looks on the ground, in degrees. 0 is right and 90 towards the
   * viewer. */
  heading: number
  alpha: number
  tile: string
}

/** One trip out and back. */
export class Voyage {
  private readonly points: { x: number; y: number; tile: string }[] = []
  /** How far each point is from the first. */
  private readonly away: number[] = [0]
  private sailed = 0
  private turned = 0
  private age = 0
  private home = 0

  /** `squash` is how much the map is pressed together from top to bottom. */
  constructor(
    course: Place[],
    private readonly squash: number,
  ) {
    type Point = { x: number; y: number }
    const middle = (a: Point, b: Point) => ({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 })
    // Smooth bends, from the middle of one side of a tile to that of another.
    for (let i = 1; i < course.length; i++) {
      const [before, tile, after] = [course[i - 1], course[i], course[i + 1]]
      if (!before || !tile) continue
      const [a, c] = [middle(before, tile), after ? middle(tile, after) : tile]
      // The last piece is straight, up to the middle of the tile.
      const via = after ? tile : middle(a, c)
      for (let step = i === 1 ? 0 : 1; step <= 10; step++) {
        const t = step / 10
        const mix = (p: number, q: number, r: number) => (1 - t) ** 2 * p + 2 * t * (1 - t) * q + t * t * r
        this.points.push({ x: mix(a.x, via.x, c.x), y: mix(a.y, via.y, c.y), tile: tile.id })
      }
    }
    for (let i = 1; i < this.points.length; i++) {
      const [a, b] = [this.points[i - 1], this.points[i]]
      if (a && b) this.away.push((this.away[i - 1] ?? 0) + Math.hypot(b.x - a.x, (b.y - a.y) / squash))
    }
  }

  private get length() {
    return this.away.at(-1) ?? 0
  }

  /** Goes on for this many seconds. `null` when the ship is back. */
  step(seconds: number): Pose | null {
    this.age += seconds
    const { length } = this
    if (this.turned < 1 && this.sailed >= length) {
      this.turned = Math.min(1, this.turned + seconds / TURN)
    } else {
      // Slower near both ends.
      const pace = SPEED * Math.min(1, 0.2 + Math.min(this.sailed, length - this.sailed) / 45)
      this.sailed = Math.min(length, Math.max(0, this.sailed + pace * seconds * (this.turned < 1 ? 1 : -1)))
      if (this.turned >= 1 && this.sailed <= 0) this.home += seconds
    }
    if (this.home >= FADE) return null

    let i = this.away.findIndex((away) => away >= this.sailed)
    i = Math.max(1, i)
    const [a, b] = [this.points[i - 1], this.points[i]]
    if (!a || !b) return null
    const [from = 0, to = 0] = [this.away[i - 1], this.away[i]]
    const part = to > from ? (this.sailed - from) / (to - from) : 0
    const mix = (p: number, q: number) => p + (q - p) * part
    return {
      x: mix(a.x, b.x),
      y: mix(a.y, b.y),
      heading: this.direction(i, part) + (this.turned < 0.5 ? 0 : 180),
      alpha: Math.min(1, this.age / FADE, 1 - this.home / FADE, Math.abs(1 - 2 * this.turned)),
      tile: b.tile,
    }
  }

  /** Between two pieces of the way it looks a little along both. */
  private direction(i: number, part: number): number {
    const along = (i: number) => {
      const [a, b] = [this.points[i - 1], this.points[i]]
      return a && b ? (Math.atan2((b.y - a.y) / this.squash, b.x - a.x) * 180) / Math.PI : null
    }
    const now = along(i) ?? 0
    const other = along(part < 0.5 ? i - 1 : i + 1) ?? now
    const bend = ((((other - now) % 360) + 540) % 360) - 180
    return now + bend * Math.abs(part - 0.5)
  }
}
