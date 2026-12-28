// Spec 050, criteria 1 to 3, 8 and 11 in the game store, with the real
// engine in-process and a fake IndexedDB.
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { SingleDeal } from '../../src/engine/types'
import { idbSingles, idbStore, type SessionStore, type SingleStore } from '../../src/lib/storage'
import { useSettings } from '../../src/lib/settings'
import { useDailyStore } from '../../src/stores/daily'
import { setSessionStore, setSingleStore, setSleep, useGameStore, type Single } from '../../src/stores/game'
import { sharedOfRecord, whatIfDeal } from '../../src/lib/single'
import { disposeWorkers, inProcessClient, Picker } from './engine-helper'

let db = 0
let sessions: SessionStore
let singles: SingleStore

beforeEach(() => {
  localStorage.clear()
  setActivePinia(createPinia())
  sessions = idbStore(`single-${++db}`)
  singles = idbSingles(`single-${db}`)
  setSessionStore(sessions)
  setSingleStore(singles)
  setSleep(async () => {})
  // An open rule card holds the bots.
  useSettings().ruleCards.value = false
})
afterEach(async () => {
  const game = useGameStore()
  game.leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

async function ready() {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  game.connect(client)
  await game.hello()
  await game.init()
  return { game, worker }
}

type Game = ReturnType<typeof useGameStore>

async function settle(game: Game) {
  for (let i = 0; i < 4000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}

async function playSome(game: Game, moves: number, pick = new Picker(5n)) {
  await settle(game)
  for (let k = 0; k < moves && !game.live!.isOver; k++) {
    const legal = game.live!.legal
    await game.act([legal[pick.index(legal.length)]])
    await settle(game)
  }
}

const DEAL: SingleDeal = { cards: '4711', dealer: 2, radelci: [0, 1, 0, 2], level: 'rules' }
const SHARED: Single = { kind: 'shared', key: 'shared-1' }

const actions = (snapshot: string) => (JSON.parse(snapshot) as { current: { actions: number[] } }).current.actions

describe('criterion 2: the unfinished session stays as it is', () => {
  it('while a single deal is open, played to the end and left', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 3)
    const stored = JSON.stringify(await sessions.loadCurrent())
    const resumable = JSON.stringify(game.resumable)
    const live = game.live!.snapshot

    expect(await game.openSingle(SHARED, DEAL)).toBe(true)
    expect(game.single?.key).toBe('shared-1')
    expect(game.live!.info.single).toBe(true)
    await playSome(game, 5)
    expect(JSON.stringify(await sessions.loadCurrent())).toBe(stored)
    await playSome(game, 100)
    expect(game.live!.isOver).toBe(true)
    expect(JSON.stringify(await sessions.loadCurrent())).toBe(stored)
    expect(JSON.stringify(game.resumable)).toBe(resumable)

    await game.closeSingle()
    expect(game.single).toBeNull()
    expect(game.live!.snapshot).toBe(live)
    expect(JSON.stringify(await sessions.loadCurrent())).toBe(stored)
    // "Nadaljuj" goes on with it.
    expect(await game.resume()).toBe(true)
    await playSome(game, 1)
    expect(actions(game.live!.snapshot).slice(0, actions(live).length)).toEqual(actions(live))
  })

  it('"Nadaljuj" straight from a single deal opens the session', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 2)
    const live = game.live!.snapshot
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 2)
    game.leaveTable()
    game.sit()
    expect(await game.resume()).toBe(true)
    expect(game.single).toBeNull()
    expect(actions(game.live!.snapshot).slice(0, actions(live).length)).toEqual(actions(live))
  })

  it('a new session after a single deal keeps the old one as closed, once', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 2)
    const old = game.live!.info.seed
    await game.openSingle(SHARED, DEAL)
    await game.start('rules')
    expect(game.single).toBeNull()
    expect(game.live!.info.single).toBe(false)
    expect((await sessions.kept()).map((s) => [s.id, s.status])).toEqual([[old, 'closed']])
    expect((await sessions.loadCurrent())!.id).toBe(game.live!.info.seed)
  })

  it('after a reload with a session stored, and with no storage at all', async () => {
    const { game } = await ready()
    expect(await game.openSingle(SHARED, DEAL)).toBe(true)
    await game.closeSingle()
    expect(game.live).toBeNull()

    const broken = () => Promise.reject(new Error('no IndexedDB'))
    setSessionStore({ probe: broken, saveCurrent: broken, loadCurrent: broken, clearCurrent: broken, keep: broken, kept: broken })
    setSingleStore({ load: broken, save: broken, drop: broken, all: broken })
    await game.start('rules')
    await playSome(game, 2)
    const live = game.live!.snapshot
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 2)
    await game.closeSingle()
    expect(game.live!.snapshot).toBe(live)
  })

  it('a refused deal leaves the session on the table', async () => {
    const { game } = await ready()
    await game.start('rules')
    await settle(game)
    const live = game.live!.snapshot
    expect(await game.openSingle(SHARED, { ...DEAL, moves: [159] })).toBe(false)
    expect(game.single).toBeNull()
    expect(game.live!.snapshot).toBe(live)
    expect(game.notice).toBe('single.refused')
  })
})

