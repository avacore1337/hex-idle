import { defineConfig, devices } from "@playwright/test"

const port = 5199

export default defineConfig({
  testDir: "./tests",
  fullyParallel: true,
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
  webServer: {
    // Vite allows one server per project, but yours may be open too.
    command: `npx vite --port ${port} --strictPort --bypass-lock`,
    url: `http://localhost:${port}`,
  },
})
