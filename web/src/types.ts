// The JSON that the core speaks. Amounts are exact decimals in text.

export type Resource = "timber" | "stone" | "metal"
export type Cost = Record<Resource, string>

export type Action =
  | { type: "claim" | "upgrade" | "destroy"; tile: string }
  | { type: "build"; tile: string; building: string }
  | { type: "set_sail" }
  | { type: "buy_upgrade"; upgrade: string }
  | { type: "start_run"; map: string }
  | { type: "cheat"; cheat: Cheat }

export type Cheat =
  | { type: "free"; action: Action }
  | { type: "set_stock"; stock: Cost }
  | { type: "fill"; caps: string }
  | { type: "reveal_all" }
  | { type: "set_relics"; relics: number }
  | { type: "set_upgrade"; upgrade: string; level: number }
  | { type: "own"; tile: string }
  | { type: "place"; tile: string; building: string; level: number }

export type Reason =
  | { type: "cannot_afford"; missing: Cost }
  | { type: "locked"; upgrade: string }
  | { type: "not_enough_relics"; missing: number }
  | {
      type:
        | "hidden"
        | "already_owned"
        | "not_owned"
        | "not_adjacent"
        | "blocked"
        | "is_core"
        | "unknown_building"
        | "has_building"
        | "no_building"
        | "wrong_terrain"
        | "max_level"
        | "run_ended"
        | "run_not_ended"
        | "unknown_upgrade"
        | "unknown_map"
    }

export type Result<T> = { Ok: T } | { Err: Reason }

export interface Tile {
  terrain: string
  owned: boolean
  building: { building: string; level: number; boost: number; upgrade_cost: Cost | null } | null
}

export interface View {
  tick: number
  stock: Cost
  cap: Cost
  income_per_second: Cost
  relics: {
    /** From earlier runs, not spent yet. */
    owned: number
    /** What setting sail now would add. */
    from_churches: number
    from_faith: number
    /** Until faith gives one more. */
    next_in_ticks: number | null
  }
  /** Between runs, at the shrine. */
  ended: boolean
  claim_cost: Cost | null
  build_costs: Record<string, Cost>
  tiles: Record<string, Tile>
}

export interface Inspection {
  map: string
  seed: number
  cheated: boolean
  state_hash: string
  total_produced: Cost
  full_income_per_second: Cost
}

export interface Choices {
  maps: Record<string, number>
  presets: Record<string, string>
  buildings: Record<string, string>
  terrain: Record<string, string>
  /** The highest level of each upgrade. */
  upgrades: Record<string, number>
}

export interface ExtraTerrain {
  building: string
  terrain: string
}

/** What one level of an upgrade adds. Has exactly one of these. */
export interface Effect {
  unlock?: string
  terrain?: ExtraTerrain
  income?: Record<Resource, number>
  storage?: number
  starting_stock?: Cost
  free_claims?: number
  sight?: number
  church_discount?: number
  relics_per_church?: number
}

export interface Upgrade {
  id: string
  name: string
  effect: Effect
  level: number
  max_level: number
  cost: number | null
  problem: Reason | null
}

export interface Shrine {
  branches: Record<string, Upgrade[]>
  /** All bought upgrades together. */
  bonuses: Required<Omit<Effect, "unlock" | "terrain">> & {
    unlocked: string[]
    terrain: ExtraTerrain[]
  }
  /** For `start_run`. */
  next_map: string
  /** By terrain. `needs` is the upgrade that must be bought first. */
  fits: Record<string, { building: string; needs: string | null }[]>
}
