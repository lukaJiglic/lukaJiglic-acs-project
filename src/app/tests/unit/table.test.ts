// The table on real positions from the engine (in-process): criterion 4,
// and criteria 34 to 46 where a mounted component shows them.
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import TableView from '../../src/components/table/TableView.vue'
import { EngineHost } from '../../src/engine/host'
import type { TableState } from '../../src/engine/types'
import { signed, t } from '../../src/i18n'
import { useSettings } from '../../src/lib/settings'
import { useGameStore } from '../../src/stores/game'
import { loadModule, Picker } from './engine-helper'

beforeEach(() => {
  setActivePinia(createPinia())
  document.body.innerHTML = ''
})

function host(): EngineHost {
  return new EngineHost(loadModule())
}

let id = 0
const req = <T,>(h: EngineHost, body: object) => h.handle({ ...(body as { kind: 'state' }), id: ++id }) as T

/** Plays a session; calls `visit` at every state, the user by the picker. */
/** The user bids tri, dve or ena when it can, so the user is often the declarer. */
function eager(st: TableState, pick: Picker): number {
  if (st.view.phase === 'bidding') {
    const low = st.legal.filter((s) => s >= 2 && s <= 4)
    if (low.length) return low[0]
  }
  return st.legal[pick.index(st.legal.length)]
}

function walk(
  seed: number,
  level: 'random' | 'rules',
  visit: (st: TableState) => boolean | void,
  choose: (st: TableState, pick: Picker) => number = (st, pick) => st.legal[pick.index(st.legal.length)],
) {
  const h = host()
  let st = req<TableState>(h, { kind: 'start', seed: String(seed), level })
  const pick = new Picker(BigInt(seed))
  for (let d = 0; d < 1; d++) {
    while (!st.isOver) {
      if (visit(st) === true) return
      if (st.toAct === 0) st = req<TableState>(h, { kind: 'apply', slots: [choose(st, pick)] })
      else st = req<TableState>(h, { kind: 'botStep' })
    }
    visit(st)
  }
}

function mountAt(st: TableState) {
  const game = useGameStore()
  game.live = st
  return { game, w: mount(TableView, { attachTo: document.body }) }
}

function enabledSlots(root: Element): number[] {
  const slots = new Set<number>()
  root.querySelectorAll('button[data-slot]').forEach((b) => {
    if (!(b as HTMLButtonElement).disabled) slots.add(Number(b.getAttribute('data-slot')))
  })
  return [...slots].sort((a, b) => a - b)
}

describe('criterion 4: the enabled controls are exactly the legal slots', () => {
  it('on 300 positions from seeded deals, in every phase', () => {
    useSettings().confirmPlay.value = false
    // At most 60 positions per phase, so the rare phases get their share.
    const byPhase = new Map<string, TableState[]>()
    const total = () => [...byPhase.values()].reduce((a, l) => a + l.length, 0)
    for (let seed = 1; total() < 300 && seed < 3000; seed++) {
      walk(
        seed,
        seed % 2 ? 'random' : 'rules',
        (st) => {
          if (st.toAct !== 0 || st.isOver) return
          const list = byPhase.get(st.view.phase) ?? []
          if (list.length < 60 && total() < 300) list.push(st)
          byPhase.set(st.view.phase, list)
        },
        seed % 3 ? eager : undefined,
      )
    }
    const positions = [...byPhase.values()].flat()
    expect(positions).toHaveLength(300)
    const phases = new Set<string>()
    for (const st of positions) {
      setActivePinia(createPinia())
      document.body.innerHTML = ''
      const { w } = mountAt(st)
      phases.add(st.view.phase)
      if (st.view.phase === 'discard') {
        // The tray: every legal discard card is enabled; Potrdi sends them.
        expect(enabledSlots(w.element), 'discard').toEqual([...st.legal].sort((a, b) => a - b))
      } else {
        expect(enabledSlots(w.element), st.view.phase).toEqual([...st.legal].sort((a, b) => a - b))
      }
      w.unmount()
    }
    for (const p of ['bidding', 'kingCall', 'talonPick', 'discard', 'announcements', 'play']) {
      expect(phases, p).toContain(p)
    }
    // 300 positions mount the table 300 times: about 2 s here, 5.2 s on the CI runner (11c7d37).
  }, 60_000)

  it('no control is enabled while a bot is to act', () => {
    let checked = 0
    for (let seed = 4; checked < 20; seed++) {
      walk(seed, 'rules', (st) => {
        if (st.toAct > 0 && !st.isOver && checked < 20) {
          setActivePinia(createPinia())
          document.body.innerHTML = ''
          const { w } = mountAt(st)
          expect(enabledSlots(w.element)).toEqual([])
          w.unmount()
          checked++
        }
        return checked >= 20
      })
    }
    expect(checked).toBe(20)
  })
})

