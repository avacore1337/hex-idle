import vue from "@vitejs/plugin-vue"
import { defineConfig } from "vite"

export default defineConfig({
  // Relative, so that a build works in any folder: the game page and each preview.
  base: "./",
  plugins: [vue()],
  build: { rolldownOptions: { input: ["index.html", "wiki.html"] } },
})
