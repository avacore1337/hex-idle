// The running game and its clock. All rules live in the core; this only turns
// real time into ticks and passes actions on.
import { computed, ref, shallowRef, watch } from "vue"
import { Game } from "../pkg/hex_wasm.js"
import { start } from "./start"
import { storage } from "./storage"
import {
  RESOURCES,
  type Action,
  type Choices,
  type Cost,
  type Inspection,
  type Preview,
  type Reason,
  type Rescued,
  type Resource,
  type Result,
  type Room,
  type Shrine,
  type Tile,
  type StepTime,
  type Trip,
  type Tutorial,
  type View,
} from "./types"
import { amount } from "./words"

export { amount }
export const TICKS_PER_SECOND = 10
// 30 days, which takes about a second. Without a limit, a computer that wakes
// from sleep at 1000× would freeze the page.
const MAX_TICKS_AT_ONCE = 30 * 24 * 60 * 60 * TICKS_PER_SECOND
const STORAGE_KEY = "hex-idle-dev"
/** When the stored game was last played, in milliseconds. 0 if it was paused. */
const TIME_KEY = "hex-idle-dev-time"
/** The `Seen` from when the player stopped looking, until they know the news. */
const SEEN_KEY = "hex-idle-dev-seen"
/** What the player has earned, in a format that never changes. */
const LIFELINE_KEY = "hex-idle-dev-lifeline"
/** The card about a rescued game, until the player has read it. */
const RESCUED_KEY = "hex-idle-dev-rescued"
/** The last start of a branch that was used. */
const START_KEY = "hex-idle-dev-start"
const CLOSED_KEY ="hex-idle-tutorial-closed"
/** Copies of whole saves, one of each: the last that couldn't be loaded, and the last time the player set sail. */
const COPY_KEYS = { broken: "hex-idle-dev-broken", sailed: "hex-idle-dev-sailed" }
/** Being away for less than this isn't worth a message. */
const SHORT_BREAK = 60_000

export const choices: Choices = JSON.parse(Game.names())
/** Whether this is a dev build. The real game has no cheats, and so no dev menu. */
export const hasCheats = "devInspect" in Game.prototype
export const speeds = [0, 1, 10, 100, 1000]

export const speed = ref(1)
export const freePurchases = ref(false)
export const showPictures = ref(true)
/** A choice that stays after a reload. */
function remembered(key: string, start: boolean) {
  const stored = storage.getItem(key)
  const choice = ref(stored === null ? start : stored === "yes")
  watch(choice, (value) => storage.setItem(key, value ? "yes" : "no"))
  return choice
}
/** A plain map without movement instead of the one drawn with Pixi. */
export const performanceMode = remembered("hex-idle-performance", false)
/** Until the page is loaded again, so that one bad connection changes nothing for good. */
const pixiFailed = ref(false)
export const plainMap = computed(() => performanceMode.value || pixiFailed.value)
export function noPixi(why: string) {
  pixiFailed.value = true
  message.value = why
}
export const mapEffects = remembered(
  "hex-idle-map-effects",
  !matchMedia("(prefers-reduced-motion: reduce)").matches,
)
/** Counts up when the dev menu sends out the ship on the map. */
export const shipCalls = ref(0)
export const selected = ref("0,0")
/** The number of the scout that is selected instead of a tile. */
export const selectedScout = ref<number | null>(null)
/** Whether the next tile you press is where that scout should go. */
export const moving = ref(false)
export function select(tile: string) {
  selected.value = tile
  selectedScout.value = null
}
/** The tile that the map marks. */
export const marked = computed(() => (selectedScout.value === null ? selected.value : ""))
export const message = ref("")
/** Whether the mouse is on the core's upgrade, so the map shows what it opens up. */
export const planningCore = ref(false)

const failed = (error: unknown) => {
  message.value = error instanceof Error ? error.message : String(error)
}

// A stored game that can't be loaded, for example after a change to `data/`,
// stays where it is until you play the rescued one or have read about it.
// Undoing the change brings it back. After that, there is still the copy.
let keepStored = false
/** What the card says about a rescued game. `kept` if there is a copy of the old one. */
export const rescued = shallowRef<(Rescued & { kept: boolean }) | null>(null)
/** When the game that was loaded was last played. */
let playedUntil = 0

