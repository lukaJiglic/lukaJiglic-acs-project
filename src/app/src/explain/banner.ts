// The banner of coached play (spec 026, criterion 12): one sentence on the
// agent's move and one on the user's. Templates bound to the model's
// numbers (D16); a rare move gets no number (reading 3), and card play
// gets the grade's word (D318). Where the agent left the network's move, a
// sentence between the two says why (spec 040, criterion 11; spec 047).
import type { Judgement } from '../engine/types'
import { t } from '../i18n'
import { doing, inPoints, ownMove, searchClause } from './clauses'
import { gradeWord } from './grades'
import type { Verdict } from './judge'

function ownText(b: string, v: Verdict): string {
  if (v.kind === 'unjudged') return t('coach.unjudged', { b })
  if (v.rare) return t('coach.rare', { b })
  // Only the adviser shows these (spec 029, reading 4): the coach never stops them.
  if (v.grade === 'best') return t('coach.close', { b })
  return v.points === null ? t('coach.graded', { b, grade: gradeWord(v) }) : t('coach.gap', { b, n: inPoints(-v.points) })
}

/** The feedback of a lesson (spec 028, criterion 6): the agent's move, and what the rules say about the learner's. */
export function answerText(j: Judgement, v: Verdict): string {
  const agent = t('explain.T1', { action: doing(j.explanation) })
  return `${agent} ${v.kind === 'same' ? t('lesson.same') : ownText(ownMove(j), v)}`
}

export function banner(j: Judgement, v: Verdict): string {
  const agent = t('explain.T1', { action: doing(j.explanation) })
  const how = searchClause(j.explanation)
  return [agent, how && t(how.key, how.params), ownText(ownMove(j), v)].filter(Boolean).join(' ')
}