describe('criteria 34 to 36: seats, status bar, marks', () => {
  it('bot seats sit left, top, right; each shows level, cards left, tricks taken', () => {
    walk(7, 'rules', (st) => {
      if (st.view.phase !== 'play' || st.view.tricks.length < 2) return
      const { w } = mountAt(st)
      for (const s of [1, 2, 3]) {
        const seat = w.find(`[data-test=seat-${s}]`)
        expect(seat.text()).toContain(t('level.short.rules'))
        expect(seat.find('[data-test=cards-left]').text()).toBe(t('table.cardsLeft', { n: st.view.handSizes[s] }))
        expect(seat.find('[data-test=tricks-taken]').text()).toBe(t('table.tricksTaken', { n: st.view.tricksTaken[s] }))
      }
      // The trick lies toward each card's seat: seat 1 left, 2 top, 3 right.
      for (const p of st.view.current) {
        const pos = ['bottom', 'left', 'top', 'right'][p.seat]
        expect(w.find(`[data-test=trick-${pos}]`).attributes('data-seat')).toBe(String(p.seat))
      }
      return true
    })
  })

  it('status bar: back, contract chip with the called king, "Igra", score, menu', () => {
    walk(11, 'rules', (st) => {
      if (st.view.phase !== 'play' || st.view.calledKing === null) return
      const { w } = mountAt(st)
      const bar = w.find('[data-test=status-bar]')
      expect(bar.find('[data-test=back]').exists()).toBe(true)
      expect(bar.find('[data-test=contract-chip]').text()).toContain(t(`contract.${st.view.contract}` as never))
      expect(bar.find('[data-test=contract-chip]').text()).toContain('kralj')
      expect(bar.find('[data-test=mode-badge]').text()).toBe('Igra')
      expect(bar.find('[data-test=score]').exists()).toBe(true)
      expect(bar.find('[data-test=menu]').exists()).toBe(true)
      return true
    })
  })

  it('the menu has the rules in force, Settings and "Zapusti"', async () => {
    walk(12, 'rules', (st) => {
      if (st.toAct !== 0) return
      const { w } = mountAt(st)
      void w.find('[data-test=menu]').trigger('click')
      return true
    })
    await new Promise((r) => setTimeout(r, 0))
    const panel = document.querySelector('[data-test=menu-panel]')!
    expect(panel.querySelector('[data-test=menu-rules]')?.textContent).toContain(t('table.menu.rules', { name: 'Default' }))
    expect(panel.querySelector('[data-test=menu-settings]')).not.toBeNull()
    expect(panel.querySelector('[data-test=menu-leave]')).not.toBeNull()
  })

  it('the partner mark shows only once the engine makes the partner public', () => {
    let hidden = 0
    let shown = 0
    for (let seed = 1; seed < 80 && (hidden < 20 || shown < 20); seed++) {
      walk(seed, 'rules', (st) => {
        if (st.view.phase !== 'play' || st.view.calledKing === null) return
        setActivePinia(createPinia())
        document.body.innerHTML = ''
        const { w } = mountAt(st)
        const marks = w.findAll('[data-test=mark-partner]')
        // Independent of the view's partner field: before the called king is
        // played (and nothing in the round showed it), no seat is marked.
        const kingPlayed = st.view.events.some((e) => e.kind === 'play' && e.value === st.view.calledKing)
        if (!kingPlayed && !st.view.events.some((e) => e.kind === 'announce' || e.kind === 'kontra')) {
          expect(marks, `seed ${seed}`).toHaveLength(0)
        }
        if (st.view.partner === null || st.view.partner === 0) {
          expect(marks).toHaveLength(0)
          hidden++
        } else {
          expect(marks).toHaveLength(1)
          expect(w.find(`[data-test=seat-${st.view.partner}] [data-test=mark-partner]`).exists()).toBe(true)
          shown++
        }
        w.unmount()
      })
    }
    expect(hidden).toBeGreaterThan(0)
    expect(shown).toBeGreaterThan(0)
    // Up to 80 seeded deals: 2 s here, up to 5.7 s on a CI runner.
  }, 30_000)
})

