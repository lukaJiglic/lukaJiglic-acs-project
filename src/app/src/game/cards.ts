// Cards by index (docs/encoding.md section 1): taroks I-XXI are 0-20,
// škis 21; then srce 22-29, karo 30-37, pik 38-45, križ 46-53, low to high.
import { t, type Key } from '../i18n'

const ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI', 'XII', 'XIII', 'XIV', 'XV', 'XVI',
  'XVII', 'XVIII', 'XIX', 'XX', 'XXI']
const RED_RANKS = ['4', '3', '2', '1', 'F', 'C', 'D', 'K']
const BLACK_RANKS = ['7', '8', '9', '10', 'F', 'C', 'D', 'K']

export const isTarok = (card: number): boolean => card <= 21

/** 0 srce, 1 karo, 2 pik, 3 križ; -1 for a tarok. */
export const suitOf = (card: number): number => (card <= 21 ? -1 : Math.floor((card - 22) / 8))

/** The index mark: XXI, Š, K, 10. */
export function cardMark(card: number): string {
  if (card <= 20) return ROMAN[card]
  if (card === 21) return 'Š'
  const suit = suitOf(card)
  return (suit < 2 ? RED_RANKS : BLACK_RANKS)[(card - 22) % 8]
}

/** A spoken name for screen readers and button labels. */
export function cardLabel(card: number): string {
  if (card <= 20) return t('card.tarok', { n: ROMAN[card] })
  if (card === 21) return t('card.skis')
  const mark = cardMark(card)
  const rank = /\d/.test(mark) ? mark : t(`rank.${mark}` as Key)
  return t('card.suit', { suit: t(`suit.${suitOf(card)}` as Key), rank })
}

/** D92: taroks above, suits below; each sorted high to low, suits in order srce, karo, pik, križ. */
export function sortHand(cards: number[]): { taroks: number[]; suits: number[] } {
  const taroks = cards.filter(isTarok).sort((a, b) => b - a)
  const suits = cards
    .filter((c) => !isTarok(c))
    .sort((a, b) => suitOf(a) - suitOf(b) || b - a)
  return { taroks, suits }
}

export const KINGS = [29, 37, 45, 53]

/** Each card keeps a tap strip this wide at least (criterion 38). */
export const MIN_STRIP = 26

/**
 * The hand's geometry (criterion 38): the card width and the step between
 * cards in a row of `n` cards in `width` px. At 360 × 800 the hand is 344 px
 * wide, so a row of 12 cards keeps a 26 px strip.
 */
export function handLayout(width: number, n: number): { cardW: number; step: number } {
  const cardW = Math.max(52, Math.min(68, Math.floor(width / 7)))
  if (n <= 1) return { cardW, step: cardW }
  const room = width - cardW
  return { cardW, step: Math.max(MIN_STRIP, Math.min(cardW + 4, Math.floor(room / (n - 1)))) }
}
