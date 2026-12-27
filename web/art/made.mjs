// Remembers in `made.json` what each picture was made of, so that `verify`
// notices when a recipe has changed but its picture hasn't. The models aren't in
// git, so there it also says which versions of them were used.
import { createHash } from "node:crypto"
import { existsSync } from "node:fs"
import { readFile, readdir, writeFile } from "node:fs/promises"
import { dirname, join } from "node:path"
import { PIXELS, SHEET_COLUMNS, TILT, frameOf } from "./frame.mjs"
import { sheets, sprites } from "./recipes.mjs"

export const pack = join(import.meta.dirname, "pack")
export const pictures = join(import.meta.dirname, "../src/art")
export const recipes = { ...sprites, ...sheets }
/** The colours of the Hexagon pack that the game uses. */
export const SUMMER = "hexagons_medieval_Summer.png"

const file = join(import.meta.dirname, "made.json")
const hash = (content) => createHash("sha256").update(content).digest("hex").slice(0, 16)

/** Where each model is, by name. Those of the other packs start with the pack,
 * such as `tools/axe`. */
export async function modelPaths() {
  const paths = {}
  if (!existsSync(pack)) return paths
  for (const file of await readdir(pack, { recursive: true })) {
    if (!/\.(gltf|glb)$/.test(file)) continue
    const [from] = file.split("/")
    const name = file.split("/").pop().replace(/(\.gltf|\.glb)+$/, "")
    paths[from === "hexagon" ? name : `${from}/${name}`] = file
  }
  return paths
}

/** The models in a picture, also those for animations and in somebody's hand. */
function modelsIn(recipe) {
  return recipe
    .flat(Infinity)
    .flatMap((part) => (typeof part === "string" ? [part] : [part.pose?.clip.split(":")[0], part.holds]))
    .filter((name) => name && name !== "nugget" && name !== "shadow")
}

/** Of a model with everything that belongs to it, or `null` if it isn't there. */
async function modelHash(path) {
  if (!path) return null
  const content = await readFile(join(pack, path))
  if (path.endsWith(".glb")) return hash(content)
  const { buffers = [], images = [] } = JSON.parse(content)
  const others = [...buffers, ...images].map(({ uri }) => {
    // All seasons have the same models. See render.mjs.
    if (uri.endsWith("hexagons_medieval.png")) return join(pack, "hexagon/Textures", SUMMER)
    return join(pack, dirname(path), decodeURIComponent(uri))
  })
  if (!others.every(existsSync)) return null
  return hash(Buffer.concat([content, ...(await Promise.all(others.map((other) => readFile(other))))]))
}

/** Of all models in each picture together, or the names of those that aren't there. */
async function modelHashes() {
  const paths = await modelPaths()
  const hashes = new Map()
  const found = {}
  for (const [name, recipe] of Object.entries(recipes)) {
    const models = [...new Set(modelsIn(recipe))].sort()
    for (const model of models) if (!hashes.has(model)) hashes.set(model, await modelHash(paths[model]))
    const missing = models.filter((model) => !hashes.get(model))
    found[name] = missing.length ? { missing } : { all: hash(models.map((model) => hashes.get(model)).join()) }
  }
  return found
}

/** Changes with everything in git that decides how a picture looks. */
async function recipeHashes() {
  const lock = JSON.parse(await readFile(join(import.meta.dirname, "../package-lock.json")))
  const same = [await readFile(join(import.meta.dirname, "page.js"), "utf8"), lock.packages["node_modules/three"].version, PIXELS, TILT]
  // Another version of Node may round the last digits in its own way.
  const round = (_, value) => (typeof value === "number" ? Number(value.toFixed(6)) : value)
  return Object.fromEntries(
    Object.entries(recipes).map(([name, recipe]) => {
      const all = [...same, frameOf(name), name in sheets ? SHEET_COLUMNS : 1, recipe]
      return [name, hash(JSON.stringify(all, round))]
    }),
  )
}

async function read() {
  return existsSync(file) ? JSON.parse(await readFile(file, "utf8")) : { pictures: {} }
}

/** What is wrong with the pictures, by name. Doesn't need the models. */
export async function problems() {
  const [made, now] = [await read(), await recipeHashes()]
  const found = {}
  for (const [name, recipe] of Object.entries(now)) {
    const picture = join(pictures, `${name}.webp`)
    const before = made.pictures[name]
    if (!existsSync(picture)) found[name] = "doesn't exist"
    else if (before?.recipe !== recipe) found[name] = "is older than its recipe"
    else if (before.picture !== hash(await readFile(picture))) found[name] = "isn't the one that was made"
  }
  for (const name of await readdir(pictures)) {
    if (!(name.replace(/\.webp$/, "") in now)) found[name] = "has no recipe"
  }
  return found
}

/** Models that aren't there or not complete, and pictures that were made of other
 * versions. */
export async function otherModels() {
  const [made, now] = [await read(), await modelHashes()]
  const [missing, changed] = [{}, {}]
  for (const [name, models] of Object.entries(now)) {
    for (const model of models.missing ?? []) missing[model] = "is missing or not complete"
    const before = made.pictures[name]?.models
    if (models.all && before && before !== models.all) changed[name] = "was made of other models"
  }
  return { missing, changed }
}

/** After these pictures were rendered. */
export async function remember(names) {
  const [made, now, models] = [await read(), await recipeHashes(), await modelHashes()]
  for (const name of names) {
    const picture = hash(await readFile(join(pictures, `${name}.webp`)))
    made.pictures[name] = { recipe: now[name], models: models[name].all, picture }
  }
  // A line for each, so that git shows what changed.
  const lines = Object.keys(made.pictures)
    .filter((name) => name in now)
    .sort()
    .map((name) => `    ${JSON.stringify(name)}: ${JSON.stringify(made.pictures[name])}`)
  await writeFile(file, `{\n  "pictures": {\n${lines.join(",\n")}\n  }\n}\n`)
}

/** Such as "  scout-foot is older than its recipe". Not all, if there are many. */
export function list(found) {
  const lines = Object.entries(found).map(([name, what]) => `  ${name} ${what}`)
  return [...lines.slice(0, 15), ...(lines.length > 15 ? [`  and ${lines.length - 15} more`] : [])].join("\n")
}
