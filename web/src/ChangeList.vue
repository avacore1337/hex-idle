<script setup lang="ts">
import { computed } from "vue"
import { whatItDoes } from "./buildings"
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

/** What it does in words, also if there is nothing to change here yet. */
const words = computed(() => {
  const { action } = props
  if (action.type === "upgrade" && action.tile === "0,0") {
    return view.value.core.opens.map((id) => `Allows the ${(choices.buildings[id] ?? id).toLowerCase()}`)
  }
  void shrine.value
  return action.type === "build" ? whatItDoes(action.building, preview(action)?.gives) : []
})
</script>

<template>
  <div class="changes">
    <div v-for="line in changes" :key="line.label" :data-change="line.label">
      <span>{{ line.label }}</span>
      <span :class="line.better ? 'better' : 'worse'">{{ line.from }} → {{ line.to }}</span>
    </div>
    <div v-for="line in words" :key="line">{{ line }}</div>
  </div>
</template>
