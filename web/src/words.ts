// Buildings and upgrades in words, for the game and the wiki. Needs no running
// game: the callers bring the names and numbers, which come from the core.
import type { Effect, Resource, Scouting } from "./types"

/** By id. */
export interface Names {
  buildings: Record<string, string>
  terrain: Record<string, string>
}

/** What a building does apart from its own income and room. */
export interface Does {
  boost?: { buildings: string[]; percent: number } | null
  trade?: { percent: number; returns: number } | null
  bridge?: boolean
  /** In percent. */
  hall?: number | null
  tower?: { near: number; farther: number } | null
}

/** Such as "a, b and c". */
export const list = (words: string[]) =>
  words.length > 1 ? `${words.slice(0, -1).join(", ")} and ${words.at(-1)}` : (words[0] ?? "")

/** One line for each thing. */
export function doesLines({ boost, trade, bridge, hall, tower }: Does, names: Names): string[] {
  const lines: string[] = []
  if (boost) {
    const helped = boost.buildings.map((id) => (names.buildings[id] ?? id).toLowerCase())
    lines.push(`Each ${list(helped)} next to it makes +${boost.percent}% per level`)
  }
  if (trade) {
    lines.push(
      `Each level sells ${trade.percent}% of the income of what is above its cap, and gets ${trade.returns}% as much of what is below its cap`,
    )
  }
  if (bridge) lines.push("Lets you claim the land next to it, also on the other side")
  if (hall) lines.push(`+${hall}% to all income per level, for each different type of building next to it`)
  if (tower) {
    lines.push(`Land up to ${tower.near} tiles from it has the price of land ${tower.farther} tile nearer to the castle`)
  }
  return lines
}

/** One line for each thing that an effect, or all of them together, gives.
 * Only mentions the income of `resources`. */
export function effectLines(effect: Effect, names: Names, resources: Resource[]): string[] {
  const building = (id: string) => names.buildings[id] ?? id
  const lines: string[] = []
  if (effect.unlock) lines.push(`Unlocks the ${building(effect.unlock).toLowerCase()}`)
  if (effect.map) lines.push("Leads to a new island")
  if (effect.win) lines.push("With this you have won")
  if (effect.terrain) {
    const terrain = names.terrain[effect.terrain.terrain] ?? effect.terrain.terrain
    lines.push(`${building(effect.terrain.building)} on ${terrain.toLowerCase()}`)
  }
  const income = resources.map((name) => [name, effect.income?.[name] ?? 0] as const)
  const [first = 0, ...others] = income.map(([, percent]) => percent)
  const same = first > 0 && others.every((percent) => percent === first)
  if (same) lines.push(`+${first}% income of everything`)
  for (const [name, percent] of income) {
    if (percent > 0 && !same) lines.push(`+${percent}% ${name}`)
  }
  if (effect.storage) lines.push(`+${effect.storage}% warehouse storage`)
  // Those with the same amount share a line.
  const stock = Object.entries(effect.starting_stock ?? {}).map(([name, more]) => [name, Number(more)] as const)
  for (const more of new Set(stock.map(([, more]) => more))) {
    const names = stock.filter(([, other]) => other === more).map(([name]) => name)
    if (more > 0) lines.push(`Start with ${more} more ${list(names)}`)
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
    const store = building(effect.core_warehouse).toLowerCase()
    lines.push(`The castle is also a ${store}, with room for about what its level costs`)
  }
  const higher = effect.core_warehouse_levels
  if (higher) lines.push(`+${higher} ${higher === 1 ? "level" : "levels"} for the warehouse in the castle`)
  if (effect.claim_discount) lines.push(`Land costs ${effect.claim_discount}% less`)
  if (effect.core_discount) lines.push(`Castle levels cost ${effect.core_discount}% less`)
  if (effect.faith) lines.push(`+${effect.faith}% faith`)
  const relics = effect.relics_per_church
  if (relics) lines.push(`+${relics} ${relics === 1 ? "relic" : "relics"} per church`)
  if (effect.trade) lines.push(`Markets get ${effect.trade}% more for what they sell`)
  if (effect.copy_growth) {
    const { buildings, percent } = effect.copy_growth
    const kinds = list(buildings.map((id) => building(id).toLowerCase()))
    lines.push(`${kinds.charAt(0).toUpperCase()}${kinds.slice(1)}: each one raises the price of the next ${percent}% less`)
  }
  if (effect.claim_growth) lines.push(`Each claim raises the price of the next ${effect.claim_growth}% less`)
  if (effect.level_growth) {
    lines.push(`Each level of a building raises the price of the next ${effect.level_growth}% less`)
  }
  if (effect.faith_growth) {
    lines.push(`Each relic from faith raises what the next one needs ${effect.faith_growth}% less`)
  }
  return [...lines, ...scoutLines(effect.scouts ?? {})]
}

