// How the pictures are framed. Used for rendering and for placing them on the
// map. A tile is 2 units wide, and its middle is at (0, 0).

/** Camera angle above the ground, in degrees. 90 looks straight down. */
export const TILT = 55
/** What a picture shows, in units. */
export const FRAME = { left: -1.1, right: 1.1, top: 2.1, bottom: -1.6 }
export const PIXELS = 128

/** A ship alone. There are many of them, so they have no empty space. */
export const SHIP = { left: -0.74, right: 0.74, top: 0.93, bottom: -0.55 }
/** The ship looks this many ways, evenly around the compass. Number 0 sails to
 * the right, and the next ones turn towards the viewer. */
export const HEADINGS = 48

/** A scout alone, on foot or on a horse, and the ways that the horse looks. */
export const SCOUT = { left: -0.5, right: 0.5, top: 0.75, bottom: -0.25 }
export const SCOUT_HEADINGS = 16
/** What a scout does on foot. The picture `sheet-scout` has `frames` pictures for
 * each of the `headings`, of which the first looks to `from` degrees. `clip` is
 * the KayKit animation, and `seconds` how long it takes on the map. That is
 * slower than it was made, to stay calm. Twelve ways to walk are enough, because
 * from tile to tile it's always a multiple of 60 degrees, except at a bridge. */
export const SCOUT_MOVES = {
  walk: { clip: "animations/Rig_Medium_MovementBasic:Walking_A", frames: 12, headings: 12, from: 0, seconds: 2.4 },
  idle: { clip: "animations/Rig_Medium_General:Idle_A", frames: 8, headings: 1, from: 60, seconds: 2.4 },
  dig: { clip: "animations/Rig_Medium_Tools:Digging", frames: 16, headings: 1, from: 30, seconds: 2.4, holds: "tools/shovel" },
}
/** How many pictures are next to each other on a sheet. */
export const SHEET_COLUMNS = 14

/** The windmill's sails, seen from straight ahead. On the map they are pressed
 * flat, turn around their middle, and go where the hub is. */
const SAILS_SIZE = 0.6
export const SAILS = { left: -SAILS_SIZE, right: SAILS_SIZE, top: SAILS_SIZE, bottom: -SAILS_SIZE, tilt: 0 }
export const WINDMILL = { scale: 1.1, hub: { y: 0.957, z: 0.332 } }

/** A river's banks or a beach, which are as flat as the ground. */
export const BANK = { left: -1.05, right: 1.05, top: 1, bottom: -1 }

/** Where a building at the water can have its back: at this side and the next
 * one, clockwise from the east. The best is first, because there we see the
 * front. */
export const BANKS = [4, 3, 5, 2, 0, 1]

/** Most pictures show a whole tile. */
export function frameOf(name) {
  if (name.startsWith("bank-")) return BANK
  if (name.startsWith("ship-")) return SHIP
  if (name.startsWith("scout-") || name === "sheet-scout") return SCOUT
  if (name === "part-windmill-sails") return SAILS
  return FRAME
}
