// Upgrades in words. The numbers come from the core.
import { choices, resources } from "./game"
import type { Effect, Shrine } from "./types"
import * as words from "./words"

const building = (id: string) => choices.buildings[id] ?? id

/** One line for each thing that an effect, or all of them together, gives. */
export const effectLines = (effect: Effect) => words.effectLines(effect, choices, resources.value)

export function summary({ unlocked, terrain, discount, boost, ...bonuses }: Shrine["bonuses"]) {
  const each = (kind: "discount" | "boost", all: Record<string, number>) =>
    Object.entries(all).flatMap(([id, percent]) =>
      effectLines({ [kind]: { building: id, percent } }),
    )
  return {
    bonuses: [...effectLines(bonuses), ...each("discount", discount), ...each("boost", boost)],
    unlocks: [
      ...unlocked.map(building),
      ...terrain.flatMap((extra) => effectLines({ terrain: extra })),
    ],
  }
}
