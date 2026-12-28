// The bubble at a seat (criterion 36): its last bid or announcement.
import { t, type Key } from '../i18n'
import type { UserView } from '../engine/types'
import { kontraLabel } from './slots'

/** Everything said so far, in order. */
export function says(view: UserView): { seat: number; text: string }[] {
  const levels = [0, 0, 0, 0, 0, 0]
  const out: { seat: number; text: string }[] = []
  for (const e of view.events) {
    let text: string | null = null
    if (e.kind === 'kontra' && e.value !== null) text = kontraLabel(e.value, levels[e.value]++)
    else if (e.kind === 'pass') text = t('bid.pass')
    else if (e.kind === 'bid' || e.kind === 'contract') text = t(`contract.${e.value}` as Key)
    else if (e.kind === 'king') text = t(`king.${e.value}` as Key)
    else if (e.kind === 'announce') text = t(`bonus.${e.value}` as Key)
    else if (e.kind === 'barvniValat') text = t('barvniValat')
    if (text !== null && e.seat !== null) out.push({ seat: e.seat, text })
  }
  return out
}

export function lastSay(view: UserView, seat: number): string | null {
  return says(view).findLast((s) => s.seat === seat)?.text ?? null
}
