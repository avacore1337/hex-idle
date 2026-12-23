// Clicking the plus on land buys it at once. The rest of the tile only selects.
import { computed, reactive, ref } from "vue"
import { dispatch, preview, selected, shrine } from "./game"
import { tiles } from "./mapTiles"
import type { Camera } from "./camera"

// A bit more than the circle, in the units of the map.
const NEAR = 11

export function usePlus(camera: Camera, area: () => Element | null | undefined) {
  const under = ref<string | null>(null)
  const mouse = reactive({ x: 0, y: 0 })
  // A click doesn't say this in every browser.
  let isMouse = true

  function find(event: MouseEvent): string | null {
    const box = area()?.getBoundingClientRect()
    if (!box) return null
    Object.assign(mouse, { x: event.clientX - box.left, y: event.clientY - box.top })
    const x = (mouse.x - box.width / 2) / camera.zoom + camera.x
    const y = (mouse.y - box.height / 2) / camera.zoom + camera.y
    const near = tiles.value.find(
      (tile) => tile.state === "claimable" && Math.hypot(tile.x - x, tile.y - y) < NEAR,
    )
    return near?.id ?? null
  }

  /** Also for a finger that comes down, which never hovers. */
  function hoverPlus(event: PointerEvent) {
    isMouse = event.pointerType === "mouse"
    under.value = isMouse ? find(event) : null
  }
  const leavePlus = () => (under.value = null)

  /** Whether the click was on a plus. A finger can't see the price first, so
   * it selects, and only buys what is already selected. */
  function clickPlus(event: MouseEvent): boolean {
    const tile = find(event)
    if (!tile || (!isMouse && tile !== selected.value)) return false
    selected.value = tile
    dispatch({ type: "claim", tile })
    under.value = null
    return true
  }

  const price = computed(() => {
    // Every action replaces this, and only actions change the price.
    void shrine.value
    const claimable = tiles.value.some(({ id, state }) => id === under.value && state === "claimable")
    return under.value && claimable ? (preview({ type: "claim", tile: under.value })?.cost ?? null) : null
  })
  return { hoverPlus, leavePlus, clickPlus, mouse, price }
}
