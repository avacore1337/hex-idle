<script setup lang="ts">
import { computed, ref, shallowRef, watch } from "vue"
import { icon, upgradeIcon } from "../pictures"
import { RESOURCES } from "../types"
import { effectLines } from "../words"
import BuildingCard from "./BuildingCard.vue"
import CostTable, { type Row } from "./CostTable.vue"
import LineChart from "./LineChart.vue"
import WasText from "./WasText.vue"
import { factor, inWords, same, short, unchanged, versions, type Price, type Upgrade, type Wiki } from "./numbers"

const props = defineProps<{ now: Wiki }>()

// The controls.
const version = ref(Object.keys(versions).at(-1) ?? "")
const levels = ref(10)
const onlyChanges = ref(false)

const old = shallowRef<Wiki>()
watch(
  version,
  async (name) => {
    const loaded = await versions[name]?.()
    // Another choice may have been faster.
    if (version.value === name) old.value = loaded
  },
  { immediate: true },
)
const changesOnly = computed(() => onlyChanges.value && old.value !== undefined)

// Buildings, in groups by what they are for.
const GROUPS = ["Make something", "Store", "Help their neighbours", "Everything else"] as const
const groups = computed(() => {
  const found = new Map(GROUPS.map((group) => [group, [] as string[]]))
  for (const [id, building] of Object.entries(props.now.buildings)) {
    if (changesOnly.value && unchanged(building, old.value?.buildings[id])) continue
    const group = building.levels[0]?.makes ? 0 : building.levels[0]?.room ? 1 : building.boosts || building.town_hall ? 2 : 3
    found.get(GROUPS[group])?.push(id)
  }
  return [...found].filter(([, ids]) => ids.length > 0)
})
const gone = computed(() =>
  Object.entries(old.value?.buildings ?? {}).filter(([id]) => !props.now.buildings[id]).map(([, { name }]) => name),
)

/** The first one of each building, from cheap to expensive. */
const firstRows = computed<Row[]>(() =>
  Object.entries(props.now.buildings)
    .map(([id, { name, copies, copy_growth, level_growth }]) => {
      const before = old.value?.buildings[id]
      const values = [
        { now: factor(copy_growth), old: before && factor(before.copy_growth) },
        { now: factor(level_growth), old: before && factor(before.level_growth) },
      ]
      return { name, price: copies[0], old: before?.copies[0], values }
    })
    .sort((a, b) => Number(a.price?.cost.timber ?? 0) - Number(b.price?.cost.timber ?? 0)),
)

// How everything grows, each starting from 1.
const from1 = (values: number[]) => values.slice(0, 10).map((value) => value / (values[0] || 1))
/** All of these cost timber, and their other resources grow just as fast. */
const timber = (prices: Price[] | undefined) => (prices ?? []).map(({ cost }) => Number(cost.timber))
const churchId = computed(() => Object.keys(props.now.buildings).find((id) => props.now.buildings[id]?.levels[0]?.faith))
const storeId = computed(() =>
  Object.keys(props.now.buildings).find((id) => {
    const level = props.now.buildings[id]?.levels[0]
    return level?.room && !level.makes
  }),
)
const growing = computed(() => {
  const { buildings, claims, faith } = props.now
  const store = buildings[storeId.value ?? ""]
  const church = buildings[churchId.value ?? ""]
  const all: [string, string, number[]][] = [
    ["Church, level", "#eb6263", timber(church?.levels)],
    ["Church, one more", "#9887ef", timber(church?.copies)],
    ["Level", "#338ced", timber(store?.levels)],
    ["Warehouse room", "#00a888", (store?.levels ?? []).map(({ room }) => Number(room?.timber))],
    ["Faith per relic", "#e24d8b", faith.map(Number)],
    ["Land", "#d28e05", timber(claims)],
    ["One more of a kind", "#e76624", timber(store?.copies)],
  ]
  return all.map(([name, colour, values]) => ({ name, colour, values: from1(values) }))
})
const growthRows = computed(() => {
  const of = (wiki: Wiki | undefined) => {
    if (!wiki) return []
    const church = wiki.buildings[churchId.value ?? ""]
    const store = wiki.buildings[storeId.value ?? ""]
    const tower = Object.values(wiki.buildings).find((building) => building.watchtower)
    const bridge = Object.values(wiki.buildings).find((building) => building.bridge)
    return [
      ["The next level of a building", factor(store?.level_growth ?? null)],
      ["Level 2, on top of that", factor(store?.first_level ?? null)],
      ["One more building of the same kind", factor(store?.copy_growth ?? null)],
      ["The next claim", factor(wiki.growth.claim)],
      ["Room from the next warehouse level", factor(wiki.growth.room)],
      ["Room from level 2, on top of that", factor(wiki.growth.first_room)],
      ["Faith for the next relic", factor(wiki.growth.faith)],
      ["The next church", factor(church?.copy_growth ?? null)],
      ["The next level of a church", factor(church?.level_growth ?? null)],
      ["The next watchtower", factor(tower?.copy_growth)],
      ["The next bridge", factor(bridge?.copy_growth)],
    ]
  }
  const before = of(old.value)
  const rows = of(props.now).map(([name, value], index) => ({ name, value, before: before[index]?.[1] }))
  // Such as the extra step at level 2, which only older versions have.
  return rows.filter((row) => row.value !== "×1" || (row.before ?? "×1") !== "×1")
})

