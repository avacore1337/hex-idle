<script setup lang="ts">
import { computed } from "vue"
import { amount, away, duration, readNews, resources } from "./game"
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
    relics: after.relics.from_faith - before.from_faith,
    fetched: after.relics.from_scouts - (before.from_scouts ?? after.relics.from_scouts),
    // Nothing else opens up the map while you are away.
    found: Object.keys(after.tiles).length - (before.tiles ?? Infinity),
    idle: after.scouts?.crew.some(({ doing }) => doing === "idle") ?? false,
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
      <li v-if="news.fetched > 0"><ItemName name="relics" /> +{{ news.fetched }} from your scouts</li>
    </ul>
    <p v-if="news.found > 0">Your scouts have explored {{ news.found }} more tiles.</p>
    <p v-if="news.idle">A scout has nothing to do.</p>
    <p v-if="news.full.length">Above the cap, so less came in: {{ news.full.join(", ") }}.</p>
    <button @click="readNews">Continue</button>
  </section>
</template>
