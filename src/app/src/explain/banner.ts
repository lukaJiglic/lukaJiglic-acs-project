// The banner of coached play (spec 026, criterion 12): one sentence on the
// agent's move and one on the user's. Templates bound to the model's
// numbers (D16); a rare move gets no number (reading 3).
import type { Judgement } from '../engine/types'
import { t } from '../i18n'
import { doing, inPoints, label } from './clauses'
import type { Verdict } from './judge'

/** The user's own move: one action, or the cards of the discard. */
export function ownMove(j: Judgement): string {
  return j.steps
    .map((s) => s.slot)
    .sort((a, b) => a - b)
    .map((slot) => label(j.explanation, slot))
    .join(', ')
}

export function banner(j: Judgement, v: Verdict): string {
  const agent = t('explain.T1', { action: doing(j.explanation) })
  const move = ownMove(j)
  const own = v.points === null ? t('coach.rare', { b: move }) : t('coach.gap', { b: move, n: inPoints(-v.points) })
  return `${agent} ${own}`
}
