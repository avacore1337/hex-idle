<script setup lang="ts">
import { computed, ref, shallowRef, watch } from "vue"
import { icon, upgradeIcon } from "../pictures"
import { RESOURCES } from "../types"
import { effectLines } from "../words"
import BuildingCard from "./BuildingCard.vue"
import DotChart from "./DotChart.vue"
import LineChart from "./LineChart.vue"
import WasText from "./WasText.vue"
import { factor, inWords, same, short, time, versions, type Price, type Upgrade, type Wiki } from "./numbers"

const props = defineProps<{ now: Wiki }>()

// The controls.
const version = ref(Object.keys(versions).at(-1) ?? "")
const measure = ref("price")
const log = ref(true)
const levels = ref(10)
const onlyChanges = ref(false)
const MEASURES = {
  price: "Price of each level, in working time",
  timber: "Price of each level, in timber",
  stone: "Price of each level, in stone",
  metal: "Price of each level, in metal",
  food: "Price of each level, in food",
  total: "Price of all levels together",
  copies: "Price of one more of the same",
  gives: "What it gives",
  pays_back: "How soon a level pays back",
}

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
    if (changesOnly.value && same(building, old.value?.buildings[id])) continue
    const group = building.levels[0]?.makes ? 0 : building.levels[0]?.room ? 1 : building.boosts || building.town_hall ? 2 : 3
    found.get(GROUPS[group])?.push(id)
  }
  return [...found].filter(([, ids]) => ids.length > 0)
})
const gone = computed(() =>
  Object.entries(old.value?.buildings ?? {}).filter(([id]) => !props.now.buildings[id]).map(([, { name }]) => name),
)

const firstPrices = computed(() =>
  Object.entries(props.now.buildings).map(([id, building]) => ({
    name: building.name,
    now: Number(building.levels[0]?.work),
    before: Number(old.value?.buildings[id]?.levels[0]?.work ?? 0) || undefined,
  })),
)

const percentPrices = computed(() =>
  Object.entries(props.now.buildings).flatMap(([id, { name, levels }]) => {
    const price = levels[0]?.each_percent
    const before = old.value?.buildings[id]?.levels[0]?.each_percent
    return price ? [{ name, now: Number(price), before: before ? Number(before) : undefined }] : []
  }),
)

// How everything grows, each starting from 1.
const from1 = (values: number[]) => values.slice(0, 10).map((value) => value / (values[0] || 1))
const work = (prices: Price[] | undefined) => (prices ?? []).map((price) => Number(price.work))
const churchId = computed(() => Object.keys(props.now.buildings).find((id) => props.now.buildings[id]?.levels[0]?.faith))
const storeId = computed(() =>
  Object.keys(props.now.buildings).find((id) => {
    const level = props.now.buildings[id]?.levels[0]
    return level?.room && !level.makes
  }),
)
const example = computed(() => props.now.buildings.lumberjack)
const growing = computed(() => {
  const { buildings, claims, faith } = props.now
  const store = buildings[storeId.value ?? ""]
  const church = buildings[churchId.value ?? ""]
  const all: [string, string, number[]][] = [
    ["Church, level", "#eb6263", work(church?.levels)],
    ["Church, one more", "#9887ef", work(church?.copies)],
    // One that never costs extra food or metal, as others do from some level on.
    ["Level", "#338ced", work(Object.values(buildings).find(({ boosts }) => boosts)?.levels)],
    ["Warehouse room", "#00a888", (store?.levels ?? []).map(({ room }) => Number(room?.timber))],
    ["Faith per relic", "#e24d8b", faith.map(Number)],
    ["Land", "#d28e05", work(claims)],
    ["One more of a kind", "#e76624", work(store?.copies)],
  ]
  return all.map(([name, colour, values]) => ({ name, colour, values: from1(values) }))
})
const growthRows = computed(() => {
  const of = (wiki: Wiki | undefined) => {
    if (!wiki) return []
    const church = wiki.buildings[churchId.value ?? ""]
    const store = wiki.buildings[storeId.value ?? ""]
    const tower = Object.values(wiki.buildings).find((building) => building.watchtower)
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
      ["The next watchtower", factor(tower?.copy_growth ?? null)],
    ]
  }
  const before = of(old.value)
  return of(props.now).map(([name, value], index) => ({ name, value, before: before[index]?.[1] }))
})

const claimLines = computed(() => [
  ...(old.value ? [{ name: "Before", colour: "var(--before)", values: work(old.value.claims) }] : []),
  { name: "Now", colour: "var(--now)", values: work(props.now.claims) },
])

