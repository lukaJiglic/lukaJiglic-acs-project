// The 160 action slots (docs/encoding.md section 5) and their labels.
// The app holds no rule: which slots are legal always comes from the engine.
import { t, type Key } from '../i18n'
import { cardLabel } from './cards'

export type SlotGroup = 'bid' | 'king' | 'packet' | 'discard' | 'announce' | 'kontra' | 'done' | 'barvniValat' | 'play' | 'none'

export const SLOT = {
  pass: 0,
  bid: (contract: number) => 1 + contract,
  king: (suit: number) => 13 + suit,
  packet: (packet: number) => 17 + packet,
  discard: (card: number) => 23 + card,
  announce: (bonus: number) => 77 + bonus,
  kontra: (target: number) => 82 + target,
  done: 88,
  barvniValat: 89,
  play: (card: number) => 90 + card,
}

export function slotGroup(slot: number): SlotGroup {
  if (slot <= 12) return 'bid'
  if (slot <= 16) return 'king'
  if (slot <= 22) return 'packet'
  if (slot <= 76) return 'discard'
  if (slot <= 81) return 'announce'
  if (slot <= 87) return 'kontra'
  if (slot === 88) return 'done'
  if (slot === 89) return 'barvniValat'
  if (slot <= 143) return 'play'
  return 'none'
}

/** The card of a discard or play slot. */
export function slotCard(slot: number): number {
  return slotGroup(slot) === 'discard' ? slot - 23 : slot - 90
}

/** The label of a kontra raising `target` from `level` (0 none … 3 sub). */
export function kontraLabel(target: number, level: number): string {
  return t('kontraLine', { level: t(`kontra.${Math.min(level, 3)}` as Key), target: t(`target.${target}` as Key) })
}

/** The button text of a slot. For a kontra, `level` is the target's current level. */
export function slotLabel(slot: number, level = 0): string {
  switch (slotGroup(slot)) {
    case 'bid':
      return slot === 0 ? t('bid.pass') : t(`contract.${slot - 1}` as Key)
    case 'king':
      return t(`king.${slot - 13}` as Key)
    case 'packet':
      return t('packet', { n: slot - 16 })
    case 'announce':
      return t(`bonus.${slot - 77}` as Key)
    case 'kontra':
      return kontraLabel(slot - 82, level)
    case 'done':
      return t('announce.none')
    case 'barvniValat':
      return t('barvniValat')
    case 'discard':
    case 'play':
      return cardLabel(slotCard(slot))
    default:
      return String(slot)
  }
}
