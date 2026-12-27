<script setup lang="ts">
import { computed } from "vue"
import { useCamera } from "./camera"
import { marked, moving, select, selectedScout } from "./game"
import { ARROW, BUILDING_SIZE, DIG, LOOSE, SHOVEL, TIME, WALK, WALKER, nextReach, outline, reach, shape, showReach, squash, tiles } from "./mapTiles"
import { BAG, BANK_ON_TILE, FRAME_ON_TILE, SCOUT_ON_MAP, SCOUT_SHEET, icon, scoutFrame } from "./pictures"
import { usePlus } from "./plus"
import PlusPrice from "./PlusPrice.vue"
import { RIPPLE, type Walker, moveScout, scoutAt, walkers } from "./scouts"

const { area, camera, size, zoom, dragging, centre, onWheel, onDown, onMove, onUp } = useCamera(
  () => ({ x: 0, y: 0, zoom: 1.25 }),
  [0.3, 4],
)

const { hoverPlus, leavePlus, clickPlus, pointAt, price, priceStyle } = usePlus(camera, size, () => area.value)

function onHover(event: PointerEvent) {
  onMove(event)
  hoverPlus(event)
}

const box = computed(() => {
  const [width, height] = [size.width / camera.zoom, size.height / camera.zoom]
  return `${camera.x - width / 2} ${camera.y - height / 2} ${width} ${height}`
})

/** The part of the sheet with a scout who doesn't move, counted in pictures. */
function still({ move, heading }: Walker) {
  const index = scoutFrame(move === "ride" ? move : "idle", heading)
  return `${index % SCOUT_SHEET.columns} ${Math.floor(index / SCOUT_SHEET.columns)} 1 1`
}

function onClick(event: MouseEvent, tile: string) {
  if (dragging.value) return
  if (moving.value) return moveScout(tile)
  if (clickPlus(event)) return
  const scout = scoutAt(pointAt(event))
  if (scout !== null) selectedScout.value = scout
  else select(tile)
}
</script>