// All tabs store the game in the same place, so only the newest one may play.
// It writes its own id here before it reads the game. Any other tab stops as
// soon as it notices, and checks this every time before it stores something.
const TAB_KEY = "hex-idle-tab"
const tabId = `${Date.now()}-${Math.random()}`
storage.setItem(TAB_KEY, tabId)

/** Whether a newer tab took over. This one no longer plays or stores the game. */
export const elsewhere = ref(false)

/** A broken save without room for a copy next to it. Moved when its place is needed. */
let toMove: string | null = null
/** The same, until it has a copy. Its text can be copied from here. */
let unkept: string | null = null

/** Whether there was room. The game itself matters more than a copy. */
function keepCopy(of: keyof typeof COPY_KEYS, save: string): boolean {
  try {
    storage.setItem(COPY_KEYS[of], save)
    return true
  } catch {
    return false
  }
}

/** The game that a branch opens with, the first time. */
function branchGame(): Game | null {
  if (!start || !hasCheats) return null
  const id = `${start.branch} ${start.preset}`
  if (storage.getItem(START_KEY) === id) return null
  try {
    const created = Game.devPreset(start.preset)
    // First, so that it can't happen again and again if there is no room.
    storage.setItem(START_KEY, id)
    // What belongs to the game that this replaces. `store` replaces the rest.
    for (const key of [TIME_KEY, SEEN_KEY, RESCUED_KEY, CLOSED_KEY]) storage.removeItem(key)
    return created
  } catch (error) {
    failed(error)
    return null
  }
}

function firstGame(): Game {
  const created = branchGame()
  if (created) return created
  const save = storage.getItem(STORAGE_KEY)
  const lifeline = storage.getItem(LIFELINE_KEY)
  if (!save && !lifeline) return new Game("first")
  const opened = Game.open(save ?? "", lifeline)
  const found: Rescued | null = JSON.parse(opened.rescued())
  if (!found) {
    playedUntil = Number(storage.getItem(TIME_KEY))
    rescued.value = JSON.parse(storage.getItem(RESCUED_KEY) ?? "null")
    return opened
  }
  keepStored = true
  storage.removeItem(SEEN_KEY)
  const kept = save !== null && save !== "" && found.saved !== "refund"
  if (kept && !keepCopy("broken", save)) toMove = unkept = save
  rescued.value = { ...found, kept }
  return opened
}

let game = firstGame()
const readView = (): View => JSON.parse(game.view())
const readShrine = (): Shrine => JSON.parse(game.shrine())
const readTutorial = (): Tutorial => JSON.parse(game.tutorial())

export const view = shallowRef(readView())
/** Only for the dev menu. */
export function inspect(): Inspection {
  void view.value
  return JSON.parse(game.devInspect())
}
export const shrine = shallowRef(readShrine())
export const tutorial = shallowRef(readTutorial())
/** The tutorial step whose text the player closed. The next one opens by itself. */
export const closedStep = ref(storage.getItem(CLOSED_KEY) ?? "")
watch(closedStep, (id) => storage.setItem(CLOSED_KEY, id))
/** Whether the player is looking at the shrine during a run. */
export const visiting = ref(false)
/** Whether the card about having won is open. */
export const showWon = ref(false)
/** Relics that the last run brought, until the shrine has shown them arrive. */
export const arriving = ref(0)

/** Whether the player has got as far as gold. Until then it isn't mentioned. */
const knowsGold = computed(() => {
  const { stock, relics } = view.value
  const second = Object.keys(shrine.value.maps).length > 1
  return second || Number(stock.gold) > 0 || Number(relics.gold) > 0
})
export const resources = computed(() =>
  RESOURCES.filter((name) => name !== "gold" || knowsGold.value),
)

function refresh() {
  view.value = readView()
  tutorial.value = readTutorial()
}

