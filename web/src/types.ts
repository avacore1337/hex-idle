// The JSON that the core speaks. Amounts are exact decimals in text.

export type Resource = "timber" | "stone" | "metal" | "food" | "gold"
export const RESOURCES: Resource[] = ["timber", "stone", "metal", "food", "gold"]
export type Cost = Record<Resource, string>

export type Action =
  | { type: "claim" | "claim_ruins" | "upgrade" | "destroy" | "surrender"; tile: string }
  | { type: "order_scout" | "cancel_order"; tile: string }
  | { type: "move_scout"; scout: number; tile: string }
  | { type: "order_ruins" }
  | { type: "set_auto_scouts"; on: boolean }
  | { type: "upgrade_to"; tile: string; level: number }
  | { type: "build"; tile: string; building: string }
  | { type: "set_sail" }
  | { type: "buy_upgrade"; upgrade: string }
  | { type: "reset_upgrades" }
  | { type: "start_run"; map: string }
  | { type: "dismiss_hint"; step: string }
  | { type: "set_tutorial"; on: boolean }
  | { type: "cheat"; cheat: Cheat }

export type Cheat =
  | { type: "free"; action: Action }
  | { type: "set_stock"; stock: Cost }
  | { type: "fill"; caps: string }
  | { type: "reveal_all" }
  | { type: "hurry_scouts" }
  | { type: "set_sail" }
  | { type: "set_relics"; relics: number }
  | { type: "set_gold"; gold: string }
  | { type: "set_sailed"; runs: number }
  | { type: "set_upgrade"; upgrade: string; level: number }
  | { type: "set_core_level"; level: number }
  | { type: "jump_in_tutorial"; step: string }
  | { type: "own"; tile: string }
  | { type: "place"; tile: string; building: string; level: number }

export type Reason =
  | { type: "cannot_afford"; missing: Cost }
  | { type: "locked"; upgrade: string }
  | { type: "not_enough_relics"; missing: number }
  | { type: "not_enough_gold"; missing: string }
  | { type: "too_far"; core_level: number }
  | { type: "free_land_first"; left: number; within: number }
  | { type: "core_too_low"; core_level: number }
  | { type: "too_few_relics" | "too_few_spent"; needed: number }
  | { type: "too_many_orders"; most: number }
  | {
      type:
        | "no_scouts"
        | "no_way"
        | "already_ordered"
        | "not_ordered"
        | "nothing_loose"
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
        | "no_ruins"
        | "no_harbour"
        | "no_other_side"
        | "cuts_off"
        | "kept_for_good"
        | "only_one"
        | "max_level"
        | "run_ended"
        | "run_not_ended"
        | "no_upgrades"
        | "unknown_upgrade"
        | "unknown_map"
        | "unknown_hint"
    }

export type Result<T> = { Ok: T } | { Err: Reason }

export interface Tile {
  terrain: string
  owned: boolean
  /** `on_ruins` is how much better it is for standing on claimed ruins, in percent. */
  building: { building: string; level: number; boost: number; adds: number; on_ruins: number; upgrade_cost: Cost | null } | null
  /** Relics that scouts can fetch, once there are scouts. */
  loose: { left: number; all: number } | null
  /** Its ruins have been claimed. Scouts may still have something to fetch. */
  claimed: boolean
  /** Of water, the sides with land. 0 is in the east, and they go on clockwise. */
  shore: number[] | null
}

export interface Scout {
  /** The last tile it reached. */
  at: string
  /** Whether it swims there, and on the next tile that it goes to. */
  swims: [boolean, boolean]
  doing: "idle" | "explore" | "fetch" | "go" | "carry" | "dig"
  /** The tiles that are left to walk. */
  path: string[]
  /** Until it reaches the first of them, or is done digging. */
  next_in_ticks: number | null
  /** The whole step to the first of them. */
  step_ticks: number | null
  /** Until the end of its way, or until it is done digging. */
  done_in_ticks: number | null
  bag: number
  order: string | null
}

export interface Scouts {
  crew: Scout[]
  /** Whether they do something without orders. */
  auto: boolean
  /** Those that wait, the next one first. */
  orders: string[]
  most_orders: number
  /** Relics that this run has brought home. */
  home: number
  /** Those that would be lost by setting sail now. */
  in_bags: number
  /** Until the last of those is home. */
  home_in_ticks: number | null
}

