import { defineConfig, devices } from "@playwright/test"

// Each copy of the repo has its own port, so that two can be tested at once.
const folder = [...import.meta.dirname].reduce((sum, char) => (sum * 31 + char.charCodeAt(0)) % 800, 0)
const port = 5200 + folder
export const realPort = port + 1000

export default defineConfig({
  testDir: "./tests",
  fullyParallel: true,
  // GitHub's computers have no graphics card and few cores. Two maps drawn at
  // the same time are so slow there that clicks time out.
  workers: process.env.CI ? 1 : undefined,
  reporter: "list",
  // Everything here is instant, so a missing button should fail quickly.
  timeout: 15_000,
  use: { baseURL: `http://localhost:${port}`, actionTimeout: 3000 },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"], viewport: { width: 1500, height: 900 } },
    },
  ],
  webServer: [
    {
      // Vite allows one server per project, but yours may be open too.
      command: `npx vite --port ${port} --strictPort --bypass-lock`,
      env: { NO_START: "yes" },
      url: `http://localhost:${port}`,
    },
    {
      // The game for players, from `npm run real`. For real-build.spec.ts.
      command: `npx vite preview --mode real --port ${realPort} --strictPort`,
      url: `http://localhost:${realPort}`,
    },
  ],
})
