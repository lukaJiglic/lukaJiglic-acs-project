// "Izbriši vse podatke" (spec 050, criterion 16). The app's files and the
// model's weights are in the service worker's cache and stay.
import { eraseStored } from './storage'

/** Every key of the app in localStorage begins with this. */
const OURS = 'tarok.'

/** `stored`: false when IndexedDB does not work here, so nothing is kept in it. */
export async function eraseAll(stored: boolean): Promise<void> {
  try {
    if (stored) await eraseStored()
  } finally {
    for (const key of Object.keys(localStorage)) if (key.startsWith(OURS)) localStorage.removeItem(key)
  }
}
