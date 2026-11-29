import { defineConfig, devices } from '@playwright/test'

/**
 * Browser journeys against a running ApexSSL. `scripts/e2e.sh` starts one on a fresh data
 * directory and sets APEXSSL_E2E_URL; the URL must be the server's APEXSSL_PUBLIC_URL, since
 * passkeys and the write guard are bound to that origin.
 */
export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  workers: 1,
  reporter: 'list',
  timeout: 120_000,
  use: {
    baseURL: process.env.APEXSSL_E2E_URL ?? 'http://localhost:5173',
    trace: 'retain-on-failure',
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 900 } } }],
})
