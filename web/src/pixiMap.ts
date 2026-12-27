// The map drawn with Pixi, for the trial in ticket 10. It gets the same tiles
// as HexMap.vue, and adds effects that are hard to do without a graphics card.
import {
  Application,
  Assets,
  Container,
  Filter,
  Graphics,
  GraphicsPath,
  Rectangle,
  Sprite,
  Text,
  Texture,
  UniformGroup,
  defaultFilterVert,
} from "pixi.js"
import { ARROW, BUILDING_SIZE, DIG, LOOSE, SHOVEL, SIZE, TIME, WALK, WALKER, type MapTile } from "./mapTiles"
import { BAG, BANK_ON_TILE, FRAME_ON_TILE, SAILS_ON_TILE, SCOUT_ON_MAP, SCOUT_SHEET, SHIP_ON_MAP, SHIP_SHEET, type Sheet, icon, scoutFrame, shipFrame, windmill } from "./pictures"
import { RIPPLE, type Walker } from "./scouts"
import { Voyage, findCourse } from "./voyage"

/** The colour of the sparks, for whatever has something to find. */
const SPARKLING: Record<string, number> = {
  ruins: 0x9fe8ff,
}
/** Where smoke leaves the building, from the middle of the tile. The castle has a
 * number for its level. */
const CHIMNEYS: Record<string, [number, number]> = {
  smelter: [6, -34],
  lumber_mill: [-7, -26],
  core1: [-21, -13],
  core2: [-21, -13],
  core4: [0, -46],
  core5: [0, -46],
}
/** Seconds for the windmill's sails to go around once. */
const SAILS_TURN = 16
/** Seconds the ship stays in the harbour, at least, and how many more at most. */
const [SHIP_WAITS, SHIP_WAITS_MORE] = [25, 40]

// The mask says where there is water, and red is how bright the tile is.
const WATER_SHADER = `#version 300 es
precision highp float;
precision highp int;
in vec2 vTextureCoord;
out vec4 finalColor;
uniform sampler2D uTexture;
uniform vec4 uInputSize;
uniform vec4 uOutputFrame;
uniform float uTime;
uniform vec2 uOrigin;
uniform float uZoom;

// With whole numbers, because phones round others in their own way. Then two
// cells don't agree about the corner between them, and waves end in a line.
float hash(ivec2 p) {
  uvec2 q = uvec2(p) * uvec2(1597334673u, 3812015801u);
  uint n = (q.x ^ q.y) * 1597334673u;
  n = (n ^ (n >> 15)) * 2246822519u;
  return float(n >> 8) / 16777216.0;
}
float noise(vec2 p) {
  ivec2 cell = ivec2(floor(p));
  vec2 f = p - floor(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(cell), hash(cell + ivec2(1, 0)), f.x),
             mix(hash(cell + ivec2(0, 1)), hash(cell + ivec2(1, 1)), f.x), f.y);
}
void main() {
  vec4 mask = texture(uTexture, vTextureCoord);
  if (mask.a < 0.01) { finalColor = vec4(0.0); return; }
  vec2 at = (vTextureCoord * uInputSize.xy + uOutputFrame.xy - uOrigin) / uZoom;
  at.y *= 1.6;
  vec2 drift = vec2(uTime * 0.12, uTime * 0.05);
  float bend = noise(at * 0.035 - drift);
  float a = noise(at * 0.075 + drift + bend * 1.5);
  float b = noise(at * 0.075 - drift.yx * 1.4 - bend + 7.0);
  float swell = noise(at * 0.02 + drift * 0.5);
  float crest = smoothstep(0.95, 1.0, 1.0 - abs(a - b)) * smoothstep(0.35, 0.65, bend);
  vec3 color = mix(vec3(0.05, 0.20, 0.42), vec3(0.32, 0.68, 0.82), swell);
  float light = crest * 0.6;
  color = mix(color, vec3(0.93, 0.98, 1.0), light);
  float strength = max(0.38, light);
  finalColor = vec4(color * mask.r, 1.0) * strength * mask.a;
}`

// Enough for smoke, clouds and water, and easy on the battery of a phone.
const CALM_FPS = 30
// While the map follows a finger or the mouse, and a moment after that.
const SMOOTH_FPS = 60
const SMOOTH_MS = 300
// The game says where scouts are 10 times a second, and in between they glide.
// This is how many seconds they are behind.
const GLIDE = 0.15
// Farther than this is another game or a lot of skipped time.
const GLIDE_MOST = 5 * SIZE

const TINTS: Record<string, number> = {
  owned: 1,
  claimable: 0.68,
  reachable: 0.6,
  far: 0.45,
}