/** Replaces the game. Shows the error and keeps the old one if that fails. */
function replace(create: () => Game): boolean {
  try {
    const next = create()
    const found: Rescued | null = JSON.parse(next.rescued())
    game.free()
    game = next
    closedStep.value = ""
    // Whoever pasted a save still has it.
    rescued.value = found && { ...found, kept: false }
  } catch (error) {
    failed(error)
    return false
  }
  message.value = ""
  select("0,0")
  visiting.value = false
  showWon.value = false
  arriving.value = 0
  readNews()
  keepStored = false
  shrine.value = readShrine()
  refresh()
  store()
  return true
}

export const newGame = (map: string, seed?: number) => replace(() => new Game(map, seed))
export const startPreset = (name: string) => replace(() => Game.devPreset(name))
export const importSave = (text: string) => replace(() => Game.importSave(text))

/** How much of a save this version can read, without loading it. `null` for nothing, with
 * the reason in `message`. */
export function readable(text: string): "all" | "part" | null {
  try {
    const read = Game.importSave(text)
    const part = JSON.parse(read.rescued()) !== null
    read.free()
    return part ? "part" : "all"
  } catch (error) {
    failed(error)
    return null
  }
}

export function playReplay(text: string) {
  if (!replace(() => Game.playReplay(text))) return
  if (JSON.parse(text).state_hash !== game.stateHash()) {
    message.value = "This replay ended differently when it was recorded. The rules or numbers have changed."
  }
}

/** The player knows what happened to their game, and goes on with this one. */
export function readRescued() {
  rescued.value = null
  keepStored = false
  store()
}

/** A copy as text for `importSave`, or `null` if there is none. */
export function exportCopy(of: keyof typeof COPY_KEYS): string | null {
  const save = (of === "broken" && unkept) || storage.getItem(COPY_KEYS[of])
  return save && Game.packSave(save)
}

/** For the dev menu: breaks what is stored, and loads the page again. */
export function breakStored(what: "run" | "upgrades" | "save" | "lifeline" | "everything") {
  if (!mayStore()) return
  keepStored = false
  store()
  const save = game.save()
  const { meta, run, ...rest } = JSON.parse(save)
  const cut = save.slice(0, save.length / 2)
  const broken = {
    run: JSON.stringify({ ...rest, meta, run: { ...run, core_level: 0 } }),
    upgrades: JSON.stringify({ ...rest, meta: { ...meta, upgrades: { ...meta.upgrades, no_longer_there: 1 } }, run }),
    save: cut,
    lifeline: save,
    everything: cut,
  }
  storage.setItem(STORAGE_KEY, broken[what])
  if (what === "lifeline" || what === "everything") storage.setItem(LIFELINE_KEY, "broken")
  // So that leaving the page doesn't repair it.
  keepStored = true
  location.reload()
}
/** For the dev menu: as if the shrine had changed on purpose. */
export const refund = () => replace(() => game.devRefund())

export const exportSave = () => game.exportSave()
export const exportJson = () => JSON.stringify(JSON.parse(game.save()), null, 2)
export const exportReplay = () => game.replay()
export const exportPreset = () => game.devExportPreset("new_preset")

const wrap = (action: Action): Action =>
  freePurchases.value && action.type !== "cheat"
    ? { type: "cheat", cheat: { type: "free", action } }
    : action

/** What an action costs, or why it isn't possible. */
export function check(action: Action): Result<Cost> {
  return JSON.parse(game.check(JSON.stringify(wrap(action))))
}

/** What an action on a tile costs and would change. Only actions change the answer. */
export function preview(action: Action): Preview | null {
  return JSON.parse(game.preview(JSON.stringify(action)))
}

/** Whether each part of a price fits in the store. */
export function roomFor(cost: Cost): Record<Resource, Room> {
  void view.value
  return JSON.parse(game.roomFor(JSON.stringify(cost)))
}

/** What claiming a tile costs, and why. */
export function claimPrice(tile: string) {
  // Scouts leave trails, which can make land cheaper at any time.
  void view.value
  return preview({ type: "claim", tile })
}

/** The land that has its normal price only from the next castle level on. */
export function nextLevelReaches(): string[] {
  void view.value
  return JSON.parse(game.nextLevelReaches())
}

