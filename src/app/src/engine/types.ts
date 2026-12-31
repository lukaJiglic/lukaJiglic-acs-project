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

/** A side of a deal at a real table (spec 052). */
export type ClaimSide = 'declarers' | 'opponents'
export interface Claim {
  /** Who announced it. */
  by: number | null
  /** Who made it. */
  side: ClaimSide | null
}

/** A deal as it is told at the table: `Sheet` of engine-wasm/src/calculator.rs. */
export interface CalculatorSheet {
  rules: string
  radelci: number[]
  contract: number
  declarer: number | null
  partner: number | null
  points: number | null
  onACard: boolean
  won: boolean | null
  klop: number[] | null
  trula: Claim
  kralji: Claim
  kraljUltimo: Claim
  pagatUltimo: Claim
  pagatPlayer: number | null
  valat: Claim
  kontra: number[]
  mond: number | null
}

/** Why a sheet cannot be: `Refused` there. */
export type CalculatorRefusal =
  | 'rules'
  | 'contract'
  | 'declarer'
  | 'partner'
  | 'points'
  | 'allTricks'
  | 'talon'
  | 'bonusPoints'
  | 'klopPoints'
  | 'won'
  | 'kraljUltimo'
  | 'lastTrick'
  | 'lastCard'
  | 'pagatPlayer'
  | 'kontra'
  | 'mond'
  | 'announced'
export type CalculatorAnswer = { result: DealResult } | { refused: CalculatorRefusal }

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
  /** The decision behind each row, for `explainRecord` (spec 025, criterion 8). */
  decisions: RowDecisions
  /**
   * An entered deal (spec 029): the learner's seat and the cards nobody saw.
   * Those are left out of the lists above.
   */
  entered?: { seat: number; unseen: number[] }
}

/** Indices into the record's `decisions`, beside the rows of the review. */
export interface RowDecisions {
  /**
   * One per entry of `events`. Null where no seat decided: the start, the
   * talon turned up, the klop the auction ends in, a hand laid open.
   */
  events: (number | null)[]
  /** One per card of `discards`. */
  discards: number[]
  /** Per trick its four cards, in the order of play. */
  tricks: Seats<number>[]
  /**
   * The seats that said nothing in the round of announcements, in the order
   * they spoke, each with its first decision there. Empty in klop.
   */
  silent: { seat: number; decision: number }[]
}

// ---- The explanation of one decision (spec 025): `explain` and
// `explainRecord`, from engine-wasm/src/explain.rs. All of it is read from
// what the deciding seat knows (D94). "Points" are relative points: the
// seat's entry minus the mean of the other three. Numbers are unrounded.

export interface Explanation {
  /** The index of the decision in the deal's record. Live: how many actions the deal has had. */
  decision: number
  phase: Exclude<Phase, 'over'>
  /** The seat that decides. Always 0 live. */
  seat: number
  /** Who plays the seat: the user, or a bot of this level. Null when `explainRecord` got no level. */
  level: 'user' | 'random' | 'rules' | 'net' | null
  /** The declarer, as far as the auction has named one. */
  declarer: number | null
  /** The contract, 0 (klop) to 11, once it is fixed. F2 and F3 are shown from then on. */
  contract: number | null
  /** The kontra level per target before the decision; `slotLabel` needs it. */
  kontra: number[]
  /** Every legal action, in rising slot order. */
  actions: ExplainedAction[]
  /** The agent's choice: the slot it plays at T = 0, ties broken as the bot breaks them. */
  choice: number
  /** How the card was found (spec 040). Card play with two or more legal cards only. */
  play: PlayView | null
  /**
   * Discard phase only: the cards the agent would still lay away, each its
   * choice after the ones before. The first is `choice`; mark them all.
   */
  discardChain: DiscardLink[] | null
  /**
   * The parts of the deal's estimated result, in points, in the order of
   * `DealResult.parts`. They belong to the deal, not to an action. The last,
   * radelc, is training-only: do not show it (reading 4).
   */
  value: number[]
  partner: PartnerHead
  /** The seat's role. Null until it has one. */
  role: Role | null
  teammate: Teammate
  /**
   * Per seat what this seat knows: true on the declarer's side, false an
   * opponent, null not known. All null in klop.
   */
  sides: Seats<boolean | null>
  facts: Facts
  /** `explainRecord`: the slot that was played. Null live. */
  taken: number | null
}

/**
 * How the agent's card, or its move at the talon and the discards, was found: the network proposes, then the hidden
 * cards are dealt again and every legal card is played out on `draws` hands.
 * The hands are the likelier ones of `pool`, or, with `pool` 0, dealt straight
 * from the network's guess (`guessed`) or evenly.
 */