function brightness(tile: MapTile, selected: boolean): number {
  const light = tile.opening ? 0.95 : (TINTS[tile.state] ?? 1)
  return Math.min(1, selected ? light + 0.15 : light)
}

// Slightly blue, because dark land also has less colour.
const tint = (light: number) => {
  const red = Math.round(255 * light * (light < 0.9 ? 0.96 : 1))
  const blue = Math.min(255, Math.round(255 * light * (light < 0.9 ? 1.08 : 1)))
  return (red << 16) | (red << 8) | blue
}

const colors = new Map<string, string>()
/** From style.css, so that both maps use the same. */
function terrainColor(terrain: string): string {
  const known = colors.get(terrain)
  if (known) return known
  const probe = document.createElementNS("http://www.w3.org/2000/svg", "polygon")
  probe.setAttribute("class", `ground ${terrain}`)
  document.body.append(probe)
  const color = getComputedStyle(probe).fill
  probe.remove()
  colors.set(terrain, color)
  return color
}

/** A soft round spot, for smoke, sparkles and the shadows of clouds. */
function spot(): Texture {
  const canvas = document.createElement("canvas")
  canvas.width = canvas.height = 64
  const context = canvas.getContext("2d")
  if (context) {
    const fade = context.createRadialGradient(32, 32, 0, 32, 32, 32)
    fade.addColorStop(0, "#ffffff")
    fade.addColorStop(0.4, "#ffffff99")
    fade.addColorStop(1, "#ffffff00")
    context.fillStyle = fade
    context.fillRect(0, 0, 64, 64)
  }
  return Texture.from(canvas)
}

/** The pictures on a sheet, which all share its place in the graphics card. */
function cut({ url, columns, rows, frames }: Sheet): Texture[] {
  const { source } = Texture.from(url)
  const width = source.width / columns
  const height = source.height / rows
  return Array.from({ length: frames }, (_, index) => {
    const frame = new Rectangle((index % columns) * width, Math.floor(index / columns) * height, width, height)
    return new Texture({ source, frame })
  })
}

interface Node {
  key: string
  /** Of what was built here. */
  level: number
  base: Container
  bank: Container
  things: Container
  overlay: Container
  /** What stands on the tile, which jumps when it is built or upgraded. */
  top: Container | null
  /** Of a windmill. */
  sails: Sprite | null
}

/** The parts of a scout. `air` is where its body can be seen in the water. */
interface Crew {
  scout: Container
  ring: Graphics
  ripple: Graphics
  body: Sprite
  bag: Sprite
  air: Graphics
  sunk: number
}

/** Something that moves for a while. It gets its age in seconds, and returns
 * whether it goes on. */
type Moving = (age: number) => boolean

export interface MapLines {
  selected: string
  reach: string | null
  nextReach: string | null
  outline: string
  shape: string
  squash: number
}

export class PixiMap {
  private readonly app = new Application()
  private readonly world = new Container()
  private readonly bases = new Container({ sortableChildren: true })
  private readonly water = new Container()
  private readonly banks = new Container({ sortableChildren: true })
  private readonly wake = new Container()
  private readonly things = new Container({ sortableChildren: true })
  private readonly lines = new Container()
  private readonly effects = new Container()
  private readonly overlay = new Container()
  private readonly clouds = new Container()
  private readonly spot = spot()
  private readonly nodes = new Map<string, Node>()
  private readonly uniforms = new UniformGroup({
    uTime: { value: 0, type: "f32" },
    uOrigin: { value: new Float32Array([0, 0]), type: "vec2<f32>" },
    uZoom: { value: 1, type: "f32" },
  })
  private moving: { from: number; step: Moving }[] = []
  private tiles: MapTile[] = []
  private waterKey = ""
  private linesKey = ""
  private time = 0
  private drawn = 0
  private nextPuff = 0
  private nextSparkle = 0
  private ship: { voyage: Voyage; course: string[]; sprite: Sprite; light: number; nextWake: number } | null = null
  private readonly crew: Crew[] = []
  /** Where each of them is by now. The map may still be on its way there. */
  private places: Walker[] = []
  /** What they look like, see `scoutFrame`. */
  private scoutLooks: Texture[] = []
  /** See `shipFrame`. */
  private shipLooks: Texture[] = []
  private readonly ways = new Graphics()
  /** What was shown last. */
  private scouts = { key: "[]", home: 0, tick: 0, squash: 1, carried: [] as boolean[] }
  private nextVoyage = 10
  private squash = 1
  private changed = true
  private smoothUntil = 0
  private animated = false
  /** Off while something else covers the map. */
  visible = true

