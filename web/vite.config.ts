import { execFileSync } from "node:child_process"
import vue from "@vitejs/plugin-vue"
import { defineConfig } from "vite"
import { start } from "./start.mjs"

function currentBranch() {
  try {
    const args = ["rev-parse", "--abbrev-ref", "HEAD"]
    return execFileSync("git", args, { cwd: import.meta.dirname, encoding: "utf8" }).trim()
  } catch {
    return "main"
  }
}

/** The tests always begin with a new game. */
function usesStart(mode: string) {
  if (mode === "real" || process.env.NO_START) return false
  const branch = currentBranch()
  return branch !== "main" && branch === start.branch
}

// `--mode real` builds the game for players, without cheats and dev menu. Only
// the WASM is another one, and the page hides what isn't in it.
export default defineConfig(({ mode }) => ({
  // Relative, so that a build works in any folder: the game page and each preview.
  base: "./",
  plugins: [vue()],
  define: { "import.meta.env.START": JSON.stringify(usesStart(mode) ? start : null) },
  resolve: {
    alias: mode === "real" ? [{ find: /^.*\/pkg\//, replacement: `${import.meta.dirname}/pkg-real/` }] : [],
  },
  build: {
    outDir: mode === "real" ? "dist-real" : "dist",
    rolldownOptions: { input: ["index.html", "wiki.html"] },
  },
}))