const castleRows = computed<Row[]>(() =>
  props.now.castle.map((level, index) => {
    const before = old.value?.castle[index]
    return {
      name: index + 1,
      price: index === 0 ? undefined : level,
      old: index === 0 ? undefined : before,
      values: [
        { now: `+${level.income}%`, old: before && `+${before.income}%` },
        { now: String(level.claim_distance), old: before && String(before.claim_distance) },
        { now: String(level.relics), old: before && String(before.relics) },
        { now: roomAt(props.now, index), old: old.value && roomAt(old.value, index) },
      ],
    }
  }),
)
const ruinRows = computed<Row[]>(() =>
  props.now.ruins.map((ruins, index) => {
    const steps = ruins.distance ?? index + 1
    const kind = ruins.kind ?? "ruins"
    const before = old.value?.ruins.find(
      (other, step) => (other.kind ?? "ruins") === kind && (other.distance ?? step + 1) === steps,
    )
    const wall = ruins.behind && (props.now.terrain[ruins.behind] ?? ruins.behind).toLowerCase()
    return {
      name: `${steps} tiles from the castle${wall ? `, behind the ${wall}` : ""}`,
      price: ruins,
      old: before,
      values: [
        { now: String(ruins.relics), old: before && String(before.relics) },
        { now: String(ruins.loose ?? 0), old: before && String(before.loose ?? 0) },
      ],
    }
  }),
)
const claimRows = computed<Row[]>(() =>
  props.now.claims.map((price, index) => ({ name: index + 1, price, old: old.value?.claims[index] })),
)

const minutes = (ticks: number) => ticks / 600

// The shrine.
const SECTIONS: Record<string, string> = {
  wood: "Wood", stone: "Stone", metal: "Metal", food: "Food", storage: "Storage", land: "Land",
  faith: "Faith", voyage: "Goals", scouts: "Scouts", sea: "Beyond the sea",
}
const names = computed(() => ({
  buildings: Object.fromEntries(Object.entries(props.now.buildings).map(([id, { name }]) => [id, name])),
  terrain: props.now.terrain,
}))
const words = ({ effect, later = [] }: Upgrade) =>
  [effect, ...later]
    .map((level) => effectLines(level, names.value, RESOURCES).join(", "))
    .map((text, index) => (index > 0 ? `Level ${index + 1}: ${text}` : text))
    .join(". ")
const prices = ({ costs, gold }: Upgrade) =>
  costs.map((relics, index) => (gold[index] ? `${relics} + ${short(Number(gold[index]))} gold` : String(relics))).join(", ")
