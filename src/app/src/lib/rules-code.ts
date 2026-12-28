// The code of a rule set (spec 050, criteria 13 and 14; D39, D48): a version,
// one letter for each toggle in the engine's order, and a check sign.
import { optionText, rowName } from '../i18n/rules'
import { DEFAULT_RULES, ENGINE_TOGGLES, GROUPS, ROWS, type EngineToggle, type RuleValues } from './rules'

/** A new toggle or another order needs the next digit. */
export const CODE_VERSION = '1'

/** The check signs: 31 of them, a prime, without 0, 1, i, l and o. */
const SIGNS = '23456789abcdefghjkmnpqrstuvwxyz'

/** Each letter counts by its place, so a wrong letter and two swapped ones change the sign. */
function checkSign(body: string): string {
  let sum = 0
  for (let i = 0; i < body.length; i++) sum += (i + 1) * body.charCodeAt(i)
  return SIGNS[sum % SIGNS.length]
}

export function rulesCode(values: RuleValues): string {
  const body = CODE_VERSION + ENGINE_TOGGLES.map((id) => values[id]).join('')
  return body + checkSign(body)
}

export type ReadCode = { values: RuleValues } | { error: 'unreadable' | 'newer' }

/** Reads a typed or opened code. Case, spaces and dashes do not matter. */
export function readRulesCode(text: string): ReadCode {
  const code = text.toLowerCase().replace(/[\s-]/g, '')
  if (/^[2-9][a-z0-9]{10,}$/.test(code)) return { error: 'newer' }
  const body = code.slice(0, -1)
  if (code.length !== ENGINE_TOGGLES.length + 2 || code[0] !== CODE_VERSION || code.at(-1) !== checkSign(body)) return { error: 'unreadable' }
  const values = { ...DEFAULT_RULES }
  for (const [i, id] of ENGINE_TOGGLES.entries()) {
    const letter = body[i + 1]
    if (!ROWS[id].options.some((o) => o.letter === letter)) return { error: 'unreadable' }
    values[id] = letter
  }
  return { values }
}

/** A toggle that two rule sets differ in, with the labels of its options. */
export interface RuleChange {
  id: EngineToggle
  name: string
  from: string
  to: string
}

/** What would change, in the order of the screen. */
export function ruleChanges(from: RuleValues, to: RuleValues): RuleChange[] {
  return GROUPS.flatMap((g) => g.rows)
    .filter((row) => row.kind === 't0' && from[row.id as EngineToggle] !== to[row.id as EngineToggle])
    .map((row) => {
      const id = row.id as EngineToggle
      return { id, name: rowName(row), from: optionText(id, from[id]), to: optionText(id, to[id]) }
    })
}
