// The pictures of terrain and buildings. web/art explains how they are made.
import { FRAME } from "../art/frame.mjs"

const files = import.meta.glob<string>("./art/*.webp", {
  eager: true,
  query: "?url",
  import: "default",
})

/** From back to front, or `null` if one is missing, such as for a new building. */
export function pictures(terrain: string, building?: string): string[] | null {
  const names = building ? [`site-${terrain}`, `building-${building}`] : [`ground-${terrain}`]
  // Only the dev UI can build on terrain without a site, such as water.
  const ground = files[`./art/${names[0]}.webp`] ?? files[`./art/ground-${terrain}.webp`]
  const top = names[1] ? files[`./art/${names[1]}.webp`] : null
  return ground && top !== undefined ? [ground, top].filter((file) => file !== null) : null
}

// A tile is 2 units wide in the pictures, and √3 × 40 on the map.
const UNIT = (Math.sqrt(3) * 40) / 2
export const FRAME_ON_TILE = {
  x: FRAME.left * UNIT,
  y: -FRAME.top * UNIT,
  width: (FRAME.right - FRAME.left) * UNIT,
  height: (FRAME.top - FRAME.bottom) * UNIT,
}
