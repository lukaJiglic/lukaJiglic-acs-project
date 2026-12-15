// The measured quality of the network's signals (spec 024), as the panel
// shows it (spec 025: M1, M2 and T9). Read from models/<model>/signals.json,
// which src/train/tarok_train/signals.py writes. The build check reads the
// file by the same function, so a field missing here stops the build.
import type { Phase } from '../engine/types'

/** How often the partner head names the right seat (G8), for one role. */
export interface PartnerAccuracy {
  /** The share of decisions, 0 to 1. */
  accuracy: number
  decisions: number
  deals: number
}

export interface ModelSignals {
  /** Null for a role that was not measured. The called partner never is: it knows. */
  partner: { declarer: PartnerAccuracy | null; opponent: PartnerAccuracy | null }
  /** The mean absolute error of Q of the action taken (G10), in relative points, by phase. */
  qError: Record<Exclude<Phase, 'over'>, number>
}

function at(file: unknown, path: string[]): unknown {
  let v = file
  path.forEach((key, i) => {
    if (typeof v !== 'object' || v === null || !(key in v)) {
      throw new Error(`signals.json lacks ${path.slice(0, i + 1).join('.')}`)
    }
    v = (v as Record<string, unknown>)[key]
  })
  return v
}

function number(file: unknown, ...path: string[]): number {
  const v = at(file, path)
  if (typeof v !== 'number' || !Number.isFinite(v)) throw new Error(`signals.json: ${path.join('.')} is not a number`)
  return v
}

/** The fields the panel uses. Throws on the first that is missing. */
export function readSignals(file: unknown): ModelSignals {
  const role = (name: string): PartnerAccuracy | null => {
    // A role without a decision is written as {"n": 0}.
    if ((at(file, ['g8', name]) as { n?: unknown } | null)?.n === 0) return null
    return {
      accuracy: number(file, 'g8', name, 'accuracy', 'value'),
      decisions: number(file, 'g8', name, 'decisions'),
      deals: number(file, 'g8', name, 'deals'),
    }
  }
  const mae = (phase: string) => number(file, 'g10', 'q_taken', 'per_phase', phase, 'mae', 'value')
  return {
    partner: { declarer: role('declarer'), opponent: role('opponent') },
    qError: {
      bidding: mae('bidding'),
      contractChoice: mae('contract choice'),
      kingCall: mae('king call'),
      talonPick: mae('talon pick'),
      discard: mae('discard'),
      announcements: mae('announcements'),
      play: mae('play'),
    },
  }
}
