// The adviser's entries in words (spec 029): what was entered, and where in
// the deal. Templates only (D16).
import { t, type Key } from '../i18n'
import type { AdviserEntry } from '../engine/types'
import { cardLabel } from './cards'
import { SLOT, slotCard, slotGroup, slotLabel } from './slots'

const isPlay = (e: AdviserEntry) => e.kind === 'act' && slotGroup(e.slot) === 'play'
const isOwnDiscard = (e: AdviserEntry | undefined) => e?.kind === 'act' && e.seat === 0 && slotGroup(e.slot) === 'discard'

/** The level of a kontra's target before entry `k`. */
function kontraLevel(entries: readonly AdviserEntry[], k: number): number {
  const e = entries[k]
  return entries.slice(0, k).filter((x) => x.kind === 'act' && e.kind === 'act' && x.slot === e.slot).length
}

/** "Levi: pik kralj". */
export function entryText(entries: readonly AdviserEntry[], k: number): string {
  const e = entries[k]
  if (e.kind === 'talon') return t('adviser.entry.talon', { x: cardLabel(e.card) })
  if (e.kind === 'shown') return t('adviser.entry.shown', { x: cardLabel(e.card) })
  if (e.kind === 'open') return t('adviser.entry.open', { x: cardLabel(e.card) })
  if (e.kind === 'noMoreShown') return t('adviser.noMoreShown')
  const seat = t(`seat.${e.seat}` as Key)
  const group = slotGroup(e.slot)
  if (group === 'discard') return t('adviser.entry.discard', { seat, x: cardLabel(slotCard(e.slot)) })
  if (e.slot === SLOT.done) {
    const before = entries[k - 1]
    const spoke = before?.kind === 'act' && before.seat === e.seat && ['announce', 'kontra', 'barvniValat'].includes(slotGroup(before.slot))
    return t('adviser.entry.act', { seat, x: t(spoke ? 'announce.done' : 'announce.none') })
  }
  return t('adviser.entry.act', { seat, x: slotLabel(e.slot, group === 'kontra' ? kontraLevel(entries, k) : 0) })
}

/** "3. štih", or the phase before the first card. */
export function entryPlace(entries: readonly AdviserEntry[], k: number): string {
  const e = entries[k]
  const before = entries.slice(0, k).filter(isPlay).length
  if (isPlay(e)) return t('adviser.place.trick', { n: Math.floor(before / 4) + 1 })
  // Klop's talon card and the open hand come after a trick.
  if (before > 0) return t('adviser.place.trick', { n: Math.ceil(before / 4) })
  if (e.kind !== 'act') return t('adviser.place.talon')
  const group = slotGroup(e.slot)
  if (group === 'bid' || group === 'king') return t('adviser.place.bidding')
  if (group === 'packet' || group === 'discard') return t('adviser.place.talon')
  return t('adviser.place.announcements')
}

/** Where the group of entry `k` starts: the learner's discards are one entry on screen. */
export function groupStart(entries: readonly AdviserEntry[], k: number): number {
  let at = k
  if (isOwnDiscard(entries[k])) while (isOwnDiscard(entries[at - 1])) at--
  return at
}

/** The entries as the learner made them, from `k` on: own discards together. */
export function groupAt(entries: readonly AdviserEntry[], k: number): AdviserEntry[] {
  let end = k + 1
  if (isOwnDiscard(entries[k])) while (isOwnDiscard(entries[end])) end++
  return entries.slice(k, end)
}

/** The text of a whole group: "Ti: založeno karo dama, pik 7". */
export function groupText(entries: readonly AdviserEntry[], k: number): string {
  const group = groupAt(entries, k)
  const first = group[0]
  if (first.kind !== 'act' || group.length === 1) return entryText(entries, k)
  return t('adviser.entry.discard', {
    seat: t(`seat.${first.seat}` as Key),
    x: group.map((e) => (e.kind === 'act' ? cardLabel(slotCard(e.slot)) : '')).join(', '),
  })
}