  static async create(parent: HTMLElement, urls: string[]): Promise<PixiMap> {
    const map = new PixiMap()
    const { app } = map
    await app.init({
      // Nothing else, because the water needs it.
      preference: ["webgl"],
      width: Math.max(1, parent.clientWidth),
      height: Math.max(1, parent.clientHeight),
      backgroundAlpha: 0,
      antialias: true,
      autoDensity: true,
      autoStart: false,
      resolution: Math.min(window.devicePixelRatio, 2),
    })
    try {
      const { renderer } = app
      if (!("context" in renderer) || renderer.context.webGLVersion !== 2) throw new Error("the water needs WebGL 2")
      // The pictures are drawn at a third of their size, which flickers
      // without smaller copies.
      await Assets.load(urls.map((src) => ({ src, data: { autoGenerateMipmaps: true } })))
    } catch (error) {
      map.destroy()
      throw error
    }
    parent.append(app.canvas)
    // After sleep, the browser may have thrown the picture away.
    app.canvas.addEventListener("webglcontextrestored", () => (map.changed = true))
    map.build()
    return map
  }

  private build() {
    const filter = Filter.from({
      gl: { vertex: defaultFilterVert, fragment: WATER_SHADER },
      resources: { waterUniforms: this.uniforms },
      // Water is soft, so a quarter of the points is enough. It is worked out
      // for each of them, which is the slowest part of the map.
      resolution: this.app.renderer.resolution / 2,
      antialias: "inherit",
    })
    this.water.filters = [filter]
    this.scoutLooks = cut(SCOUT_SHEET)
    this.shipLooks = cut(SHIP_SHEET)
    this.world.addChild(this.bases, this.water, this.banks, this.lines, this.wake, this.things, this.clouds)
    this.world.addChild(this.ways, this.effects, this.overlay)
    this.app.stage.addChild(this.world)
    for (let index = 0; index < 5; index++) {
      const cloud = new Container()
      for (const [x, y, size] of [[0, 0, 5], [90, 20, 4], [-80, 25, 3.5], [30, -30, 3.5]] as const) {
        const part = new Sprite({ texture: this.spot, tint: 0x081018, alpha: 0.14, anchor: 0.5 })
        part.position.set(x, y)
        part.scale.set(size, size * 0.6)
        cloud.addChild(part)
      }
      this.clouds.addChild(cloud)
    }
    // Pixi would draw every time. Here `tick` decides.
    this.app.ticker.remove(this.app.render, this.app)
    this.app.ticker.maxFPS = CALM_FPS
    this.app.ticker.add(() => this.tick())
    this.app.ticker.start()
  }

  destroy() {
    this.app.destroy({ removeView: true }, { children: true })
    this.spot.destroy(true)
    // Not the sheets they are cut from, which the next map uses again.
    for (const look of [...this.scoutLooks, ...this.shipLooks]) look.destroy()
  }

  /** How many pictures were drawn since the last time this was asked. */
  countDrawn(): number {
    const { drawn } = this
    this.drawn = 0
    return drawn
  }

  animate(on: boolean) {
    this.animated = on
    this.changed = true
    this.water.visible = this.clouds.visible = on
    if (!on) {
      this.finish()
    }
  }

  /** Ends everything that moves. */
  private finish() {
    this.moving = []
    this.glide(Infinity)
    this.dismissShip()
    for (const child of [...this.effects.removeChildren(), ...this.wake.removeChildren()]) child.destroy()
    for (const node of this.nodes.values()) node.top?.scale.set(BUILDING_SIZE)
  }

  look(x: number, y: number, zoom: number, width: number, height: number) {
    const { screen } = this.app
    const resized = width > 1 && (screen.width !== width || screen.height !== height)
    if (resized) this.app.renderer.resize(width, height)
    this.world.scale.set(zoom)
    this.world.position.set(width / 2 - x * zoom, height / 2 - y * zoom)
    this.uniforms.uniforms.uOrigin = new Float32Array([this.world.x, this.world.y])
    this.uniforms.uniforms.uZoom = zoom
    this.changed = true
    this.smoothUntil = performance.now() + SMOOTH_MS
    this.app.ticker.maxFPS = SMOOTH_FPS
    // A new size empties the picture, so don't wait.
    if (resized && this.visible) this.draw()
  }

