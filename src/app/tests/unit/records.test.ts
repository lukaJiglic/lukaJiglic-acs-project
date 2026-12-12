// Spec 033, criterion 10 (E5, D258): "Izvozi zapise iger" in Settings
// writes one JSON file with the records the app keeps. Written from the
// criterion: the file holds every kept session and the unfinished one, as
// stored; it names its format for `src/bots/src/bin/user_games.rs`; the
// button in Settings downloads it; without IndexedDB it still gives a file.
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { t } from '../../src/i18n'
import { RECORDS_FORMAT, REVOKE_AFTER_MS, recordsFile, recordsFileName } from '../../src/lib/records'
import type { SessionStore, StoredSession } from '../../src/lib/storage'
import { keptRecords, setSessionStore } from '../../src/stores/game'
import SettingsView from '../../src/views/SettingsView.vue'
import { APP_VERSION } from '../../src/version'

function session(id: string, status: StoredSession['status']): StoredSession {
  const snapshot = JSON.stringify({ seed: id, level: 'rules', rows: [{ deal: 1, record: `{"seed":"${id}"}` }] })
  return { id, status, engineVersion: '0.5.1', level: 'rules', snapshot, deal: 2, score: 10, savedAt: 1 }
}

function fakeStore(kept: StoredSession[], current?: StoredSession): SessionStore {
  return {
    probe: async () => {},
    saveCurrent: async () => {},
    loadCurrent: async () => current,
    clearCurrent: async () => {},
    keep: async () => {},
    kept: async () => kept,
  }
}

const broken: SessionStore = {
  probe: () => Promise.reject(new Error('no IndexedDB')),
  saveCurrent: () => Promise.reject(new Error('no IndexedDB')),
  loadCurrent: () => Promise.reject(new Error('no IndexedDB')),
  clearCurrent: () => Promise.reject(new Error('no IndexedDB')),
  keep: () => Promise.reject(new Error('no IndexedDB')),
  kept: () => Promise.reject(new Error('no IndexedDB')),
}

beforeEach(() => setActivePinia(createPinia()))
afterEach(() => vi.restoreAllMocks())

describe('spec 033, criterion 10: the file of the records', () => {
  it('holds the kept sessions, then the unfinished one, as stored', () => {
    const a = session('1', 'finished')
    const b = session('2', 'closed')
    const c = session('3', 'open')
    const file = recordsFile([a, b], c, { appVersion: '0.1.0', engineVersion: '0.5.1', at: new Date(Date.UTC(2026, 11, 12)) })
    expect(file.format).toBe(RECORDS_FORMAT)
    expect(file.formatVersion).toBe(1)
    expect(file.appVersion).toBe('0.1.0')
    expect(file.engineVersion).toBe('0.5.1')
    expect(file.exportedAt).toBe('2026-12-12T00:00:00.000Z')
    expect(file.sessions).toEqual([a, b, c])
    // The snapshot stays the stored string: the Rust reader parses it.
    expect(typeof file.sessions[0].snapshot).toBe('string')
  })

  it('does not hold a session twice', () => {
    const a = session('1', 'finished')
    const file = recordsFile([a], a, { appVersion: '', engineVersion: '', at: new Date(0) })
    expect(file.sessions).toEqual([a])
  })

  it('names the format the Rust reader checks', () => {
    expect(RECORDS_FORMAT).toBe('tarok-trener-zapisi-iger')
    expect(recordsFileName(new Date(Date.UTC(2026, 0, 5, 23)))).toMatch(/^tarok-zapisi-iger-2026-01-0[56]\.json$/)
  })

  it('reads the store; without IndexedDB it gives an empty list', async () => {
    const a = session('1', 'finished')
    const c = session('3', 'open')
    setSessionStore(fakeStore([a], c))
    expect(await keptRecords()).toEqual({ kept: [a], current: c })
    setSessionStore(broken)
    expect(await keptRecords()).toEqual({ kept: [], current: undefined })
    // idbStore's calls throw at once, before any promise, without IndexedDB.
    const throwsAtOnce: SessionStore = {
      ...broken,
      kept: () => {
        throw new Error('no IndexedDB')
      },
      loadCurrent: () => {
        throw new Error('no IndexedDB')
      },
    }
    setSessionStore(throwsAtOnce)
    expect(await keptRecords()).toEqual({ kept: [], current: undefined })
  })
})

