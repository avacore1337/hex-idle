// Clicking the plus on land buys it at once. The rest of the tile only selects.
import { computed, reactive, ref } from "vue"
import { dispatch, preview, selected, shrine } from "./game"
import { tiles } from "./mapTiles"
import type { Camera } from "./camera"

// A bit more than the circle, in the units of the map.
const NEAR = 11

export function usePlus(
  camera: Camera,
  size: { width: number; height: number },
  area: () => Element | null | undefined,
) {
  const mouse = reactive({ x: 0, y: 0 })
  // A click doesn't say this in every browser.
  let isMouse = true
  const hovering = ref(false)

  /** The plus at the mouse or finger. It also changes while the mouse is
   * still, when you can suddenly afford the land under it. */
  const under = computed(() => {
    const x = (mouse.x - size.width / 2) / camera.zoom + camera.x
    const y = (mouse.y - size.height / 2) / camera.zoom + camera.y
    const near = tiles.value.find(
      (tile) => tile.state === "claimable" && Math.hypot(tile.x - x, tile.y - y) < NEAR,
    )
    return near?.id ?? null
  })

  function moveTo(event: MouseEvent) {
    const box = area()?.getBoundingClientRect()
    if (box) Object.assign(mouse, { x: event.clientX - box.left, y: event.clientY - box.top })
  }

  /** Also for a finger that comes down, which never hovers. */
  function hoverPlus(event: PointerEvent) {
    isMouse = event.pointerType === "mouse"
    hovering.value = isMouse
    moveTo(event)
  }
  const leavePlus = () => (hovering.value = false)

  /** Whether the click was on a plus. A finger can't see the price first, so
   * it selects, and only buys what is already selected. */
  function clickPlus(event: MouseEvent): boolean {
    moveTo(event)
    const tile = under.value
    if (!tile || (!isMouse && tile !== selected.value)) return false
    selected.value = tile
    dispatch({ type: "claim", tile })
    return true
  }

  const price = computed(() => {
    // Every action replaces this, and only actions change the price.
    void shrine.value
    return hovering.value && under.value
      ? (preview({ type: "claim", tile: under.value })?.cost ?? null)
      : null
  })

  /** Beside the mouse, on the side where there is room. */
  const priceStyle = computed(() => {
    const [left, up] = [mouse.x > size.width - 160, mouse.y > size.height - 130]
    return {
      left: `${mouse.x}px`,
      top: `${mouse.y}px`,
      translate: `${left ? "calc(-100% - 14px)" : "14px"} ${up ? "calc(-100% - 14px)" : "14px"}`,
    }
  })
  return { hoverPlus, leavePlus, clickPlus, price, priceStyle }
}