// The shrine.
const SECTIONS: Record<string, string> = {
  wood: "Wood", stone: "Stone", metal: "Metal", food: "Food", storage: "Storage", land: "Land",
  faith: "Faith", voyage: "Sea chart", sea: "Beyond the sea",
}
const names = computed(() => ({
  buildings: Object.fromEntries(Object.entries(props.now.buildings).map(([id, { name }]) => [id, name])),
  terrain: props.now.terrain,
}))
const words = (upgrade: Upgrade) => effectLines(upgrade.effect, names.value, RESOURCES).join(", ")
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
    const changed = !!before && (prices(before) !== cost || !same(before.effect, upgrade.effect) || oldGrown !== grown)
    return {
      id, name: upgrade.name, section: upgrade.section, text, cost, grown, oldGrown,
      relics: upgrade.costs[0] ?? 0,
      isNew: old.value !== undefined && !before,
      changed,
      oldCost: before && prices(before) !== cost ? prices(before) : "",
      oldText: before && !same(before.effect, upgrade.effect) ? words(before) || "something else" : "",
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
const roomAt = (wiki: Wiki, index: number) =>
  short(Number(wiki.buildings[storeId.value ?? ""]?.levels[index]?.room?.timber ?? 0))
const at = (distance: number, all: number) =>
  distance === 0 ? "Next to the castle" : `${distance + 1}${distance === all - 1 ? " or more" : ""} tiles away`
</script>

<template>
  <main class="wiki">
    <h1>Hex idle wiki</h1>
    <p>
      Every price and number of the game as it is built here, without upgrades from the shrine. They come straight from the
      game's own files, so this page is never out of date. <a href="./">Back to the game</a>
    </p>
    <p>
      <b>Working time</b> makes prices comparable: how long one lumberjack, one quarry, one mine and so on, all at level 1,
      need to make everything that something costs, one after the other.
      <template v-if="example">
        A {{ example.name.toLowerCase() }} costs {{ inWords(example.levels[0]?.cost) }}, which takes
        {{ time(Number(example.levels[0]?.work)) }}.
      </template>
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
        Charts show
        <select v-model="measure">
          <option v-for="(name, id) in MEASURES" :key="id" :value="id">{{ name }}</option>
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
      <label><input v-model="log" type="checkbox" /> Log scale</label>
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
        <LineChart :lines="growing" log named :height="330" label="How many times as much as the first one" across="number" unit="×" />
        <p>A straight line grows by the same factor each time, and a steeper one by more. A level has a jump at 2.</p>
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
      <DotChart label="Working time for the first one of each, at level 1" :rows="firstPrices" />
    </section>
    <section class="card">
      <DotChart label="Working time for each percent that a booster adds, at level 1" :rows="percentPrices" />
      <p>For one neighbour. The more kinds of neighbours it helps, the more it may cost.</p>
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
          :measure="measure"
          :log="log"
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
        <table>
          <thead>
            <tr><th>Level</th><th class="words">Price</th><th>Work</th><th>All income</th><th>Land up to</th><th>Relics</th><th>Room as a warehouse</th></tr>
          </thead>
          <tbody>
            <tr v-for="(level, index) in now.castle" :key="index">
              <th>{{ index + 1 }}</th>
              <td class="words">
                {{ index === 0 ? "–" : inWords(level.cost) }}
                <small v-if="old?.castle[index] && !same(old.castle[index].cost, level.cost)">was {{ inWords(old.castle[index].cost) }}</small>
              </td>
              <td>
                {{ index === 0 ? "–" : time(Number(level.work)) }}
                <WasText v-if="index > 0" :now="time(Number(level.work))" :old="old?.castle[index] && time(Number(old.castle[index].work))" />
              </td>
              <td>+{{ level.income }}% <WasText :now="`+${level.income}%`" :old="old?.castle[index] && `+${old.castle[index].income}%`" /></td>
              <td>{{ level.claim_distance }} <WasText :now="level.claim_distance" :old="old?.castle[index]?.claim_distance" /></td>
              <td>{{ level.relics }} <WasText :now="level.relics" :old="old?.castle[index]?.relics" /></td>
              <td>{{ roomAt(now, index) }} <WasText :now="roomAt(now, index)" :old="old && roomAt(old, index)" /></td>
            </tr>
          </tbody>
        </table>
        <h3>Ruins</h3>
        <table>
          <thead><tr><th>Where</th><th class="words">Price</th><th>Work</th><th>Relics</th></tr></thead>
          <tbody>
            <tr v-for="(ruins, index) in now.ruins" :key="index">
              <th>{{ at(index, now.ruins.length) }}</th>
              <td class="words">
                {{ inWords(ruins.cost) }}
                <small v-if="old?.ruins[index] && !same(old.ruins[index].cost, ruins.cost)">was {{ inWords(old.ruins[index].cost) }}</small>
              </td>
              <td>
                {{ time(Number(ruins.work)) }}
                <WasText :now="time(Number(ruins.work))" :old="old?.ruins[index] && time(Number(old.ruins[index].work))" />
              </td>
              <td>{{ ruins.relics }} <WasText :now="ruins.relics" :old="old?.ruins[index]?.relics" /></td>
            </tr>
          </tbody>
        </table>
      </section>
      <section class="card">
        <LineChart :lines="claimLines" :log="log" is-time :height="260" label="Working time for each claim" across="claim" />
        <p>
          The first claim costs {{ inWords(now.claims[0]?.cost) }}, and each one {{ factor(now.growth.claim) }} the one before.
        </p>
        <details>
          <summary>All claims</summary>
          <table>
            <thead><tr><th>Claim</th><th class="words">Price</th><th>Work</th></tr></thead>
            <tbody>
              <tr v-for="(claim, index) in now.claims" :key="index">
                <th>{{ index + 1 }}</th>
                <td class="words">
                  {{ inWords(claim.cost) }}
                  <small v-if="old?.claims[index] && !same(old.claims[index].cost, claim.cost)">was {{ inWords(old.claims[index].cost) }}</small>
                </td>
                <td>{{ time(Number(claim.work)) }}</td>
              </tr>
            </tbody>
          </table>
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
