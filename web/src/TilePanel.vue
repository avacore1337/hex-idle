<script setup lang="ts">
import { computed, onUnmounted, watch } from "vue"
import AmountList from "./AmountList.vue"
import ChangeList from "./ChangeList.vue"
import {
  affordableLevel,
  check,
  choices,
  claimPrice,
  describe,
  dispatch,
  freePurchases,
  hasLevels,
  isWanted,
  isBlocked,
  planningCore,
  preview,
  resources,
  selected,
  shortly,
  shrine,
  trip,
  tutorial,
  view,
  waitFor,
} from "./game"
import { asking, earned, tooEarly } from "./sailing"
import type { Action, Cost } from "./types"

const NOTHING: Cost = { timber: "0", stone: "0", metal: "0", food: "0", gold: "0" }

interface Option {
  /** Stays the same while the label changes. */
  key?: string
  label: string
  action: Action
  cost?: Cost | null
}

const tile = computed(() => view.value.tiles[selected.value])

/** What a building still needs from the castle, if anything. */
function castle(building: string): string {
  const core_level = choices.core_levels[building] ?? 0
  return view.value.core.level < core_level ? describe({ type: "core_too_low", core_level }) : ""
}

/**
 * What this terrain accepts, and after that what it could accept with an
 * upgrade. Buildings that never fit aren't mentioned.
 */
const fitting = computed(() =>
  (shrine.value.fits[tile.value?.terrain ?? ""] ?? [])
    .filter((fit) => !fit.makes_gold || resources.value.includes("gold"))
    .map(({ building, needs }) => ({
      id: building,
      name: choices.buildings[building] ?? building,
      cost: view.value.build_costs[building] ?? NOTHING,
      problem: needs ? describe({ type: "locked", upgrade: needs }) : castle(building),
      later: needs !== null,
    }))
    .sort((a, b) => Number(a.problem !== "") - Number(b.problem !== "")),
)

/** What is left to claim here, also before you own the land. */
const ruins = computed((): Option | null => {
  void shrine.value
  const action: Action = { type: "claim_ruins", tile: selected.value }
  const cost = preview(action)?.cost
  return cost ? { label: "Claim ruins", action, cost } : null
})

/** As many levels as you can pay for, but at least two, so that it is always
 * there and its price says what is missing. */
const several = computed((): Option[] => {
  const level = tile.value?.building?.level
  if (!level) return []
  const to = Math.max(affordableLevel(selected.value), level + 2)
  const action: Action = { type: "upgrade_to", tile: selected.value, level: to }
  const cost = preview(action)?.cost
  return cost ? [{ key: "several", label: `Buy ${to - level} levels`, action, cost }] : []
})

const blocked = computed(() => isBlocked(tile.value?.terrain ?? ""))
/** Whether a harbour could stand here. */
const water = computed(() => blocked.value && fitting.value.some(({ id }) => id === "harbour"))

/** For land that the castle doesn't reach. */
const far = computed(() => claimPrice(selected.value)?.far ?? null)

const plural = (relics: number) => (relics === 1 ? "relic" : "relics")
/** Sending a scout here, or taking the order back. */
const scouting = computed(() => {
  const id = selected.value
  if (!view.value.scouts || id === "0,0") return null
  const cancel: Action = { type: "cancel_order", tile: id }
  if ("Ok" in check(cancel)) {
    return { label: "Take back the order", action: cancel, possible: true, text: "A scout has the order to go here." }
  }
  const action: Action = { type: "order_scout", tile: id }
  const result = check(action)
  const takes = trip(id)
  let text = "Err" in result ? describe(result.Err) : ""
  if (!text && takes) {
    const time = shortly(takes.ticks)
    text = takes.relics > 0
      ? `Brings ${takes.relics} ${plural(takes.relics)} home in about ${time}.`
      : `There in about ${time}. Then it ${view.value.scouts.auto ? "explores from" : "waits"} here.`
  }
  return { label: "Send a scout", action, possible: "Ok" in result, text }
})

const builds = computed((): Option[] =>
  fitting.value.map(({ id: building, name, cost }) => ({
    label: name,
    action: { type: "build", tile: selected.value, building },
    cost,
  })),
)

const actions = computed((): Option[] => {
  const id = selected.value
  if (!tile.value) return []
  if (id === "0,0") {
    const cost = view.value.core.upgrade_cost
    return cost ? [{ label: "Upgrade", action: { type: "upgrade", tile: id }, cost }] : []
  }
  const { owned, building } = tile.value
  if (!owned) {
    const action: Action = { type: "claim", tile: id }
    return [{ label: "Claim", action, cost: claimPrice(id)?.cost }]
  }
  if (building) {
    const destroy: Option = { label: "Destroy", action: { type: "destroy", tile: id } }
    if (!hasLevels(building)) return [destroy]
    return [
      { label: "Upgrade", action: { type: "upgrade", tile: id }, cost: building.upgrade_cost },
      ...several.value,
      destroy,
    ]
  }
  const options = ruins.value ? [ruins.value] : builds.value
  const surrender: Option = { label: "Surrender", action: { type: "surrender", tile: id } }
  const result = check(surrender.action)
  // Never offered for land that you can't give back.
  if ("Err" in result && result.Err.type === "kept_for_good") return options
  return [...options, surrender]
})