/** For walking onto a tile with an order. */
export interface StepTime {
  ticks: number
  swims: boolean
  /** For digging out the next loose relic there. */
  dig_ticks: number | null
}

/** What sending a scout somewhere takes, there and back, and what it brings. */
export interface Trip {
  ticks: number
  /** The part of that for digging. */
  dig_ticks: number
  relics: number
}

export interface View {
  /** Land that is too far for the core, but near a watchtower. */
  watched: string[]
  scouts: Scouts | null
  /** What the markets do per second, not counted in the income. */
  trade: { sold: Cost; bought: Cost } | null
  tick: number
  stock: Cost
  cap: Cost
  income_per_second: Cost
  /** Before the soft cap. */
  full_income_per_second: Cost
  relics: {
    /** From earlier runs, not spent yet. */
    owned: number
    /** The same for gold, in the core's notation. */
    gold: string
    /** How many a run must give before it can end. */
    needed: number
    /** What setting sail now would add. */
    from_churches: number
    from_ruins: number
    from_scouts: number
    from_core: number
    /** How many of each those are. */
    churches: number
    ruins: number
    from_faith: number
    /** Everything made in this run. */
    faith: string
    faith_per_second: string
    /** The part that counts towards the next relic, and what that one needs. */
    towards_next: string
    next_needs: string | null
    /** Until faith gives one more. */
    next_in_ticks: number | null
  }
  core: {
    level: number
    max_level: number
    /** How many tiles away from the core land can be claimed. */
    claim_distance: number
    upgrade_cost: Cost | null
    /** The buildings that the next level allows. */
    opens: string[]
  }
  /** Between runs, at the shrine. */
  ended: boolean
  claim_cost: Cost | null
  build_costs: Record<string, Cost>
  tiles: Record<string, Tile>
}

/** Before the soft cap. */
export interface Totals {
  income_per_second: Cost
  cap: Cost
  faith_per_second: string
  /** What setting sail would give, apart from faith. */
  relics: number
  claim_distance: number
  /** Like `watched` in `View`. */
  watched: string[]
}

/** Whether the store has room to save up for a price. Above the cap that is slow,
 * and at some point income stops. */
export type Room = "fits" | "slowly" | "never"

export interface Preview {
  cost: Cost
  /** For land beyond the castle's reach: how far, and how many times as expensive. */
  far: { steps: number; times: string } | null
  /** What a new booster adds at level 1 to those next to it, in percent. */
  gives: number | null
  before: Totals
  after: Totals
}

export interface Inspection {
  map: string
  seed: number
  cheated: boolean
  state_hash: string
  total_produced: Cost
}

/** What was saved from a game that couldn't be loaded. */
export interface Rescued {
  /** Everything but the run, what the upgrades cost, the same on purpose, or nothing. */
  saved: "upgrades" | "relics" | "refund" | "nothing"
  why: string
  /** To spend at the shrine now. */
  relics: number
  gold: string
  /** What the new run has on top of the usual, or will have. */
  stock: Cost
  /** Whether the new run hasn't started yet. */
  at_shrine: boolean
  /** The lost run's map has to be unlocked again. */
  locked: { map: string; upgrade: string } | null
  complete: boolean
}

/** What the dev menu can choose from. */
export interface DevChoices {
  maps: Record<string, number>
  /** Those along a game in order, and then those for testing, without a stage. */
  presets: { id: string; description: string; stage: number | null }[]
  /** Id and title of each step, in order. */
  tutorial: [string, string][]
}

/** Names and facts that never change during a game. */
export interface Choices {
  buildings: Record<string, string>
  /** What a building adds to each neighbour of one type, per level. */
  boosts: Record<string, { buildings: string[]; percent: number }>
  /** What one level sells of the income, and what it gets for it, in percent. */
  trades: Record<string, { percent: number; returns: number }>
  /** What the first level makes per second, by building. */
  makes: Record<string, Cost>
  /** The terrain where a building can stand without other upgrades. */
  stands_on: Record<string, string[]>
  /** What a level adds to all income for each type of building next to it, in percent. */
  town_halls: Record<string, number>
  /** The castle level that a building needs. */
  core_levels: Record<string, number>
  watchtowers: Record<string, { near: number; farther: number }>
  bridges: string[]
  terrain: Record<string, string>
  /** How much more a building there makes, in percent. Only where it is more. */
  terrain_income: Record<string, Record<Resource, number>>
  /** How much better a building on claimed ruins is, in percent. */
  ruins_bonus: number
  /** Terrain that isn't land. */
  blocked: string[]
  /** Also those that the shrine still hides. */
  upgrades: Record<string, { name: string; max_level: number }>
}

