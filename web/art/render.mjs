// Turns 3D models from KayKit packs into the pictures in `web/src/art`. See README.md in this folder.
//
//   node art/render.mjs            the game's pictures
//   node art/render.mjs --new      only those that don't exist yet
//   node art/render.mjs --only scout   only those with this in their name
//   node art/render.mjs winter    the same in another season, into target/art
//   node art/render.mjs --models   an overview of all models, into target/art
import { existsSync } from "node:fs"
import { mkdir,readFile, readdir, writeFile } from "node:fs/promises"
import { extname, join, relative } from "node:path"
import { chromium } from "@playwright/test"
import { SHEET_COLUMNS, frameOf } from "./frame.mjs"
import { sheets, sprites } from "./recipes.mjs"

const onlyNew = process.argv[2] === "--new"
const only = process.argv[2] === "--only" ? process.argv[3] : ""
if (only === undefined) throw new Error("--only needs a part of a name")
const mode = onlyNew || only ? undefined : process.argv[2]
const pack = join(import.meta.dirname, "pack")
const web = join(import.meta.dirname, "..")
const output = mode ? join(web, "../target/art", mode.replace("--", "")) : join(web, "src/art")

// Where each model is, by name. Those of the other packs start with the pack,
// such as `tools/axe`.
const paths = {}
for (const file of await readdir(pack, { recursive: true })) {
  if (!/\.(gltf|glb)$/.test(file)) continue
  const [from] = file.split("/")
  const name = file.split("/").pop().replace(/(\.gltf|\.glb)+$/, "")
  paths[from === "hexagon" ? name : `${from}/${name}`] = file
}

const SEASONS = {
  spring: "hexagons_medieval.png",
  summer: "hexagons_medieval_Summer.png",
  fall: "hexagons_medieval_Fall.png",
  winter: "hexagons_medieval_Winter.png",
}
const season = mode in SEASONS ? mode : "summer"

const types = { ".js": "text/javascript", ".mjs": "text/javascript", ".png": "image/png", ".gltf": "model/gltf+json" }
const folders = { models: pack, three: join(web, "node_modules/three"), art: import.meta.dirname }
const html = `<script type="importmap">
  {"imports": {"three": "/three/build/three.module.js", "three/": "/three/"}}
</script><script type="module" src="/art/page.js"></script>`

const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] })
const page = await browser.newPage()
page.setDefaultTimeout(10_000)
page.on("pageerror", (error) => console.error("page error:", error.message))
page.on("console", (line) => line.type() === "error" && console.error(line.text()))
await page.route("http://art.test/**", async (route) => {
  const [folder, ...rest] = decodeURIComponent(new URL(route.request().url()).pathname).slice(1).split("/")
  if (!folder) return route.fulfill({ contentType: "text/html", body: html })
  const path = join(folders[folder] ?? "", ...rest)
  if (!folders[folder] || relative(folders[folder], path).startsWith("..")) return route.abort()
  try {
    // All models share one texture, and each season has its own version of it.
    const isTexture = path.endsWith("hexagons_medieval.png")
    const body = await readFile(isTexture ? join(pack, "hexagon/Textures", SEASONS[season]) : path)
    await route.fulfill({ body, contentType: types[extname(path)] ?? "application/octet-stream" })
  } catch {
    await route.fulfill({ status: 404 })
  }
})
const jobs =
  mode === "--models"
    ? Object.fromEntries(
        Object.keys(paths)
          .filter((name) => !/_(red|green|yellow)(_|$)|_accent$|^(hex_road|hex_river|hex_coast|wall)/.test(name))
          .map((name) => [name.replace("/", "-"), [["hex_grass"], [name]]]),
      )
    : { ...sprites, ...sheets }

await page.goto("http://art.test/")
await page.waitForFunction(() => window.render)
await mkdir(output, { recursive: true })
let bytes = 0
let count = 0
for (const [name, parts] of Object.entries(jobs)) {
  if (onlyNew && existsSync(join(output, `${name}.webp`))) continue
  if (!name.includes(only)) continue
  count++
  const image =
    parts === sheets[name]
      ? await page.evaluate((job) => window.renderSheet(...job), [parts, SHEET_COLUMNS, paths, frameOf(name)])
      : await page.evaluate((job) => window.render(...job), [parts, paths, mode === "--models" ? undefined : frameOf(name)])
  const data = Buffer.from(image, "base64")
  bytes += data.length
  await writeFile(join(output, `${name}.webp`), data)
}
await browser.close()
console.log(`${count} pictures, ${Math.round(bytes / 1000)} kB, in ${output}`)