const options = computed(() => {
  // `check` depends on this too.
  const free = freePurchases.value
  return actions.value.map((option) => {
    const result = check(option.action)
    const base = { ...option, cost: (!free && option.cost) || NOTHING, missing: NOTHING, problem: "", later: false }
    if ("Ok" in result) return { ...base, ok: true }
    if (result.Err.type === "cannot_afford") {
      return { ...base, ok: false, missing: result.Err.missing }
    }
    return { ...base, ok: false, problem: describe(result.Err), later: result.Err.type === "locked" }
  })
})

/** Whether the tutorial asks for this, here. */
function wanted({ type, ...rest }: Action): boolean {
  const here = tutorial.value.step?.tiles.includes(selected.value) ?? false
  return here && isWanted(type, "building" in rest ? rest.building : tile.value?.building?.building)
}

// A line that disappears under the mouse doesn't tell that the mouse has left.
const stopPlanning = () => (planningCore.value = false)
watch([selected, () => options.value.length], stopPlanning)
onUnmounted(stopPlanning)
</script>

<template>
  <section v-if="tile" class="tile-panel" aria-label="Selected tile">
    <h2>{{ selected === "0,0" ? "Castle" : choices.terrain[tile.terrain] }}</h2>
    <p v-if="selected === '0,0'">
      Level {{ view.core.level }} of {{ view.core.max_level }} · reaches land up to
      {{ view.core.claim_distance }} tiles away, and what is farther costs more
    </p>
    <p v-else>
      {{ selected }}
      <template v-if="tile.building">
        · {{ choices.buildings[tile.building.building] }}
        <template v-if="hasLevels(tile.building)">{{ ` level ${tile.building.level} ` }}</template>
        <template v-if="tile.building.boost">· +{{ tile.building.boost }}% from neighbours</template>
        <template v-if="tile.building.adds">· +{{ tile.building.adds }}% to all income</template>
      </template>
    </p>
    <p v-if="far">
      {{ far.steps }} {{ far.steps === 1 ? "tile" : "tiles" }} beyond the castle's reach, so it costs
      {{ Number(far.times) }} times as much.
    </p>
    <template v-if="blocked">
      <p v-if="tile.building && choices.bridges.includes(tile.building.building)">
        You can claim the land next to it, also on the other side. What you claimed stays yours without it.
      </p>
      <p v-else-if="!water">Nothing else can be built up here. Only a mountain pass leads to the land behind.</p>
      <p v-else-if="tile.building" class="row">
        <button :disabled="tooEarly !== ''" @click="asking = true">Set sail</button>
        <span>{{ tooEarly || `The ship is ready, for ${earned} relics.` }}</span>
      </p>
      <p v-else>
        You need a harbour to set sail. Only a bridge lets you claim land from here.
      </p>
    </template>
    <ul>
      <!-- On the whole line, because a disabled button doesn't notice the mouse. -->
      <li
        v-for="option in options"
        :key="option.key ?? option.label"
        :class="{ locked: option.problem, later: option.later }"
        @pointerenter="planningCore = selected === '0,0'"
        @pointerleave="planningCore = false"
      >
        <button
          :class="{ danger: ['destroy', 'surrender'].includes(option.action.type), wanted: wanted(option.action) }"
          :disabled="!option.ok"
          @click="dispatch(option.action)"
        >
          {{ option.label }}
        </button>
        <span v-if="option.problem" :class="{ wide: option.action.type === 'surrender' }">{{ option.problem }}</span>
        <span v-else-if="option.action.type === 'surrender'" class="wide">
          Gives this tile back, so the next claim costs less. You get nothing for it.
        </span>
        <template v-else>
          <AmountList :amounts="option.cost" :missing="option.missing" />
          <!-- Always there, so that nothing moves when you can afford it. -->
          <button
            v-if="option.cost !== NOTHING && !option.key"
            class="small"
            :disabled="option.ok"
            @click="waitFor(option.action)"
          >
            Skip until affordable
          </button>
        </template>
        <ChangeList :action="option.action" />
      </li>
    </ul>
    <template v-if="ruins">
      <p>Claiming the ruins gives relics when you set sail, and leaves land to build on.</p>
      <ul v-if="!tile.owned" aria-label="After claiming the land">
        <li>
          <span>{{ ruins.label }}</span>
          <AmountList :amounts="ruins.cost ?? NOTHING" />
          <ChangeList :action="ruins.action" />
        </li>
      </ul>
    </template>
    <section v-if="scouting" class="scouting">
      <p v-if="tile.loose">
        {{ tile.loose.left }} of {{ tile.loose.all }} loose {{ plural(tile.loose.all) }} left. Only scouts can fetch
        them, and they don't need the land.
        <template v-if="tile.claimed">You can build here once they are gone.</template>
      </p>
      <p v-else-if="ruins">No loose relics here, so nothing for scouts.</p>
      <div class="row">
        <button
          :class="{ wanted: wanted(scouting.action) }"
          :disabled="!scouting.possible"
          @click="dispatch(scouting.action)"
        >
          {{ scouting.label }}
        </button>
        <span>{{ scouting.text }}</span>
      </div>
    </section>
    <template v-if="!ruins && !tile.owned">
      <h3>{{ fitting.length ? "Can be built here" : "Nothing can be built here yet" }}</h3>
      <ul aria-label="Can be built here">
        <li v-for="building in fitting" :key="building.id" :class="{ locked: building.problem, later: building.later }">
          <span>{{ building.name }}</span>
          <span v-if="building.problem">{{ building.problem }}</span>
          <AmountList v-else :amounts="building.cost" />
          <ChangeList :action="{ type: 'build', tile: selected, building: building.id }" />
        </li>
      </ul>
    </template>
  </section>
</template>
