<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue"
import { closedStep, dispatch, tutorial } from "./game"

const step = computed(() => (tutorial.value.on ? tutorial.value.step : null))
const steps = computed(() => {
  const { progress } = step.value ?? {}
  return progress && progress[1] > 1 ? `${progress[0]} of ${progress[1]}` : ""
})

const closed = computed(() => step.value?.id === closedStep.value)
const last = computed(() => {
  const { number } = step.value ?? {}
  return !!number && number[0] === number[1]
})
const dismiss = (step: string) => dispatch({ type: "dismiss_hint", step })

// The card can change just as you press a button, and then another one is there.
// So the buttons of a new step wait for a moment.
const changing = ref(false)
let timer = 0
watch(
  () => step.value?.id,
  () => {
    changing.value = true
    clearTimeout(timer)
    timer = window.setTimeout(() => (changing.value = false), 500)
  },
)
onUnmounted(() => clearTimeout(timer))
</script>

<template>
  <section v-if="step" class="tutorial" :class="{ closed }" aria-label="Tutorial">
    <h2>
      {{ step.title }}
      <span v-if="!closed">{{ step.number ? `Step ${step.number[0]} of ${step.number[1]}` : "Hint" }}</span>
    </h2>
    <p v-if="!closed">{{ step.text }}</p>
    <div class="row" :class="{ changing }">
      <strong v-if="steps && !closed">{{ steps }}</strong>
      <!-- "Show tutorial" brings it back. -->
      <button
        v-if="!closed && !last"
        class="small"
        aria-label="Skip tutorial"
        @click="dispatch({ type: 'set_tutorial', on: false })"
      >
        Skip <span class="spacious">tutorial</span><span class="compact">all</span>
      </button>
      <button v-if="!step.number" @click="dismiss(step.id)">Got it</button>
      <button v-else-if="last && !closed" @click="dismiss(step.id)">Finish</button>
      <button v-else-if="!closed" @click="closedStep = step.id">Close</button>
      <button v-else class="expand" aria-label="Open" title="Open" @click="closedStep = ''">
        <svg viewBox="0 0 14 14" aria-hidden="true"><path d="M8.5 1H13v4.5M13 1L8 6M5.5 13H1V8.5M1 13l5-5" /></svg>
      </button>
    </div>
  </section>
</template>