  show(tiles: MapTile[], lines: MapLines) {
    this.tiles = tiles
    const left = new Set(this.nodes.keys())
    const news: string[] = []
    let lost = false
    for (const tile of tiles) {
      left.delete(tile.id)
      const before = this.nodes.get(tile.id)
      const chosen = tile.id === lines.selected
      const { state, opening, buyable, upgradable, wanted, border, images, loose, time } = tile
      const key = JSON.stringify([state, opening, buyable, time, upgradable, wanted, border, images, loose?.left, tile.lines, chosen, lines.squash])
      if (before?.key === key) continue
      const level = tile.level ?? 0
      if (before) this.remove(tile.id, before)
      this.add(tile, key, chosen, lines)
      this.changed = true
      const node = this.nodes.get(tile.id)
      if (node) Object.assign(node, { level })
      if (!before) continue
      if (level < before.level) lost = true
      else if (level > before.level) news.push(tile.id)
    }
    for (const id of left) {
      const node = this.nodes.get(id)
      if (node) this.remove(id, node)
      this.changed = true
    }
    // Many at once is another game, and not something that was built.
    if (this.animated && !lost && news.length <= 3) news.forEach((id) => this.celebrate(id))
    // Its course is wrong once the tiles are somewhere else.
    if (this.ship && this.squash !== lines.squash) this.dismissShip()
    this.squash = lines.squash
    this.checkShip()
    this.showWater(tiles, lines)
    this.showReach(lines)
  }

  /** `home` is how many relics they have brought. */
  showScouts(walkers: Walker[], home: number, tick: number) {
    const before = this.scouts
    // In another run, on a map with another tilt or behind the shrine, they
    // don't glide to their new place.
    const jumps = !this.animated || !this.visible || tick < before.tick || this.squash !== before.squash
    const known = jumps ? 0 : this.crew.length
    this.places = walkers
    // The same ones, with the same parts for each.
    while (this.crew.length > walkers.length) this.crew.pop()?.scout.destroy({ children: true })
    while (this.crew.length < walkers.length) {
      const [scout, body] = [new Container(), new Sprite()]
      const bag = new Sprite({ texture: Texture.from(icon("relics") ?? "") })
      bag.setSize(BAG.width, BAG.height)
      bag.position.set(BAG.x, BAG.y)
      const ring = new Graphics().ellipse(0, 0, 12, 7).fill({ color: 0xffe3a8, alpha: 0.2 })
      ring.stroke({ width: 2, color: 0xffe3a8 })
      const ripple = new Graphics().ellipse(0, 0, RIPPLE.rx, RIPPLE.ry).fill({ color: 0xffffff, alpha: 0.18 })
      ripple.stroke({ width: 1, color: 0xffffff, alpha: 0.6 })
      const air = new Graphics().rect(-30, -60, 60, 60).fill(0xffffff)
      scout.addChild(ring, ripple, body, bag, air)
      this.things.addChild(scout)
      this.crew.push({ scout, ring, ripple, body, bag, air, sunk: 0 })
    }
    walkers.forEach((walker, index) => {
      const member = this.crew[index]
      if (!member) return
      const { scout, ring, body, bag } = member
      ring.visible = walker.chosen
      this.dress(body, walker, index)
      body.setSize(SCOUT_ON_MAP.width, SCOUT_ON_MAP.height)
      body.position.x = SCOUT_ON_MAP.x
      bag.visible = walker.carries
      const far = Math.hypot(walker.x - scout.x, walker.y - scout.y) > GLIDE_MOST
      if (index >= known || far) {
        scout.position.set(walker.x, walker.y)
        this.sink(member, walker.sunk)
      }
      // In front of whatever is on its tile.
      scout.zIndex = (walker.y / (1.5 * SIZE * this.squash)) * 10_000 + 3000 + walker.x
    })
    const key = JSON.stringify(
      walkers.map(({ x, y, heading, move, carries, sunk, chosen }) => {
        return [Math.round(x * 2), Math.round(y * 2), Math.round(heading), move, carries, sunk, chosen]
      }),
    )
    if (key !== before.key) {
      this.changed = true
      this.ways.clear()
      for (const { way } of walkers) this.drawWay(way)
    }
    // A new game has another number, too, but seldom exactly one or two more.
    const brought = home - before.home
    if (this.animated && before.key !== "[]" && brought > 0 && brought <= 3) {
      walkers.forEach((walker, index) => {
        if (before.carried[index] && !walker.carries) {
          for (let puff = 0; puff < 8; puff++) {
            const angle = (puff / 8) * 2 * Math.PI
            this.puff(walker.x, walker.y - 8, Math.cos(angle) * 16, Math.sin(angle) * 11, 1.2, 0x9fe8ff, 0.7)
          }
        }
      })
    }
    this.scouts = { key, home, tick, squash: this.squash, carried: walkers.map(({ carries }) => carries) }
  }

  private glide(seconds: number) {
    const part = 1 - Math.exp(-seconds / GLIDE)
    this.crew.forEach((member, index) => {
      const walker = this.places[index]
      if (!walker) return
      const { scout, body, sunk } = member
      const { x, y } = walker
      scout.position.set(scout.x + (x - scout.x) * part, scout.y + (y - scout.y) * part)
      // Slower than the rest, because it happens all at once.
      const deeper = walker.sunk - sunk
      this.sink(member, Math.abs(deeper) < 0.1 ? walker.sunk : sunk + (deeper * part) / 3)
      this.dress(body, walker, index)
    })
  }

