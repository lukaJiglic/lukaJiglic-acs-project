// The local day (spec 050, criterion 7). An app that lies in the background
// over midnight shows the new day when it is looked at again.
import { onBeforeUnmount, shallowRef } from 'vue'
import { dayKey } from './single'

export function useToday() {
  const now = shallowRef(new Date())
  const look = () => {
    const at = new Date()
    if (dayKey(at) !== dayKey(now.value)) now.value = at
  }
  document.addEventListener('visibilitychange', look)
  onBeforeUnmount(() => document.removeEventListener('visibilitychange', look))
  return now
}