function grownFrom({ requires, spend_first }: Upgrade, wiki: Wiki): string {
  const parents = requires.map((id) => wiki.upgrades[id]?.name ?? id).join(", ") || "–"
  return spend_first ? `${parents}, after spending ${spend_first} relics` : parents
}
const sections = computed(() => {
  const was = old.value?.upgrades ?? {}
  const rows = Object.entries(props.now.upgrades).map(([id, upgrade]) => {
    // An id may change while the name stays.
    const before = was[id] ?? Object.values(was).find(({ name }) => name === upgrade.name)
    const text = words(upgrade)
    const cost = prices(upgrade)
    const grown = grownFrom(upgrade, props.now)
    const oldGrown = before && old.value && grownFrom(before, old.value)
    const other = !!before && !(same(before.effect, upgrade.effect) && same(before.later ?? [], upgrade.later ?? []))
    const changed = !!before && (prices(before) !== cost || other || oldGrown !== grown)
    return {
      id, name: upgrade.name, section: upgrade.section, text, cost, grown, oldGrown,
      relics: upgrade.costs[0] ?? 0,
      isNew: old.value !== undefined && !before,
      changed,
      oldCost: before && prices(before) !== cost ? prices(before) : "",
      oldText: before && other ? words(before) || "something else" : "",
    }
  })
  const shown = rows
    .filter(({ isNew, changed }) => !changesOnly.value || isNew || changed)
    .sort((a, b) => a.relics - b.relics)
  const ids = [...new Set([...Object.keys(SECTIONS), ...rows.map(({ section }) => section)])]
  return ids
    .map((id) => ({ id, name: SECTIONS[id] ?? (id || "Middle"), rows: shown.filter(({ section }) => section === id) }))
    .filter((section) => section.rows.length > 0)
})
const goneUpgrades = computed(() => {
  const still = new Set(Object.values(props.now.upgrades).map(({ name }) => name))
  return Object.entries(old.value?.upgrades ?? {})
    .filter(([id, { name }]) => !props.now.upgrades[id] && !still.has(name))
    .map(([, { name }]) => name)
})
/** What a castle of this level holds once it counts as a warehouse. */
const roomAt = (wiki: Wiki, index: number) => {
  // Older versions don't say, because it was the castle's own level.
  const level = wiki.castle[index]?.warehouse_level ?? index + 1
  return short(Number(wiki.buildings[storeId.value ?? ""]?.levels[level - 1]?.room?.timber ?? 0))
}
</script>