describe('criterion 37: the hand', () => {
  it('two rows, taroks above, suits below; legal full strength, the others dimmed', () => {
    useSettings().confirmPlay.value = true
    let checked = false
    for (let seed = 21; seed < 80 && !checked; seed++) {
      walk(seed, 'rules', (st) => {
      if (st.view.phase !== 'play' || st.toAct !== 0) return
      const taroks = st.view.hand.filter((c) => c <= 21)
      const suits = st.view.hand.filter((c) => c > 21)
      // Both rows, and some card the engine forbids, so dimming is seen.
      if (!taroks.length || !suits.length || st.legal.length === st.view.hand.length) return
      const { w } = mountAt(st)
      const rows = w.findAll('[data-test^=hand-row-]')
      expect(rows[0].findAll('button').every((b) => Number(b.attributes('data-card')) <= 21)).toBe(true)
      expect(rows[rows.length - 1].findAll('button').every((b) => Number(b.attributes('data-card')) > 21)).toBe(true)
      for (const b of w.findAll('[data-test=hand] button')) {
        const legal = st.legal.includes(Number(b.attributes('data-slot')))
        expect(b.classes('dim')).toBe(!legal)
      }
      expect(w.findAll('[data-test=hand] button.dim').length).toBeGreaterThan(0)
      checked = true
      return true
    })
    }
    expect(checked).toBe(true)
  })

  it('a tap lifts, a second tap plays; with confirm off one tap plays', async () => {
    for (const confirm of [true, false]) {
      setActivePinia(createPinia())
      useSettings().confirmPlay.value = confirm
      let found: TableState | null = null
      walk(22, 'rules', (st) => {
        if (st.view.phase === 'play' && st.toAct === 0) {
          found = st
          return true
        }
      })
      const st = found as unknown as TableState
      const { game, w } = mountAt(st)
      const sent: number[][] = []
      game.act = async (slots: number[]) => {
        sent.push(slots)
        return true
      }
      const card = w.find('[data-test=hand] button:not([disabled])')
      await card.trigger('click')
      if (confirm) {
        expect(sent).toEqual([])
        expect(card.attributes('aria-pressed')).toBe('true')
        await card.trigger('click')
      }
      expect(sent).toEqual([[Number(card.attributes('data-slot'))]])
      w.unmount()
    }
  })
})