export interface Tutorial {
  on: boolean
  step: {
    id: string
    title: string
    text: string
    /** Which one it is, and how many there are. `null` for hints. */
    number: [number, number] | null
    /** How much of the goal is done, and how much it takes. */
    progress: [number, number] | null
    /** The type of the action that helps, and which building or upgrades it is about. Empty if it is any. */
    action: Action["type"] | null
    what: string[]
    tiles: string[]
  } | null
}

export interface ExtraTerrain {
  building: string
  terrain: string
}

export interface ForBuilding {
  building: string
  percent: number
}

export interface ForBuildings {
  buildings: string[]
  percent: number
}

/** What one level of an upgrade adds. Has exactly one of these. */
export interface Effect {
  unlock?: string
  map?: string
  win?: boolean
  terrain?: ExtraTerrain
  income?: Record<Resource, number>
  storage?: number
  starting_stock?: Cost
  free_claims?: number
  sight?: number
  discount?: ForBuilding
  claim_discount?: number
  core_discount?: number
  boost?: ForBuilding
  /** The building whose room the castle has, at its own level. */
  core_warehouse?: string | null
  core_warehouse_levels?: number
  faith?: number
  relics_per_church?: number
  trade?: number
  /** These make prices grow more slowly, in percent. */
  copy_growth?: ForBuildings
  claim_growth?: number
  level_growth?: number
  faith_growth?: number
  scouts?: Scouting
}

/** Each effect names only what it changes. */
export interface Scouting {
  /** How many more there are. */
  crew?: number
  /** Speed, in percent. */
  walking?: number
  /** On top of that, with an order. */
  ordered?: number
  digging?: number
  sight?: number
  bag?: number
  /** Ruins that show from the start. */
  rumours?: number
  /** How much nearer land counts where one has walked. */
  trails?: number
  climbing?: number
  swimming?: number
  /** More loose relics in ruins that are far away. */
  far_relics?: number
}

export interface Upgrade {
  name: string
  /** On a hex grid around the shrine. */
  at: string
  section: string
  /** The upgrades that it grows from. */
  requires: string[]
  /** The names of those that are still missing. */
  needs: string[]
  /** Where those are that grow from it, also the hidden ones. */
  leads_to: string[]
  /** The relics that must be spent on others first, until they are. */
  spend_first: { spent: number; needed: number } | null
  /** A good one to begin with, until you have it. */
  recommended: boolean
  /** What each level adds. */
  effect: Effect
  /** What the levels you have add up to, and with one more. */
  now: Effect | null
  next: Effect | null
  level: number
  max_level: number
  cost: number | null
  /** Needed on top of `cost`. */
  gold: string
  affordable: boolean
  problem: Reason | null
}

export interface Shrine {
  /** Only those within reach. */
  upgrades: Record<string, Upgrade>
  /** Where all upgrades are, also the hidden ones. Never changes. */
  layout: Record<string, { at: string; section: string; requires: string[] }>
  /** All bought upgrades together. */
  bonuses: Required<Omit<Effect, "unlock" | "terrain" | "map" | "win" | "discount" | "boost" | "copy_growth">> & {
    /** By building id. */
    copy_growth: Record<string, number>
    discount: Record<string, number>
    boost: Record<string, number>
    unlocked: string[]
    terrain: ExtraTerrain[]
  }
  /** For `start_run`. */
  next_map: string
  /** Names of the maps that can be chosen, by id. */
  maps: Record<string, string>
  /** By terrain. `needs` is the upgrade that must be bought first. */
  fits: Record<string, { building: string; needs: string | null; makes_gold: boolean }[]>
  /** The first time that the game was won, with all runs together. */
  won: { runs: number; ticks: number } | null
  /** What taking back all upgrades returns, or `null` if that isn't possible now. */
  gives_back: { relics: number; gold: string } | null
}
