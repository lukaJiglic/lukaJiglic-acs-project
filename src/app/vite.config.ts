/// <reference types="vitest/config" />
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import { VitePWA } from 'vite-plugin-pwa'
import { BASE, pwaOptions } from './pwa.config.ts'
import { shippedCheck } from './shipped-check.ts'

const pkg = JSON.parse(readFileSync(new URL('./package.json', import.meta.url), 'utf8'))
// APP_BUILD_TAG marks a second build for the update test (criterion 59).
const tag = process.env.APP_BUILD_TAG
const appVersion = tag ? `${pkg.version}+${tag}` : pkg.version

export default defineConfig({
  base: BASE,
  plugins: [shippedCheck(), vue(), VitePWA(pwaOptions)],
  define: {
    __APP_VERSION__: JSON.stringify(appVersion),
  },
  build: {
    outDir: process.env.APP_OUT_DIR ?? 'dist',
    emptyOutDir: true,
    target: 'es2022',
  },
  worker: { format: 'es' },
  server: {
    // The cards live in src/assets/cards and the weights in models/, outside
    // the app folder. Only those trees, not the whole repository.
    fs: {
      allow: [fileURLToPath(new URL('..', import.meta.url)), fileURLToPath(new URL('../../models', import.meta.url))],
    },
  },
  test: {
    environment: 'happy-dom',
    // A test that hangs still ends. The criteria on time measure for themselves.
    testTimeout: 20_000,
    include: ['tests/unit/**/*.test.ts'],
    setupFiles: ['tests/unit/setup.ts'],
  },
})
