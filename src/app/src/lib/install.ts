// The install hint (criterion 31): kept when the browser offers install.
import { computed, ref } from 'vue'

interface InstallPromptEvent extends Event {
  prompt: () => Promise<void>
}

const deferred = ref<InstallPromptEvent | null>(null)

window.addEventListener('beforeinstallprompt', (e) => {
  e.preventDefault()
  deferred.value = e as InstallPromptEvent
})
window.addEventListener('appinstalled', () => {
  deferred.value = null
})

export function useInstallPrompt() {
  return {
    available: computed(() => deferred.value !== null),
    async install(): Promise<void> {
      const e = deferred.value
      deferred.value = null
      await e?.prompt()
    },
  }
}

/** For tests: forget an offered install. */
export function resetInstallPrompt(): void {
  deferred.value = null
}
