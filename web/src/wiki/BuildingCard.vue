<script setup lang="ts">
import { computed } from "vue"
import { icon, pictures } from "../pictures"
import { RESOURCES, type Resource } from "../types"
import { doesLines } from "../words"
import LineChart, { type Line } from "./LineChart.vue"
import WasText from "./WasText.vue"
import { factor, inWords, same, short, time, type Building, type Level, type Some, type Wiki } from "./numbers"

const props = defineProps<{
  id: string
  wiki: Wiki
  old?: Wiki
  /** Which of `MEASURES` the chart shows. */
  measure: string
  log: boolean
  levels: number
}>()

const NOW = "var(--now)"
const BEFORE = "var(--before)"

const now = computed(() => props.wiki.buildings[props.id] as Building)
const before = computed(() => props.old?.buildings[props.id])
const names = computed(() => ({
  buildings: Object.fromEntries(Object.entries(props.wiki.buildings).map(([id, { name }]) => [id, name])),
  terrain: props.wiki.terrain,
}))

function describe(building: Building, wiki: Wiki) {
  const { boosts, trades, bridge, town_hall, watchtower } = building
  const does = doesLines(
    {
      boost: boosts && { buildings: boosts.building, percent: boosts.percent },
      trade: trades,
      bridge,
      hall: town_hall?.percent,
      tower: watchtower,
    },
    names.value,
  )
  const ground = building.terrain.map((id) => wiki.terrain[id] ?? id).join(", ").toLowerCase()
  const needs = []
  if (building.needs) needs.push(`“${wiki.upgrades[building.needs]?.name}” from the shrine`)
  if (building.core_level) needs.push(`castle level ${building.core_level}`)
  return { does: does.join(". "), place: `On ${ground}${needs.length > 0 ? `. Needs ${needs.join(" and ")}` : ""}` }
}
const text = computed(() => describe(now.value, props.wiki))
const oldText = computed(() => before.value && props.old && describe(before.value, props.old))
// A bridge has a picture for each direction.
const picture = computed(() => pictures(now.value.terrain[0] ?? "", now.value.bridge ? `${props.id}-0` : props.id))

/** The one resource that it makes. */
const made = computed(() => Object.keys(now.value.levels[0]?.makes ?? {})[0] as Resource | undefined)
const first = (some: Some | undefined) => Number(Object.values(some ?? {})[0] ?? 0)

/** What the chart shows of one version, with its label, or nothing. */
const MEASURES: Record<string, { label: () => string; isTime: boolean; of: (building: Building) => (number | undefined)[]; unit?: () => string }> = {
  price: {
    label: () => "Working time for each level",
    isTime: true,
    of: ({ levels }) => (levels.length > 1 ? levels.map(({ work }) => Number(work)) : []),
  },
  total: {
    label: () => "Working time for all levels up to this one",
    isTime: true,
    of: ({ levels }) => (levels.length > 1 ? levels.map(({ total }) => Number(total.work)) : []),
  },
  copies: {
    label: () => "Working time for one more of the same",
    isTime: true,
    of: ({ copies }) => (copies.length > 1 ? copies.map(({ work }) => Number(work)) : []),
  },
  gives: {
    label: () => gives.value?.label ?? "",
    isTime: false,
    of: ({ levels }) => levels.map((level) => gives.value?.of(level)),
    unit: () => gives.value?.unit ?? "",
  },
  pays_back: {
    label: () => "Time until a level has made what it cost",
    isTime: true,
    of: ({ levels }) => levels.map(({ pays_back }) => (pays_back ? Number(pays_back) : undefined)),
  },
}

const gives = computed<{ label: string; unit?: string; of: (level: Level) => number } | null>(() => {
  const level = now.value.levels[0]
  if (made.value) return { label: `${made.value} per second`, of: ({ makes }) => first(makes) }
  if (level?.faith) return { label: "faith per second", of: ({ faith }) => Number(faith) }
  if (level?.percent) return { label: "More for each neighbour it helps", unit: "%", of: ({ percent }) => percent ?? 0 }
  if (level?.room) return { label: "Room for each resource", of: ({ room }) => first(room) }
  return null
})

/** The price of each level in one resource. Such measures are its name. */
const inOne = (name: Resource): (typeof MEASURES)[string] => ({
  label: () => `${name[0]?.toUpperCase()}${name.slice(1)} for each level`,
  isTime: false,
  of: ({ levels }) => (levels.some(({ cost }) => cost[name]) ? levels.map(({ cost }) => Number(cost[name] ?? 0)) : []),
})

const chart = computed(() => {
  const resource = RESOURCES.find((name) => name === props.measure)
  const measure = resource ? inOne(resource) : MEASURES[props.measure]
  if (!measure) return null
  const line = (name: string, colour: string, building: Building | undefined): Line[] => {
    const all = building ? measure.of(building) : []
    const values = all.filter((value) => value !== undefined).slice(0, props.levels)
    return values.length > 1 ? [{ name, colour, values }] : []
  }
  // Before comes first, so that now is drawn on top.
  const found = [...line("Before", BEFORE, before.value), ...line("Now", NOW, now.value)]
  if (!found.some(({ name }) => name === "Now")) return null
  return { lines: found, label: measure.label(), isTime: measure.isTime, unit: measure.unit?.() ?? "" }
})

