<script setup lang="ts">
import { computed } from "vue"
import { choices, claims, selected, view } from "./game"

const SIZE = 40
const WIDTH = Math.sqrt(3) * SIZE

const corners = Array.from({ length: 6 }, (_, corner) => {
  const angle = (Math.PI / 180) * (60 * corner - 30)
  const radius = SIZE - 2
  return `${(radius * Math.cos(angle)).toFixed(1)},${(radius * Math.sin(angle)).toFixed(1)}`
}).join(" ")

const tiles = computed(() =>
  Object.entries(view.value.tiles).map(([id, tile]) => {
    const [q = 0, r = 0] = id.split(",").map(Number)
    const claim = claims.value.get(id)
    const building = tile.building && choices.buildings[tile.building.building]
    return {
      id,
      ...tile,
      x: WIDTH * (q + r / 2),
      y: 1.5 * SIZE * r,
      state: tile.owned ? "owned" : claim ? "claimable" : claim === false ? "reachable" : "far",
      label: id === "0,0" ? "Core" : building,
      title: `${id}: ${choices.terrain[tile.terrain]}`,
    }
  }),
)

const box = computed(() => {
  const x = Math.max(...tiles.value.map((tile) => Math.abs(tile.x))) + SIZE
  const y = Math.max(...tiles.value.map((tile) => Math.abs(tile.y))) + SIZE
  return `${-x} ${-y} ${2 * x} ${2 * y}`
})
</script>

<template>
  <svg class="map" :viewBox="box" aria-label="Map">
    <g
      v-for="tile in tiles"
      :key="tile.id"
      :transform="`translate(${tile.x} ${tile.y})`"
      :class="['tile', tile.state, { selected: tile.id === selected }]"
      :data-tile="tile.id"
      @click="selected = tile.id"
    >
      <title>{{ tile.title }}</title>
      <polygon :points="corners" :class="tile.terrain" />
      <text v-if="tile.label" y="-5">{{ tile.label }}</text>
      <text v-if="tile.building" y="8">level {{ tile.building.level }}</text>
      <text v-if="tile.building?.boost" y="21">+{{ tile.building.boost }}%</text>
    </g>
  </svg>
</template>
