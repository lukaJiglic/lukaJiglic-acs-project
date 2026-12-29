// Spec 025, criteria 10 and 11: one file names the shipped model, and the
// build refuses a signals file that does not belong to the weights.
import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, relative } from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import { checkShipped, shippedCheck, shippedFolder } from '../../shipped-check'
import { STRENGTH } from '../../src/game/strength'
import { SHIPPED_NAME, SHIPPED_SIGNALS } from '../../src/model/shipped'
import { readSignals } from '../../src/model/signals'

const APP = join(__dirname, '..', '..')
const SRC = join(APP, 'src')
const MODELS = join(APP, '..', '..', 'models')
const SHIPPED = join(SRC, 'model', 'shipped.ts')
const walk = (dir: string): string[] =>
  readdirSync(dir).flatMap((n) => {
    const p = join(dir, n)
    return statSync(p).isDirectory() ? walk(p) : [p]
  })

describe('criterion 10: one file names the shipped model', () => {
  it('no other file under src/app/src names a model folder or tarok-c', () => {
    const names = readdirSync(MODELS).filter((n) => statSync(join(MODELS, n)).isDirectory())
    expect(names).toContain('tarok-c6')
    const named = walk(SRC)
      .filter((f) => !f.includes(join('engine', 'pkg')))
      // A lesson names the model that chose its moves (spec 028); it loads none.
      .filter((f) => !(f.includes(join(SRC, 'lessons')) && f.endsWith('.json')))
      .filter((f) => /\.(ts|vue|css|js|json)$/.test(f))
      .filter((f) => {
        const text = readFileSync(f, 'utf8')
        return /tarok-c|models\/\w/.test(text) || names.some((n) => text.includes(n))
      })
      .map((f) => relative(SRC, f).replaceAll('\\', '/'))
    expect(named).toEqual(['model/shipped.ts'])
  })

  it('the strength line and the signals are of that model', () => {
    const folder = shippedFolder(readFileSync(SHIPPED, 'utf8'))
    expect(SHIPPED_NAME).toBe(folder)
    expect(STRENGTH.model).toBe(folder)
    const file = JSON.parse(readFileSync(join(MODELS, folder, 'signals.json'), 'utf8'))
    expect(SHIPPED_SIGNALS).toEqual(readSignals(file))
  })
})

const signals = () => JSON.parse(readFileSync(join(MODELS, 'tarok-c6', 'signals.json'), 'utf8'))

describe('criterion 11: the numbers the panel reads', () => {
  it('are those of the file, by role and by phase', () => {
    const f = signals()
    const s = readSignals(f)
    expect(s.partner.declarer).toEqual({
      accuracy: f.g8.declarer.accuracy.value,
      decisions: f.g8.declarer.decisions,
      deals: f.g8.declarer.deals,
    })
    expect(s.partner.opponent!.accuracy).toBe(f.g8.opponent.accuracy.value)
    const phases = f.g10.q_taken.per_phase
    expect(s.qError).toEqual({
      bidding: phases.bidding.mae.value,
      contractChoice: phases['contract choice'].mae.value,
      kingCall: phases['king call'].mae.value,
      talonPick: phases['talon pick'].mae.value,
      discard: phases.discard.mae.value,
      announcements: phases.announcements.mae.value,
      play: phases.play.mae.value,
    })
  })

  it('a role that was not measured is null; a missing field is an error with its path', () => {
    const f = signals()
    f.g8.opponent = { n: 0 }
    expect(readSignals(f).partner.opponent).toBeNull()
    delete f.g8.opponent
    expect(() => readSignals(f)).toThrow(/g8\.opponent/)
    const g = signals()
    delete g.g10.q_taken.per_phase['king call']
    expect(() => readSignals(g)).toThrow(/king call/)
    const t = signals()
    t.g8.declarer.accuracy.value = '0.7'
    expect(() => readSignals(t)).toThrow(/g8\.declarer\.accuracy\.value/)
  })
})

