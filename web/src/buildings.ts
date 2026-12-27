// What buildings do, in words, for the map and the shrine. The numbers come from
// the core.
import { choices, resources, shrine } from "./game"
import { doesLines, list } from "./words"

/** What a building does apart from its own income and room, one line for each thing.
 * `gives` is what it adds to its neighbours on a certain tile, in percent. */
export function whatItDoes(id: string, gives?: number | null): string[] {
  const { boost: boosts, trade: returns } = shrine.value.bonuses
  // Gold isn't mentioned before you can go there.
  const secret = resources.value.includes("gold")
    ? []
    : Object.values(shrine.value.fits).flat().filter((fit) => fit.makes_gold)
  const boost = choices.boosts[id]
  const trade = choices.trades[id]
  return doesLines(
    {
      boost: boost && {
        buildings: boost.buildings.filter((other) => !secret.some((fit) => fit.building === other)),
        percent: gives ?? boost.percent + (boosts[id] ?? 0),
      },
      trade: trade && { percent: trade.percent, returns: trade.returns + returns },
      bridge: choices.bridges.includes(id),
      hall: choices.town_halls[id],
      tower: choices.watchtowers[id],
    },
    choices,
  )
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
