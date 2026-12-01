// Browser tests (spec 019, reading 7): Chromium and WebKit at 360 x 800.
// The builds come first: npm run e2e:build (the app and a second build for
// the update test). The test server serves them at the Pages base path.
import { defineConfig, devices } from '@playwright/test'

export default defineConfig({
  testDir: 'tests/e2e',
  timeout: 60_000,
  fullyParallel: false,
  workers: 1,
  reporter: [['list']],
  use: {
    baseURL: 'http://127.0.0.1:4180',
    viewport: { width: 360, height: 800 },
    serviceWorkers: 'allow',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'], viewport: { width: 360, height: 800 } } },
    { name: 'webkit', use: { ...devices['Desktop Safari'], viewport: { width: 360, height: 800 } } },
  ],
  webServer: {
    command: 'node tests/e2e/server.mjs',
    url: 'http://127.0.0.1:4180/lukaJiglic-acs-project/',
    reuseExistingServer: false,
  },
})
