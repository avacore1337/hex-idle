// What buildings do, in words, for the map and the shrine. The numbers come from
// the core.
import { choices, resources, shrine } from "./game"

const name = (id: string) => (choices.buildings[id] ?? id).toLowerCase()

/** Such as "a, b and c". */
const list = (words: string[]) =>
  words.length > 1 ? `${words.slice(0, -1).join(", ")} and ${words.at(-1)}` : (words[0] ?? "")

/** What a building does apart from its own income and room, one line for each thing. */
export function whatItDoes(id: string): string[] {
  const lines: string[] = []
  const boost = choices.boosts[id]
  if (boost) {
    // Gold isn't mentioned before you can go there.
    const secret = resources.value.includes("gold")
      ? []
      : Object.values(shrine.value.fits).flat().filter((fit) => fit.makes_gold)
    const known = boost.buildings.filter((other) => !secret.some((fit) => fit.building === other))
    const percent = boost.percent + (shrine.value.bonuses.boost[id] ?? 0)
    lines.push(`Each ${list(known.map(name))} next to it makes +${percent}% per level`)
  }
  const trade = choices.trades[id]
  if (trade) {
    const returns = trade.returns + shrine.value.bonuses.trade
    lines.push(
      `Each level sells ${trade.percent}% of the income of what is above its cap, and gets ${returns}% as much of what is below its cap`,
    )
  }
  if (choices.bridges.includes(id)) lines.push("Lets you claim the land next to it, also on the other side")
  const hall = choices.town_halls[id]
  if (hall) lines.push(`+${hall}% to all income per level, for each different type of building next to it`)
  const tower = choices.watchtowers[id]
  if (tower) {
    lines.push(`Land up to ${tower.near} tiles from it can be claimed ${tower.farther} tile farther from the castle`)
  }
  const eats = choices.eats[id]
  if (eats) lines.push(`Eats ${Number(eats)} food/s per level, and does nothing without it`)
  return lines
}

/** The same for someone who has never seen it, with what it makes and where it stands. */
export function introduction(id: string): string[] {
  const made = resources.value.filter((resource) => Number(choices.makes[id]?.[resource] ?? 0) > 0)
  const lines = made.map((resource) => `Makes ${resource}`)
  const more = shrine.value.bonuses.terrain.filter(({ building }) => building === id)
  const ground = new Set([...(choices.stands_on[id] ?? []), ...more.map(({ terrain }) => terrain)])
  const places = [...ground].map((terrain) => (choices.terrain[terrain] ?? terrain).toLowerCase())
  return [...lines, ...whatItDoes(id), `Stands on ${list(places)}`]
}
