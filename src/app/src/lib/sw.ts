// Service worker registration (criteria 58, 59). A new version installs in
// the background and waits; it takes over at the next start of the app.
// No prompt, no reload (reading 13).
import { registerSW } from 'virtual:pwa-register'
import { SW_OPTIONS } from './sw-options'

export function startServiceWorker(): void {
  if (!('serviceWorker' in navigator)) return
  registerSW(SW_OPTIONS)
}