describe('criteria 39, 40, 46: T-1, T-2 and the strip', () => {
  it('dealer and forehand are marked; bids of the other seats show as bubbles', () => {
    walk(30, 'rules', (st) => {
      if (st.view.phase !== 'bidding' || st.toAct !== 0) return
      const { w } = mountAt(st)
      const dealer = st.view.dealer
      const dealerMark = dealer === 0 ? '[data-test=user-dealer]' : `[data-test=seat-${dealer}] [data-test=mark-dealer]`
      expect(w.find(dealerMark).exists()).toBe(true)
      const fh = st.view.forehand
      const fhMark = fh === 0 ? '[data-test=user-forehand]' : `[data-test=seat-${fh}] [data-test=mark-forehand]`
      expect(w.find(fhMark).exists()).toBe(true)
      for (const e of st.view.events.filter((x) => (x.kind === 'pass' || x.kind === 'bid') && x.seat !== 0)) {
        expect(w.find(`[data-test=seat-${e.seat}] [data-test=bubble]`).exists()).toBe(true)
      }
      expect(w.find('[data-test=strip]').text()).toBe(t('strip.bidding', { who: t('strip.you') }))
      return true
    })
  })

  it('the strip in play shows the trick number and whose turn; no "Namig"', () => {
    walk(31, 'rules', (st) => {
      if (st.view.phase !== 'play') return
      const { w } = mountAt(st)
      const who = st.toAct === 0 ? t('strip.you') : t(`seat.${st.toAct}` as never)
      expect(w.find('[data-test=strip]').text()).toBe(t('strip.trick', { n: st.view.tricks.length + 1, who }))
      expect(w.text()).not.toContain('Namig')
      return true
    })
  })
})

describe('criterion 41: T-3 king call', () => {
  it('four buttons, the user\'s own kings marked', () => {
    let seen = false
    for (let seed = 1; seed < 400 && !seen; seed++) {
      walk(
        seed,
        'rules',
        (st) => {
        if (st.view.phase !== 'kingCall' || st.toAct !== 0) return
        const { w } = mountAt(st)
        const kings = w.findAll('[data-test=kings] button')
        expect(kings).toHaveLength(4)
        const own = [29, 37, 45, 53].filter((k) => st.view.hand.includes(k)).length
        expect(w.findAll('[data-test=own-king]')).toHaveLength(own)
        seen = true
        return true
      },
        eager,
      )
    }
    expect(seen).toBe(true)
  })
})

describe('criterion 42: T-4 talon', () => {
  it('packets of the contract size where the engine shows the talon; none in berač, solo brez, valat', () => {
    let shown = 0
    let hidden = 0
    for (let seed = 1; seed < 300 && (shown < 3 || hidden < 1); seed++) {
      walk(seed, 'random', (st) => {
        if (st.view.phase !== 'talonPick') return
        const { w } = mountAt(st)
        if (st.view.talon) {
          const packets = w.findAll('[data-test^=packet-]')
          expect(packets).toHaveLength(6 / st.view.packetSize!)
          for (const p of packets) expect(p.findAll('.talon-card')).toHaveLength(st.view.packetSize!)
          shown++
        } else {
          expect(w.find('[data-test=talon]').exists()).toBe(false)
          hidden++
        }
        w.unmount()
        return true
      })
    }
    expect(shown).toBeGreaterThan(0)
  })
})

type Chooser = (st: TableState, pick: Picker) => number

/** The user passes whenever it may: with the rule bots this often gives klop. */
const passer: Chooser = (st, pick) => (st.legal.includes(0) ? 0 : st.legal[pick.index(st.legal.length)])

/** The eager user, who as declarer puts a tarok down where it may. */
const tarokDiscarder: Chooser = (st, pick) => {
  if (st.view.phase === 'discard') {
    const tarok = st.legal.find((s) => s >= 23 && s - 23 <= 21)
    if (tarok !== undefined) return tarok
  }
  return eager(st, pick)
}

/** The first state of seeds 1… where `test` holds. */
function find(
  test: (st: TableState) => boolean,
  level: 'random' | 'rules' = 'random',
  chooser?: Chooser,
  limit = 600,
): TableState {
  for (let seed = 1; seed < limit; seed++) {
    let hit: TableState | null = null
    walk(seed, level, (st) => {
      if (test(st)) {
        hit = st
        return true
      }
    }, chooser ?? (seed % 2 ? eager : undefined))
    if (hit) return hit
  }
  throw new Error('no such position')
}

