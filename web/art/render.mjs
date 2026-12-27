// Turns 3D models from KayKit packs into the pictures in `web/src/art`. See README.md in this folder.
//
//   node art/render.mjs            the game's pictures
//   node art/render.mjs --new      only those that don't exist yet, or whose recipe changed
//   node art/render.mjs --only scout   only those with this in their name
//   node art/render.mjs --check    renders nothing, but fails if --new would. Part of `verify`
//   node art/render.mjs winter    the same in another season, into target/art
//   node art/render.mjs --models   an overview of all models, into target/art
import { mkdir, readFile, writeFile } from "node:fs/promises"
import { extname, join, relative } from "node:path"
import { chromium } from "@playwright/test"
import { SHEET_COLUMNS, frameOf } from "./frame.mjs"
import { SUMMER, list, modelPaths, otherModels, pack, pictures, problems, recipes, remember } from "./made.mjs"
import { sheets } from "./recipes.mjs"

const wrong = await problems()
if (process.argv[2] === "--check") {
  if (!Object.keys(wrong).length) process.exit()
  console.error(`${list(wrong)}\nrun \`node art/render.mjs --new\` in web/, and delete pictures without a recipe`)
  process.exit(1)
}
const onlyNew = process.argv[2] === "--new"
const only = process.argv[2] === "--only" ? process.argv[3] : ""
if (only === undefined) throw new Error("--only needs a part of a name")
const mode = onlyNew || only ? undefined : process.argv[2]
const web = join(import.meta.dirname, "..")
const output = mode ? join(web, "../target/art", mode.replace("--", "")) : pictures
const paths = await modelPaths()
// Here the models are there, which `--check` can't count on.
if (onlyNew) Object.assign(wrong, (await otherModels()).changed)

const SEASONS = {
  spring: "hexagons_medieval.png",
  summer: SUMMER,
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
    : recipes

await page.goto("http://art.test/")
await page.waitForFunction(() => window.render)
await mkdir(output, { recursive: true })
let bytes = 0
const done = []
for (const [name, parts] of Object.entries(jobs)) {
  if (onlyNew && !(name in wrong)) continue
  if (!name.includes(only)) continue
  const image =
    parts === sheets[name]
      ? await page.evaluate((job) => window.renderSheet(...job), [parts, SHEET_COLUMNS, paths, frameOf(name)])
      : await page.evaluate((job) => window.render(...job), [parts, paths, mode === "--models" ? undefined : frameOf(name)])
  const data = Buffer.from(image, "base64")
  bytes += data.length
  await writeFile(join(output, `${name}.webp`), data)
  done.push(name)
}
await browser.close()
if (!mode) await remember(done)
console.log(`${done.length} pictures, ${Math.round(bytes / 1000)} kB, in ${output}`)
