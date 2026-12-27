// How the pictures are framed. Used for rendering and for placing them on the
// map. A tile is 2 units wide, and its middle is at (0, 0).

/** Camera angle above the ground, in degrees. 90 looks straight down. */
export const TILT = 55
/** What a picture shows, in units. */
export const FRAME = { left: -1.1, right: 1.1, top: 2.1, bottom: -1.6 }
export const PIXELS = 128

/** A ship alone. There are many of them, so they have no empty space. */
export const SHIP = { left: -0.74, right: 0.74, top: 0.93, bottom: -0.55 }
/** A scout alone, on foot or on a horse. */
export const SCOUT = { left: -0.5, right: 0.5, top: 0.75, bottom: -0.25 }

/** What is on a sheet, which is many pictures in one: for each move, `frames`
 * pictures for each of the `headings`. These are evenly around the compass, and
 * the first one looks to `from` degrees. 0 is to the right, and they go on
 * towards the viewer. `seconds` is how long all frames take. */
export const SHIP_MOVES = {
  sail: { frames: 1, headings: 48, from: 0, seconds: 1 },
}
/** `clip` is the KayKit animation. On the map it's slower than it was made, to
 * stay calm. Twelve ways to walk are enough, because from tile to tile it's
 * always a multiple of 60 degrees, except at a bridge. */
export const SCOUT_MOVES = {
  walk: { clip: "animations/Rig_Medium_MovementBasic:Walking_A", frames: 12, headings: 12, from: 0, seconds: 4.8 },
  idle: { clip: "animations/Rig_Medium_General:Idle_A", frames: 8, headings: 1, from: 60, seconds: 2.4 },
  dig: { clip: "animations/Rig_Medium_Tools:Digging", frames: 16, headings: 1, from: 30, seconds: 2.4, holds: "tools/shovel" },
  ride: { clip: "animations/Rig_Medium_Simulation:Sit_Chair_Idle", frames: 1, headings: 16, from: 0, seconds: 1 },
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
  if (name === "sheet-ship") return SHIP
  if (name === "sheet-scout") return SCOUT
  if (name === "part-windmill-sails") return SAILS
  return FRAME
}
