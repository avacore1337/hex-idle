// What the core says about a version of the game (`Wiki` in crates/core), and how
// the page writes it. Nothing here works out a price.
import { RESOURCES, type Effect, type Resource } from "../types"

/** Only the resources that it is about. */
export type Some = Partial<Record<Resource, string>>

export interface Price {
  cost: Some
  /** Seconds of making all of it, see `Price` in the core. */
  work: string
}

export interface Level extends Price {
  total: Price
  makes?: Some
  faith?: string
  room?: Some
  percent?: number
  pays_back?: string
  each_percent?: string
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
  spend_first: number
}

/** Older versions may lack what was added later, so anything new is optional. */
export interface Wiki {
  starting_stock: Some
  base_cap: string
  castle_income: Some
  castle: (Price & { claim_distance: number; income: number; relics: number })[]
  growth: { claim: string; room: string; first_room: string; faith: string }
  claims: Price[]
  faith: string[]
  ruins: (Price & { relics: number })[]
  buildings: Record<string, Building>
  upgrades: Record<string, Upgrade>
  terrain: Record<string, string>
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

const UNITS = [
  [365 * 86_400, "y"],
  [86_400, "d"],
  [3600, "h"],
  [60, "m"],
] as const

/** Such as 43s, 5.7m or 3.2h. */
export function time(seconds: number): string {
  const [size, unit] = UNITS.find(([size]) => seconds >= size) ?? [1, "s"]
  return `${short(Number((seconds / size).toPrecision(seconds / size < 100 ? 2 : 3)))}${unit}`
}

export const factor = (value: string | null) => (value === null ? "–" : `×${Number(value)}`)

/** Such as "14 timber, 29 stone". */
export const inWords = (some: Some = {}) =>
  RESOURCES.filter((name) => some[name])
    .map((name) => `${short(Number(some[name]))} ${name}`)
    .join(", ") || "nothing"

export const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

/** Ticks of an axis that starts at `low` and ends at `high`. */
export function ticks(low: number, high: number, log: boolean, isTime: boolean): number[] {
  const day = 86_400
  const year = 365 * day
  if (!log) {
    const rough = high / 4
    // Round numbers of the unit that the axis is written in.
    const unit = isTime ? ([year, day, 3600, 60].find((size) => rough >= size) ?? 1) : 1
    const size = unit * 10 ** Math.floor(Math.log10(rough / unit))
    const step = [1, 2, 5, 10].map((n) => n * size).find((n) => n >= rough) ?? rough
    return Array.from({ length: Math.floor(high / step) + 1 }, (_, n) => n * step)
  }
  const all = isTime
    ? [1, 10, 60, 600, 3600, 36_000, 10 * day, 100 * day, ...Array.from({ length: 12 }, (_, n) => year * 10 ** n)]
    : Array.from({ length: 24 }, (_, n) => 10 ** (n - 6))
  const inside = all.filter((n) => n >= low * 0.999 && n <= high * 1.001)
  const every = Math.ceil(inside.length / 6)
  return inside.filter((_, index) => index % every === 0)
}
