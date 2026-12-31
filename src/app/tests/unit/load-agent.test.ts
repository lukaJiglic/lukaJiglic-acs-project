// @vitest-environment node
// Spec 054: the agent of one or two weight files, through the real module.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { EngineHost, type EngineModule } from '../../src/engine/host'
import { loadAgent, PATIENCE_MS } from '../../src/engine/load-agent'
import type { ModelInfo, RequestBody } from '../../src/engine/protocol'
import type { Explanation, TableState } from '../../src/engine/types'
import { SHIPPED_BELIEF, SHIPPED_NAME, SHIPPED_SIGNALS } from '../../src/model/shipped'
import { digest, loadModule, modelFile, Picker } from './engine-helper'

const ROOT = join(__dirname, '..', '..', '..', '..')
const BELIEF = new Uint8Array(readFileSync(join(ROOT, 'src/bots/tests/data/belief/net.safetensors')))
const PACKED = new Uint8Array(readFileSync(join(ROOT, 'src/bots/tests/data/belief/packed.safetensors')))
const golden = (file: string) =>
  JSON.parse(readFileSync(join(ROOT, 'src/app/engine-wasm/tests/golden', file), 'utf8')) as {
    seed: number
    temperature: number
    actions: string
    n_actions: number
    entries: number[]
  }[]
const sha = (b: Uint8Array) => createHash('sha256').update(b).digest('hex')

const urls = { model: new URL('https://x/model.safetensors'), belief: new URL('https://x/belief.safetensors') }
let hosts: EngineHost[] = []
let warned: ReturnType<typeof vi.spyOn>
beforeEach(() => {
  hosts = []
  warned = vi.spyOn(console, 'warn').mockImplementation(() => {})
})
afterEach(() => {
  hosts.forEach((h) => h.dispose())
  warned.mockRestore()
})

/** The agent with what each address answers; what was asked for. */
async function agent(files: { model: Uint8Array; belief?: Uint8Array | Error }, belief: URL | null = urls.belief) {
  const host = new EngineHost(loadModule())
  hosts.push(host)
  const asked: string[] = []
  const info = await loadAgent(host, { name: 'tarok-c6', signals: SHIPPED_SIGNALS, model: urls.model, belief }, async (url) => {
    asked.push(String(url))
    const got = url === urls.model ? files.model : files.belief
    if (!got || got instanceof Error) throw got ?? new Error('HTTP 404')
    return new Uint8Array(got)
  })
  return { host, info, asked }
}
const ask = <T>(h: EngineHost, body: RequestBody) => structuredClone(h.handle({ ...body, id: 1 })) as T

/** The actions of a seeded deal of three agents; the user passes where it can, else takes the picker's slot, as in the native test. */
function deal(h: EngineHost, seed: number) {
  let s = ask<TableState>(h, { kind: 'start', seed: String(seed), level: 'net', temperature: 0 })
  const pick = new Picker(BigInt(seed))
  const slot = (legal: number[]) => (legal.includes(0) ? 0 : legal[pick.index(legal.length)])
  while (!s.isOver) s = s.toAct === 0 ? ask(h, { kind: 'apply', slots: [slot(s.legal)] }) : ask(h, { kind: 'botStep' })
  const actions = JSON.parse(s.snapshot).current.actions as number[]
  return { seed, temperature: 0, actions: digest(actions), n_actions: actions.length, entries: s.result!.entries }
}

describe('criterion 1: without a second file', () => {
  it('asks for one file, and the agent has the identity of that file', async () => {
    const { info, asked } = await agent({ model: modelFile().bytes }, null)
    expect(asked).toEqual([String(urls.model)])
    expect(info.sha256).toBe(modelFile().sha256)
    expect(warned).not.toHaveBeenCalled()
  })
})

