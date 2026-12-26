<script setup lang="ts">
import { computed } from "vue"
import { pictures } from "../pictures"
import type { Resource } from "../types"
import { doesLines } from "../words"
import CostTable, { type Row } from "./CostTable.vue"
import WasText from "./WasText.vue"
import { factor, short, type Building, type Level, type Wiki } from "./numbers"

const props = defineProps<{
  id: string
  wiki: Wiki
  old?: Wiki
  levels: number
}>()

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
  const made = Object.keys(building.levels[0]?.makes ?? {})[0] as Resource | undefined
  const more = (id: string) => (made && wiki.terrain_income?.[id]?.[made]) || 0
  const places = building.terrain.map((id) => {
    const name = (wiki.terrain[id] ?? id).toLowerCase()
    return more(id) > 0 ? `${name} (+${more(id)}% ${made})` : name
  })
  const ground = places.join(", ")
  const needs = []
  if (building.needs) needs.push(`“${wiki.upgrades[building.needs]?.name}” from the shrine`)
  if (building.core_level) needs.push(`castle level ${building.core_level}`)
  return { does: does.join(". "), place: `On ${ground}${needs.length > 0 ? `. Needs ${needs.join(" and ")}` : ""}` }
}
const text = computed(() => describe(now.value, props.wiki))
const oldText = computed(() => before.value && props.old && describe(before.value, props.old))
// A bridge has a picture for each direction.
const picture = computed(() => pictures(now.value.terrain[0] ?? "", now.value.bridge ? `${props.id}-0` : props.id))

/** Only older versions have an extra step at level 2. */
const perLevel = ({ level_growth, first_level }: Building) =>
  factor(level_growth) + (first_level && Number(first_level) !== 1 ? `, and level 2 another ${factor(first_level)}` : "")

/** What a level gives, with all levels below it. */
const gives = computed<{ name: string; of: (level: Level) => string }[]>(() => {
  const level = now.value.levels[0]
  const all = []
  const made = Object.keys(level?.makes ?? {})[0] as Resource | undefined
  const stored = Object.keys(level?.room ?? {})[0] as Resource | undefined
  if (made) all.push({ name: `Makes ${made}/s`, of: ({ makes }: Level) => short(Number(makes?.[made] ?? 0)) })
  if (level?.faith) all.push({ name: "Faith/s", of: ({ faith }: Level) => short(Number(faith ?? 0)) })
  if (level?.percent) all.push({ name: "Adds", of: ({ percent }: Level) => `+${percent ?? 0}%` })
  if (stored) all.push({ name: "Room", of: ({ room }: Level) => short(Number(room?.[stored] ?? 0)) })
  return all
})

const levelRows = computed<Row[]>(() =>
  now.value.levels.slice(0, props.levels).map((level, index) => {
    const old = before.value?.levels[index]
    const values = gives.value.map(({ of }) => ({ now: of(level), old: old && of(old) }))
    return { name: index + 1, price: level, old, values }
  }),
)
const copyRows = computed<Row[]>(() =>
  now.value.copies.slice(0, props.levels).map((price, index) => ({ name: index + 1, price, old: before.value?.copies[index] })),
)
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
    <p v-if="text.does">{{ text.does }}. <WasText :now="text.does" :old="oldText?.does" /></p>
    <p v-if="now.copy_growth">
      One more of the same costs {{ factor(now.copy_growth) }}
      <WasText :now="factor(now.copy_growth)" :old="before && factor(before.copy_growth)" />
    </p>
    <p v-if="now.level_growth">
      Each level costs {{ perLevel(now) }} <WasText :now="perLevel(now)" :old="before && perLevel(before)" />
    </p>
    <template v-if="now.level_growth">
      <CostTable what="Level" :rows="levelRows" :gives="gives.map(({ name }) => name)" />
      <details v-if="now.copy_growth">
        <summary>One more of the same, at level 1</summary>
        <CostTable what="Number" :rows="copyRows" />
      </details>
    </template>
    <CostTable v-else what="Number" :rows="copyRows" />
  </article>
</template>
