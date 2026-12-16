// SC-01 Home: criteria 28 to 31 (and the Home part of 22).
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import HomeView from '../../src/views/HomeView.vue'
import { useGameStore } from '../../src/stores/game'
import { t } from '../../src/i18n'
import { APP_VERSION } from '../../src/version'
import { resetInstallPrompt } from '../../src/lib/install'
import { useSettings } from '../../src/lib/settings'

function mountHome() {
  return mount(HomeView, { global: { plugins: [] }, attachTo: document.body })
}

beforeEach(() => {
  setActivePinia(createPinia())
  resetInstallPrompt()
  document.body.innerHTML = ''
})

describe('criterion 28: header, tiles and links', () => {
  it('shows the title and an online or offline mark', () => {
    const w = mountHome()
    expect(w.find('[data-test=band] h1').text()).toBe('Tarok trener')
    expect([t('net.online'), t('net.offline')]).toContain(w.find('[data-test=net]').text())
  })

  it('has the three tiles in the order of D2, all live since spec 029', () => {
    const w = mountHome()
    const tiles = w.findAll('[data-test^=tile-]')
    expect(tiles.map((x) => x.attributes('data-test'))).toEqual(['tile-learn', 'tile-play', 'tile-adviser'])
    for (const id of ['tile-learn', 'tile-play', 'tile-adviser']) expect(w.find(`[data-test=${id}]`).attributes('aria-disabled')).toBeUndefined()
  })

  it('each tile leads with a colour swatch', () => {
    const w = mountHome()
    for (const tile of w.findAll('[data-test^=tile-]')) {
      expect(tile.element.firstElementChild?.classList.contains('swatch')).toBe(true)
    }
  })

  it('has the links Pravila (live, spec 036), Stopnje (dimmed) and Nastavitve (live)', async () => {
    const w = mountHome()
    expect(w.find('[data-test=link-rules]').attributes('aria-disabled')).toBeUndefined()
    await w.find('[data-test=link-rules]').trigger('click')
    expect(window.location.hash).toBe('#/pravila')
    expect(w.find('[data-test=link-levels]').attributes('aria-disabled')).toBe('true')
    expect(w.find('[data-test=link-settings]').attributes('aria-disabled')).toBeUndefined()
  })

  it('the Igra tile opens the setup sheet', async () => {
    const w = mountHome()
    await w.find('[data-test=tile-play]').trigger('click')
    expect(window.location.hash).toBe('#/igra')
  })

  it('the Učenje tile opens the hub (spec 026, criterion 10)', async () => {
    const w = mountHome()
    await w.find('[data-test=tile-learn]').trigger('click')
    expect(window.location.hash).toBe('#/ucenje')
  })

  it('the Svetovalec tile opens the adviser (spec 029)', async () => {
    const w = mountHome()
    await w.find('[data-test=tile-adviser]').trigger('click')
    expect(window.location.hash).toBe('#/svetovalec')
  })

  it('a dimmed link says "kmalu" and does nothing', async () => {
    const w = mountHome()
    const link = w.find('[data-test=link-levels]')
    expect(link.text()).toContain(t('common.soon'))
    await link.trigger('click')
    expect(window.location.hash).toBe('')
  })
})

describe('criterion 29: the "Nadaljuj" card', () => {
  it('shows mode, deal number and the user\'s score; a tap resumes', async () => {
    const game = useGameStore()
    game.resumable = { mode: 'play', deal: 4, score: 35, rules: '' }
    const w = mountHome()
    const card = w.find('[data-test=resume]')
    expect(card.exists()).toBe(true)
    expect(card.text()).toContain(t('home.resumeLine', { mode: t('mode.play'), deal: 4, score: '+35' }))
    expect(t('home.resumeLine', { mode: 'Igra', deal: 4, score: '+35' })).toBe('Igra · igra 4 · +35')
    await card.trigger('click')
    expect(window.location.hash).toBe('#/igra')
  })
})

describe('criterion 30: footer; spec 022, criterion 21: the model', () => {
  it('shows the app version, the engine version and the model state', async () => {
    const game = useGameStore()
    game.engineVersion = '0.4.0'
    const w = mountHome()
    await flushPromises()
    const footer = () => w.find('[data-test=footer]').text()
    expect(footer()).toContain(APP_VERSION)
    expect(footer()).toContain('0.4.0')
    expect(w.find('[data-test=footer-model]').text()).toBe('nalaganje modela')
    game.model = { state: 'ready', name: 'tarok-c1', rules: null }
    await flushPromises()
    expect(w.find('[data-test=footer-model]').text()).toBe('model tarok-c1')
    expect(footer()).not.toContain('brez modela')
    game.model = { state: 'failed', name: null, rules: null }
    await flushPromises()
    expect(w.find('[data-test=footer-model]').text()).toBe('model ni na voljo')
  })
})

describe('criterion 31: first run', () => {
  it('no "Nadaljuj" card, one intro sentence', () => {
    const w = mountHome()
    expect(w.find('[data-test=resume]').exists()).toBe(false)
    expect(w.find('[data-test=intro]').text()).toBe(t('home.intro'))
  })

  it('no intro once a session was started', () => {
    useSettings().everStarted.value = true
    const w = mountHome()
    expect(w.find('[data-test=intro]').exists()).toBe(false)
  })

  it('a dismissible install hint when the browser offers install', async () => {
    const w = mountHome()
    expect(w.find('[data-test=install]').exists()).toBe(false)
    const ev = new Event('beforeinstallprompt', { cancelable: true })
    window.dispatchEvent(ev)
    await flushPromises()
    expect(ev.defaultPrevented).toBe(true)
    expect(w.find('[data-test=install]').exists()).toBe(true)
    await w.find('[data-test=install-dismiss]').trigger('click')
    expect(w.find('[data-test=install]').exists()).toBe(false)
    expect(useSettings().installHintDismissed.value).toBe(true)
  })

  it('"Namesti" calls the browser\'s install prompt once', async () => {
    const w = mountHome()
    const ev = Object.assign(new Event('beforeinstallprompt', { cancelable: true }), {
      prompt: vi.fn(() => Promise.resolve()),
    })
    window.dispatchEvent(ev)
    await flushPromises()
    await w.find('[data-test=install] .install-go').trigger('click')
    await flushPromises()
    expect(ev.prompt).toHaveBeenCalledTimes(1)
    expect(w.find('[data-test=install]').exists()).toBe(false)
  })
})
