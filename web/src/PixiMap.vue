<script setup lang="ts">
// The normal map. HexMap.vue shows the same in performance mode.
import { onMounted, onUnmounted, ref, shallowRef, useTemplateRef, watch, watchEffect } from "vue"
import { useCamera } from "./camera"
import { hasCheats, mapEffects, marked, noPixi, select, selectedScout, shipCalls, view, visiting } from "./game"
import { SIZE, WIDTH, nextReach, outline, reach, shape, showReach, squash, tiles } from "./mapTiles"
import { allPictures } from "./pictures"
import { PixiMap } from "./pixiMap"
import { usePlus } from "./plus"
import PlusPrice from "./PlusPrice.vue"
import { moveScout, moving, scoutAt, walkers } from "./scouts"

const { camera, size, zoom, dragging, centre, onWheel, onDown, onMove, onUp } = useCamera(
  () => ({ x: 0, y: 0, zoom: 1.25 }),
  [0.3, 4],
)

const canvas = useTemplateRef<HTMLElement>("canvas")
const { hoverPlus, leavePlus, clickPlus, pointAt, price, priceStyle } = usePlus(camera, size, () => canvas.value)
const map = shallowRef<PixiMap | null>(null)
const fps = ref(0)
let gone = false

onMounted(async () => {
  if (!canvas.value) return
  try {
    const made = await PixiMap.create(canvas.value, allPictures)
    // The player may have switched back meanwhile.
    if (gone) made.destroy()
    else map.value = made
  } catch (error) {
    console.error(error)
    noPixi("This browser can't draw the moving map, so performance mode is on.")
  }
})
const counter = setInterval(() => (fps.value = map.value?.countDrawn() ?? 0), 1000)
onUnmounted(() => {
  gone = true
  clearInterval(counter)
  map.value?.destroy()
})

watchEffect(() => map.value?.look(camera.x, camera.y, camera.zoom, size.width, size.height))
watchEffect(() => map.value?.animate(mapEffects.value))
watch(shipCalls, () => map.value?.sendShip())
watchEffect(() => {
  if (map.value) map.value.visible = !view.value.ended && !visiting.value
})
watch(
  [map, tiles, marked, showReach, reach, nextReach],
  () =>
    map.value?.show(tiles.value, {
      selected: marked.value,
      reach: showReach.value ? reach.value : null,
      nextReach: nextReach.value,
      outline,
      shape,
      squash: squash.value,
    }),
  { immediate: true },
)

watchEffect(() => map.value?.showScouts(walkers.value, view.value.scouts?.home ?? 0, view.value.tick))

/** The tile under the mouse, if there is one. */
function tileAt(event: MouseEvent): string | null {
  const { x, y } = pointAt(event)
  const r = y / (1.5 * SIZE * squash.value)
  const q = x / WIDTH - r / 2
  // The three parts must stay 0 together, so correct the one that is rounded most.
  const [a, b, c] = [Math.round(q), Math.round(r), Math.round(-q - r)]
  const [da, db, dc] = [Math.abs(a - q), Math.abs(b - r), Math.abs(c + q + r)]
  // `+ 0` turns -0 into 0.
  const id = `${(da > db && da > dc ? -b - c : a) + 0},${(db >= da && db > dc ? -a - c : b) + 0}`
  return id in view.value.tiles ? id : null
}

function onClick(event: MouseEvent) {
  if (dragging.value) return
  const tile = tileAt(event)
  if (moving.value) {
    if (tile) moveScout(tile)
    return
  }
  if (clickPlus(event)) return
  const scout = scoutAt(pointAt(event))
  if (scout !== null) selectedScout.value = scout
  else if (tile) select(tile)
}

const title = ref("")
function hover(event: PointerEvent) {
  onMove(event)
  hoverPlus(event)
  const id = tileAt(event)
  const scout = walkers.value[scoutAt(pointAt(event)) ?? -1]
  title.value = scout?.title ?? tiles.value.find((tile) => tile.id === id)?.title ?? ""
}
</script>

<template>
  <div class="map">
    <div
      ref="area"
      class="canvas"
      :class="{ dragging, 'over-tile': title }"
      :title="title"
      role="img"
      aria-label="Map"
      :data-ready="map !== null"
      @wheel.prevent="onWheel"
      @pointerdown="onDown($event), hoverPlus($event)"
      @pointermove="hover"
      @pointerleave="leavePlus"
      @pointerup="onUp"
      @pointercancel="onUp"
      @click="onClick"
    >
      <div ref="canvas" class="canvas"></div>
    </div>
    <PlusPrice :price="price" :style="priceStyle" />
    <div class="camera">
      <button aria-label="Zoom in" @click="zoom(1.25)">+</button>
      <button aria-label="Zoom out" @click="zoom(0.8)">−</button>
      <button @click="centre">Centre</button>
      <span v-if="hasCheats" class="fps">{{ fps }} fps</span>
    </div>
  </div>
</template>
