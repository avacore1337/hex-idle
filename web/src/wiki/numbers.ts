// What the core says about a version of the game (`Wiki` in crates/core), and how
// the page writes it. Nothing here works out a price.
import { RESOURCES, type Effect, type Resource } from "../types"

/** Only the resources that it is about. */
export type Some = Partial<Record<Resource, string>>

export interface Price {
  cost: Some
}

export interface Level extends Price {
  makes?: Some
  faith?: string
  room?: Some
  percent?: number
}

export interface Building {
  name: string
  terrain: string[]
  core_level: number
  needs: string | null
  boosts: { building: string[]; percent: number } | null
  trades: { percent: number; returns: number } | null
  town_hall: { percent: number } | null
  watchtower: { near: number; farther: number } | null
  bridge: boolean
  harbour: boolean
  copy_growth: string | null
  level_growth: string | null
  first_level: string | null
  copies: Price[]
  levels: Level[]
}

export interface Upgrade {
  name: string
  section: string
  requires: string[]
  costs: number[]
  gold: string[]
  effect: Effect
  /** What the levels after the first add, if that isn't the same. */
  later?: Effect[]
  spend_first: number
}

/** Older versions may lack what was added later, so anything new is optional. */
export interface Wiki {
  starting_stock: Some
  base_cap: string
  castle_income: Some
  castle: (Price & { claim_distance: number; income: number; relics: number; warehouse_level?: number | null })[]
  growth: { claim: string; room: string; first_room: string; faith: string }
  claims: Price[]
  faith: string[]
  /** Older versions have only one kind and don't name it, or have no `distance` and one entry
   * for each step from 1 on. */
  ruins: (Price & { kind?: string; behind?: string | null; distance?: number; relics: number; loose?: number })[]
  /** How much better a building on claimed ruins is, in percent. */
  ruins_bonus?: number
  scouts?: { step_ticks: number; farther: number; swimming?: number; dig_ticks: number; range: number; sight: number; orders: number; far: number }
  buildings: Record<string, Building>
  upgrades: Record<string, Upgrade>
  terrain: Record<string, string>
  /** How much more a building there makes, in percent. */
  terrain_income?: Record<string, Partial<Record<Resource, number>>>
}

const files = import.meta.glob<Wiki>("./versions/*.json", { import: "default" })
/** Of older versions, by name, from old to new. */
export const versions = Object.fromEntries(
  Object.entries(files).map(([path, load]) => [path.replace(/^.*\/|\.json$/g, ""), load]),
)

/** Three digits, without zeros at the end: 0.012, 43, 1.7K, 275K. */
export function short(value: number): string {
  if (value === 0) return "0"
  if (value < 1000) return String(Number(value.toPrecision(3)))
  const step = Math.min(4, Math.floor(Math.log10(Number(value.toPrecision(3))) / 3))
  return Number((value / 1000 ** step).toPrecision(3)) + (["", "K", "M", "B", "T"][step] ?? "")
}

export const factor = (value: string | null | undefined) => (value ? `×${Number(value)}` : "–")

/** Such as "14 timber, 29 stone". */
export const inWords = (some: Some = {}) =>
  RESOURCES.filter((name) => some[name])
    .map((name) => `${short(Number(some[name]))} ${name}`)
    .join(", ") || "nothing"

export const amount = (some: Some | undefined, name: Resource) => (some?.[name] ? short(Number(some[name])) : "–")

/** Only the resources that any of these cost. */
export const paidIn = (prices: Price[]) => RESOURCES.filter((name) => prices.some(({ cost }) => cost[name]))

export const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

/** Only older versions have these, and the page no longer shows them. */
const GONE = ["work", "total", "pays_back", "each_percent"]

export function unchanged(now: unknown, before: unknown): boolean {
  if (typeof now !== "object" || typeof before !== "object" || !now || !before) return now === before
  const [a, b] = [now, before] as Record<string, unknown>[]
  const keys = new Set([...Object.keys(now), ...Object.keys(before)].filter((key) => !GONE.includes(key)))
  return [...keys].every((key) => unchanged(a?.[key], b?.[key]))
}

/** Powers of ten between `low` and `high`, at most six of them. */
export function ticks(low: number, high: number): number[] {
  const inside = Array.from({ length: 24 }, (_, n) => 10 ** (n - 6)).filter((n) => n >= low * 0.999 && n <= high * 1.001)
  const every = Math.ceil(inside.length / 6)
  return inside.filter((_, index) => index % every === 0)
}
