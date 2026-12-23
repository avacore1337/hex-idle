<script setup lang="ts">
import { computed } from "vue"
import { amount, choices, preview, resources, shrine, view } from "./game"
import type { Action } from "./types"

// What an action on a tile would change, as "before → after".
const props = defineProps<{ action: Action }>()

const changes = computed(() => {
  // Every action replaces this, and only actions change a preview.
  void shrine.value
  const result = preview(props.action)
  if (!result) return []
  const { before, after } = result
  const lines = [
    ...resources.value.map((name) => ({
      label: `${name}/s`,
      from: before.income_per_second[name],
      to: after.income_per_second[name],
    })),
    ...resources.value.map((name) => ({
      label: `${name} cap`,
      from: before.cap[name],
      to: after.cap[name],
    })),
    { label: "faith/s", from: before.faith_per_second, to: after.faith_per_second },
  ].map((line) => ({ ...line, better: Number(line.to) > Number(line.from) }))
  const changed = lines
    .filter(({ from, to }) => from !== to)
    .map((line) => ({ ...line, from: amount(line.from), to: amount(line.to) }))
  const counts = [
    { label: "relics", from: before.relics, to: after.relics },
    { label: "claim distance", from: before.claim_distance, to: after.claim_distance },
  ]
  for (const { label, from, to } of counts) {
    if (from !== to) changed.push({ label, from: `${from}`, to: `${to}`, better: to > from })
  }
  return changed
})

/** What a building does for its neighbours, even if it has none yet. */
const boost = computed(() => {
  const { action } = props
  const found = action.type === "build" && choices.boosts[action.building]
  if (!found) return ""
  // Gold isn't mentioned before you can go there.
  const secret = resources.value.includes("gold")
    ? []
    : Object.values(shrine.value.fits).flat().filter((fit) => fit.makes_gold)
  const known = found.buildings.filter((id) => !secret.some((fit) => fit.building === id))
  const names = known.map((id) => (choices.buildings[id] ?? id).toLowerCase())
  const target = names.length > 1 ? `${names.slice(0, -1).join(", ")} and ${names.at(-1)}` : names[0]
  const more = shrine.value.bonuses.boost[action.building] ?? 0
  return `+${found.percent + more}% per level for each neighbouring ${target}`
})

/** What a market does, which only shows once something is above its cap. */
const trade = computed(() => {
  const { action } = props
  const found = action.type === "build" && choices.trades[action.building]
  if (!found) return ""
  const returns = found.returns + shrine.value.bonuses.trade
  return `Each level sells ${found.percent}% of the income of what is above its cap, and gets ${returns}% as much of what is below its cap`
})
/** What the special buildings do, in words. */
const special = computed(() => {
  const { action } = props
  if (action.type === "upgrade" && action.tile === "0,0") {
    return view.value.core.opens.map((id) => `Allows the ${(choices.buildings[id] ?? id).toLowerCase()}`)
  }
  if (action.type !== "build") return []
  const id = action.building
  const [hall, tower, eats] = [choices.town_halls[id], choices.watchtowers[id], choices.eats[id]]
  return [
    choices.bridges.includes(id) && "Lets you claim the land next to it, also on the other side",
    hall && `+${hall}% to all income per level, for each different type of building next to it`,
    tower && `Land up to ${tower.near} tiles from it can be claimed ${tower.farther} tile farther from the castle`,
    eats && `Eats ${Number(eats)} food/s per level, and does nothing without it`,
  ].filter((line) => line)
})
</script>

<template>
  <div class="changes">
    <div v-for="line in changes" :key="line.label" :data-change="line.label">
      <span>{{ line.label }}</span>
      <span :class="line.better ? 'better' : 'worse'">{{ line.from }} → {{ line.to }}</span>
    </div>
    <div v-if="boost">{{ boost }}</div>
    <div v-if="trade">{{ trade }}</div>
    <div v-for="line in special" :key="`${line}`">{{ line }}</div>
  </div>
</template>
