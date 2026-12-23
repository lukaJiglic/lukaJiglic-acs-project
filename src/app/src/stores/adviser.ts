// "Svetovalec" (spec 029): an evening at a real table. One store for this
// concern. The rules, the open deal and its stand-in live in the worker;
// here is what the page shows, the learner's intended move, a correction
// under way, and the stored form.
import { defineStore } from 'pinia'
import { EngineError } from '../engine/client'
import type { RequestBody } from '../engine/protocol'
import type { AdviserAnswer, AdviserEntry, AdviserRefusal, AdviserState, Judgement, Why } from '../engine/types'
import { verdict, type Verdict } from '../explain/judge'
import { groupAt, groupStart } from '../game/entries'
import { SLOT, slotCard, slotGroup } from '../game/slots'
import { seatNames, type Key } from '../i18n'
import { idbEvenings, type Correction, type EveningStore, type StoredEvening } from '../lib/storage'
import { useGameStore, type ReviewOutcome } from './game'

/** The learner's intended move beside the agent's. Nothing is entered yet (D17). */
export interface Asked {
  slots: number[]
  judgement: Judgement
  verdict: Verdict
  why: boolean
}

/** What the engine did not take, and why. */
export interface Refused {
  entries: AdviserEntry[]
  why: AdviserRefusal
}

/** The setup of A-1, kept while the learner looks at the rules. */
const freshSetup = () => ({ dealer: null as number | null, names: ['', '', ''], radelci: [0, 0, 0, 0] })

/** The setup outlives a reload too (criterion 11). */
const SETUP = 'tarok.adviserSetup'
function storedSetup(): ReturnType<typeof freshSetup> {
  try {
    const s = JSON.parse(localStorage.getItem(SETUP) ?? 'null') as ReturnType<typeof freshSetup> | null
    return s && s.names.length === 3 && s.radelci.length === 4 ? s : freshSetup()
  } catch {
    return freshSetup()
  }
}

/** A seat's name on screen at most. */
export const NAME_LENGTH = 10

let evenings: EveningStore = idbEvenings()
export function setEveningStore(s: EveningStore): void {
  evenings = s
}

/** The evenings for "Pregledi", the open one last. Without IndexedDB there are none. */
export async function keptEvenings(): Promise<StoredEvening[]> {
  try {
    const open = await evenings.load()
    const kept = await evenings.kept()
    return open && !kept.some((e) => e.id === open.id) ? [...kept, open] : kept
  } catch {
    return []
  }
}

/** What stands in the same place of a deal: a seat's word in the round, its bid, its card, a shown tarok. */
const ROUND: string[] = ['announce', 'kontra', 'done', 'barvniValat']
function placeOf(e: AdviserEntry): string {
  if (e.kind !== 'act') return e.kind === 'noMoreShown' ? 'shown' : e.kind
  const group = slotGroup(e.slot)
  return `${e.seat} ${ROUND.includes(group) ? 'round' : group}`
}

/**
 * A silence that nobody owes any more: the play has begun, or another seat
 * has the word and its own word comes next. Before the round of
 * announcements every silence is still owed.
 */
function surplus(e: AdviserEntry, next: AdviserEntry | undefined, st: AdviserState): boolean {
  if (e.kind !== 'act' || e.slot !== SLOT.done) return false
  if (st.view?.phase === 'play') return true
  return st.view?.phase === 'announcements' && st.turn.kind === 'act' && st.turn.seat !== e.seat && !!next && placeOf(next) === `${st.turn.seat} round`
}
const isPlayOf = (e: AdviserEntry, slot: number) => e.kind === 'act' && e.slot === slot
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