describe('spec 033, criterion 10: the button in Settings', () => {
  it('downloads one JSON file with the records', async () => {
    const a = session('1', 'finished')
    setSessionStore(fakeStore([a]))
    let blob: Blob | undefined
    const create = vi.fn((b: Blob) => {
      blob = b
      return 'blob:records'
    })
    const revoke = vi.fn()
    Object.assign(URL, { createObjectURL: create, revokeObjectURL: revoke })
    const timers = vi.spyOn(globalThis, 'setTimeout')
    const names: string[] = []
    const click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
      names.push(this.download)
      expect(this.href).toBe('blob:records')
    })
    const w = mount(SettingsView)
    const button = w.find('[data-test=export-records]')
    expect(button.text()).toBe(t('settings.export'))
    await button.trigger('click')
    await vi.waitFor(() => expect(click).toHaveBeenCalledTimes(1))
    expect(names[0]).toMatch(/^tarok-zapisi-iger-\d{4}-\d{2}-\d{2}\.json$/)
    expect(blob?.type).toBe('application/json')
    const file = JSON.parse(await blob!.text())
    expect(file.format).toBe(RECORDS_FORMAT)
    expect(file.appVersion).toBe(APP_VERSION)
    expect(file.sessions).toEqual([a])
    await vi.waitFor(() => expect(w.find('[data-test=export-status]').text()).toBe(t('settings.exportDone', { n: 1 })))
    // The object URL is revoked later, not at once (Safari on iOS).
    expect(revoke).not.toHaveBeenCalled()
    const call = timers.mock.calls.find((c) => c[1] === REVOKE_AFTER_MS)
    expect(REVOKE_AFTER_MS).toBeGreaterThanOrEqual(30_000)
    ;(call?.[0] as () => void)()
    expect(revoke).toHaveBeenCalledWith('blob:records')
  })

  it('says so when the download fails, and the status line is always there', async () => {
    setSessionStore(fakeStore([]))
    Object.assign(URL, {
      createObjectURL: () => {
        throw new Error('no blobs')
      },
      revokeObjectURL: vi.fn(),
    })
    const w = mount(SettingsView)
    const status = w.find('[data-test=export-status]')
    expect(status.exists()).toBe(true)
    expect(status.attributes('role')).toBe('status')
    expect(status.text()).toBe('')
    await w.find('[data-test=export-records]').trigger('click')
    await vi.waitFor(() => expect(w.find('[data-test=export-status]').text()).toBe(t('settings.exportFailed')))
    expect(w.find('[data-test=export-records]').attributes('disabled')).toBeUndefined()
  })

  it('a second tap while the export runs does not export twice', async () => {
    let release: (v: StoredSession[]) => void = () => {}
    const slow: SessionStore = {
      ...fakeStore([]),
      kept: () => new Promise<StoredSession[]>((r) => (release = r)),
    }
    setSessionStore(slow)
    const create = vi.fn(() => 'blob:records')
    Object.assign(URL, { createObjectURL: create, revokeObjectURL: vi.fn() })
    const w = mount(SettingsView)
    const button = w.find('[data-test=export-records]')
    await button.trigger('click')
    expect(button.attributes('disabled')).toBeDefined()
    // A tap that reaches the handler anyway (the guard, not only the attribute).
    await (w.vm as unknown as { exportRecords?: () => Promise<void> }).exportRecords?.()
    await button.trigger('click')
    release([])
    await vi.waitFor(() => expect(w.find('[data-test=export-status]').text()).toBe(t('settings.exportDone', { n: 0 })))
    expect(create).toHaveBeenCalledTimes(1)
    expect(button.attributes('disabled')).toBeUndefined()
  })
})