export interface PlayView {
  /** Who decided: the network's card stayed, the points rule, or the draws. */
  decider: 'network' | 'points' | 'search'
  /** The network's most likely card. */
  network: number
  /** 0 if no draw could be made. */
  draws: number
  /** The even draws that `draws` were picked from as the likelier ones; 0 where there was no pool. */
  pool: number
  /** The hands follow the network's guess; false for even draws (klop, berač). */
  guessed: boolean
  /** On how many draws the choice did better, and worse, than the network's card. */
  better: number
  worse: number
  /** Every legal card against the choice, in rising slot order; empty without draws. */
  cards: CardAgainst[]
}

export interface CardAgainst {
  slot: number
  /** What the card would lose against the choice, in points; negative if the draws alone speak for it. */
  loss: number
  /** The standard error of `loss`. */
  error: number
  /** On how many draws this card did better, and worse, than the agent's (spec 027). */
  better: number
  worse: number
}

/**
 * `why`: what the choice depends on, and the counterfactual (spec 027), from
 * engine-wasm/src/why.rs. Computed only when the panel shows it.
 */
export interface Why {
  decision: number
  /** Cards of the deciding seat's hand. Empty where nothing can be said. */
  attribution: CardWeight[]
  /** One changed card after which the agent takes the move asked for, or null. */
  counterfactual: { out: number; into: number } | null
}

export interface CardWeight {
  card: number
  /** The network's probability of the choice with the card, and without it. */
  with: number
  without: number
}

export interface ExplainedAction {
  slot: number
  /** The policy at T = 1, 0 to 1. Over the actions it sums to 1. */
  pi: number
  /** The estimated result of the deal after this action, in points. */
  q: number
  /**
   * False only for the moves of a rule switch the network was not trained
   * with (slots 10 and 89). It never takes them: `pi` is 0 and `q` means nothing.
   */
  choosable: boolean
}

/**
 * What the agent says about an action before it is made, or about one
 * decision of a finished deal (spec 026): `judge` and `judgeRecord`, from
 * engine-wasm/src/judge.rs. The rules are in `src/explain/judge.ts`.
 */
export interface Judgement {
  /** The decision as `explain` gives it; `taken` is the slot of the first step. */
  explanation: Explanation
  /** One step; for a discard set one per card, the most likely card first. */
  steps: JudgedStep[]
  /** Discard phase: the cards the agent would lay away, rising. */
  ownSet: number[] | null
  /** Announcements: the agent says the same later in this turn. */
  sameLater: boolean
}

export interface JudgedStep {
  slot: number
  pi: number
  /** The estimated result after the action, in points. */
  q: number
  choosable: boolean
  /** What the agent does at this step. */
  choice: number
  choiceQ: number
  /** A discard against the agent's on the same dealt hands (spec 047); null for the agent's own card and without a search. */
  against: CardAgainst | null
}

export interface DiscardLink {
  card: number
  /** The policy of this card after the cards before it. */
  pi: number
}

/**
 * The partner head. Its four classes: no partner, then the seats one, two
 * and three places after the deciding seat.
 */
export interface PartnerHead {
  /** The head's raw outputs (logits). */
  raw: Seats<number>
  /** Their softmax over all four classes. For shares of the possible seats divide by those seats' sum. */
  p: Seats<number>
  /** The seats that can still be the one teammate, as G8 was measured; in the order of the classes. */
  possible: number[]
}

/** `partner` is the called partner; `noTeams` is klop. */
export type Role = 'declarer' | 'partner' | 'opponent' | 'noTeams'

/** What the seat knows about its one teammate. `public`: all four seats know it. */
export type Teammate =
  /** Before the contract is fixed, and before the king is called where one is. */
  | { kind: 'notFixed' }
  | { kind: 'noTeams' }
  /** The declarer plays alone. `public` false: this seat is the declarer and holds the called king. */
  | { kind: 'alone'; public: boolean }
  /** This seat. `public` false: this seat is the called partner, and only it knows. */
  | { kind: 'seat'; seat: number; public: boolean }
  /** A king is called and this seat does not know its teammate: P1. */
  | { kind: 'hidden' }

/** Where a trula card is, as far as the seat knows. */
export type TrulaPlace =
  | 'hand'
  | 'played'
  /** Discarded, in the seat's knowledge: its own discards and the taroks shown. */
  | 'laidAway'
  /** In the open talon and not taken, or given to a trick in klop. */
  | 'talon'
  /** Not seen, or taken from the open talon by another seat. */
  | 'out'

/** Counted from the seat's view, not guessed by the network (reading 5). */
export interface Facts {
  /** Taroks whose place is `out`. */
  taroksOut: number
  pagat: TrulaPlace
  mond: TrulaPlace
  skis: TrulaPlace
}

/** A deal of a lesson so far, from the learner's seat (spec 028). */
export interface LessonState {
  view: UserView
  /** Empty when another seat is to act. */
  legal: number[]
  /** The index of the decision to come. */
  decision: number
  facts: Facts
  isOver: boolean
}