describe('criterion 35: leaving keeps the session', () => {
  it('"Zapusti" stops the bots and goes Home; the session stays', async () => {
    const st = find((s) => s.view.phase === 'play' && s.toAct === 0, 'rules')
    const { game, w } = mountAt(st)
    let stopped = 0
    const stop = game.stop.bind(game)
    game.stop = () => {
      stopped++
      stop()
    }
    await w.find('[data-test=menu]').trigger('click')
    await w.find('[data-test=menu-leave]').trigger('click')
    expect(stopped).toBe(1)
    expect(window.location.hash).toBe('#/')
    expect(game.live).toEqual(st)
  })
})

describe('criterion 42: discarded taroks are shown to all', () => {
  it('beside the declarer, once the engine shows them', () => {
    const st = find((s) => s.view.shownDiscards.length > 0 && s.view.phase === 'play', 'rules', tarokDiscarder)
    const { w } = mountAt(st)
    const where =
      st.view.declarer === 0 ? '[data-test=user-shown-discards]' : `[data-test=seat-${st.view.declarer}] [data-test=shown-discards]`
    expect(w.find(where).findAll('[data-card]').map((c) => Number(c.attributes('data-card')))).toEqual(st.view.shownDiscards)
  })
})

describe('criterion 44: "Zadnji štih"', () => {
  it('shows the last trick with its winner', async () => {
    const st = find((s) => s.view.phase === 'play' && s.toAct === 0 && s.view.tricks.length > 0, 'rules')
    const { w } = mountAt(st)
    await w.find('[data-test=last-trick]').trigger('click')
    const sheet = w.find('[data-test=last-trick-sheet]')
    const last = st.view.tricks[st.view.tricks.length - 1]
    expect(sheet.findAll('[data-card]').map((c) => Number(c.attributes('data-card')))).toEqual(last.cards)
    expect(sheet.findAll('.win')).toHaveLength(1)
  })

  it('a finished trick stays on the table with its winner marked during the pause', () => {
    const st = find((s) => s.view.phase === 'play' && s.view.tricks.length === 1 && s.view.current.length === 0, 'rules')
    const game = useGameStore()
    game.live = st
    game.pause = { id: 1, trick: st.view.tricks[0], tap: true }
    const w = mount(TableView, { attachTo: document.body })
    expect(w.findAll('[data-test=trick] .slot')).toHaveLength(4)
    expect(w.findAll('[data-test=trick] .slot.winner')).toHaveLength(1)
    expect(w.find(`[data-test=trick] .slot.winner`).attributes('data-seat')).toBe(String(st.view.tricks[0].winner))
    expect(w.find('[data-test=tap-to-go]').text()).toBe(t('table.tapToGo'))
  })
})

describe('criterion 45: klop, berač, early ends', () => {
  it('klop: the talon card of the trick appears beside it after its fourth card', () => {
    const st = find(
      (s) => s.view.contract === 0 && s.view.tricks.length >= 1 && s.view.tricks.length <= 6 && s.view.current.length === 0,
      'rules',
      passer,
    )
    const tr = st.view.tricks[st.view.tricks.length - 1]
    expect(tr.gift).not.toBeNull()
    const game = useGameStore()
    game.live = st
    game.pause = { id: 2, trick: tr, tap: false }
    const w = mount(TableView, { attachTo: document.body })
    expect(Number(w.find('[data-test=klop-gift] [data-card]').attributes('data-card'))).toBe(tr.gift)
    expect(w.find('[data-test=strip]').exists()).toBe(true)
  })

  it('berač: no partner mark at any seat', () => {
    const st = find((s) => s.view.contract === 7 && s.view.phase === 'play')
    const { w } = mountAt(st)
    expect(w.findAll('[data-test=mark-partner]')).toHaveLength(0)
  })

  it('a berač or valat that ends early ends on the table with one line that says why', () => {
    const st = find((s) => s.isOver && s.view.tricks.length < 12 && [7, 9, 10, 11].includes(s.view.contract ?? -1))
    const { w } = mountAt(st)
    const line = w.find('[data-test=early-end]').text()
    const n = st.view.tricks.length
    expect([t('result.earlyBerac', { n }), t('result.earlyValat', { n })]).toContain(line)
  })
})