  /** Lowers a scout into the water, and hides what is below the surface. */
  private sink(member: Crew, sunk: number) {
    const { ripple, body, bag, air } = member
    member.sunk = sunk
    body.y = SCOUT_ON_MAP.y + sunk
    bag.y = BAG.y + sunk
    ripple.visible = sunk > 0
    air.visible = sunk > 0
    body.mask = sunk > 0 ? air : null
  }

  /** The picture of a scout for this moment. Without movement, `time` stands
   * still, and so does the scout. */
  private dress(body: Sprite, walker: Walker, index: number) {
    // They don't walk in step.
    const time = this.time + index * 0.7
    body.texture = this.scoutLooks[scoutFrame(walker.move, walker.heading, time)] ?? Texture.EMPTY
  }

  /** In dots that stay where they are while the scout comes closer. */
  private drawWay(way: Walker["way"]) {
    let left = 0
    way.slice(1).forEach(([x, y], index) => {
      const [fromX = x, fromY = y] = way[index] ?? []
      const length = Math.hypot(x - fromX, y - fromY)
      for (; left < length; left += 8) {
        const done = left / length
        this.ways.circle(fromX + (x - fromX) * done, fromY + (y - fromY) * done, 1.2)
      }
      left -= length
    })
    this.ways.fill({ color: 0xffffff, alpha: 0.8 })
  }

  private remove(id: string, node: Node) {
    for (const part of [node.base, node.bank, node.things, node.overlay]) part.destroy({ children: true })
    this.nodes.delete(id)
  }

