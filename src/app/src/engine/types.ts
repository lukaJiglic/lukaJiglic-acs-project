// The shapes the binding sends as JSON (src/app/engine-wasm, serde camelCase).
// Cards are card indices 0-53, seats engine seats 0-3; the user is seat 0.

export interface EventView {
  kind:
    | 'start' | 'pass' | 'bid' | 'contract' | 'king' | 'talonShown' | 'talonTaken' | 'discardShown'
    | 'announce' | 'kontra' | 'klopTalon' | 'barvniValat' | 'handShown' | 'play'
  seat: number | null
  trick: number
  position: number
  value: number | null
}

export interface TrickView {
  leader: number
  cards: [number, number, number, number]
  winner: number
  gift: number | null
}

export type Phase =
  | 'bidding' | 'contractChoice' | 'kingCall' | 'talonPick' | 'discard' | 'announcements' | 'play' | 'over'

export interface UserView {
  phase: Phase
  toAct: number | null
  userSeat: number
  dealer: number
  forehand: number
  hand: number[]
  handSizes: [number, number, number, number]
  events: EventView[]
  declarer: number | null
  contract: number | null
  calledKing: number | null
  talon: number[] | null
  packetSize: number | null
  takenPacket: number | null
  shownDiscards: number[]
  ownDiscards: number[]
  discardsMade: number
  partner: number | null
  alone: boolean
  sides: [boolean | null, boolean | null, boolean | null, boolean | null]
  userIsPartner: boolean
  announced: (number | null)[]
  kontra: number[]
  tricks: TrickView[]
  current: { seat: number; card: number }[]
  leader: number | null
  tricksTaken: [number, number, number, number]
  radelci: [number, number, number, number]
  shownHand: number[] | null
}

export type Seats<T> = [T, T, T, T]

export interface DealResult {
  entries: Seats<number>
  /** Per seat: game, difference, trula, kralji, kralj ultimo, pagat ultimo, valat, mondfang, klop, radelc. */
  parts: Seats<number[]>
  radelciBefore: Seats<number>
  radelciAfter: Seats<number>
  declarerPoints: number
  opponentsPoints: number
  declarerWon: boolean
  /** Won on card points with 35 points plus a card, 106 thirds (D197, spec 031). */
  wonOnACard: boolean
  contract: number | null
  declarer: number | null
  partner: number | null
  announced: (number | null)[]
  kontra: number[]
  record: string
  /** Seats whose entry a radelc doubled, read from the engine. */
  doubled: Seats<boolean>
}

/** The review of a finished deal (spec 023), rebuilt by the engine from the record. */
export interface DealReview {
  result: DealResult
  dealer: number
  /** Each seat's twelve cards at the start. */
  hands: Seats<number[]>
  /** The six talon cards in the order they lay. */
  talon: number[]
  packetSize: number | null
  takenPacket: number | null
  /** All the declarer's discards, hidden ones included. */
  discards: number[]
  /** Where the talon cards not taken went. */
  talonTo: 'opponents' | 'declarer' | 'tricks'
  calledKing: number | null
  events: EventView[]
  tricks: TrickView[]
  /** The cards that count for each side at the end; empty in klop. */
  declarerPile: number[]
  opponentsPile: number[]
  /** Klop: each seat's points. */
  seatPoints: Seats<number> | null
}

export interface Settlement {
  radelci: Seats<number>
  penalty: Seats<number>
  totals: Seats<number>
}

export interface SessionInfo {
  seed: string
  level: 'random' | 'rules' | 'net'
  deal: number
  dealer: number
  totals: Seats<number>
  radelci: Seats<number>
  rows: { deal: number; entries: Seats<number>; radelciAfter: Seats<number>; contract: number | null; declarer: number | null }[]
  ended: Settlement | null
  /** The model of the level "net" (spec 022): its name and SHA-256. */
  model?: { name: string; sha256: string } | null
  /** The level net's temperature in card play, in hundredths (spec 032); null for the other levels. */
  temperature?: number | null
  /** The rules of the session (spec 036, criterion 21): the preset's name or "custom", the text form, each toggle's letter. */
  rules?: { preset: string; text: string; values: Record<string, string> }
}

/** Everything the page needs after each step. */
export interface TableState {
  view: UserView
  legal: number[]
  toAct: number
  isOver: boolean
  result: DealResult | null
  info: SessionInfo
  snapshot: string
  /** The bot action of a botStep request. */
  botMove?: { seat: number; slot: number }
}
