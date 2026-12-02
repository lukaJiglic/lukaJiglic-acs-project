// The bubble at a seat (criterion 36): its last bid or announcement.
import { t, type Key } from '../i18n'
import type { UserView } from '../engine/types'
import { kontraLabel } from './slots'

export function lastSay(view: UserView, seat: number): string | null {
  const levels = [0, 0, 0, 0, 0, 0]
  let last: string | null = null
  for (const e of view.events) {
    if (e.kind === 'kontra' && e.value !== null) {
      const said = kontraLabel(e.value, levels[e.value])
      levels[e.value]++
      if (e.seat === seat) last = said
      continue
    }
    if (e.seat !== seat) continue
    if (e.kind === 'pass') last = t('bid.pass')
    else if (e.kind === 'bid' || e.kind === 'contract') last = t(`contract.${e.value}` as Key)
    else if (e.kind === 'king') last = t(`king.${e.value}` as Key)
    else if (e.kind === 'announce') last = t(`bonus.${e.value}` as Key)
    else if (e.kind === 'barvniValat') last = t('barvniValat')
  }
  return last
}