const tick = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0))
}
const OTHER: Single = { kind: 'shared', key: 'shared-2' }

describe('criterion 2 with something else under way', () => {
  /** The page and the storage agree about what lies on the table. */
  async function agree(game: Game) {
    expect(game.live!.info.single).toBe(game.single !== null)
    for (const s of await singles.all()) expect((JSON.parse(s.snapshot) as { single?: unknown }).single, s.single!.key).toBeDefined()
    const current = await sessions.loadCurrent()
    if (current) expect((JSON.parse(current.snapshot) as { single?: unknown }).single).toBeUndefined()
  }

  it('one single deal closed and another opened in one tick', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 1)
    const live = game.live!.snapshot
    await game.openSingle(SHARED, DEAL)
    void game.closeSingle()
    expect(await game.openSingle(OTHER, { ...DEAL, cards: '12' })).toBe(true)
    expect(game.single!.key).toBe('shared-2')
    expect(game.live!.info.seed).toBe('12')
    await game.closeSingle()
    expect(game.live!.snapshot).toBe(live)
  })

  it('a session that starts while a single deal is opened', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 2)
    const starts = game.start('rules')
    await game.openSingle(SHARED, DEAL)
    await starts
    await playSome(game, 2)
    await agree(game)
    const fresh = (await sessions.loadCurrent())!
    await game.closeSingle()
    expect(fresh.id).toBe(game.live!.info.seed)
  })

  it('a stored session that comes back while a single deal is opened', async () => {
    const a = await ready()
    await a.game.start('rules')
    await playSome(a.game, 2)
    a.game.leaveTable()
    setActivePinia(createPinia())
    const { game } = await ready()
    const comes = game.resume()
    await game.openSingle(SHARED, DEAL)
    await comes
    await playSome(game, 2)
    await agree(game)
    const stored = JSON.stringify(await sessions.loadCurrent())
    await playSome(game, 1)
    expect(JSON.stringify(await sessions.loadCurrent())).toBe(stored)
  })

  it('a bot step under way when it is opened belongs to the session', async () => {
    let wake: (() => void)[] = []
    setSleep(() => new Promise((r) => wake.push(r)))
    const { game } = await ready()
    await game.start('rules', 0, undefined, undefined, '3')
    for (let k = 0; k < 200 && game.live!.toAct === 0; k++) await game.act([game.live!.legal[0]])
    const n = actions(game.live!.snapshot).length
    await tick(3)
    wake.forEach((r) => r())
    wake = []
    await game.openSingle(SHARED, DEAL)
    await tick()
    await agree(game)
    await game.closeSingle()
    expect(actions(game.live!.snapshot).length).toBeGreaterThanOrEqual(n)
    expect((await sessions.loadCurrent())!.snapshot).toBe(game.live!.snapshot)
  })

  it('a hint asked in a single deal that is closed meanwhile writes no session', { timeout: 60_000 }, async () => {
    const { game } = await ready()
    await game.loadModel()
    await game.start('rules')
    await playSome(game, 2)
    await game.openSingle(SHARED, DEAL)
    await settle(game)
    const stored = JSON.stringify(await sessions.loadCurrent())
    const hint = game.askHint()
    await tick(2)
    await game.closeSingle()
    await hint
    await tick()
    expect(JSON.stringify(await sessions.loadCurrent())).toBe(stored)

    // An ended session that the page had left does not come back.
    await game.endSession()
    game.close()
    await game.openSingle(SHARED, DEAL)
    await settle(game)
    const second = game.askHint()
    await game.closeSingle()
    await second
    await tick()
    expect(game.live).toBeNull()
  })

  it('a stored single deal that waits for the model gives way when the page is left', { timeout: 60_000 }, async () => {
    const a = await ready()
    await a.game.loadModel()
    await a.game.openSingle(SHARED, { ...DEAL, level: 'net', temperature: 0 })
    a.game.leaveTable()
    for (let i = 0; i < 2000 && (i < 5 || a.game.busy); i++) await tick(1)
    setActivePinia(createPinia())
    const { game } = await ready()
    const waits = game.resumeSingle('shared-1')
    await tick()
    expect(game.waitingModel).toBe(true)
    game.leaveTable()
    expect(game.waitingModel).toBe(false)
    game.sit()
    await game.start('rules')
    await game.loadModel()
    expect(await waits).toBe(false)
    expect(game.single).toBeNull()
    expect(game.live!.info.single).toBe(false)
    expect(game.notice).toBeNull()
    expect(await singles.load('shared-1'), 'still there for later').toBeDefined()
  })

  it('single deals that cannot be stored do not stop the saving of the session', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 1)
    const no = () => Promise.reject(new Error('quota'))
    setSingleStore({ load: no, save: no, drop: no, all: no })
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 1)
    await game.closeSingle()
    await game.resume()
    await playSome(game, 2)
    expect((await sessions.loadCurrent())!.snapshot).toBe(game.live!.snapshot)
  })

  it('no move is taken while the table changes', async () => {
    const { game } = await ready()
    await game.start('rules')
    await playSome(game, 1)
    const session = game.live!.snapshot
    const opens = game.openSingle(SHARED, DEAL)
    await tick(0)
    await Promise.resolve()
    expect(game.canAct).toBe(false)
    await opens
    await settle(game)
    expect(game.canAct).toBe(true)
    const closes = game.closeSingle()
    await Promise.resolve()
    expect(game.canAct).toBe(false)
    expect(await game.act([game.live!.legal[0]])).toBe(false)
    await closes
    expect(game.live!.snapshot).toBe(session)
    expect(game.canAct).toBe(true)
  })

  it('a stored single deal does not come once its page is left', async () => {
    const a = await ready()
    await a.game.openSingle(SHARED, DEAL)
    a.game.leaveTable()
    await tick()
    setActivePinia(createPinia())
    const { game } = await ready()
    const comes = game.resumeSingle('shared-1')
    game.leaveTable()
    expect(await comes).toBe(false)
    expect(game.single).toBeNull()
  })

  it('a refused deal leaves the bots of the session at work', async () => {
    const { game } = await ready()
    await game.start('rules')
    expect(await game.openSingle(SHARED, { ...DEAL, moves: [159] })).toBe(false)
    await settle(game)
    expect(game.live!.isOver || game.live!.toAct === 0).toBe(true)
  })
})

