// How the pictures are framed. Used for rendering and for placing them on the
// map. A tile is 2 units wide, and its middle is at (0, 0).

/** Camera angle above the ground, in degrees. 90 looks straight down. */
export const TILT = 55
/** What a picture shows, in units. */
export const FRAME = { left: -1.1, right: 1.1, top: 2.1, bottom: -1.6 }
export const PIXELS = 128
