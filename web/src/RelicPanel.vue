<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watch } from "vue"
import BonusSummary from "./BonusSummary.vue"
import InfoBox from "./InfoBox.vue"
import { icon } from "./pictures"
import { amount, dispatch, duration, isWanted, resources, shortly, view, visiting } from "./game"
import { asking, earned, tooEarly } from "./sailing"

const relics = computed(() => view.value.relics)
const count = (number: number, one: string, more: string) => `${number} ${number === 1 ? one : more}`

// The harbour may ask while this is out of sight.
const question = useTemplateRef("question")
watch(asking, async (now) => {
  await nextTick()
  if (now) question.value?.scrollIntoView({ block: "nearest" })
})
</script>

<template>
  <section class="relics" aria-label="Relics">
    <InfoBox>
      <div class="total">
        <img class="small-icon" :src="icon('relics')" alt="" />
        <strong>{{ relics.owned }}</strong> {{ relics.owned === 1 ? "relic" : "relics" }}
        <span>+{{ earned }} this run</span>
      </div>
      <template #box>
        <!-- Every line is always there, so that nothing moves. -->
        <dl>
          <template v-if="resources.includes('gold')">
            <dt>Gold there</dt>
            <dd>{{ amount(relics.gold) }}, and more when you set sail</dd>
          </template>
          <dt>Castle level {{ view.core.level }}</dt>
          <dd>+{{ relics.from_core }}</dd>
          <dt>{{ count(relics.churches, "church", "churches") }}</dt>
          <dd>+{{ relics.from_churches }}</dd>
          <dt>{{ count(relics.ruins, "ruin", "ruins") }}</dt>
          <dd>+{{ relics.from_ruins }}</dd>
          <template v-if="view.scouts">
            <dt>Scouts</dt>
            <dd>+{{ relics.from_scouts }}, {{ view.scouts.in_bags }} on the way</dd>
          </template>
          <dt>Faith</dt>
          <dd>+{{ relics.from_faith }} for {{ amount(relics.faith) }}</dd>
          <dt>This run</dt>
          <dd><strong>+{{ earned }}</strong></dd>
          <dt>Per second</dt>
          <dd>{{ amount(relics.faith_per_second) }} faith</dd>
          <dt>Next one</dt>
          <dd>
            {{ amount(relics.towards_next) }} /
            {{ relics.next_needs === null ? "–" : amount(relics.next_needs, true) }}
          </dd>
          <dt>Ready in</dt>
          <dd>
            {{ relics.next_in_ticks === null ? "needs a church" : duration(relics.next_in_ticks) }}
          </dd>
        </dl>
      </template>
    </InfoBox>
    <p v-if="asking" ref="question" class="ask">
      End this run for {{ earned }} {{ earned === 1 ? "relic" : "relics" }}? You lose your land,
      buildings and resources.
      <template v-if="Number(view.stock.gold) > 0">
        The {{ amount(view.stock.gold) }} gold in your store comes home with you.
      </template>
      <strong v-if="view.scouts?.in_bags">
        Your scouts still carry {{ count(view.scouts.in_bags, "relic", "relics") }}, which you would lose.
        <template v-if="view.scouts.home_in_ticks !== null">
          Home in {{ shortly(view.scouts.home_in_ticks) }}.
        </template>
      </strong>
      <span class="row">
        <button @click="dispatch({ type: 'set_sail' })">Yes, set sail</button>
        <button @click="asking = false">Not yet</button>
      </span>
    </p>
    <div v-else class="row">
      <span v-if="tooEarly">{{ tooEarly }}</span>
      <button v-else :class="{ wanted: isWanted('set_sail') }" @click="asking = true">Set sail for +{{ earned }}</button>
      <button :aria-pressed="visiting" @click="visiting = !visiting">Shrine</button>
    </div>
    <details>
      <summary>Your bonuses</summary>
      <BonusSummary />
    </details>
  </section>
</template>
