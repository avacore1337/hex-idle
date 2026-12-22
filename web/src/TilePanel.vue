<script setup lang="ts">
import { computed } from "vue"
import { check, choices, costText, describe, dispatch, freePurchases, selected } from "./game"
import { view, waitFor } from "./game"
import type { Action } from "./types"

const tile = computed(() => view.value.tiles[selected.value])

const options = computed(() => {
  const id = selected.value
  const actions: { label: string; action: Action }[] = []
  if (!tile.value || id === "0,0") return []
  if (!tile.value.owned) {
    actions.push({ label: "Claim", action: { type: "claim", tile: id } })
  } else if (tile.value.building) {
    actions.push({ label: "Upgrade", action: { type: "upgrade", tile: id } })
    actions.push({ label: "Destroy", action: { type: "destroy", tile: id } })
  } else {
    for (const [building, name] of Object.entries(choices.buildings)) {
      actions.push({ label: name, action: { type: "build", tile: id, building } })
    }
  }
  // `freePurchases` changes the results too, so it has to be read here.
  void freePurchases.value
  return actions.map(({ label, action }) => {
    const result = check(action)
    return "Ok" in result
      ? { label, action, ok: true, wait: false, note: costText(result.Ok) }
      : {
          label,
          action,
          ok: false,
          wait: result.Err.type === "cannot_afford",
          note: describe(result.Err),
        }
  })
})
</script>

<template>
  <section v-if="tile" aria-label="Selected tile">
    <h2>{{ selected === "0,0" ? "Core" : choices.terrain[tile.terrain] }}</h2>
    <p>
      {{ selected }}
      <template v-if="tile.building">
        · {{ choices.buildings[tile.building.building] }} level {{ tile.building.level }}
        <template v-if="tile.building.boost">· +{{ tile.building.boost }}% from neighbours</template>
      </template>
    </p>
    <ul>
      <li v-for="option in options" :key="option.label">
        <button :disabled="!option.ok" @click="dispatch(option.action)">{{ option.label }}</button>
        <span>{{ option.note }}</span>
        <button v-if="option.wait" class="small" @click="waitFor(option.action)">
          Skip until affordable
        </button>
      </li>
    </ul>
  </section>
</template>
