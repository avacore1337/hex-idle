// A page for choosing an animation, its speed and how many pictures it needs. It
// draws like render.mjs, so it looks the same as in the game.
//
//   node art/preview.mjs   on http://localhost:5175
import { readFile } from "node:fs/promises"
import { createServer } from "node:http"
import { join } from "node:path"
import { SCOUT, SCOUT_MOVES } from "./frame.mjs"
import { fileFor } from "./files.mjs"
import { modelPaths, pack } from "./made.mjs"

const PORT = 5175

/** The animations in a model, with their length in seconds. */
async function clipsIn(path) {
  const content = await readFile(join(pack, path))
  // After 12 bytes about the file comes the length of the text that describes it.
  const { animations = [], accessors } = JSON.parse(content.toString("utf8", 20, 20 + content.readUInt32LE(12)))
  return animations.map(({ name, samplers }) => ({
    name,
    seconds: Math.max(...samplers.map(({ input }) => accessors[input].max[0])),
  }))
}

const paths = await modelPaths()
const names = Object.keys(paths)
const from = (start) => names.filter((name) => name.startsWith(start)).sort()
if (!from("animations/").length) throw new Error("the models aren't there, see packs.mjs")
const clips = {}
for (const name of from("animations/")) clips[name] = await clipsIn(paths[name])
const known = { paths, clips, characters: from("adventurers/"), tools: from("tools/"), moves: SCOUT_MOVES, frame: SCOUT }

createServer(async (request, response) => {
  const { pathname } = new URL(request.url, "http://localhost")
  if (pathname === "/known.json") {
    response.writeHead(200, { "content-type": "application/json" })
    return response.end(JSON.stringify(known))
  }
  const found = await fileFor(pathname === "/" ? "/art/preview.html" : pathname)
  if (!found) return response.writeHead(404).end()
  response.writeHead(200, { "content-type": found.type })
  response.end(found.body)
}).listen(PORT, "127.0.0.1", () => console.log(`http://localhost:${PORT}`))
