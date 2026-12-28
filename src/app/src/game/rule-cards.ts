// The eleven rule cards "Pravila na karticah" (spec 028, criteria 9 and 11;
// D101): what fires each, and its text under the rules in force. The
// triggers are the table "Rule cards: triggers" of the spec. They read the
// page's state only: the view of seat 0, and the result sheet at the end.
// The texts are the user's file docs/lessons/028-texts.md.
import type { TableState } from '../engine/types'
import { english } from '../i18n'
import { LESSON_TEXTS } from '../i18n/lesson-texts'
import { LESSON_TEXTS as LESSON_TEXTS_EN } from '../i18n/lesson-texts-en'
import { cleanValues, type RuleValues } from '../lib/rules'
import { isTarok } from './cards'

/** In the order of the table: when several fire at once, the first is shown first. */
export const RULE_CARDS = [
  'klop',
  'berac',
  'kralj-v-talonu',
  'ostanek-talona',
  'kontra',
  'trula-v-stihu',
  'mondfang',
  'kralj-ultimo',
  'pagat-ultimo',
  'valat',
  'radelc',
] as const
export type RuleCardId = (typeof RULE_CARDS)[number]

const PAGAT = 0
const MOND = 20
const SKIS = 21
const KLOP = 0
const SOLO_BREZ = 8
const BARVNI_VALAT = 10
const VALAT = 11
/** Berač and odprti berač. */
const BERAC = [7, 9]
/** An announcement's value in the events. */
const SAID = { kraljUltimo: 2, pagatUltimo: 3, valat: 4 }
/** A bonus's place in the result's parts. */
const PART = { kraljUltimo: 4, pagatUltimo: 5, valat: 6 }

/** The rules of the session at the table. */
export const rulesOf = (state: TableState): RuleValues => cleanValues(state.info.rules?.values ?? {})

/**
 * The cards that one step of a deal fires, in the order of RULE_CARDS.
 * Without a state before, or with one of another deal, none.
 */
export function triggered(before: TableState | null, after: TableState): RuleCardId[] {
  if (!before || before.info.seed !== after.info.seed || before.info.deal !== after.info.deal) return []
  const a = before.view
  const b = after.view
  const events = b.events.slice(a.events.length)
  const said = (bonus: number) => events.some((e) => e.kind === 'announce' && e.value === bonus)
  const contract = a.contract !== b.contract ? b.contract : null
  const kingInTalon = (v: typeof b) => !!v.talon && v.calledKing !== null && v.talon.includes(v.calledKing)
  const result = after.isOver && !before.isOver ? after.result : null
  const written = (part: number) => !!result && result.parts.some((p) => p[part] !== 0)

  const fired = new Set<RuleCardId>()
  if (contract === KLOP) fired.add('klop')
  if (contract !== null && BERAC.includes(contract)) fired.add('berac')
  if (kingInTalon(b) && !kingInTalon(a)) fired.add('kralj-v-talonu')
  if (b.takenPacket !== null && a.takenPacket === null) fired.add('ostanek-talona')
  if (events.some((e) => e.kind === 'kontra')) fired.add('kontra')
  for (const { cards, leader, winner } of b.tricks.slice(a.tricks.length)) {
    if (!cards.includes(SKIS) || !cards.includes(MOND)) continue
    const trula = cards.includes(PAGAT)
    if (trula && (b.contract !== BARVNI_VALAT || isTarok(cards[0]))) fired.add('trula-v-stihu')
    // The contracts that charge for a lost mond; S22 b spares it where the pagat takes the trick.
    const charges = b.contract !== null && ((b.contract > KLOP && b.contract < BERAC[0]) || b.contract === SOLO_BREZ)
    const spared = rulesOf(after).S22 === 'b' && cards[(winner - leader + 4) % 4] === PAGAT
    if (charges && !spared) fired.add('mondfang')
  }
  if (said(SAID.kraljUltimo) || written(PART.kraljUltimo)) fired.add('kralj-ultimo')
  if (said(SAID.pagatUltimo) || written(PART.pagatUltimo)) fired.add('pagat-ultimo')
  if (contract === VALAT || said(SAID.valat) || written(PART.valat)) fired.add('valat')
  if (result && (result.doubled.some(Boolean) || result.radelciAfter.some((n, s) => n !== result.radelciBefore[s]))) fired.add('radelc')
  return RULE_CARDS.filter((id) => fired.has(id))
}

export interface RuleCardText {
  title: string
  sentences: string[]
}

/** Does the condition at the end of a key, "[S32=ab, S33=a]", hold? A key without one always does. */
function holds(key: string, rules: RuleValues): boolean {
  const conditions = key.match(/\[(.+)\]$/)?.[1].split(', ') ?? []
  return conditions.every((c) => {
    const [toggle, letters] = c.split('=')
    return letters.includes(rules[toggle as keyof RuleValues])
  })
}

/** A card's text under a set of rules. scripts/lesson-texts.mjs checks that exactly one variant holds. */
export function ruleCard(id: RuleCardId, rules: RuleValues): RuleCardText {
  const { naslov, ...rest } = (english() ? LESSON_TEXTS_EN : LESSON_TEXTS).Kartice[id]
  const sentences = [1, 2, 3].flatMap((n) => Object.entries(rest).filter(([key]) => key.startsWith(`stavek ${n}`) && holds(key, rules)))
  return { title: naslov, sentences: sentences.map(([, text]) => text).filter((text) => text !== '—') }
}
