// Turns the 3D models of the KayKit Medieval Hexagon Pack into the pictures in
// `web/src/art`. See README.md in this folder.
//
//   node art/render.mjs <pack folder>            renders everything
//   node art/render.mjs <pack folder> --models   an overview of all models
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises"
import { extname, join, relative } from "node:path"
import { chromium } from "@playwright/test"
import { sprites } from "./recipes.mjs"

const [pack, mode] = process.argv.slice(2)
if (!pack) throw new Error("give the folder of the KayKit pack")
const models = join(pack, "addons/kaykit_medieval_hexagon_pack/Assets/gltf")
const web = join(import.meta.dirname, "..")
const output = mode === "--models" ? join(web, "../target/art") : join(web, "src/art")

// Models are named without their folder, so find out where each one is.
const paths = {}
for (const file of await readdir(models, { recursive: true })) {
  if (file.endsWith(".gltf")) paths[file.split("/").pop().replace(".gltf", "")] = file
}

const types = { ".js": "text/javascript", ".mjs": "text/javascript", ".png": "image/png", ".gltf": "model/gltf+json" }
const folders = { models, three: join(web, "node_modules/three"), art: import.meta.dirname }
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
    const body = await readFile(path)
    await route.fulfill({ body, contentType: types[extname(path)] ?? "application/octet-stream" })
  } catch {
    await route.fulfill({ status: 404 })
  }
})
await page.goto("http://art.test/")
await page.waitForFunction(() => window.render)

const jobs =
  mode === "--models"
    ? Object.fromEntries(
        Object.keys(paths)
          .filter((name) => !/_(red|green|yellow)$|^(hex_road|hex_river|hex_coast|wall)/.test(name))
          .map((name) => [name, [["hex_grass"], [name]]]),
      )
    : sprites

await mkdir(output, { recursive: true })
let bytes = 0
for (const [name, parts] of Object.entries(jobs)) {
  const image = await page.evaluate(([parts, paths]) => window.render(parts, paths), [parts, paths])
  const data = Buffer.from(image, "base64")
  bytes += data.length
  await writeFile(join(output, `${name}.webp`), data)
}
await browser.close()
console.log(`${Object.keys(jobs).length} pictures, ${Math.round(bytes / 1000)} kB, in ${output}`)
