<script setup lang="ts">
import { computed } from "vue"
import { dispatch, tutorial } from "./game"

const step = computed(() => (tutorial.value.on ? tutorial.value.step : null))
const steps = computed(() => {
  const { progress } = step.value ?? {}
  return progress && progress[1] > 1 ? `${progress[0]} of ${progress[1]}` : ""
})
</script>

<template>
  <section v-if="step" class="tutorial" aria-label="Tutorial">
    <h2>
      {{ step.title }}
      <span>{{ step.number ? `Step ${step.number[0]} of ${step.number[1]}` : "Hint" }}</span>
    </h2>
    <p>{{ step.text }}</p>
    <div class="row">
      <strong v-if="step.number">{{ steps }}</strong>
      <button v-else @click="dispatch({ type: 'dismiss_hint', step: step.id })">Got it</button>
      <button
        class="small"
        aria-label="Hide tutorial"
        @click="dispatch({ type: 'set_tutorial', on: false })"
      >
        Hide<span class="spacious">&nbsp;tutorial</span>
      </button>
    </div>
  </section>
</template>
