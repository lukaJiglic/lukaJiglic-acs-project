// The measured strength of the trained level, one line per temperature step
// (spec 022, criterion 18; spec 032, criteria 28 and 29). The numbers come
// from models/<model>/strength.json, which tools/write_strength.py writes
// from the match files; none is typed here.
import { DEFAULT_TEMPERATURE } from '../engine/protocol'
import { english, t, type Key } from '../i18n'
import { SHIPPED_STRENGTH as strength } from '../model/shipped'

export interface Step {
  /** T of card play in hundredths (D218). */
  temperature_hundredths: number
  /** The i18n key of the step's name. */
  name: string
  deals: number
  seed: number
  h: { mean: number; low: number; high: number }
  points_per_deal: { mean: number; low: number; high: number }
}

export interface Strength {
  model: string
  date: string
  steps: Step[]
}

export const STRENGTH: Strength = strength

/** The steps, strongest (lowest T) first. */
export const STEPS: readonly Step[] = [...strength.steps].sort((a, b) => a.temperature_hundredths - b.temperature_hundredths)

/** The step with this T; any other value gives the default step (D219). */
export function stepOf(hundredths: number, steps: readonly Step[] = STEPS): Step {
  return (
    steps.find((s) => s.temperature_hundredths === hundredths) ??
    steps.find((s) => s.temperature_hundredths === DEFAULT_TEMPERATURE) ??
    steps[0]
  )
}

/** The step's name. */
export function stepName(step: Step): string {
  return t(step.name as Key)
}

/** The decimal sign: 0,5 and 0.5. */
const comma = (text: string): string => (english() ? text : text.replace('.', ','))

/**
 * The shown temperature (D222): T divided by the weakest step's T, so the
 * steps read 0, 0,5 and 1. At most two decimals.
 */
export function shownTemperature(step: Step, steps: readonly Step[] = STEPS): string {
  const weakest = Math.max(...steps.map((s) => s.temperature_hundredths))
  const shown = weakest === 0 ? 0 : Math.round((step.temperature_hundredths / weakest) * 100) / 100
  return comma(String(shown))
}

/** One decimal: 3,5; a sign when asked: +3,5, −0,2. */
export function decimal(x: number, sign = false): string {
  const r = Math.round(x * 10) / 10
  const text = comma(Math.abs(r).toFixed(1))
  if (r < 0) return `−${text}`
  return sign && r > 0 ? `+${text}` : text
}

/** 10000 → "10.000", in English "10,000". */
export function thousands(n: number): string {
  return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, english() ? ',' : '.')
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']

/** 2026-12-05 → "5. 12. 2026", in English "5 Dec 2026". */
export function shownDate(iso: string): string {
  const [y, m, d] = iso.split('-').map(Number)
  return english() ? `${d} ${MONTHS[m - 1]} ${y}` : `${d}. ${m}. ${y}`
}

/** "+5,3 točke na igro proti Pravilom (5,0 do 5,6), 10.000 iger · <model>, 5. 12. 2026". */
export function stepLine(step: Step, s: Strength = STRENGTH): string {
  const p = step.points_per_deal
  return t('level.net.line', {
    points: decimal(p.mean, true),
    low: decimal(p.low),
    high: decimal(p.high),
    deals: thousands(step.deals),
    model: s.model,
    date: shownDate(s.date),
  })
}