<template>
  <div class="map">
    <svg
      ref="area"
      :viewBox="box"
      :class="{ dragging }"
      aria-label="Map"
      @wheel.prevent="onWheel"
      @pointerdown="onDown($event), hoverPlus($event)"
      @pointermove="onHover"
      @pointerleave="leavePlus"
      @pointerup="onUp"
      @pointercancel="onUp"
    >
      <g
        v-for="tile in tiles"
        :key="tile.id"
        :transform="`translate(${tile.x} ${tile.y})`"
        :class="['tile', tile.state, { selected: tile.id === marked, opening: tile.opening }]"
        :data-tile="tile.id"
        @click="onClick($event, tile.id)"
      >
        <title>{{ tile.title }}</title>
        <image v-if="tile.images" :href="tile.images.base" v-bind="FRAME_ON_TILE" />
        <polygon v-else :points="shape" :class="['ground', tile.terrain]" />
        <image v-if="tile.images?.bank" :href="tile.images.bank" v-bind="BANK_ON_TILE" />
        <!-- On the ground, so behind whatever stands on it. -->
        <path
          v-if="tile.border"
          :d="tile.border"
          :transform="`scale(1 ${squash})`"
          class="border"
        />
        <polygon
          v-if="tile.id === marked"
          :points="outline"
          :transform="`scale(1 ${squash})`"
          class="outline"
        />
        <template v-if="tile.images">
          <image
            v-for="(image, layer) in tile.images.things"
            :key="image"
            :href="image"
            v-bind="FRAME_ON_TILE"
            :transform="layer === 1 ? `scale(${BUILDING_SIZE})` : undefined"
          />
        </template>
        <!-- The pictures are see-through for clicks, so that tall things don't
             get in the way of the tile behind. -->
        <polygon
          v-if="tile.images"
          :points="shape"
          :transform="`scale(1 ${squash})`"
          class="ground pictured"
        />
      </g>
      <clipPath id="above-water"><rect x="-30" y="-60" width="60" height="60" /></clipPath>
      <!-- On top of all pictures. -->
      <path
        v-if="nextReach !== null"
        :d="nextReach"
        :transform="`scale(1 ${squash})`"
        class="reach next"
      />
      <path v-if="showReach" :d="reach" :transform="`scale(1 ${squash})`" class="reach" />
      <g
        v-for="tile in tiles"
        :key="tile.id"
        :transform="`translate(${tile.x} ${tile.y})`"
        class="overlay"
      >
        <polygon
          v-if="tile.wanted"
          :points="outline"
          :transform="`scale(1 ${squash})`"
          class="wanted"
        />
        <g v-if="tile.buyable" class="buy">
          <circle r="7" />
          <path d="M-3.5 0H3.5M0 -3.5V3.5" />
        </g>
        <g v-if="tile.upgradable" class="upgradable" :transform="`translate(${ARROW.x} ${ARROW.y})`">
          <circle r="6" />
          <path :d="ARROW.path" />
        </g>
        <g v-if="tile.loose?.left" class="loose" :transform="`translate(${LOOSE.x} ${LOOSE.y})`">
          <rect x="-12" y="-6.5" width="24" height="13" rx="6.5" />
          <image :href="icon('relics')" x="-10" y="-6" width="12" height="12" />
          <text x="6" y="3.6">{{ tile.loose.left }}</text>
        </g>
        <g v-if="tile.time && !tile.time.dig" class="time" :style="{ fill: tile.time.swims ? TIME.water : TIME.land }">
          <rect :x="TIME.x" :y="TIME.y" :width="TIME.width" :height="TIME.height" :rx="TIME.height / 2" />
          <text :y="TIME.y + 10.5">{{ tile.time.text }}</text>
        </g>
        <g v-if="tile.time?.dig" class="time dig">
          <polygon :points="outline" :transform="`scale(1 ${squash})`" :stroke="DIG.color" />
          <rect :x="WALK.x" :y="WALK.y" :width="WALK.width" :height="WALK.height" :rx="WALK.height / 2" />
          <rect :x="DIG.x" :y="DIG.y" :width="DIG.width" :height="DIG.height" :rx="DIG.height / 2" />
          <image :href="icon('scout')" v-bind="WALKER" />
          <image :href="icon('shovel')" v-bind="SHOVEL" />
          <text :x="WALK.end" :y="WALK.y + 10.5" :style="{ fill: tile.time.swims ? TIME.water : TIME.land }">{{ tile.time.text }}</text>
          <text :x="DIG.end" :y="DIG.y + 10.5" :style="{ fill: DIG.color }">{{ tile.time.dig }}</text>
        </g>
        <text
          v-for="(line, index) in tile.lines"
          :key="index"
          :y="tile.images ? 14 + 12 * index : -5 + 13 * index"
        >
          {{ line }}
        </text>
      </g>
      <g v-for="(scout, index) in walkers" :key="`scout ${index}`" class="overlay scout">
        <path v-if="scout.way.length" :d="`M${scout.way.map((point) => point.join(' ')).join('L')}`" />
        <ellipse v-if="scout.chosen" :cx="scout.x" :cy="scout.y" rx="12" ry="7" />
        <g :transform="`translate(${scout.x} ${scout.y})`">
          <ellipse v-if="scout.sunk" class="ripple" v-bind="RIPPLE" />
          <!-- What is under water isn't shown. -->
          <g :clip-path="scout.sunk ? 'url(#above-water)' : undefined">
            <svg v-bind="SCOUT_ON_MAP" :y="SCOUT_ON_MAP.y + scout.sunk" :viewBox="still(scout)">
              <image :href="SCOUT_SHEET.url" :width="SCOUT_SHEET.columns" :height="SCOUT_SHEET.rows" />
            </svg>
          </g>
        </g>
        <image
          v-if="scout.carries"
          :href="icon('relics')"
          v-bind="BAG"
          :transform="`translate(${scout.x} ${scout.y + scout.sunk})`"
        />
      </g>
    </svg>
    <PlusPrice :price="price" :style="priceStyle" />
    <div class="camera">
      <button aria-label="Zoom in" @click="zoom(1.25)">+</button>
      <button aria-label="Zoom out" @click="zoom(0.8)">−</button>
      <button @click="centre">Centre</button>
    </div>
  </div>
</template>