describe('criteria 10 and 11: a deal from a decision', () => {
  it('every decision of the user in a real record opens at the user\'s turn, again and again', async () => {
    const { game } = await ready()
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 200)
    const record = game.live!.result!.record!
    expect(sharedOfRecord(record)).toMatchObject({ cards: DEAL.cards, dealer: DEAL.dealer, radelci: DEAL.radelci })
    const { decisions } = JSON.parse(record) as { decisions: { seat: number }[] }
    const own = decisions.flatMap((d, k) => (d.seat === 0 ? [k] : []))
    expect(own.length).toBeGreaterThan(3)
    for (const k of own) {
      const deal = whatIfDeal(record, k, 'rules', 0)!
      expect(await game.openSingle({ kind: 'whatIf', key: 'whatIf', again: deal, before: 0 }, deal), String(k)).toBe(true)
      expect(game.live!.toAct, String(k)).toBe(0)
      // "Še enkrat": the deal now sits in reactive state.
      const single = game.single as Extract<Single, { kind: 'whatIf' }>
      expect(await game.openSingle(single, single.again), String(k)).toBe(true)
      expect(actions(game.live!.snapshot)).toEqual(deal.moves)
    }
  })
})

describe('criterion 3: a deal from a link and the daily deal go on after a reload', () => {
  it('from the store, by their key', async () => {
    const a = await ready()
    await a.game.openSingle(SHARED, DEAL)
    await playSome(a.game, 4)
    const { snapshot, view } = a.game.live!
    a.game.leaveTable()
    setActivePinia(createPinia())
    const b = await ready()
    expect(await b.game.resumeSingle('shared-2')).toBe(false)
    expect(b.game.single).toBeNull()
    expect(await b.game.resumeSingle('shared-1')).toBe(true)
    expect(b.game.single).toMatchObject(SHARED)
    expect(b.game.live!.view).toEqual(view)
    expect(actions(b.game.live!.snapshot)).toEqual(actions(snapshot))
  })

  it('one that cannot be read is dropped with a line', async () => {
    const { game } = await ready()
    await singles.save({ id: 'x', status: 'open', engineVersion: '0', level: 'rules', snapshot: '{}', deal: 1, score: 0, savedAt: 1, single: SHARED })
    expect(await game.resumeSingle('shared-1')).toBe(false)
    expect(game.notice).toBe('single.unreadable')
    expect(await singles.all()).toEqual([])
  })

  it('reading 4: finished, it is kept once like a session of one deal', async () => {
    const { game } = await ready()
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 200)
    const kept = await sessions.kept()
    expect(kept).toHaveLength(1)
    expect(kept[0]).toMatchObject({ status: 'finished', deal: 1, single: SHARED, score: game.live!.result!.entries[0] })
    expect((JSON.parse(kept[0].snapshot) as { rows: { record?: string }[] }).rows[0].record).toBe(game.live!.result!.record)
    // Played again it is a second entry.
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 200)
    expect(await sessions.kept()).toHaveLength(2)
  })

  it('opened again after its end it is not kept a second time', async () => {
    const { game } = await ready()
    await game.openSingle(SHARED, DEAL)
    await playSome(game, 200)
    const kept = JSON.stringify(await sessions.kept())
    await game.closeSingle()
    expect(await game.resumeSingle('shared-1')).toBe(true)
    expect(game.live!.isOver).toBe(true)
    expect(JSON.stringify(await sessions.kept())).toBe(kept)
  })

  it('a stored entry that is no single deal is refused', async () => {
    const { game } = await ready()
    await game.start('rules')
    const session = (await sessions.loadCurrent())!
    await singles.save({ ...session, single: SHARED })
    expect(await game.resumeSingle('shared-1')).toBe(false)
    expect(game.single).toBeNull()
  })

  it('reading 4: a what-if deal is kept nowhere', async () => {
    const { game } = await ready()
    await game.openSingle({ kind: 'whatIf', key: 'whatIf', again: DEAL, before: -40 }, DEAL)
    await playSome(game, 200)
    expect(await sessions.kept()).toEqual([])
    expect(await singles.all()).toEqual([])
    expect(await sessions.loadCurrent()).toBeUndefined()
  })
})

