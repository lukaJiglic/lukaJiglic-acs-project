/// <reference types="vitest/config" />
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import { VitePWA } from 'vite-plugin-pwa'
import { BASE, pwaOptions } from './pwa.config.ts'

const pkg = JSON.parse(readFileSync(new URL('./package.json', import.meta.url), 'utf8'))
// APP_BUILD_TAG marks a second build for the update test (criterion 59).
const tag = process.env.APP_BUILD_TAG
const appVersion = tag ? `${pkg.version}+${tag}` : pkg.version
// Until the WASM module reports its own (stage a), the engine version is read here.
const cargo = readFileSync(new URL('../engine/Cargo.toml', import.meta.url), 'utf8')
const engineVersion = cargo.match(/^version\s*=\s*"([^"]+)"/m)![1]

export default defineConfig({
  base: BASE,
  plugins: [vue(), VitePWA(pwaOptions)],
  define: {
    __APP_VERSION__: JSON.stringify(appVersion),
    __ENGINE_VERSION__: JSON.stringify(engineVersion),
  },
  build: {
    outDir: process.env.APP_OUT_DIR ?? 'dist',
    emptyOutDir: true,
    target: 'es2022',
  },
  worker: { format: 'es' },
  server: {
    // The cards live in src/assets/cards, outside the app folder.
    fs: { allow: [fileURLToPath(new URL('..', import.meta.url))] },
  },
  test: {
    environment: 'happy-dom',
    include: ['tests/unit/**/*.test.ts'],
    setupFiles: ['tests/unit/setup.ts'],
  },
})