  private add(tile: MapTile, key: string, chosen: boolean, lines: MapLines) {
    const part = (layer: Container) => {
      const found = new Container({ x: tile.x, y: tile.y, zIndex: tile.r * 10_000 + tile.x })
      layer.addChild(found)
      return found
    }
    const [base, bank, things, overlay] = [part(this.bases), part(this.banks), part(this.things), part(this.overlay)]
    const color = tint(brightness(tile, chosen))
    const picture = (url: string, { x, y, width, height } = FRAME_ON_TILE) => {
      const sprite = new Sprite({ texture: Texture.from(url), tint: color })
      sprite.setSize(width, height)
      sprite.position.set(x, y)
      return sprite
    }
    const flat = (path: string, width: number, stroke: number) => {
      const line = new Graphics().path(new GraphicsPath(path))
      line.stroke({ width, color: stroke, cap: "round", join: "round" })
      line.scale.y = lines.squash
      return line
    }
    let top: Container | null = null
    let sails: Sprite | null = null
    if (tile.images) {
      base.addChild(picture(tile.images.base))
      if (tile.images.bank) bank.addChild(picture(tile.images.bank, BANK_ON_TILE))
      tile.images.things.forEach((url, layer) => {
        if (layer === 0) return things.addChild(picture(url))
        top = new Container({ scale: BUILDING_SIZE })
        if (url === windmill.whole) {
          sails = new Sprite({ texture: Texture.from(windmill.sails), tint: color, anchor: 0.5 })
          sails.setSize(SAILS_ON_TILE.width, SAILS_ON_TILE.height)
          sails.rotation = this.sailsAt(tile.x)
          // Pressed flat after turning, because we look at them from above.
          const flat = new Container({ y: SAILS_ON_TILE.middle, scale: { x: 1, y: SAILS_ON_TILE.flat } })
          flat.addChild(sails)
          top.addChild(picture(windmill.still), flat, picture(windmill.hub))
        } else {
          top.addChild(picture(url))
        }
        return things.addChild(top)
      })
    } else {
      const ground = new Graphics().poly(numbers(lines.shape)).fill(terrainColor(tile.terrain))
      ground.stroke({ width: 1, color: 0x000000, alpha: 0.3 })
      ground.tint = color
      ground.scale.y = lines.squash
      base.addChild(ground)
    }
    if (tile.border) things.addChildAt(flat(tile.border, 3.5, 0x6cc4ff), 0)
    if (chosen) things.addChildAt(flat(closed(lines.outline), 3, 0xffe3a8), 0)
    if (tile.wanted) {
      const mark = flat(closed(lines.outline), 2.5, 0xffc46b)
      mark.label = "wanted"
      overlay.addChild(mark)
    }
    if (tile.buyable) {
      const plus = new Graphics().circle(0, 0, 7).fill({ color: 0x15181c, alpha: 0.8 })
      plus.stroke({ width: 1.2, color: 0xffc46b })
      plus.moveTo(-3.5, 0).lineTo(3.5, 0).moveTo(0, -3.5).lineTo(0, 3.5)
      plus.stroke({ width: 1.8, color: 0xffc46b, cap: "round" })
      overlay.addChild(plus)
    }
    if (tile.upgradable) {
      const arrow = new Graphics({ x: ARROW.x, y: ARROW.y }).circle(0, 0, 6).fill({ color: 0x15181c, alpha: 0.75 })
      arrow.path(new GraphicsPath(ARROW.path)).stroke({ width: 2, color: 0x7ddc6a, cap: "round", join: "round" })
      overlay.addChild(arrow)
    }
    // Sharp up to a zoom of about 3.
    const write = (text: string, fill: string, fontSize: number, outline: number) =>
      new Text({
        text,
        resolution: 4,
        style: {
          fill,
          fontFamily: "system-ui, sans-serif",
          fontSize,
          stroke: { color: "#000000", alpha: 0.6, width: outline, join: "round" },
        },
      })
    if (tile.loose?.left) {
      const mark = new Graphics({ x: LOOSE.x, y: LOOSE.y }).roundRect(-12, -6.5, 24, 13, 6.5)
      mark.fill({ color: 0x15181c, alpha: 0.75 }).stroke({ width: 1, color: 0x9fe8ff })
      const relic = new Sprite({ texture: Texture.from(icon("relics") ?? "") })
      relic.setSize(12, 12)
      relic.position.set(-10, -6)
      const number = write(`${tile.loose.left}`, "#9fe8ff", 9.5, 0)
      number.anchor.set(0.5)
      number.x = 6
      mark.addChild(relic, number)
      overlay.addChild(mark)
    }
    if (tile.time) {
      const time = (words: string, color: string, { x, y, width, height, end }: typeof TIME & { end?: number }) => {
        const mark = new Graphics().roundRect(x, y, width, height, height / 2).fill({ color: 0x15181c, alpha: 0.75 })
        const text = write(words, color, 10.5, 0)
        text.anchor.set(end === undefined ? 0.5 : 1, 0.5)
        text.position.set(end ?? 0, y + height / 2)
        overlay.addChild(mark, text)
      }
      const picture = (name: string, { x, y, width, height }: typeof SHOVEL) => {
        const sprite = new Sprite({ texture: Texture.from(icon(name) ?? "") })
        sprite.setSize(width, height)
        sprite.position.set(x, y)
        overlay.addChild(sprite)
      }
      const { text, swims, dig } = tile.time
      const color = swims ? TIME.water : TIME.land
      if (dig) {
        const around = new Graphics().poly(numbers(lines.outline)).fill({ color: DIG.color, alpha: 0.15 })
        around.stroke({ width: 3, color: DIG.color, join: "round" })
        around.scale.y = lines.squash
        overlay.addChildAt(around, 0)
        time(text, color, WALK)
        time(dig, DIG.color, DIG)
        picture("scout", WALKER)
        picture("shovel", SHOVEL)
      } else time(text, color, TIME)
    }
    tile.lines.forEach((line, index) => {
      const text = write(`${line}`, "#ffffff", 10.5, 3)
      text.anchor.set(0.5, 0.8)
      text.y = (tile.images ? 14 : -5) + 12 * index
      overlay.addChild(text)
    })
    this.nodes.set(tile.id, { key, level: 0, base, bank, things, overlay, top, sails })
  }

  /** Windmills don't all stand the same way. */
  private sailsAt(x: number): number {
    return (this.time / SAILS_TURN) * 2 * Math.PI + x * 0.7
  }

  /** Sends the ship out now, if it is in a harbour. */
  sendShip() {
    if (!this.ship) this.nextVoyage = this.time
  }

  private dismissShip() {
    this.ship?.sprite.destroy()
    this.ship = null
    this.nextVoyage = this.time + SHIP_WAITS + Math.random() * SHIP_WAITS_MORE
  }

  /** The harbour may be gone, or a bridge in the way. */
  private checkShip() {
    if (!this.ship) return
    const at = new Map(this.tiles.map((tile) => [tile.id, tile.building?.building]))
    const [harbour = "", ...way] = this.ship.course
    if (at.get(harbour) !== "harbour" || way.some((id) => !at.has(id) || at.get(id))) this.dismissShip()
  }

