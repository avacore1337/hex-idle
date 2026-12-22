// The JSON that the core speaks. Amounts are exact decimals in text.

export type Resource = "timber" | "stone" | "metal"
export type Cost = Record<Resource, string>

export type Action =
  | { type: "claim" | "upgrade" | "destroy"; tile: string }
  | { type: "build"; tile: string; building: string }
  | { type: "cheat"; cheat: Cheat }

export type Cheat =
  | { type: "free"; action: Action }
  | { type: "set_stock"; stock: Cost }
  | { type: "fill"; caps: string }
  | { type: "reveal_all" }
  | { type: "own"; tile: string }
  | { type: "place"; tile: string; building: string; level: number }

export type Reason =
  | { type: "cannot_afford"; missing: Cost }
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
  cap: string
  income_per_second: Cost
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
  /** The buildings that each terrain accepts. */
  fits: Record<string, string[]>
}