/** How long each tile takes that the selected scout can be sent to, while you
 * choose where. */
export const stepTimes = computed((): Record<string, StepTime> => {
  // Your land may grow meanwhile.
  void view.value
  return moving.value ? JSON.parse(game.stepTimes(selectedScout.value ?? 0)) : {}
})

/** What sending a scout there now would take. */
export function trip(tile: string): Trip | null {
  // The scouts move with every tick.
  void view.value
  return JSON.parse(game.trip(tile))
}

/** The highest level of a building that the stock pays for now. */
export function affordableLevel(tile: string): number {
  // The stock and every action replace this.
  void view.value
  return game.affordableLevel(tile) ?? 0
}

export function dispatch(action: Action) {
  const { ended: endedBefore, relics: { owned: relicsBefore } } = view.value
  let result: Result<View>
  try {
    result = JSON.parse(game.dispatch(JSON.stringify(wrap(action))))
  } catch (error) {
    // Such as a cheat with an invalid number.
    return failed(error)
  }
  message.value = "Err" in result ? describe(result.Err) : ""
  if ("Ok" in result) {
    // Reading or hiding the tutorial isn't playing yet.
    if (action.type !== "dismiss_hint" && action.type !== "set_tutorial") keepStored = false
    const jumped = action.type === "cheat" && action.cheat.type === "jump_in_tutorial"
    if (jumped || action.type === "set_tutorial") closedStep.value = ""
    if (action.type === "start_run") {
      visiting.value = false
      select("0,0")
    }
  }
  const wonBefore = shrine.value.won
  shrine.value = readShrine()
  if (!wonBefore && shrine.value.won) showWon.value = true
  refresh()
  if ("Ok" in result && action.type === "set_sail") {
    arriving.value = view.value.relics.owned - relicsBefore
  }
  store()
  // While the card offers to go back to the old one, that one stays.
  const offered = rescued.value?.saved === "nothing"
  if (view.value.ended && !endedBefore && !elsewhere.value && !offered) keepCopy("sailed", game.save())
}

function step(ticks: number) {
  game.advance(ticks)
  refresh()
}

/** Skips time. Stored at once, because it can be a lot of progress. */
export function skip(ticks: number) {
  step(ticks)
  store()
}

/** Skips to the moment that an action becomes possible. */
export function waitFor(action: Action) {
  const json = game.devAdvanceUntil(JSON.stringify(action), MAX_TICKS_AT_ONCE)
  const result: Result<View> = JSON.parse(json)
  message.value =
    "Err" in result ? `Waiting won't help, even for 30 days. ${describe(result.Err)}` : ""
  refresh()
  store()
}

/** Whether the tutorial is about this action, so that its button stands out. */
export function isWanted(type: Action["type"], what?: string): boolean {
  const { on, step } = tutorial.value
  return on && step?.action === type && (step.what.length === 0 || what === undefined || step.what.includes(what))
}

/** Harbours and watchtowers don't, and those have no next one from the start. */
export const hasLevels = (building: Tile["building"]) =>
  building !== null && (building.level > 1 || building.upgrade_cost !== null)

/** Water and peaks. Only a bridge leads to the land beyond, even when it is yours. */
export const isBlocked = (terrain: string) => choices.blocked.includes(terrain)

/** Your buildings, and the castle, whose next level you can pay for now. */
export const upgradable = computed(() => {
  const { stock, tiles, core } = view.value
  const enough = (cost: Cost | null | undefined) =>
    cost && (freePurchases.value || Object.entries(cost).every(([name, value]) => Number(stock[name as Resource]) >= Number(value)))
  const found = Object.keys(tiles).filter((id) => enough(tiles[id]?.building?.upgrade_cost))
  return new Set(enough(core.upgrade_cost) ? [...found, "0,0"] : found)
})

/** Unowned tiles next to yours: whether you can afford them now. */
export const claims = computed(() => {
  const found = new Map<string, boolean>()
  for (const [tile, { owned }] of Object.entries(view.value.tiles)) {
    if (owned) continue
    const result = check({ type: "claim", tile })
    if ("Ok" in result) found.set(tile, true)
    else if (result.Err.type === "cannot_afford") found.set(tile, false)
  }
  return found
})

