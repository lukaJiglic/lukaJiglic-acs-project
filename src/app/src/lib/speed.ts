// Speed values of the table (spec 019, reading 10). Set in this one file.
export type Speed = 'hitro' | 'normalno' | 'pocasi'

export interface SpeedValues {
  /** Delay before each bot action. */
  botDelayMs: number
  /** Pause at the end of a trick; null means wait for a tap. */
  trickPauseMs: number | null
  tapToContinue: boolean
}

export const SPEEDS: Record<Speed, SpeedValues> = {
  hitro: { botDelayMs: 250, trickPauseMs: 400, tapToContinue: false },
  normalno: { botDelayMs: 600, trickPauseMs: 900, tapToContinue: false },
  pocasi: { botDelayMs: 1000, trickPauseMs: null, tapToContinue: true },
}

export const SPEED_ORDER: Speed[] = ['hitro', 'normalno', 'pocasi']
