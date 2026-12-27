// The pictures of terrain and buildings. web/art explains how they are made.
import {
  BANK,
  BANKS,
  FRAME,
  SAILS,
  SCOUT,
  SCOUT_MOVES,
  SHEET_COLUMNS,
  SHIP,
  SHIP_MOVES,
  TILT,
  WINDMILL,
} from "../art/frame.mjs"

const files = import.meta.glob<string>("./art/*.webp", {
  eager: true,
  query: "?url",
  import: "default",
})

const file = (name: string) => files[`./art/${name}.webp`]

/** What Pixi loads before it draws the map. */
export const allPictures = Object.entries(files)
  .filter(([name]) => /\/(base|bank|ground|site|building|part|sheet|icon-relics|icon-scout|icon-shovel)[-.]/.test(name))
  .map(([, url]) => url)

export interface Pictures {
  base: string
  /** Grass or sand at the edge of water, on top of the base. */
  bank: string | null
  /** What stands on it, from back to front. */
  things: string[]
}

/** The castle grows with its level. */
export function castle(level: number): string {
  while (level > 1 && !file(`building-core-${level}`)) level--
  return `core-${level}`
}

/** The windmill in parts, for a map where things move. */
export const windmill = {
  whole: file("building-windmill"),
  still: file("part-windmill") ?? "",
  sails: file("part-windmill-sails") ?? "",
  hub: file("part-windmill-hub") ?? "",
}

type Moves = Record<string, { frames: number; headings: number; from: number; seconds: number }>

/** Many pictures in one, from left to right and from top to bottom. */
export interface Sheet {
  url: string
  columns: number
  rows: number
  /** How many pictures are on it. */
  frames: number
}

function sheet(name: string, moves: Moves): Sheet {
  const frames = Object.values(moves).reduce((sum, { frames, headings }) => sum + frames * headings, 0)
  const rows = Math.ceil(frames / SHEET_COLUMNS)
  return { url: file(`sheet-${name}`) ?? "", columns: SHEET_COLUMNS, rows, frames }
}

export const SCOUT_SHEET = sheet("scout", SCOUT_MOVES)
export const SHIP_SHEET = sheet("ship", SHIP_MOVES)

/** The number of the picture on the sheet, after this many seconds. */
function frameAt(moves: Moves, move: string, degrees: number, time: number): number {
  let first = 0
  for (const [name, { frames, headings, from, seconds }] of Object.entries(moves)) {
    if (name === move) {
      const way = Math.round(((degrees - from) * headings) / 360) % headings
      const part = Math.floor((time / seconds) * frames) % frames
      return first + ((way + headings) % headings) * frames + part
    }
    first += frames * headings
  }
  return 0
}

/** On `SCOUT_SHEET`, for a scout who looks this way, in degrees. */
export const scoutFrame = (move: keyof typeof SCOUT_MOVES, degrees: number, time = 0) =>
  frameAt(SCOUT_MOVES, move, degrees, time)
/** On `SHIP_SHEET`, for a ship that looks this way. */
export const shipFrame = (degrees: number) => frameAt(SHIP_MOVES, "sail", degrees, 0)

/** What a terrain looks like. All ruins look the same, wherever they are. */
export const looksLike = (terrain: string) => (terrain.startsWith("ruins") ? "ruins" : terrain)

interface Turned {
  /** The sides of water that have land. */
  shore?: number[] | null
  /** For a building that has a picture for each direction. */
  way?: number
}

/** The number of the picture whose back is on land, for a building at the water. */
function backToLand(shore: number[]): number {
  const land = (side: number) => Number(shore.includes(side % 6))
  const fits = BANKS.map((side) => land(side) + land(side + 1))
  return fits.indexOf(Math.max(...fits))
}

/** `null` if a picture is missing, such as for a new building. */
export function pictures(terrain: string, building?: string, { shore, way }: Turned = {}): Pictures | null {
  const base = file(`base-${terrain}`)
  const ground = file(`ground-${terrain}`)
  if (!base || !ground) return null
  // Without a picture, the water goes on until the edge of the tile.
  const bank = file(`bank-${terrain}-${shore?.join("")}`) ?? null
  if (!building) return { base, bank, things: [ground] }
  const top = file(`building-${building}`) ?? file(`building-${building}-${way ?? backToLand(shore ?? [])}`)
  // Only the dev UI can build on terrain without a site, such as water.
  return top ? { base, bank, things: [file(`site-${terrain}`) ?? ground, top] } : null
}

/** For a resource or `relics`. */
export const icon = (name: string) => file(`icon-${name}`)
/** Scenery for a section of the shrine. */
export const scene = (section: string) => file(`scene-${section}`)
/** The middle of the shrine grows with how many upgrades you own. */
export function shrinePicture(owned: number) {
  const stage = [6, 16, 32, 56].filter((needed) => owned >= needed).length + 1
  return file(`shrine-${stage}`)
}
export const upgradeIcon = (id: string) => file(`upgrade-${id}`)

// A tile is 2 units wide in the pictures, and √3 × 40 on the map.
const UNIT = (Math.sqrt(3) * 40) / 2
const onMap = ({ left, right, top, bottom }: Omit<typeof FRAME, "tilt">) => ({
  x: left * UNIT,
  y: -top * UNIT,
  width: (right - left) * UNIT,
  height: (top - bottom) * UNIT,
})
export const FRAME_ON_TILE = onMap(FRAME)
export const BANK_ON_TILE = onMap(BANK)
export const SHIP_ON_MAP = onMap(SHIP)
export const SCOUT_ON_MAP = onMap(SCOUT)
/** The relics over a scout who brings some. */
export const BAG = { x: -6, y: -36, width: 12, height: 12 }

const tilt = (TILT * Math.PI) / 180
/** Where the middle of the sails is on the windmill's tile, and how flat they
 * look because we see them from above. */
export const SAILS_ON_TILE = {
  ...onMap(SAILS),
  middle: (WINDMILL.hub.z * Math.sin(tilt) - WINDMILL.hub.y * Math.cos(tilt)) * WINDMILL.scale * UNIT,
  flat: Math.cos(tilt),
}