/** What the next level changes, such as "+25% → +50% stone". `null` if a line of
 * `now` has no counterpart in `next`, because then both have to be shown. */
export function changeLines(now: string[], next: string[]): string[] | null {
  const NUMBER = /\+?\d+(\.\d+)?%?/g
  // "1 tile" becomes "2 tiles".
  const kind = (line: string) => line.replace(NUMBER, "#").replace(/s\b/g, "")
  if (!now.every((line) => next.some((other) => kind(other) === kind(line)))) return null
  return next.map((line) => {
    const before = now.find((other) => kind(other) === kind(line))?.match(NUMBER) ?? []
    let index = 0
    return line.replace(NUMBER, (number) => {
      const old = before[index++]
      return old && old !== number ? `${old} → ${number}` : number
    })
  })
}

function scoutLines(scouts: Scouting): string[] {
  const lines: string[] = []
  const steps = (number: number) => `${number} ${number === 1 ? "step" : "steps"}`
  const { crew, walking, digging, sight, bag, rumours, trails, far_relics: far } = scouts
  if (crew) lines.push(`${crew} ${crew === 1 ? "scout" : "scouts"} to explore the island and fetch relics from ruins`)
  if (walking) lines.push(`Scouts walk ${walking}% faster`)
  if (scouts.ordered) lines.push(`Scouts with an order walk ${scouts.ordered}% faster, also on the way home`)
  if (digging) lines.push(`Scouts dig ${digging}% faster`)
  if (sight) lines.push(`Scouts see ${steps(sight)} further`)
  if (bag) lines.push(`Scouts carry ${bag + 1} relics at a time`)
  if (rumours) lines.push(`${rumours} more ruins are on the map from the start`)
  if (trails) lines.push(`Land where a scout has walked counts as ${steps(trails)} nearer for its price`)
  if (scouts.climbing) lines.push("Scouts can cross bare mountains")
  if (scouts.swimming) lines.push("Scouts can swim across the river and shallow water, but slowly")
  if (far) lines.push(`${far} more loose ${far === 1 ? "relic" : "relics"} in ruins that are far away`)
  return lines
}

/**
 * Always four digits, such as 1.234, 12.34 or 123.4K, so that text doesn't jump
 * around. Rounds down by default. Prices are rounded up, so that they never
 * look affordable too early.
 */
export function amount(text: string, up = false): string {
  const micros = Math.round(Number(text) * 1e6)
  const exponent = String(Math.floor(micros / 1e6)).length - 1
  const step = 10 ** (exponent + 3)
  const digits = up ? Math.ceil(micros / step) : Math.floor(micros / step)
  if (digits === 10_000) return amount(String(10 ** (exponent + 1)))
  const decimals = 3 - (exponent % 3)
  const suffix = ["", "K", "M", "B", "T"][Math.floor(exponent / 3)]
  return (digits / 10 ** decimals).toFixed(decimals) + suffix
}