  private sail(seconds: number) {
    if (!this.ship) {
      if (this.time < this.nextVoyage) return
      const course = this.tiles[0]?.images ? findCourse(this.tiles, Math.random) : null
      if (!course) {
        this.nextVoyage = this.time + 5
        return
      }
      const sprite = new Sprite({ alpha: 0 })
      this.things.addChild(sprite)
      const ids = course.map(({ id }) => id)
      this.ship = { voyage: new Voyage(course, this.squash), course: ids, sprite, light: 1, nextWake: 0 }
    }
    const { ship } = this
    const pose = ship.voyage.step(seconds)
    if (!pose) return this.dismissShip()
    const { sprite } = ship
    sprite.texture = this.shipLooks[shipFrame(pose.heading)] ?? Texture.EMPTY
    sprite.setSize(SHIP_ON_MAP.width, SHIP_ON_MAP.height)
    // It rocks a little.
    const y = pose.y + 0.6 * Math.sin(this.time * 1.3)
    sprite.position.set(pose.x + SHIP_ON_MAP.x, y + SHIP_ON_MAP.y)
    sprite.zIndex = (pose.y / (1.5 * SIZE * this.squash)) * 10_000 + pose.x
    sprite.alpha = pose.alpha
    const tile = this.tiles.find(({ id }) => id === pose.tile)
    // Never as dark as water that isn't yours, because the ship is.
    const light = Math.max(0.82, tile ? brightness(tile, false) : 1)
    ship.light += (light - ship.light) * Math.min(1, seconds * 1.5)
    sprite.tint = tint(ship.light)
    if (this.time > ship.nextWake) {
      ship.nextWake = this.time + 0.6
      const angle = (pose.heading * Math.PI) / 180
      const [x, back] = [pose.x - 15 * Math.cos(angle), pose.y - 15 * Math.sin(angle) * this.squash]
      this.puff(x, back, 0, 0, 3, 0xe8f6ff, 0.22 * ship.light * pose.alpha, this.wake)
    }
  }

  private showWater(tiles: MapTile[], lines: MapLines) {
    const light = (tile: MapTile) => brightness(tile, tile.id === lines.selected)
    const wet = tiles.filter((tile) => tile.images && tile.shore)
    const key = JSON.stringify(wet.map((tile) => [tile.id, light(tile), tile.shore]))
    if (key === this.waterKey) return
    this.waterKey = key
    for (const child of this.water.removeChildren()) child.destroy()
    for (const tile of wet) {
      const red = Math.round(255 * light(tile)) << 16
      const shape = numbers(lines.shape)
      const hex = new Graphics({ x: tile.x, y: tile.y })
      hex.poly(tile.images?.bank ? awayFromLand(shape, tile.shore ?? []) : shape).fill(red)
      hex.scale.y = lines.squash
      this.water.addChild(hex)
    }
    this.changed = true
  }

  private showReach({ reach, nextReach, squash }: MapLines) {
    const key = `${reach}|${nextReach}|${squash}`
    if (key === this.linesKey) return
    this.linesKey = key
    // They go on top of all pictures.
    for (const child of this.overlay.children.filter((child) => child.label === "reach")) {
      child.destroy()
    }
    for (const [path, color] of [[nextReach, 0x7ddc6a], [reach, 0xff5c50]] as const) {
      if (path === null) continue
      const line = new Graphics({ label: "reach" }).path(new GraphicsPath(path))
      line.stroke({ width: 3, color, cap: "round" })
      line.scale.y = squash
      this.overlay.addChildAt(line, 0)
    }
    this.changed = true
  }

  private start(step: Moving) {
    this.moving.push({ from: this.time, step })
  }

  /** Something was built or upgraded here. */
  private celebrate(id: string) {
    const node = this.nodes.get(id)
    const tile = this.tiles.find((tile) => tile.id === id)
    if (!node || !tile) return
    const { top } = node
    this.start((age) => {
      if (!top || top.destroyed) return false
      const left = Math.max(0, 1 - age / 0.5)
      top.scale.set(BUILDING_SIZE * (1 + 0.18 * left * Math.sin(age * 16)))
      return left > 0
    })
    const big = id === "0,0"
    const ring = new Graphics().circle(0, 0, SIZE)
    ring.stroke({ width: big ? 5 : 3, color: big ? 0xffe3a8 : 0xffffff })
    ring.position.set(tile.x, tile.y)
    this.effects.addChild(ring)
    const time = big ? 1.4 : 0.6
    this.start((age) => {
      const done = age / time
      const size = (big ? 7 : 1.3) * Math.sqrt(done)
      ring.scale.set(size, size * 0.8)
      ring.alpha = 0.7 * (1 - done)
      if (done < 1) return true
      ring.destroy()
      return false
    })
    for (let index = 0; index < (big ? 24 : 10); index++) {
      const angle = Math.random() * 2 * Math.PI
      this.puff(tile.x, tile.y, Math.cos(angle) * 30, Math.sin(angle) * 20, 0.8, 0xe8dcc0, 0.5)
    }
  }

