// The words of the grades (spec 026, criteria 20 to 22). The rules are in
// judge.ts; here are only their texts.
import type { InjectionKey, Ref } from 'vue'
import { t, type Key } from '../i18n'
import { ownMove } from './banner'
import { inPoints } from './clauses'
import type { Grade, Graded, Verdict } from './judge'

/** The signs of a game's notation: a tick, a doubt, one or two question marks. */
const SIGNS: Record<Grade, string> = { best: '✓', good: '+', inaccuracy: '?!', mistake: '?', blunder: '??' }

export const gradeSign = (v: Verdict): string => (v.grade ? SIGNS[v.grade] : '–')

/** The grade's word; a rare move says so, since it has no number (reading 3). */
export function gradeWord(v: Verdict): string {
  if (v.kind === 'unjudged') return t('grade.unjudged')
  const word = v.grade ? t(`grade.${v.grade}` as Key) : ''
  if (!v.rare) return word
  return word ? `${word}, ${t('grade.rare')}` : t('grade.rare')
}

/** "−12 točk", or nothing where no number belongs. */
export const lossText = (v: Verdict): string => (v.points ? inPoints(-v.points) : '')

/** "pik kralj: napaka, redka poteza": a key moment's line. */
export function momentText(g: Graded): string {
  const loss = lossText(g.verdict)
  return `${ownMove(g.judgement)}: ${gradeWord(g.verdict)}${loss ? `, ${loss}` : ''}`
}

/** The graded decisions of the review on screen, by their index in the record. */
export const GRADES_KEY: InjectionKey<Ref<Map<number, Graded>>> = Symbol('grades')