describe('criterion 8: the result of a day', () => {
  it('holds the user\'s entry at once and the agent\'s when its deal is played', { timeout: 120_000 }, async () => {
    const { game } = await ready()
    const daily = useDailyStore()
    const deal = await daily.dealOf('2027-01-11')
    expect(deal).toEqual({ cards: '5296485275081766670', dealer: 3, radelci: [0, 0, 0, 0], level: 'net', temperature: 0 })
    daily.finish('2027-01-11', -40)
    expect(daily.results['2027-01-11']).toEqual({ own: -40, agent: null })
    daily.finish('2027-01-11', 90)
    expect(daily.results['2027-01-11'].own, 'a day is finished once').toBe(-40)
    await game.loadModel()
    await daily.agentFor('2027-01-11')
    expect(daily.results['2027-01-11'].agent).toEqual(expect.any(Number))
    expect(daily.results['2027-01-11'].own).toBe(-40)
  })

  it('without the model the agent\'s entry stays open, and a later look asks again', async () => {
    const { game, worker } = await ready()
    worker.modelFails = true
    await game.loadModel()
    const daily = useDailyStore()
    daily.finish('2027-01-11', 10)
    await daily.agentFor('2027-01-11')
    expect(daily.results['2027-01-11']).toEqual({ own: 10, agent: null })
    expect(worker.sent.filter((r) => r.kind === 'agentDealStep')).toEqual([])
  })
})
