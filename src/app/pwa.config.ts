// The PWA options (spec 019, criteria 57 to 59). Kept apart from
// vite.config.ts so the tests can read them.
import type { ManifestOptions, VitePWAOptions } from 'vite-plugin-pwa'

/** The GitHub Pages address: https://lukajiglic.github.io/lukaJiglic-acs-project/ */
export const BASE = '/lukaJiglic-acs-project/'

// The same values as --carbon and --cream in src/styles/tokens.css (a test checks).
const CARBON = '#231f1b'
const CREAM = '#f5efe4'

export const manifest: Partial<ManifestOptions> = {
  name: 'Tarok trener',
  short_name: 'Tarok trener',
  description: 'Slovenski tarok proti botom.',
  lang: 'sl',
  start_url: BASE,
  scope: BASE,
  display: 'standalone',
  orientation: 'portrait',
  theme_color: CARBON,
  background_color: CREAM,
  icons: [
    { src: 'icons/icon-192.png', sizes: '192x192', type: 'image/png' },
    { src: 'icons/icon-512.png', sizes: '512x512', type: 'image/png' },
    { src: 'icons/icon-maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
  ],
}

export const pwaOptions: Partial<VitePWAOptions> = {
  // "prompt" without a prompt: a new service worker installs and waits until
  // every page of the app is closed. It takes over at the next start (criterion 59).
  registerType: 'prompt',
  injectRegister: false,
  manifest,
  includeAssets: ['icons/apple-touch-icon.png'],
  workbox: {
    // The released weights are precached with the app (spec 022, criterion 16; D53, D64).
    globPatterns: ['**/*.{js,css,html,wasm,woff2,png,svg,webmanifest,safetensors}'],
    navigateFallback: 'index.html',
    cleanupOutdatedCaches: true,
    maximumFileSizeToCacheInBytes: 16 * 1024 * 1024,
  },
}
