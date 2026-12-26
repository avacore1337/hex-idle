import vue from "@vitejs/plugin-vue"
import { defineConfig } from "vite"

// `--mode real` builds the game for players, without cheats and dev menu. Only
// the WASM is another one, and the page hides what isn't in it.
export default defineConfig(({ mode }) => ({
  // Relative, so that a build works in any folder: the game page and each preview.
  base: "./",
  plugins: [vue()],
  resolve: {
    alias: mode === "real" ? [{ find: /^.*\/pkg\//, replacement: `${import.meta.dirname}/pkg-real/` }] : [],
  },
  build: {
    outDir: mode === "real" ? "dist-real" : "dist",
    rolldownOptions: { input: ["index.html", "wiki.html"] },
  },
}))