const missingText = (missing: Cost) =>
  Object.entries(missing)
    .filter(([, value]) => Number(value) > 0)
    .map(([resource, value]) => `${amount(value, true)} ${resource}`)
    .join(", ")

const reasons: Record<Exclude<Reason["type"], "cannot_afford" | "locked" | "not_enough_relics" | "not_enough_gold" | "too_far" | "free_land_first" | "core_too_low" | "too_few_relics" | "too_few_spent" | "too_many_orders">, string> = {
  no_scouts: "You have no scouts.",
  no_way: "No scout can get there.",
  already_ordered: "A scout already has this order.",
  not_ordered: "No scout has this order.",
  nothing_loose: "No known ruins have loose relics without an order.",
  hidden: "This tile is hidden.",
  already_owned: "You already own this.",
  not_owned: "You don't own this tile.",
  not_adjacent: "It isn't next to your land.",
  blocked: "Water can't be claimed.",
  is_core: "The castle can only be upgraded.",
  unknown_building: "There is no such building.",
  has_building: "There is already a building.",
  no_building: "There is no building.",
  wrong_terrain: "Wrong terrain.",
  no_harbour: "The ship needs a harbour. Claim water next to your land and build one there.",
  no_other_side: "It wouldn't lead to new land.",
  cuts_off: "Some of your land would be cut off.",
  kept_for_good: "This land stays yours.",
  only_one: "You already have one. Destroy it first to move it.",
  no_ruins: "There are no ruins here.",
  max_level: "That level isn't possible.",
  run_ended: "This run is over. Start a new one at the shrine.",
  run_not_ended: "Only possible after setting sail.",
  no_upgrades: "There are no upgrades to take back.",
  unknown_upgrade: "There is no such upgrade.",
  unknown_map: "There is no such map.",
  unknown_hint: "There is no such hint.",
}


export function describe(reason: Reason): string {
  switch (reason.type) {
    case "cannot_afford":
      return `Missing ${missingText(reason.missing)}.`
    case "locked":
      return `Needs “${choices.upgrades[reason.upgrade]?.name ?? reason.upgrade}” from the shrine.`
    case "not_enough_relics":
      return `Missing ${reason.missing} relics.`
    case "not_enough_gold":
      return `Missing ${amount(reason.missing, true)} gold.`
    case "too_far":
      return `Too far away. Needs castle level ${reason.core_level}.`
    case "free_land_first":
      return `Use your ${reason.left} free ${reason.left === 1 ? "claim" : "claims"} first, at most ${reason.within} steps from the castle.`
    case "core_too_low":
      return `Needs castle level ${reason.core_level}.`
    case "too_few_relics":
      return `A ship comes once this run is worth ${reason.needed} relics.`
    case "too_few_spent":
      return `Spend ${reason.needed} relics on other upgrades first.`
    case "too_many_orders":
      return `Only ${reason.most} orders can wait.`
    default:
      return reasons[reason.type]
  }
}

/** Such as 1d 02h 03m 04s. */
export function duration(ticks: number): string {
  const seconds = Math.ceil(ticks / TICKS_PER_SECOND)
  const rest = [Math.floor(seconds / 3600) % 24, Math.floor(seconds / 60) % 60, seconds % 60]
  const [h, m, s] = rest.map((value) => String(value).padStart(2, "0"))
  return `${Math.floor(seconds / 86_400)}d ${h}h ${m}m ${s}s`
}

/** Such as 1h 05m or 4m 09s, without what is 0 in front. */
export function shortly(ticks: number): string {
  const seconds = Math.ceil(ticks / TICKS_PER_SECOND)
  const two = (value: number) => String(value).padStart(2, "0")
  const minutes = Math.floor(seconds / 60)
  return seconds >= 3600
    ? `${Math.floor(seconds / 3600)}h ${two(minutes % 60)}m`
    : `${minutes}m ${two(seconds % 60)}s`
}

