<script setup lang="ts">
import { computed } from "vue"
import { amount, away, duration, resources } from "./game"
import ItemName from "./ItemName.vue"

const news = computed(() => {
  if (!away.value) return null
  const { before, after } = away.value
  const gained = resources.value.map((name) => ({
    name,
    more: Number(after.stock[name]) - Number(before.stock[name]),
    full: Number(after.stock[name]) > Number(after.cap[name]),
  }))
  return {
    time: duration(after.tick - before.tick),
    gained: gained.filter(({ more }) => more > 0),
    full: gained.filter(({ full }) => full).map(({ name }) => name),
    relics: after.relics.from_faith - before.relics.from_faith,
  }
})
</script>

<template>
  <section v-if="news" class="away" aria-label="While you were away">
    <h2>Welcome back</h2>
    <p>Your island kept working for {{ news.time }}.</p>
    <ul>
      <li v-for="{ name, more } in news.gained" :key="name">
        <ItemName :name="name" /> +{{ amount(String(more)) }}
      </li>
      <li v-if="news.relics > 0"><ItemName name="relics" /> +{{ news.relics }} from faith</li>
    </ul>
    <p v-if="news.full.length">Above the cap, so less came in: {{ news.full.join(", ") }}.</p>
    <button @click="away = null">Continue</button>
  </section>
</template>
