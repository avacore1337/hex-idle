// The browser half of evaluation E1. See README.md for how to run it.
import { readFile } from "node:fs/promises"
import { createServer } from "node:http"
import { extname, join } from "node:path"
import { chromium } from "playwright"

const here = import.meta.dirname
const output = join(here, "../../target/e1")
const folders = { pkg: join(output, "pkg"), data: output }
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" }

const server = createServer(async (request, response) => {
  const [, folder, file] = request.url.split("/")
  if (folder === "") {
    response.setHeader("content-type", "text/html")
    response.end(`<script type="module" src="/page.js"></script>`)
    return
  }
  const path = file ? join(folders[folder] ?? here, file) : join(here, folder)
  try {
    const content = await readFile(path)
    response.setHeader("content-type", types[extname(path)] ?? "text/plain")
    response.end(content)
  } catch {
    response.statusCode = 404
    response.end()
  }
})
await new Promise((ready) => server.listen(0, "127.0.0.1", ready))

const browser = await chromium.launch()
const page = await browser.newPage()
page.on("pageerror", (error) => console.error("page error:", error.message))
await page.goto(`http://127.0.0.1:${server.address().port}/`)
await page.waitForFunction(() => window.e1)

console.log("Chromium", browser.version())
for (const name of ["stepping", "boundary", "determinism"]) {
  console.log(name, await page.evaluate((name) => window.e1[name](), name))
}
await browser.close()
server.close()