describe('criteria 48, 50, 51: the result and the session sheet', () => {
  it('after a deal: the result, one row per deal, totals, radelci dots, the two actions', () => {
    const st = find((s) => s.isOver && s.info.radelci.some((r) => r > 0))
    const { w } = mountAt(st)
    expect(w.find('[data-test=result]').exists()).toBe(true)
    expect(w.findAll('[data-test=session-row]')).toHaveLength(st.info.rows.length)
    for (let s = 0; s < 4; s++) {
      expect(w.findAll(`[data-test=radelci-${s}] .dot`)).toHaveLength(st.info.radelci[s])
      expect(w.find(`[data-test=lines-${s}] [data-test=entry] .num`).text()).toBe(signed(st.result!.entries[s]))
      expect(w.findAll(`[data-test=lines-${s}] [data-test=radelc]`)).toHaveLength(st.result!.doubled[s] ? 1 : 0)
    }
    expect(w.find('[data-test=next-deal]').exists()).toBe(true)
    expect(w.find('[data-test=end-session]').exists()).toBe(true)
  })

  it('"Končaj sejo" asks first, then shows the final table with the −70 row', async () => {
    const h = host()
    let st = req<TableState>(h, { kind: 'start', seed: '3', level: 'random' })
    const pick = new Picker(3n)
    while (!st.isOver) {
      st = st.toAct === 0 ? req<TableState>(h, { kind: 'apply', slots: [st.legal[pick.index(st.legal.length)]] }) : req<TableState>(h, { kind: 'botStep' })
    }
    const { game, w } = mountAt(st)
    game.endSession = async () => {
      game.live = req<TableState>(h, { kind: 'end' })
    }
    await w.find('[data-test=end-session]').trigger('click')
    expect(w.find('[data-test=end-confirm]').text()).toContain('−70')
    await w.find('[data-test=end-yes]').trigger('click')
    await new Promise((r) => setTimeout(r, 0))
    const ended = game.live!.info.ended!
    expect(w.find('[data-test=penalty-row]').exists()).toBe(true)
    expect(w.find('[data-test=totals-row]').text()).toContain(t('session.final'))
    expect(w.find('[data-test=go-home]').exists()).toBe(true)
    expect(w.find('[data-test=next-deal]').exists()).toBe(false)
    for (let s = 0; s < 4; s++) expect(ended.penalty[s]).toBe(-70 * st.info.radelci[s])
  })

  it('klop: each seat\'s klop entry; valat: the note that nothing else counts', () => {
    const klop = find((s) => s.isOver && s.result?.contract === 0, 'rules', passer)
    let w = mountAt(klop).w
    for (let s = 0; s < 4; s++) {
      const lines = w.findAll(`[data-test=lines-${s}] [data-test=line]`)
      for (const l of lines) expect(l.text()).toContain(t('result.klop'))
    }
    w.unmount()
    setActivePinia(createPinia())
    const valat = find((s) => s.isOver && !!s.result && s.result.parts.some((p) => p[6] !== 0))
    w = mountAt(valat).w
    expect(w.find('[data-test=valat-note]').text()).toBe(t('result.valatNote'))
  })
})

describe('criteria 53 and 54: the notice lines', () => {
  it('the table says when storage is off', () => {
    const st = find((s) => s.toAct === 0, 'rules')
    const game = useGameStore()
    game.storage = 'off'
    const { w } = mountAt(st)
    expect(w.find('[data-test=no-storage]').text()).toBe(t('strip.noStorage'))
  })
})