<template>
  <main class="wiki">
    <h1>Hex idle wiki</h1>
    <p>
      Every price and number of the game as it is built here, without upgrades from the shrine. They come straight from the
      game's own files, so this page is never out of date. <a href="./">Back to the game</a>
    </p>

    <div class="controls">
      <label>
        Compare with
        <select v-model="version">
          <option value="">nothing</option>
          <option v-for="(_, name) in versions" :key="name" :value="name">{{ name }}</option>
        </select>
      </label>
      <label>
        Levels
        <select v-model="levels">
          <option :value="5">5</option>
          <option :value="10">10</option>
          <option :value="15">15</option>
        </select>
      </label>
      <label><input v-model="onlyChanges" type="checkbox" :disabled="!old" /> Only what changed</label>
    </div>

    <nav>
      <a href="#growth">How prices grow</a>
      <a href="#buildings">Buildings</a>
      <a href="#castle">Castle, land and ruins</a>
      <a href="#shrine">Shrine</a>
    </nav>

    <h2 id="growth">How prices grow</h2>
    <div class="pair">
      <section class="card">
        <LineChart :lines="growing" label="How many times as much as the first one" across="number" />
        <p>A straight line grows by the same factor each time, and a steeper one by more.</p>
      </section>
      <section class="card">
        <table>
          <thead><tr><th>Each time</th><th>Now</th><th v-if="old">Before</th></tr></thead>
          <tbody>
            <tr v-for="row in growthRows" :key="row.name">
              <th>{{ row.name }}</th>
              <td>{{ row.value }}</td>
              <td v-if="old" :class="{ mark: row.before !== row.value }">{{ row.before }}</td>
            </tr>
          </tbody>
        </table>
      </section>
    </div>

    <h2 id="buildings">Buildings</h2>
    <section class="card">
      <CostTable what="First one, at level 1" :rows="firstRows" :gives="['One more', 'Each level']" />
    </section>
    <template v-for="[group, ids] in groups" :key="group">
      <h3>{{ group }}</h3>
      <div class="cards">
        <BuildingCard
          v-for="id in ids"
          :id="id"
          :key="id"
          :wiki="now"
          :old="old"
          :levels="levels"
        />
      </div>
    </template>
    <p v-if="gone.length > 0">No longer in the game: {{ gone.join(", ") }}.</p>

    <h2 id="castle">Castle, land and ruins</h2>
    <div class="pair">
      <section class="card scroll">
        <h3>Castle</h3>
        <p>
          A run starts with {{ inWords(now.starting_stock) }}<small v-if="old && !same(old.starting_stock, now.starting_stock)">, was {{ inWords(old.starting_stock) }}</small>.
          The castle makes {{ inWords(now.castle_income) }} per second<small v-if="old && !same(old.castle_income, now.castle_income)">, was {{ inWords(old.castle_income) }}</small>,
          and has room for {{ short(Number(now.base_cap)) }} of each<small v-if="old && old.base_cap !== now.base_cap">, was {{ short(Number(old.base_cap)) }}</small>.
        </p>
        <CostTable what="Level" :rows="castleRows" :gives="['All income', 'Land up to', 'Relics', 'Room as a warehouse']" />
        <h3>Ruins</h3>
        <p v-if="now.ruins_bonus">
          A building on claimed ruins is {{ now.ruins_bonus }}% better<small v-if="old && (old.ruins_bonus ?? 0) !== now.ruins_bonus">, was {{ old.ruins_bonus ?? 0 }}%</small>:
          the room of a warehouse, the faith of a church, and what a booster gives its neighbours. A town hall gains nothing.
        </p>
        <CostTable what="On the map" :rows="ruinRows" :gives="['Relics', 'For scouts']" />
        <template v-if="now.scouts">
          <h3>Scouts</h3>
          <p>
            A scout walks one tile in {{ minutes(now.scouts.step_ticks) }} minutes, plus {{ now.scouts.farther }}% for each step
            that the tile is away from your land.
            <template v-if="now.scouts.swimming">Where it swims, that takes {{ 1 + now.scouts.swimming / 100 }} times as long.</template>
            It sees {{ now.scouts.sight }} step around
            it. The first relic of a ruin takes {{ minutes(now.scouts.dig_ticks) }} minutes to dig out, the second twice as long,
            the third three times, and so on. By itself it goes to ruins up to {{ now.scouts.range }} tiles from the castle, and
            {{ now.scouts.orders }} orders can wait for each scout. Ruins count as far away from {{ now.scouts.far }} tiles on.
          </p>
        </template>
      </section>
      <section class="card">
        <h3>Land</h3>
        <p>
          The first claim costs {{ inWords(now.claims[0]?.cost) }}, and each one {{ factor(now.growth.claim) }} the one before.
        </p>
        <CostTable what="Claim" :rows="claimRows.slice(0, 20)" />
        <details>
          <summary>More claims</summary>
          <CostTable what="Claim" :rows="claimRows.slice(20)" />
        </details>
      </section>
    </div>

    <h2 id="shrine">Shrine</h2>
    <p>Prices are in relics, one for each level. The text says what each level adds.</p>
    <p v-if="goneUpgrades.length > 0">No longer in the game: {{ goneUpgrades.join(", ") }}.</p>
    <section v-for="section in sections" :key="section.id" class="card scroll">
      <h3>{{ section.name }}</h3>
      <table class="upgrades">
        <thead><tr><th>Upgrade</th><th>Each level</th><th><img :src="icon('relics')" alt="" />Relics</th><th>Grows from</th></tr></thead>
        <tbody>
          <tr v-for="row in section.rows" :key="row.id" :data-upgrade="row.id">
            <th><img v-if="upgradeIcon(row.id)" :src="upgradeIcon(row.id)" alt="" />{{ row.name }} <small v-if="row.isNew" class="mark">new</small></th>
            <td class="words">{{ row.text }} <small v-if="row.oldText">was {{ row.oldText }}</small></td>
            <td>{{ row.cost }} <small v-if="row.oldCost">was {{ row.oldCost }}</small></td>
            <td class="words">{{ row.grown }} <WasText :now="row.grown" :old="row.oldGrown" /></td>
          </tr>
        </tbody>
      </table>
    </section>
    <p v-if="changesOnly && sections.length === 0">Nothing changed here.</p>
  </main>
</template>
