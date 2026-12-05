// The measured strength of the trained level (spec 022, criterion 18). The
// numbers come from models/<model>/strength.json, which
// tools/write_strength.py writes from the match file; none is typed here.
import strength from '../../../../models/tarok-c1/strength.json'
import { t } from '../i18n'

export interface Strength {
  model: string
  date: string
  deals: number
  points_per_deal: { mean: number; low: number; high: number }
}

/** One decimal with a decimal comma: 3,5; a sign when asked: +3,5, −0,2. */
export function decimal(x: number, sign = false): string {
  const r = Math.round(x * 10) / 10
  const text = Math.abs(r).toFixed(1).replace('.', ',')
  if (r < 0) return `−${text}`
  return sign && r > 0 ? `+${text}` : text
}

/** 10000 → "10.000". */
export function thousands(n: number): string {
  return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '.')
}

/** 2026-12-05 → "5. 12. 2026". */
export function slovenianDate(iso: string): string {
  const [y, m, d] = iso.split('-').map(Number)
  return `${d}. ${m}. ${y}`
}

/** "+3,5 točke na igro proti Pravilom (3,2 do 3,8), 10.000 iger · tarok-c1, 5. 12. 2026". */
export function strengthLine(s: Strength = strength): string {
  const p = s.points_per_deal
  return t('level.net.line', {
    points: decimal(p.mean, true),
    low: decimal(p.low),
    high: decimal(p.high),
    deals: thousands(s.deals),
    model: s.model,
    date: slovenianDate(s.date),
  })
}
