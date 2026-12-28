// Spec 050, criteria 1, 2 and 8 in the worker's host with the real module: a
// single deal lies over the session, which waits as it is.
import { afterEach, describe, expect, it } from 'vitest'
import type { SingleDeal, TableState } from '../../src/engine/types'
import { disposeWorkers, inProcessClient } from './engine-helper'

afterEach(disposeWorkers)

const DEAL: SingleDeal = { cards: '4711', dealer: 2, radelci: [0, 1, 0, 2], level: 'rules' }

async function play(client: ReturnType<typeof inProcessClient>['client'], st: TableState, steps = Infinity): Promise<TableState> {
  for (let i = 0; i < steps && !st.isOver; i++) {
    st = await client.request<TableState>(st.toAct === 0 ? { kind: 'apply', slots: [st.legal[0]] } : { kind: 'botStep' })
  }
  return st
}

describe('spec 050: single deals in the worker', () => {
  it('criterion 2: the session waits beside a single deal and comes back as it was', async () => {
    const { client } = inProcessClient()
    const before = await play(client, await client.request<TableState>({ kind: 'start', seed: '1', level: 'rules' }), 9)
    const single = await client.request<TableState>({ kind: 'single', deal: DEAL })
    expect(single.info.single).toBe(true)
    expect(single.view.dealer).toBe(2)
    expect(single.view.radelci).toEqual([0, 1, 0, 2])
    await play(client, single)
    const back = await client.request<TableState>({ kind: 'singleClose' })
    expect(back.info.single).toBe(false)
    expect(back.snapshot).toBe(before.snapshot)
    expect(back.legal).toEqual(before.legal)
  })

  it('a second single deal takes the place of the first, not of the session', async () => {
    const { client } = inProcessClient()
    const before = await client.request<TableState>({ kind: 'start', seed: '1', level: 'rules' })
    await client.request({ kind: 'single', deal: DEAL })
    const second = await client.request<TableState>({ kind: 'single', deal: { ...DEAL, cards: '12' } })
    expect(second.info.seed).toBe('12')
    expect((await client.request<TableState>({ kind: 'singleClose' })).snapshot).toBe(before.snapshot)
  })

  it('without a session there is none after it either', async () => {
    const { client } = inProcessClient()
    await client.request({ kind: 'single', deal: DEAL })
    expect(await client.request({ kind: 'singleClose' })).toBeNull()
    await expect(client.request({ kind: 'state' })).rejects.toThrow(/no session/)
  })

  it('criterion 1: a refused deal changes nothing', async () => {
    const { client } = inProcessClient()
    const before = await client.request<TableState>({ kind: 'start', seed: '1', level: 'rules' })
    const bad: SingleDeal[] = [
      { ...DEAL, moves: [159] },
      { ...DEAL, cards: 'x' },
      { ...DEAL, cards: '18446744073709551616' },
      { ...DEAL, dealer: 4 },
      { ...DEAL, radelci: [0, 0, 0] },
      { ...DEAL, rules: 'S99=a' },
      { ...DEAL, level: 'net' },
    ]
    for (const deal of bad) await expect(client.request({ kind: 'single', deal }), JSON.stringify(deal)).rejects.toThrow()
    expect((await client.request<TableState>({ kind: 'state' })).snapshot).toBe(before.snapshot)
  })

  it('criterion 1: the snapshot restores, and moves already made are kept', async () => {
    const { client } = inProcessClient()
    const first = await play(client, await client.request<TableState>({ kind: 'single', deal: DEAL }), 25)
    const moves = (JSON.parse(first.snapshot) as { current: { actions: number[] } }).current.actions
    const from = await play(client, await client.request<TableState>({ kind: 'single', deal: { ...DEAL, moves: moves.slice(0, 20) } }), 5)
    expect(from.view).toEqual(first.view)
    const again = await client.request<TableState>({ kind: 'singleRestore', snapshot: from.snapshot })
    expect(again).toEqual({ ...from, botMove: undefined })
    await expect(client.request({ kind: 'nextDeal' })).rejects.toThrow(/no next deal/)
  })

  it('a new session ends the single deal and the session that waits', async () => {
    const { client } = inProcessClient()
    await client.request({ kind: 'start', seed: '1', level: 'rules' })
    await client.request({ kind: 'single', deal: DEAL })
    const st = await client.request<TableState>({ kind: 'start', seed: '5', level: 'rules' })
    expect((await client.request<TableState>({ kind: 'singleClose' })).snapshot).toBe(st.snapshot)
  })

  it('criterion 7: a date gives the numbers of the native test', async () => {
    const { client } = inProcessClient()
    expect(await client.request({ kind: 'dailyDeal', date: 20270111 })).toEqual({ cards: '5296485275081766670', dealer: 3 })
  })

  it('criterion 8: the agent plays the seat move by move, the session untouched', { timeout: 60_000 }, async () => {
    const { client } = inProcessClient()
    await expect(client.request({ kind: 'agentDeal', deal: DEAL })).rejects.toThrow(/model/)
    await client.request({ kind: 'loadModel' })
    const before = await client.request<TableState>({ kind: 'start', seed: '1', level: 'rules' })
    let a = await client.request<{ over: boolean; entries: number[] | null }>({ kind: 'agentDeal', deal: DEAL })
    expect(a).toEqual({ over: false, entries: null })
    let n = 0
    while (!a.over && n++ < 200) a = await client.request({ kind: 'agentDealStep' })
    expect(a.entries).toHaveLength(4)
    expect((await client.request<TableState>({ kind: 'state' })).snapshot).toBe(before.snapshot)
    await expect(client.request({ kind: 'agentDealStep' })).rejects.toThrow()
  })
})