const growth = computed(() => {
  const of = (building: Building) => [
    ...(building.copy_growth ? [`one more of the same ${factor(building.copy_growth)}`] : []),
    ...(building.level_growth ? [`each level ${factor(building.level_growth)}`] : []),
    ...(building.first_level ? [`level 2 another ${factor(building.first_level)}`] : []),
  ]
  const text = of(now.value).join(", ")
  const old = before.value && of(before.value).join(", ")
  return { text, old: old && old !== text ? old : "" }
})

const rows = computed(() =>
  now.value.levels.slice(0, props.levels).map((level, index) => ({ level, old: before.value?.levels[index] })),
)
const has = (what: "makes" | "faith" | "room" | "percent" | "pays_back") => now.value.levels.some((level) => level[what])
/** Only the resources that it ever costs. */
const paid = computed(() => RESOURCES.filter((name) => now.value.levels.some(({ cost }) => cost[name])))
const change = (a: string, b: string | undefined) => (b === undefined || a === b ? "" : `was ${b}`)
const cell = (some: Some | undefined, name: Resource) => (some?.[name] ? short(Number(some[name])) : "–")
const roomOf = (level: Level | undefined) => (level?.room ? short(first(level.room)) : undefined)
const makesOf = (level: Level | undefined) => (level?.makes ? short(first(level.makes)) : undefined)
const timeOf = (seconds: string | undefined) => (seconds ? time(Number(seconds)) : undefined)
</script>

<template>
  <article class="card" :data-building="id">
    <header>
      <span class="picture">
        <template v-if="picture">
          <img :src="picture.base" alt="" /><img v-for="thing in picture.things" :key="thing" :src="thing" alt="" />
        </template>
      </span>
      <div>
        <h3>{{ now.name }} <small v-if="old && !before" class="mark">new</small></h3>
        <p>{{ text.place }} <WasText :now="text.place" :old="oldText?.place" /></p>
      </div>
    </header>
    <p v-if="text.does">{{ text.does }} <WasText :now="text.does" :old="oldText?.does" /></p>
    <dl>
      <dt>First one</dt>
      <dd>
        <span class="cost">
          <span v-for="name in RESOURCES.filter((name) => now.levels[0]?.cost[name])" :key="name">
            <img :src="icon(name)" alt="" />{{ short(Number(now.levels[0]?.cost[name])) }} {{ name }}
          </span>
        </span>
        <small v-if="before && !same(before.levels[0]?.cost, now.levels[0]?.cost)">was {{ inWords(before.levels[0]?.cost) }}</small>
      </dd>
      <template v-if="growth.text">
        <dt>Grows</dt>
        <dd>{{ growth.text }} <small v-if="growth.old">was {{ growth.old }}</small></dd>
      </template>
    </dl>
    <LineChart
      v-if="chart"
      :lines="chart.lines"
      :label="chart.label"
      :is-time="chart.isTime"
      :unit="chart.unit"
      :log="log"
      :across="measure === 'copies' ? 'number' : 'level'"
    />
    <p v-else class="none">Nothing to draw here for this choice.</p>
    <details v-if="now.levels.length > 1">
      <summary>All levels</summary>
      <div class="scroll">
        <table>
          <thead>
            <tr>
              <th>Level</th>
              <th v-for="name in paid" :key="name">{{ name }}</th>
              <th>Work</th>
              <th>All so far</th>
              <th v-if="has('makes')">{{ made }}/s</th>
              <th v-if="has('faith')">Faith/s</th>
              <th v-if="has('percent')">Adds</th>
              <th v-if="has('room')">Room</th>
              <th v-if="has('pays_back')">Pays back</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="({ level, old: was }, index) in rows" :key="index">
              <th>{{ index + 1 }}</th>
              <td v-for="name in paid" :key="name">
                {{ cell(level.cost, name) }}<small>{{ change(cell(level.cost, name), was && cell(was.cost, name)) }}</small>
              </td>
              <td>{{ timeOf(level.work) }}<small>{{ change(timeOf(level.work) ?? "", timeOf(was?.work)) }}</small></td>
              <td>{{ timeOf(level.total.work) }}<small>{{ change(timeOf(level.total.work) ?? "", timeOf(was?.total.work)) }}</small></td>
              <td v-if="has('makes')">{{ makesOf(level) }}<small>{{ change(makesOf(level) ?? "", makesOf(was)) }}</small></td>
              <td v-if="has('faith')">{{ short(Number(level.faith)) }}<small>{{ change(short(Number(level.faith)), was?.faith && short(Number(was.faith))) }}</small></td>
              <td v-if="has('percent')">+{{ level.percent }}%<small>{{ change(`+${level.percent}%`, was?.percent ? `+${was.percent}%` : undefined) }}</small></td>
              <td v-if="has('room')">{{ roomOf(level) }}<small>{{ change(roomOf(level) ?? "", roomOf(was)) }}</small></td>
              <td v-if="has('pays_back')">{{ timeOf(level.pays_back) }}<small>{{ change(timeOf(level.pays_back) ?? "", timeOf(was?.pays_back)) }}</small></td>
            </tr>
          </tbody>
        </table>
      </div>
    </details>
  </article>
</template>
