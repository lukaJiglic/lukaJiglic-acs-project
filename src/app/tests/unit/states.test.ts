// Criterion 64: a component test for each table state T-1 to T-8 and the
// klop, berač and valat variants, on a position restored from a stored
// record (tests/unit/positions.json, written by scripts/make-positions.mjs).
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import positions from './positions.json'
import TableView from '../../src/components/table/TableView.vue'
import { EngineHost } from '../../src/engine/host'
import type { TableState } from '../../src/engine/types'
import { KINGS } from '../../src/game/cards'
import { slotLabel } from '../../src/game/slots'
import { signed, t } from '../../src/i18n'
import { useSettings } from '../../src/lib/settings'
import { useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import { loadModule } from './engine-helper'

type Name = keyof typeof positions

beforeEach(() => {
  setActivePinia(createPinia())
  document.body.innerHTML = ''
})

let id = 0
function restore(name: Name): TableState {
  const host = new EngineHost(loadModule())
  return host.handle({ id: ++id, kind: 'restore', snapshot: JSON.stringify(positions[name]) }) as TableState
}

function at(name: Name, pause = false) {
  const st = restore(name)
  const game = useGameStore()
  game.live = st
  if (pause) game.pause = { id: 1, trick: st.view.tricks[st.view.tricks.length - 1], tap: false }
  return { st, w: mount(TableView, { attachTo: document.body }) }
}

const enabled = (w: ReturnType<typeof mount>) =>
  [...new Set(w.findAll('button[data-slot]').filter((b) => !(b.element as HTMLButtonElement).disabled).map((b) => Number(b.attributes('data-slot'))))].sort(
    (a, b) => a - b,
  )

describe('criterion 64: each table state on a restored position', () => {
  it('T-1 deal: 12 cards, the dealer and the forehand marked', () => {
    const { st, w } = at('T1-deal')
    expect(st.view.events).toHaveLength(1)
    expect(w.findAll('[data-test=hand] button')).toHaveLength(12)
    const mark = (seat: number, kind: string) =>
      seat === 0 ? `[data-test=user-${kind}]` : `[data-test=seat-${seat}] [data-test=mark-${kind}]`
    expect(w.find(mark(st.view.dealer, 'dealer')).exists()).toBe(true)
    expect(w.find(mark(st.view.forehand, 'forehand')).exists()).toBe(true)
  })

  it('T-2 bidding: the ladder with the legal bids, the others\' bids as bubbles', () => {
    const { st, w } = at('T2-bidding')
    expect(w.find('[data-test=ladder]').exists()).toBe(true)
    expect(enabled(w)).toEqual(st.legal)
    // Each other seat's bubble says its last call, read from the events.
    const last: Record<number, string> = {}
    for (const e of st.view.events) {
      if (e.seat === null || e.seat === 0) continue
      if (e.kind === 'pass') last[e.seat] = slotLabel(0)
      if (e.kind === 'bid') last[e.seat] = slotLabel(1 + e.value!)
    }
    expect(Object.keys(last).length).toBeGreaterThan(0)
    for (const [seat, text] of Object.entries(last)) {
      expect(w.find(`[data-test=seat-${seat}] [data-test=bubble]`).text()).toBe(text)
    }
  })

  it('T-3 king call: four buttons, own kings marked', () => {
    const { st, w } = at('T3-king-call')
    expect(w.findAll('[data-test=kings] button')).toHaveLength(4)
    expect(w.findAll('[data-test=own-king]')).toHaveLength(KINGS.filter((k) => st.view.hand.includes(k)).length)
    expect(enabled(w)).toEqual(st.legal)
  })

  it('T-4 talon: the six cards in packets of the contract size', () => {
    const { st, w } = at('T4-talon')
    const size = st.view.packetSize!
    const packets = w.findAll('[data-test^=packet-]')
    expect(packets).toHaveLength(6 / size)
    expect(packets.flatMap((p) => p.findAll('[data-card]').map((c) => Number(c.attributes('data-card'))))).toEqual(st.view.talon)
    expect(enabled(w)).toEqual(st.legal)
  })

  it('T-4 discard: cards go to the tray; "Potrdi" when the count is right; kings and trula cannot be chosen', async () => {
    const { st, w } = at('T4-discard')
    const table = useTableStore()
    const need = st.view.packetSize!
    const confirm = w.find('[data-test=discard-confirm]')
    expect((confirm.element as HTMLButtonElement).disabled).toBe(true)
    // Kings and the trula (pagat 0, mond 20, škis 21) are never discards.
    const never = [...KINGS, 0, 20, 21].filter((c) => st.view.hand.includes(c))
    expect(never.length).toBeGreaterThan(0)
    for (const k of never) {
      expect((w.find(`[data-test=hand] button[data-card="${k}"]`).element as HTMLButtonElement).disabled).toBe(true)
    }
    for (let i = 0; i < need; i++) await w.find('[data-test=hand] button:not([disabled])').trigger('click')
    expect(table.tray).toHaveLength(need)
    expect((w.find('[data-test=discard-confirm]').element as HTMLButtonElement).disabled).toBe(false)
  })

  it('T-5 announcements: the legal announcements and kontras, and "Brez napovedi"', () => {
    const { st, w } = at('T5-announcements')
    expect(enabled(w)).toEqual(st.legal)
    expect(w.find('[data-test=announcements] button[data-slot="88"]').text()).toBe(t('announce.none'))
  })

  it('T-6 trick play: cards toward their seats, the lead marked, legal cards at full strength', () => {
    useSettings().confirmPlay.value = true
    const { st, w } = at('T6-trick')
    const slots = w.findAll('[data-test=trick] .slot')
    expect(slots).toHaveLength(st.view.current.length)
    for (const p of st.view.current) {
      expect(w.find(`[data-test=trick] .slot[data-seat="${p.seat}"]`).classes()).toContain(`at-${['bottom', 'left', 'top', 'right'][p.seat]}`)
    }
    for (const b of w.findAll('[data-test=hand] button')) {
      expect(b.classes('dim')).toBe(!st.legal.includes(Number(b.attributes('data-slot'))))
    }
    expect(w.findAll('[data-test=trick] .slot.lead')).toHaveLength(1)
    expect(w.find('[data-test=trick] .slot.lead').attributes('data-seat')).toBe(String(st.view.current[0].seat))
    expect(enabled(w)).toEqual(st.legal)
  })

  it('T-7 trick end: the winning card marked during the pause; "Zadnji štih"', async () => {
    const { st, w } = at('T7-trick-end', true)
    const last = st.view.tricks[st.view.tricks.length - 1]
    expect(w.find('[data-test=trick] .slot.winner').attributes('data-seat')).toBe(String(last.winner))
    await w.find('[data-test=last-trick]').trigger('click')
    expect(w.find('[data-test=last-trick-sheet]').exists()).toBe(true)
  })

  it('T-8 deal end: SC-05 with the engine\'s entries', () => {
    const { st, w } = at('T8-deal-end')
    for (let s = 0; s < 4; s++) {
      expect(w.find(`[data-test=lines-${s}] [data-test=entry] .num`).text()).toBe(signed(st.result!.entries[s]))
    }
    expect(w.find('[data-test=next-deal]').exists()).toBe(true)
  })

  it('klop before the first card: the "Klop" of the forehand still shows', () => {
    const { st, w } = at('klop-start')
    expect(w.find(`[data-test=seat-${st.view.forehand}] [data-test=bubble]`).text()).toBe(slotLabel(1))
    expect(w.find('[data-test=strip]').text()).toBe(t('strip.klop'))
  })

  it('klop: no declarer; the talon card of the trick beside it', () => {
    const { st, w } = at('klop', true)
    expect(st.view.contract).toBe(0)
    expect(w.findAll('[data-test=mark-declarer]')).toHaveLength(0)
    expect(Number(w.find('[data-test=klop-gift] [data-card]').attributes('data-card'))).toBe(st.view.tricks[st.view.tricks.length - 1].gift)
  })

  it('berač: no partner mark, no talon', () => {
    const { st, w } = at('berac')
    expect(st.view.contract).toBe(7)
    expect(st.view.talon).toBeNull()
    expect(w.findAll('[data-test=mark-partner]')).toHaveLength(0)
    expect(w.find('[data-test=talon]').exists()).toBe(false)
  })

  it('berač that ends early: one line says why', () => {
    const { st, w } = at('berac-early-end')
    expect(w.find('[data-test=early-end]').text()).toBe(t('result.earlyBerac', { n: st.view.tricks.length }))
  })

  it('valat: no talon; at the end, the note that nothing else counts', () => {
    const play = at('valat')
    expect(play.st.view.talon).toBeNull()
    expect(play.w.find('[data-test=contract-chip]').text()).toBe(t('contract.11'))
    play.w.unmount()
    setActivePinia(createPinia())
    const end = at('valat-end')
    expect(end.w.find('[data-test=valat-note]').text()).toBe(t('result.valatNote'))
  })
})
