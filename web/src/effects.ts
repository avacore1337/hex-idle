// Upgrades in words. The numbers come from the core.
import { choices } from "./game"
import type { Effect, Resource, Shrine } from "./types"

const building = (id: string) => choices.buildings[id] ?? id

/** One line for each thing that an effect, or all of them together, gives. */
export function effectLines(effect: Effect): string[] {
  const lines: string[] = []
  if (effect.unlock) lines.push(`Unlocks the ${building(effect.unlock).toLowerCase()}`)
  if (effect.terrain) {
    const terrain = choices.terrain[effect.terrain.terrain] ?? effect.terrain.terrain
    lines.push(`${building(effect.terrain.building)} on ${terrain.toLowerCase()}`)
  }
  const income = Object.entries(effect.income ?? {})
  const [first = 0, ...others] = income.map(([, percent]) => percent)
  const same = first > 0 && others.every((percent) => percent === first)
  if (same) lines.push(`+${first}% income of everything`)
  for (const [name, percent] of income) {
    if (percent > 0 && !same) lines.push(`+${percent}% ${name}`)
  }
  if (effect.storage) lines.push(`+${effect.storage}% warehouse storage`)
  const stock = effect.starting_stock
  for (const name of Object.keys(stock ?? {}) as Resource[]) {
    if (stock && Number(stock[name]) > 0) lines.push(`Start with ${Number(stock[name])} more ${name}`)
  }
  const claims = effect.free_claims
  if (claims) lines.push(`First ${claims === 1 ? "claim" : `${claims} claims`} free, without raising the price`)
  const sight = effect.sight
  if (sight) lines.push(`See ${sight} ${sight === 1 ? "tile" : "tiles"} further`)
  if (effect.church_discount) lines.push(`Churches cost ${effect.church_discount}% less`)
  const relics = effect.relics_per_church
  if (relics) lines.push(`+${relics} ${relics === 1 ? "relic" : "relics"} per church`)
  return lines
}

export function summary({ unlocked, terrain, ...bonuses }: Shrine["bonuses"]) {
  return {
    bonuses: effectLines(bonuses),
    unlocks: [
      ...unlocked.map(building),
      ...terrain.flatMap((extra) => effectLines({ terrain: extra })),
    ],
  }
}