/** The agent's word on the learner's answer, and the move the deal goes on with (D320). */
export interface LessonAnswer {
  judgement: Judgement
  /** Null at a hand of the bidding practice (spec 051): no move is stored there. */
  stored: number | null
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
  rows: {
    deal: number
    entries: Seats<number>
    radelciAfter: Seats<number>
    contract: number | null
    declarer: number | null
    /** Hints asked in the deal: above 0 it was played "s pomočjo" (spec 025, criterion 20). */
    hints?: number
    /** Coached play (spec 026, criterion 18): decisions the coach stopped at, and of those the moves taken back. */
    stops?: number
    takenBack?: number
  }[]
  /** Hints asked in the current deal. */
  hints?: number
  /** A coached session's strictness; null otherwise (spec 026, criterion 18). */
  coach?: 'mild' | 'medium' | 'strict' | null
  /** The coach's stops and the moves taken back in the current deal. */
  stops?: number
  takenBack?: number
  ended: Settlement | null
  /** The model of the level "net" (spec 022): its name and SHA-256. */
  model?: { name: string; sha256: string } | null
  /** The level net's temperature in card play, in hundredths (spec 032); null for the other levels. */
  temperature?: number | null
  /** The rules of the session (spec 036, criterion 21): the preset's name or "custom", the text form, each toggle's letter. */
  rules?: { preset: string; text: string; values: Record<string, string> }
  /** A single deal, not a session of deals (spec 050). */
  single?: boolean
}

/** What a single deal starts from (spec 050, reading 1). */
export interface SingleDeal {
  /** The seed of the cards, a decimal string of 64 bits, as a record names it. */
  cards: string
  dealer: number
  radelci: number[]
  level: 'random' | 'rules' | 'net'
  /** The level net's temperature in hundredths; 0 without it. */
  temperature?: number
  /** The text form; without it the Default. */
  rules?: string
  /** Moves already made, from the first bid on. */
  moves?: number[]
}

/** The agent in the user's seat of a single deal (spec 050, criterion 8). */
export interface AgentDealState {
  over: boolean
  /** What each seat writes, once it is over. */
  entries: Seats<number> | null
}

// ---- The adviser (spec 029), from engine-wasm/src/adviser.rs. The learner
// is seat 0. The stand-in deal behind it never leaves the module.

/** What can be entered. A discard of the learner is an `act`, one per card. */
export type AdviserEntry =
  | { kind: 'act'; seat: number; slot: number }
  /** A talon card that is turned up, in packet order; in klop the one of the trick just taken. */
  | { kind: 'talon'; card: number }
  /** A tarok another declarer shows as a discard. */
  | { kind: 'shown'; card: number }
  | { kind: 'noMoreShown' }
  /** A card of the open hand in odprti berač. */
  | { kind: 'open'; card: number }

/** Why an entry was not taken. `entries` are indices into the deal's entries. */
export type AdviserRefusal =
  | { kind: 'notNow' }
  | { kind: 'outOfTurn'; seat: number }
  /** The rules do not allow it. */
  | { kind: 'notLegal'; entries: number[] }
  /** No deal fits it and these entries; `ownHand`: the learner's cards are part of the reason. */
  | { kind: 'contradicts'; entries: number[]; ownHand: boolean }
  /** No deal was found in time. This says nothing about the entry. */
  | { kind: 'notFound' }

/** What has to be entered next. */
export type AdviserTurn =
  | { kind: 'hand' }
  | { kind: 'act'; seat: number }
  | { kind: 'talon'; index: number }
  | { kind: 'shown'; declarer: number; left: number }
  | { kind: 'open'; declarer: number; left: number }
  | { kind: 'over' }

export interface AdviserState {
  deal: number
  dealer: number
  /** The radelci at the start of this deal. */
  radelci: Seats<number>
  turn: AdviserTurn
  /** What the learner's seat knows; null before the hand is entered. */
  view: UserView | null
  entries: AdviserEntry[]
  /** The cards entered so far at this turn. At `hand`, the hand entered before an undo. */
  up: number[]
  /** What fits next: slots of the seat to act, or cards. */
  slots: number[]
  cards: number[]
  noMoreShown: boolean
  result: DealResult | null
  /** The finished deals, the open one's result included. */
  totals: Seats<number>
  rows: { deal: number; entries: Seats<number>; radelciAfter: Seats<number>; contract: number | null; declarer: number | null }[]
  ended: Settlement | null
  /** The text form of the rules. */
  rules: string
  snapshot: string
}

/** The answer to `adviserEnter`: how many entries were taken, and why the next was not. */
export interface AdviserAnswer {
  state: AdviserState
  taken: number
  refusal: AdviserRefusal | null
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
