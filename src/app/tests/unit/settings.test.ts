// SC-09 Settings: criteria 55 and 56; speeds of reading 10.
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import SettingsView from '../../src/views/SettingsView.vue'
import { t, tn } from '../../src/i18n'
import { SPEEDS } from '../../src/lib/speed'
import { useSettings } from '../../src/lib/settings'
import { useGameStore } from '../../src/stores/game'
import { APP_VERSION, REPO_URL } from '../../src/version'

beforeEach(() => setActivePinia(createPinia()))

describe('criterion 55: speed and confirm', () => {
  it('offers hitro, normalno, počasi and stores the choice in localStorage', async () => {
    const w = mount(SettingsView)
    const buttons = w.findAll('[data-test^=speed-]')
    expect(buttons.map((b) => b.text())).toEqual(['hitro', 'normalno', 'počasi'])
    expect(useSettings().speed.value).toBe('normalno')
    await w.find('[data-test=speed-pocasi]').trigger('click')
    expect(useSettings().speed.value).toBe('pocasi')
    expect(JSON.parse(localStorage.getItem('tarok.settings') ?? '{}').speed).toBe('pocasi')
    expect(w.find('[data-test=speed-pocasi]').attributes('aria-pressed')).toBe('true')
  })

  it('switches "Potrdi pred igranjem"', async () => {
    const w = mount(SettingsView)
    const box = w.find('[data-test=confirm] input')
    expect((box.element as HTMLInputElement).checked).toBe(true)
    await box.setValue(false)
    expect(useSettings().confirmPlay.value).toBe(false)
    expect(w.find('[data-test=confirm]').text()).toContain('Potrdi pred igranjem')
  })

  it('has no language row in this slice (D176 G)', () => {
    const w = mount(SettingsView)
    expect(w.find('[data-test=language]').exists()).toBe(false)
  })
})

describe('settings from an older version', () => {
  it('an unknown stored speed falls back to normalno', () => {
    localStorage.setItem('tarok.settings', JSON.stringify({ speed: 'fast', confirmPlay: 'yes' }))
    const s = useSettings()
    expect(s.speed.value).toBe('normalno')
    expect(s.confirmPlay.value).toBe(true)
  })
})

describe('reading 10: speed values in one file', () => {
  it('bot delays 250, 600, 1000 ms; trick pauses 400, 900 ms and a tap', () => {
    expect(SPEEDS.hitro).toEqual({ botDelayMs: 250, trickPauseMs: 400, tapToContinue: false })
    expect(SPEEDS.normalno).toEqual({ botDelayMs: 600, trickPauseMs: 900, tapToContinue: false })
    expect(SPEEDS.pocasi).toEqual({ botDelayMs: 1000, trickPauseMs: null, tapToContinue: true })
  })
})

describe('criterion 56: About', () => {
  it('shows versions, the model, the licences, the repository and the offline status', () => {
    const game = useGameStore()
    game.engineVersion = '0.4.0'
    game.model = { state: 'ready', name: 'tarok-c5', rules: null }
    const w = mount(SettingsView)
    const about = w.find('[data-test=about]').text()
    expect(about).toContain(APP_VERSION)
    expect(about).toContain('0.4.0')
    expect(w.find('[data-test=about-model]').text()).toBe('model tarok-c5')
    expect(about).toContain('MIT')
    expect(about).toContain('CC BY 4.0')
    expect(about).toContain('OFL')
    expect(w.find('[data-test=about] a[href]').attributes('href')).toBe(REPO_URL)
    expect(about).toMatch(new RegExp(`${t('net.online')}|${t('net.offline')}`))
  })
})

describe('spec 022, criterion 32: the move time of the agent', () => {
  it('shows none before a move, then the last, the median and the p95 in ms', async () => {
    const game = useGameStore()
    const w = mount(SettingsView)
    expect(w.find('[data-test=about-move-time]').text()).toBe(t('about.moveTimeNone'))
    // 1..100 ms, the last 40: median 50, p95 95 (nearest rank).
    game.moveTimes = [...Array.from({ length: 100 }, (_, i) => i + 1).filter((x) => x !== 40), 40]
    await w.vm.$nextTick()
    expect(w.find('[data-test=about-move-time]').text()).toBe(
      tn('about.moveTimeValue', 100, { last: 40, median: 50, p95: 95 }),
    )
  })
})