  private puff(
    x: number,
    y: number,
    dx: number,
    dy: number,
    time: number,
    color: number,
    alpha: number,
    layer = this.effects,
  ) {
    const sprite = new Sprite({ texture: this.spot, tint: color, anchor: 0.5, alpha: 0 })
    layer.addChild(sprite)
    this.start((age) => {
      const done = age / time
      if (done >= 1) {
        sprite.destroy()
        return false
      }
      sprite.position.set(x + dx * age, y + dy * age)
      sprite.scale.set(0.12 + 0.3 * done)
      sprite.alpha = alpha * Math.min(1, done * 6) * (1 - done)
      return true
    })
  }

  private smoke() {
    for (const tile of this.tiles) {
      const from = CHIMNEYS[tile.id === "0,0" ? `core${tile.level}` :(tile.building?.building ?? "")]
      if (!from || !tile.images) continue
      const [x, y] = [tile.x + from[0] + Math.random() * 3, tile.y + from[1]]
      this.puff(x, y, 5 + Math.random() * 4, -11 - Math.random() * 4, 3.2, 0xd9dde2, 0.5)
    }
  }

  private sparkle() {
    const places = this.tiles.filter((tile) => tile.images && tile.terrain in SPARKLING && !tile.building)
    const tile = places[Math.floor(Math.random() * places.length)]
    if (!tile) return
    const color = SPARKLING[tile.terrain] ?? 0xffffff
    const star = new Graphics()
    star.star(0, 0, 4, 6, 1.2).fill(color)
    star.blendMode = "add"
    star.position.set(tile.x + (Math.random() - 0.5) * 36, tile.y - 6 + (Math.random() - 0.5) * 22)
    this.effects.addChild(star)
    this.start((age) => {
      if (age >= 1) {
        star.destroy()
        return false
      }
      star.scale.set(Math.sin(age * Math.PI))
      star.rotation = age
      return true
    })
  }

  private drift() {
    const far = Math.max(...this.tiles.map((tile) => Math.abs(tile.x)), 200) + 320
    this.clouds.children.forEach((cloud, index) => {
      const from = index * 0.37 * 2 * far + this.time * (7 + index)
      cloud.x = (from % (2 * far)) - far
      cloud.y = Math.sin(index * 2.4) * far * 0.45 + cloud.x * 0.15
    })
  }

  private tick() {
    if (performance.now() > this.smoothUntil) this.app.ticker.maxFPS = CALM_FPS
    if (!this.visible) return
    if (this.animated) {
      // A tab that was in the background doesn't catch up.
      const seconds = Math.min(this.app.ticker.deltaMS, 100) / 1000
      this.time += seconds
      this.sail(seconds)
      this.glide(seconds)
      this.uniforms.uniforms.uTime = this.time
      this.drift()
      if (this.time > this.nextPuff) {
        this.smoke()
        this.nextPuff = this.time + 0.45
      }
      if (this.time > this.nextSparkle) {
        this.sparkle()
        this.nextSparkle = this.time + 0.35
      }
      this.moving = this.moving.filter(({ from, step }) => step(this.time - from))
      for (const node of this.nodes.values()) {
        const mark = node.overlay.getChildByLabel("wanted")
        if (mark) mark.alpha = 0.65 + 0.35 * Math.sin(this.time * 4)
        if (node.sails) node.sails.rotation = this.sailsAt(node.things.x)
      }
    } else if (!this.changed) {
      return
    }
    this.draw()
  }

  private draw() {
    this.changed = false
    this.drawn++
    this.app.render()
  }
}

const numbers = (points: string) => points.split(/[ ,]/).map(Number)

/** How far the moving water stays from land. It is soft, so it would show on the
 * tile next to it. The bank covers what is missing. */
const DRY = 3

/** A tile's shape, smaller at the sides with land. Side 0 is between corners 0
 * and 1. */
function awayFromLand(shape: number[], land: number[]): number[] {
  const corner = (index: number) => {
    const at = ((index + 6) % 6) * 2
    return [shape[at] ?? 0, shape[at + 1] ?? 0] as const
  }
  return [0, 1, 2, 3, 4, 5].flatMap((index) => {
    const [before, after] = [land.includes((index + 5) % 6), land.includes(index)]
    const [x, y] = corner(index)
    if (!before && !after) return [x, y]
    // To the middle, or along the side that has water.
    const [toX, toY] = before && after ? [0, 0] : corner(before ? index + 1 : index - 1)
    const part = DRY / Math.cos(Math.PI / 6) / SIZE
    return [x + (toX - x) * part, y + (toY - y) * part]
  })
}

const closed = (points: string) => `M${points.split(" ").join("L")}Z`
