// Criteria 26 (the binding runs in a Web Worker) and 27 (two Pinia stores).
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { EngineClient, type WorkerLike } from '../../src/engine/client'
import type { Reply, Request } from '../../src/engine/protocol'
import { useGameStore } from '../../src/stores/game'

const SRC = join(__dirname, '..', '..', 'src')

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n)
    return statSync(p).isDirectory() ? walk(p) : [p]
  })
}

/** A fake worker that answers each request on the next tick. */
class FakeWorker implements WorkerLike {
  sent: Request[] = []
  onmessage: ((e: MessageEvent<Reply>) => void) | null = null
  constructor(private answer: (r: Request) => Reply) {}
  postMessage(msg: Request): void {
    this.sent.push(msg)
    queueMicrotask(() => this.onmessage?.({ data: this.answer(msg) } as MessageEvent<Reply>))
  }
}

beforeEach(() => setActivePinia(createPinia()))

describe('criterion 26: the binding runs in a Web Worker', () => {
  it('only the worker imports the WASM module', () => {
    const offenders = walk(SRC)
      .filter((f) => /\.(ts|vue)$/.test(f))
      .filter((f) => !f.endsWith(join('engine', 'worker.ts')))
      // The module itself (built by scripts/build-wasm.mjs).
      .filter((f) => !f.includes(join('engine', 'pkg')))
      // An import of the module or of a .wasm file, static or dynamic.
      .filter((f) =>
        /(?:from|import)\s*\(?\s*['"][^'"]*(?:pkg\/tarok_wasm|\.wasm)['"]/.test(readFileSync(f, 'utf8')),
      )
      .map((f) => relative(SRC, f))
    expect(offenders).toEqual([])
  })

  it('the worker loads the WASM module and asks it for the engine version', () => {
    const worker = readFileSync(join(SRC, 'engine', 'worker.ts'), 'utf8')
    expect(worker).toContain("from './pkg/tarok_wasm.js'")
    expect(worker).toContain('new EngineHost(mod)')
    const host = readFileSync(join(SRC, 'engine', 'host.ts'), 'utf8')
    expect(host).toContain('this.mod.engineVersion()')
  })

  it('the page thread starts the worker as a module worker', () => {
    const src = readFileSync(join(SRC, 'engine', 'connect.ts'), 'utf8')
    expect(src).toMatch(/new Worker\(\s*new URL\('\.\/worker\.ts', import\.meta\.url\)/)
    expect(src).toContain("type: 'module'")
  })

  it('the client sends requests and matches replies by id', async () => {
    const fake = new FakeWorker((r) => ({ id: r.id, ok: true, value: { engineVersion: '9.9.9' } }))
    const client = new EngineClient(fake)
    const [a, b] = await Promise.all([client.request({ kind: 'hello' }), client.request({ kind: 'hello' })])
    expect(a).toEqual({ engineVersion: '9.9.9' })
    expect(b).toEqual({ engineVersion: '9.9.9' })
    expect(fake.sent.map((m) => m.id)).toEqual([1, 2])
  })

  it('an error reply rejects the request', async () => {
    const fake = new FakeWorker((r) => ({ id: r.id, ok: false, error: 'illegal slot 7' }))
    const client = new EngineClient(fake)
    await expect(client.request({ kind: 'hello' })).rejects.toThrow('illegal slot 7')
  })

  it('a worker that fails rejects the waiting and later requests', async () => {
    const silent: WorkerLike = { postMessage: () => {}, onmessage: null, onerror: null }
    const client = new EngineClient(silent)
    const waiting = client.request({ kind: 'hello' })
    silent.onerror!(new ErrorEvent('error', { message: 'no wasm' }))
    await expect(waiting).rejects.toThrow('no wasm')
    await expect(client.request({ kind: 'hello' })).rejects.toThrow('no wasm')
  })

  it('the game store talks to the engine by messages', async () => {
    const fake = new FakeWorker((r) => ({ id: r.id, ok: true, value: { engineVersion: '0.4.0' } }))
    const game = useGameStore()
    game.connect(new EngineClient(fake))
    await game.hello()
    expect(fake.sent[0].kind).toBe('hello')
    expect(game.engineVersion).toBe('0.4.0')
  })
})

describe('criterion 27: two Pinia stores (and the rules store of spec 036, criterion 25, the adviser of spec 029 and the lesson of spec 028)', () => {
  it('one for the game and session, one for the table UI, one for the chosen rules, one for the evening at a real table, one for a lesson, one for the daily deal, one each for the grades, the puzzles, the bidding practice and the calculator', () => {
    const ids = walk(SRC)
      .filter((f) => /\.(ts|vue)$/.test(f))
      .flatMap((f) => [...readFileSync(f, 'utf8').matchAll(/defineStore\(\s*'([^']+)'/g)].map((m) => m[1]))
    expect(ids.sort()).toEqual(['adviser', 'bidding', 'calculator', 'daily', 'game', 'grades', 'lesson', 'puzzle', 'rules', 'table'])
  })
})