describe('criterion 11: the build check', () => {
  const dirs: string[] = []
  afterEach(() => dirs.splice(0).forEach((d) => rmSync(d, { recursive: true, force: true })))

  /** A small release that passes, in its own folder. */
  function release(): { shipped: string; models: string; file: (n: string) => string } {
    const root = mkdtempSync(join(tmpdir(), 'shipped-'))
    dirs.push(root)
    const models = join(root, 'models')
    mkdirSync(join(models, 'tarok-x1'), { recursive: true })
    const file = (n: string) => join(models, 'tarok-x1', n)
    const weights = Buffer.from('not really weights')
    writeFileSync(file('model.safetensors'), weights)
    writeFileSync(file('strength.json'), '{}')
    const s = signals()
    s.weights.sha256 = createHash('sha256').update(weights).digest('hex')
    writeFileSync(file('signals.json'), JSON.stringify(s))
    const shipped = join(root, 'shipped.ts')
    // The release of these tests has no belief network, whatever the app ships.
    const none = readFileSync(SHIPPED, 'utf8').replace(/(SHIPPED_BELIEF: URL \| null = ).*/, '$1null')
    writeFileSync(shipped, none.replaceAll('tarok-c6', 'tarok-x1'))
    writeFileSync(file('MODEL.md'), `SHA-256 ${createHash('sha256').update('x').digest('hex')}`)
    return { shipped, models, file }
  }

  it('spec 054, criterion 6: a belief network in the folder is named, and a named one is there', () => {
    const named = (r: ReturnType<typeof release>) => {
      const text = readFileSync(r.shipped, 'utf8')
      const none = 'export const SHIPPED_BELIEF: URL | null = null'
      expect(text).toContain(none)
      writeFileSync(r.shipped, text.replace(none, "export const SHIPPED_BELIEF: URL | null = new URL('../../../../models/tarok-x1/belief.safetensors', import.meta.url)"))
    }
    const forgotten = release()
    writeFileSync(forgotten.file('belief.safetensors'), 'x')
    expect(() => checkShipped(forgotten.shipped, forgotten.models)).toThrow(/belief\.safetensors.*SHIPPED_BELIEF/)
    named(forgotten)
    expect(checkShipped(forgotten.shipped, forgotten.models)).toBe('tarok-x1')
    // Another file than the measured one, which MODEL.md names.
    writeFileSync(forgotten.file('belief.safetensors'), 'y')
    expect(() => checkShipped(forgotten.shipped, forgotten.models)).toThrow(/MODEL\.md does not name/)
    // A line that is only a comment names nothing.
    const comment = release()
    writeFileSync(comment.file('belief.safetensors'), 'x')
    writeFileSync(comment.shipped, `${readFileSync(comment.shipped, 'utf8')}\n// export const SHIPPED_BELIEF: URL | null = new URL('../../../../models/tarok-x1/belief.safetensors', import.meta.url)\n`)
    expect(() => checkShipped(comment.shipped, comment.models)).toThrow(/does not name it/)
    const missing = release()
    named(missing)
    expect(() => checkShipped(missing.shipped, missing.models)).toThrow(/belief\.safetensors is missing/)
  })

  it('passes for the shipped model, and runs in the build only', () => {
    expect(checkShipped(SHIPPED, MODELS)).toBe('tarok-c6')
    expect(shippedCheck().apply).toBe('build')
    expect(readFileSync(join(APP, 'vite.config.ts'), 'utf8')).toContain('shippedCheck()')
  })

  it('fails on a missing file, a missing field and another SHA-256', () => {
    const ok = release()
    expect(checkShipped(ok.shipped, ok.models)).toBe('tarok-x1')

    const missing = release()
    rmSync(missing.file('signals.json'))
    expect(() => checkShipped(missing.shipped, missing.models)).toThrow(/signals\.json is missing/)

    const field = release()
    const s = JSON.parse(readFileSync(field.file('signals.json'), 'utf8'))
    delete s.g10.q_taken.per_phase.play.mae
    writeFileSync(field.file('signals.json'), JSON.stringify(s))
    expect(() => checkShipped(field.shipped, field.models)).toThrow(/per_phase\.play\.mae/)

    const other = release()
    writeFileSync(other.file('model.safetensors'), 'other weights')
    expect(() => checkShipped(other.shipped, other.models)).toThrow(/SHA-256/)
  })

  it('fails when the file names two model folders', () => {
    const two = release()
    writeFileSync(two.shipped, readFileSync(two.shipped, 'utf8').replace('tarok-x1/signals.json', 'tarok-x2/signals.json'))
    expect(() => checkShipped(two.shipped, two.models)).toThrow(/one model folder/)
  })
})