/** Stops this tab if a newer one took over. */
function mayStore(): boolean {
  const newest = storage.getItem(TAB_KEY)
  // Someone may have cleared the browser's storage.
  if (newest === null) storage.setItem(TAB_KEY, tabId)
  else if (newest !== tabId) elsewhere.value = true
  return !elsewhere.value
}

function store() {
  if (elsewhere.value || !mayStore() || keepStored) return
  if (toMove !== null) {
    storage.removeItem(STORAGE_KEY)
    // It fits where it was before, unless another tab took the room just now.
    if (keepCopy("broken", toMove)) unkept = null
    else message.value = "There is no room to keep your old game. Copy it as text before you close this page."
    toMove = null
  }
  // The game matters more than the copies. The one that the card offers goes last.
  const copies = [COPY_KEYS.sailed, COPY_KEYS.broken]
  if (rescued.value?.saved === "nothing") copies.reverse()
  while (!storeGame()) {
    const copy = copies.shift()
    if (!copy) {
      message.value = "Your game can't be stored, because the browser has no room left for it."
      return
    }
    storage.removeItem(copy)
  }
}

/** Whether there was room for it. */
function storeGame(): boolean {
  try {
    storage.setItem(LIFELINE_KEY, game.lifeline())
    if (rescued.value) storage.setItem(RESCUED_KEY, JSON.stringify(rescued.value))
    else storage.removeItem(RESCUED_KEY)
    storage.setItem(STORAGE_KEY, game.save())
    storage.setItem(TIME_KEY, String(speed.value === 0 ? 0 : last))
    return true
  } catch {
    return false
  }
}

// Only other tabs' changes arrive here. The new tab goes on from what is
// stored: when this tab was hidden, or at most a few seconds ago.
storage.onSetElsewhere(TAB_KEY, mayStore)

/** What the player last saw, before they looked away. */
interface Seen {
  at: number
  tick: number
  stock: Cost
  from_faith: number
  /** Relics that scouts had brought, and how many tiles were on the map. */
  from_scouts?: number
  tiles?: number
}
/** What the player missed, until they have read it. */
export const away = shallowRef<{ before: Seen; after: View } | null>(null)

// Real time to ticks. This also makes up for the time that the page was closed,
// the computer slept, or a hidden tab was slowed down by the browser. The
// remainder is carried over, and a clock that goes backwards stands still.
let last = playedUntil > 0 ? Math.min(playedUntil, Date.now()) : Date.now()
let carried = 0
// Stored, because the browser may close a hidden tab that has played for hours.
let seen: Seen | null = playedUntil > 0 ? JSON.parse(storage.getItem(SEEN_KEY) ?? "null") : null
let looking = false

function lookAway() {
  looking = false
  // Then what came in before is still unread, or the tab was hidden already.
  if (seen) return
  const { tick, stock, relics, tiles } = view.value
  const { from_faith, from_scouts } = relics
  seen = { at: last, tick, stock, from_faith, from_scouts, tiles: Object.keys(tiles).length }
  if (!elsewhere.value && !keepStored) storage.setItem(SEEN_KEY, JSON.stringify(seen))
}

export function readNews() {
  away.value = null
  seen = null
  if (!elsewhere.value) storage.removeItem(SEEN_KEY)
}

function keepUp() {
  const now = Date.now()
  const passed = Math.max(0, now - last)
  if (document.hidden || passed >= SHORT_BREAK) lookAway()
  carried += (passed / 1000) * TICKS_PER_SECOND * speed.value
  last = now
  if (elsewhere.value) return
  const ticks = Math.min(Math.floor(carried), MAX_TICKS_AT_ONCE)
  carried %= 1
  if (ticks > 0) step(ticks)
  if (looking || document.hidden) return
  looking = true
  if (seen && view.value.tick > seen.tick && now - seen.at >= SHORT_BREAK) {
    away.value = { before: seen, after: view.value }
  } else if (seen) {
    readNews()
  }
}
keepUp()
setInterval(keepUp, 100)
setInterval(store, 5000)
addEventListener("pagehide", store)
// Opening another tab hides this one, and the other may be the game too.
document.addEventListener("visibilitychange", () => {
  keepUp()
  store()
})
