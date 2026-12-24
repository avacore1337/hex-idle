// Upgrades in words. The numbers come from the core.
import { choices, resources } from "./game"
import type { Effect, Resource, Shrine } from "./types"

const building = (id: string) => choices.buildings[id] ?? id

/** One line for each thing that an effect, or all of them together, gives. */
export function effectLines(effect: Effect): string[] {
  const lines: string[] = []
  if (effect.unlock) lines.push(`Unlocks the ${building(effect.unlock).toLowerCase()}`)
  if (effect.map) lines.push("Leads to a new island")
  if (effect.terrain) {
    const terrain = choices.terrain[effect.terrain.terrain] ?? effect.terrain.terrain
    lines.push(`${building(effect.terrain.building)} on ${terrain.toLowerCase()}`)
  }
  const income = resources.value.map((name) => [name, effect.income?.[name] ?? 0] as const)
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
  if (effect.discount) {
    const { building: id, percent } = effect.discount
    lines.push(`${building(id)}: building and upgrading costs ${percent}% less`)
  }
  if (effect.boost) {
    const { building: id, percent } = effect.boost
    lines.push(`${building(id)}: +${percent}% more boost per level`)
  }
  if (effect.core_warehouse) {
    lines.push(`The castle is also a ${building(effect.core_warehouse).toLowerCase()} of its own level`)
  }
  const higher = effect.core_warehouse_levels
  if (higher) lines.push(`+${higher} ${higher === 1 ? "level" : "levels"} for the warehouse in the castle`)
  if (effect.claim_discount) lines.push(`Land costs ${effect.claim_discount}% less`)
  if (effect.core_discount) lines.push(`Castle levels cost ${effect.core_discount}% less`)
  if (effect.faith) lines.push(`+${effect.faith}% faith`)
  const relics = effect.relics_per_church
  if (relics) lines.push(`+${relics} ${relics === 1 ? "relic" : "relics"} per church`)
  if (effect.trade) lines.push(`Markets get ${effect.trade}% more for what they sell`)
  return lines
}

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
