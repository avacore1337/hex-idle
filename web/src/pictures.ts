// The pictures of terrain and buildings. web/art explains how they are made.
import { FRAME } from "../art/frame.mjs"

const files = import.meta.glob<string>("./art/*.webp", {
  eager: true,
  query: "?url",
  import: "default",
})

const file = (name: string) => files[`./art/${name}.webp`]

/** What Pixi loads before it draws the map. */
export const allPictures = Object.entries(files)
  .filter(([name]) => /\/(base|ground|site|building)-/.test(name))
  .map(([, url]) => url)

export interface Pictures {
  base: string
  /** What stands on it, from back to front. */
  things: string[]
}

/** `null` if a picture is missing, such as for a new building. */
export function pictures(terrain: string, building?: string): Pictures | null {
  const base = file(`base-${terrain}`)
  const ground = file(`ground-${terrain}`)
  if (!base || !ground) return null
  if (!building) return { base, things: [ground] }
  const top = file(`building-${building}`)
  // Only the dev UI can build on terrain without a site, such as water.
  return top ? { base, things: [file(`site-${terrain}`) ?? ground, top] } : null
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
export const FRAME_ON_TILE = {
  x: FRAME.left * UNIT,
  y: -FRAME.top * UNIT,
  width: (FRAME.right - FRAME.left) * UNIT,
  height: (FRAME.top - FRAME.bottom) * UNIT,
}