export const useAdviserStore = defineStore('adviser', {
  state: () => ({
    /** The open evening, or null: then the setup is shown. */
    live: null as AdviserState | null,
    id: '',
    names: ['', '', ''] as string[],
    setup: storedSetup(),
    /** A-2: the cards tapped so far. They are stored at every tap. */
    picked: [] as number[],
    /** The learner's discards tapped so far, stored as `picked`. */
    tray: [] as number[],
    /** open() has looked at the storage. */
    initialised: false,
    busy: false,
    asked: null as Asked | null,
    refused: null as Refused | null,
    fix: null as Correction | null,
    /** The last own entry was the agent's move too (D316). */
    agreed: false,
    /** The model did not answer: the entries go on without advice. */
    noAdvice: false,
    storage: 'ok' as 'ok' | 'off',
    notice: null as Key | null,
  }),
  getters: {
    /** The learner is to move: the intended move is asked first. */
    ownTurn: (s) => s.live?.turn.kind === 'act' && s.live.turn.seat === 0,
    /** A tap on the learner's turn is the intended move; else it is the real one. */
    compares: (s) => !s.fix && !s.noAdvice && (s.live?.slots.length ?? 0) > 1 && useGameStore().model.state === 'ready',
  },
  actions: {
    request<T>(body: RequestBody): Promise<T> {
      return useGameStore().request<T>(body)
    },

    /** The page opens: the stored evening goes on at the same point (criterion 11). */
    async open() {
      if (this.live || this.busy) return
      this.busy = true
      try {
        let stored: StoredEvening | undefined
        try {
          stored = await evenings.load()
          this.storage = 'ok'
        } catch {
          this.storage = 'off'
        }
        if (stored?.status !== 'open') return
        try {
          this.live = await this.request<AdviserState>({ kind: 'adviserRestore', snapshot: stored.snapshot })
        } catch (err) {
          if (!(err instanceof EngineError)) throw err
          // Kept as it is; another evening can start.
          this.notice = 'strip.unreadable'
          await this.put(() => evenings.finish({ ...stored, status: 'closed', savedAt: Date.now() }))
          return
        }
        this.id = stored.id
        this.names = [...stored.names]
        this.fix = stored.fix
        this.picked = stored.picked ?? []
        this.tray = stored.tray ?? []
        this.warm()
        if (stored.intent) void this.askAgain(stored.intent)
      } finally {
        this.busy = false
        this.initialised = true
      }
    },

    /** After a reload the question stands again, once the model is there. */
    async askAgain(slots: number[]) {
      const at = this.live?.snapshot
      const game = useGameStore()
      await game.modelSettled()
      // Without the model nothing is entered for the learner: the question stands open.
      if (game.model.state !== 'ready') return
      if (this.live?.snapshot === at && !this.asked && !this.busy) await this.intend(slots, true)
    },

    /** A-1: the first deal of an evening. */
    async begin(rules: string) {
      const { dealer, names, radelci } = this.setup
      if (dealer === null || this.busy) return
      this.busy = true
      try {
        const st = await this.request<AdviserState>({ kind: 'adviserStart', dealer, radelci: [...radelci], rules })
        this.id = `svetovalec-${Date.now()}`
        this.names = names.map((n) => n.trim().slice(0, NAME_LENGTH))
        this.notice = null
        this.noAdvice = false
        this.take(st)
        await this.save()
        this.setup = freshSetup()
        this.picked = []
        this.keepSetup()
      } finally {
        this.busy = false
      }
    },

    keepSetup() {
      try {
        localStorage.setItem(SETUP, JSON.stringify(this.setup))
      } catch {
        // Without storage the setup lives as long as the page.
      }
    },

    /** A-2: a card tapped, or tapped away. */
    async pick(card: number) {
      const at = this.picked.indexOf(card)
      if (at >= 0) this.picked.splice(at, 1)
      else if (this.picked.length < 12) this.picked.push(card)
      await this.save()
    },
    async lay(card: number, need: number) {
      const at = this.tray.indexOf(card)
      if (at >= 0) this.tray.splice(at, 1)
      else if (this.tray.length < need) this.tray.push(card)
      await this.save()
    },
    async pickNone() {
      this.picked = []
      await this.save()
    },

    /** The worker's answer. Whatever was asked or refused belongs to the state before. */
    take(st: AdviserState) {
      this.live = st
      this.asked = null
      this.refused = null
      this.tray = []
    },

    /** A-2: the learner's twelve cards. */
    async setHand(cards: number[]) {
      if (this.busy || this.live?.turn.kind !== 'hand') return
      this.busy = true
      try {
        this.agreed = false
        this.take(await this.request<AdviserState>({ kind: 'adviserHand', cards: [...cards] }))
        this.picked = []
        if (this.fix?.original === 'hand') await this.replay()
        await this.save()
      } finally {
        this.busy = false
      }
      this.warm()
    },

    /**
     * Something that happened at the table. True when it fits. During a
     * correction the entries after it follow by themselves.
     */
    async enter(entries: AdviserEntry[]): Promise<boolean> {
      if (this.busy || !this.live) return false
      this.busy = true
      try {
        this.agreed = false
        // Copies: an entry from the store is reactive, which a message cannot carry.
        const sent = entries.map((e) => ({ ...e }))
        const a = await this.request<AdviserAnswer>({ kind: 'adviserEnter', entries: sent })
        const tray = this.tray
        this.take(a.state)
        if (a.refusal) {
          this.tray = tray
          this.refused = { entries: sent, why: a.refusal }
          return false
        }
        if (this.fix) await this.replay(sent)
        await this.save()
      } finally {
        this.busy = false
      }
      this.warm()
      return true
    },

    /**
     * Enters the rest of a correction, as far as it fits. What does not fit
     * is asked for next. `now` is the entry just made by hand: it takes the
     * place of the old one, or, when it is another seat's or of another
     * kind, it was missing before it and the old one follows.
     */
    async replay(now?: AdviserEntry[]) {
      const fix = this.fix
      this.fix = null
      if (!fix) return
      const old = fix.original === 'hand' ? [] : fix.original
      let tail = now && old.length && placeOf(now[0]) === placeOf(old[0]) ? fix.tail : [...(now ? old : []), ...fix.tail]
      // A card is played once: entered for another seat now, its old entry was the slip.
      const first = now?.[0]
      if (first?.kind === 'act' && slotGroup(first.slot) === 'play') tail = tail.filter((e) => !isPlayOf(e, first.slot))
      while (tail.length) {
        const a = await this.request<AdviserAnswer>({ kind: 'adviserEnter', entries: tail.map((e) => ({ ...e })), keep: true })
        this.take(a.state)
        const { turn, view } = a.state
        // Fewer discards than the new packet asks for: they come back and are asked for together.
        const partial = view?.phase === 'discard' && turn.kind === 'act' && turn.seat === 0 && a.taken > 0 && placeOf(tail[a.taken - 1]) === '0 discard'
        if (!a.refusal && !partial) return
        if (a.refusal && !partial && surplus(tail[a.taken], tail[a.taken + 1], a.state)) {
          tail = tail.slice(a.taken + 1)
          continue
        }
        // The learner's discards go together: the ones already laid away come back.
        const at = groupStart(tail, partial ? a.taken - 1 : a.taken)
        if (at < a.taken) this.take(await this.request<AdviserState>({ kind: 'adviserUndo', steps: a.taken - at }))
        const original = groupAt(tail, at)
        this.fix = { original, tail: tail.slice(at + original.length) }
        if (a.refusal && !partial) this.refused = { entries: original, why: a.refusal }
        return
      }
    },

    /** "Preskoči ta vnos": the old entry did not happen; the ones after it follow. */
    async skip() {
      const fix = this.fix
      if (this.busy || !fix || fix.original === 'hand') return
      this.busy = true
      try {
        this.refused = null
        await this.replay()
        await this.save()
      } finally {
        this.busy = false
      }
      this.warm()
    },

    /**
     * The learner's intended move (D17). The agent's own move counts as made
     * (D316); any other stands beside the agent's, and the real one is asked.
     * `again`: the question is put again after a reload. Without a tap
     * nothing is entered.
     */
    async intend(slots: number[], again = false) {
      const live = this.live
      if (this.busy || !live || !this.ownTurn) return
      const act = async () => {
        if (!again) await this.real(slots)
      }
      const game = useGameStore()
      // A correction gives no advice; nor does a move without a choice. A
      // move that does not fit goes to the engine, which says why.
      if (this.fix || live.slots.length <= 1 || game.model.state !== 'ready' || slots.some((s) => !live.slots.includes(s))) return act()
      this.busy = true
      this.refused = null
      let judgement: Judgement
      try {
        judgement = await this.request<Judgement>({ kind: 'adviserJudge', slots: [...slots] })
      } catch (err) {
        console.error(err)
        this.noAdvice = true
        this.busy = false
        return act()
      }
      this.busy = false
      if (this.live !== live) return
      this.noAdvice = false
      const v = verdict(judgement)
      if (v.kind === 'same' || v.kind === 'forced') {
        await act()
        this.agreed = !again && v.kind === 'same' && !this.refused
        return
      }
      if (live.view?.phase === 'discard') this.tray = slots.map(slotCard)
      this.asked = { slots: [...slots], judgement, verdict: v, why: false }
      await this.save()
    },

    /** The move the learner really made. */
    real(slots: number[]): Promise<boolean> {
      return this.enter(slots.map((slot) => ({ kind: 'act', seat: 0, slot })))
    },

    /** Attribution and counterfactual at the asked decision (spec 027). */
    why(choice: number, wanted?: number): Promise<Why> {
      return useGameStore().counted(this.request<Why>({ kind: 'adviserWhy', choice, wanted }))
    },

    showWhy(open: boolean) {
      if (this.asked) this.asked.why = open
    },

    /** "Nazaj k vprašanju": the intended move is open again. Nothing was entered. */
    async unask() {
      this.asked = null
      await this.save()
    },

    /** Steps back to before entry `k`; −1 is the learner's hand. */
    async back(k: number): Promise<AdviserState> {
      const n = this.live!.entries.length
      return this.request<AdviserState>({ kind: 'adviserUndo', steps: k < 0 ? n + 1 : n - k })
    },

    /** "Razveljavi" (criterion 5). In a correction the entry joins the ones that follow. */
    async undo() {
      const live = this.live
      if (this.busy || !live || live.turn.kind === 'hand') return
      const k = live.entries.length ? groupStart(live.entries, live.entries.length - 1) : -1
      if (this.fix) return this.correct(k, true)
      this.busy = true
      try {
        this.agreed = false
        this.take(await this.back(k))
        if (k < 0) this.picked = [...this.live!.up]
        await this.save()
      } finally {
        this.busy = false
      }
      this.warm()
    },

    /**
     * "Popravi" (D315): back to entry `k`, or to the hand at −1. What came
     * after it, and what was just refused, is entered again by itself. In a
     * correction the entry still to be made again stays in line; `undone`
     * ("Razveljavi") forgets what was just refused.
     */
    async correct(k: number, undone = false) {
      const live = this.live
      if (this.busy || !live || live.turn.kind === 'hand') return
      this.busy = true
      try {
        const at = k < 0 ? -1 : groupStart(live.entries, k)
        const original = at < 0 ? ('hand' as const) : groupAt(live.entries, at)
        const after = at < 0 ? live.entries : live.entries.slice(at + original.length)
        const waiting = this.fix && this.fix.original !== 'hand' ? this.fix.original : []
        const tried = undone || same(this.refused?.entries, waiting) ? [] : (this.refused?.entries ?? [])
        const replaced = tried.length > 0 && waiting.length > 0 && placeOf(tried[0]) === placeOf(waiting[0])
        const tail = [...after, ...tried, ...(replaced ? [] : waiting), ...(this.fix?.tail ?? [])]
        this.agreed = false
        this.take(await this.back(at))
        if (at < 0) this.picked = [...this.live!.up]
        this.fix = JSON.parse(JSON.stringify({ original, tail, cards: at < 0 ? this.picked : undefined })) as Correction
        await this.save()
      } finally {
        this.busy = false
      }
    },

    /** "Pusti, kot je bilo": the old entry again, and the ones after it. */
    async keepOriginal() {
      const original = this.fix?.original
      if (original === 'hand') await this.setHand(this.fix?.cards ?? this.live?.up ?? [])
      else if (original) await this.enter(original)
    },

    /** The entries after the corrected one are entered by hand. */
    async dropRest() {
      this.fix = null
      this.refused = null
      await this.save()
      this.warm()
    },

    /** The learner's turn: the model reads the deal so far. */
    warm() {
      if (!this.ownTurn || this.fix || useGameStore().model.state !== 'ready') return
      this.request<null>({ kind: 'adviserWarm' }).catch((err: unknown) => console.warn(err))
    },

    async step(kind: 'adviserNext' | 'adviserDrop' | 'adviserEnd') {
      if (this.busy || !this.live) return
      this.busy = true
      try {
        this.agreed = false
        this.fix = null
        this.picked = []
        this.take(await this.request<AdviserState>({ kind }))
        await this.save()
      } finally {
        this.busy = false
      }
    },
    /** "Nova igra" (criterion 15). */
    next() {
      return this.step('adviserNext')
    },
    /** A rule was broken at the table: the deal ends without a score (D315). */
    drop() {
      return this.step('adviserDrop')
    },
    /** "Končaj sejo": the radelci left are settled (D88). */
    end() {
      return this.step('adviserEnd')
    },

    /** Leaves the finished evening. */
    close() {
      this.$patch({ live: null, asked: null, refused: null, fix: null, picked: [], tray: [], names: ['', '', ''], agreed: false })
    },

    /** The record of a deal of this evening. */
    async recordOf(deal: number): Promise<string | null> {
      const live = this.live
      if (live?.deal === deal && live.result) return live.result.record
      return this.request<string | null>({ kind: 'adviserRecord', deal })
    },

    async review(deal: number): Promise<ReviewOutcome> {
      const record = await this.recordOf(deal)
      return record === null ? { kind: 'none' } : useGameStore().review(record)
    },

    /** The names are shown while the page is open. */
    useNames(on: boolean) {
      seatNames.value = on && this.live ? [...this.names] : []
    },

    /** Written after every step (criterion 11). */
    async save() {
      const live = this.live
      if (!live) return
      const stored: StoredEvening = JSON.parse(
        JSON.stringify({
          id: this.id,
          status: live.ended ? 'finished' : 'open',
          engineVersion: useGameStore().engineVersion,
          snapshot: live.snapshot,
          names: this.names,
          intent: this.asked?.slots ?? null,
          fix: this.fix,
          picked: this.picked,
          tray: this.tray,
          savedAt: Date.now(),
        } satisfies StoredEvening),
      )
      await this.put(() => (live.ended ? evenings.finish(stored) : evenings.save(stored)))
    },

    async put(write: () => Promise<void>) {
      try {
        await write()
        this.storage = 'ok'
      } catch {
        this.storage = 'off'
      }
    },
  },
})