describe('criterion 2: with it', () => {
  it.each([
    ['', BELIEF, 'belief-parity.json'],
    [', with 8 bits a weight too', PACKED, 'belief-packed-parity.json'],
  ])('WASM plays the cards of the native build%s', async (_, belief, file) => {
    const { host } = await agent({ model: modelFile().bytes, belief })
    expect(golden(file).length).toBeGreaterThanOrEqual(12)
    for (const want of golden(file)) expect(deal(host, want.seed)).toEqual(want)
  }, 120_000)

  it('the hint draws by it too', async () => {
    const plain = await agent({ model: modelFile().bytes }, null)
    const both = await agent({ model: modelFile().bytes, belief: BELIEF })
    let other = 0
    for (const seed of ['54001', '54002', '54003']) {
      let s = ask<TableState>(plain.host, { kind: 'start', seed, level: 'rules' })
      ask(both.host, { kind: 'start', seed, level: 'rules' })
      while (!s.isOver) {
        let body: RequestBody = { kind: 'botStep' }
        if (s.toAct === 0) {
          const [a, b] = [plain.host, both.host].map((h) => ask<Explanation>(h, { kind: 'explain' }))
          if (JSON.stringify(a.play) !== JSON.stringify(b.play)) other++
          // The network's own numbers do not change.
          expect(b.actions).toEqual(a.actions)
          body = { kind: 'apply', slots: [s.legal[0]] }
        }
        s = ask<TableState>(plain.host, body)
        ask(both.host, body)
      }
    }
    expect(other).toBeGreaterThan(5)
  }, 60_000)
})

describe('criterion 3: a second file that does not come', () => {
  it.each([
    ['is not there', new Error('the model did not load: HTTP 404')],
    ['is broken', BELIEF.slice(0, 5000)],
    ['is another kind of file', modelFile().bytes],
  ])('%s: the agent plays as without it, and the console says why', async (_, belief) => {
    const { host, info } = await agent({ model: modelFile().bytes, belief })
    expect(info.sha256).toBe(modelFile().sha256)
    expect(warned).toHaveBeenCalledTimes(1)
    const plain = await agent({ model: modelFile().bytes }, null)
    // A deal that the agent with the network plays otherwise.
    const told = golden('belief-parity.json').find((d) => deal(plain.host, d.seed).actions !== d.actions)!
    expect(deal(host, told.seed)).toEqual(deal(plain.host, told.seed))
  })

  it('does not come at all: the agent waits a while after the first file, then goes on', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    try {
      const host = new EngineHost(loadModule())
      hosts.push(host)
      let info: ModelInfo | null = null
      const files = { name: 'tarok-c6', signals: SHIPPED_SIGNALS, model: urls.model, belief: urls.belief }
      const never = new Promise<Uint8Array<ArrayBuffer>>(() => {})
      const loaded = loadAgent(host, files, (url) => (url === urls.model ? Promise.resolve(new Uint8Array(modelFile().bytes)) : never)).then((i) => (info = i))
      // The first file is hashed in real time; then the wait begins.
      while (!vi.getTimerCount()) await new Promise((r) => setImmediate(r))
      await vi.advanceTimersByTimeAsync(PATIENCE_MS - 1)
      expect(info).toBeNull()
      await vi.advanceTimersByTimeAsync(2)
      vi.useRealTimers()
      await loaded
      expect(info!.sha256).toBe(modelFile().sha256)
      expect(warned).toHaveBeenCalledTimes(1)
    } finally {
      vi.useRealTimers()
    }
  })

  it('without the first file there is no agent, and the second is not blamed', async () => {
    await expect(agent({ model: new Uint8Array(10), belief: BELIEF })).rejects.toThrow()
    expect(warned).not.toHaveBeenCalled()
  })
})

describe('criterion 4: the identity', () => {
  it('holds both files, and a session of the other agent is refused', async () => {
    const both = await agent({ model: modelFile().bytes, belief: BELIEF })
    expect(both.info.sha256).toBe(`${modelFile().sha256}+${sha(BELIEF)}`)
    const plain = await agent({ model: modelFile().bytes }, null)
    for (const [from, to] of [[both, plain], [plain, both]]) {
      const { snapshot } = ask<TableState>(from.host, { kind: 'start', seed: '7', level: 'net', temperature: 0 })
      expect(() => ask(to.host, { kind: 'restore', snapshot })).toThrow(/does not resume with model/)
      expect(ask<TableState>(from.host, { kind: 'restore', snapshot }).isOver).toBe(false)
    }
  })
})

it('the files that the app ships load, a belief network with them if there is one', async () => {
  const file = join(ROOT, 'models', SHIPPED_NAME, 'belief.safetensors')
  const belief = existsSync(file) ? new Uint8Array(readFileSync(file)) : undefined
  expect(SHIPPED_BELIEF !== null).toBe(belief !== undefined)
  const { info } = await agent({ model: modelFile().bytes, belief }, belief ? urls.belief : null)
  expect(info.sha256).toBe(belief ? `${modelFile().sha256}+${sha(belief)}` : modelFile().sha256)
})

it('the module has the second argument', () => {
  const mod: EngineModule = loadModule()
  expect(() => new mod.NetModel(modelFile().bytes, new Uint8Array(3))).toThrow()
})
