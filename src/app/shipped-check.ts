// The build check of the shipped model (spec 025, criterion 11): the panel
// must not show numbers measured on other weights. Kept apart from
// vite.config.ts so the tests can run it.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import type { Plugin } from 'vite'
import { readSignals } from './src/model/signals.ts'

const FILES = ['model.safetensors', 'signals.json', 'strength.json']

/** The folder that shipped.ts names, the same one for its three files. */
export function shippedFolder(source: string): string {
  const named = [...source.matchAll(/models\/([\w.-]+)\/([\w.-]+)['"]/g)]
  const folders = [...new Set(named.map((m) => m[1]))]
  if (folders.length !== 1 || !FILES.every((f) => named.some((m) => m[2] === f))) {
    throw new Error(`src/model/shipped.ts must name one model folder for ${FILES.join(', ')}; it names: ${folders.join(', ')}`)
  }
  return folders[0]
}

/** Throws when the release is not whole; gives its name. */
export function checkShipped(shipped: string, models: string): string {
  const folder = shippedFolder(readFileSync(shipped, 'utf8'))
  for (const f of FILES) {
    if (!existsSync(join(models, folder, f))) throw new Error(`models/${folder}/${f} is missing; the app ships this model`)
  }
  // Spec 054, criterion 6: a second weight file that is forgotten would play another agent than the measured one.
  const line = readFileSync(shipped, 'utf8').match(/^export const SHIPPED_BELIEF: URL \| null =\s*(null$|new URL\(\s*'[^']*\/belief\.safetensors',)/m)
  if (!line) throw new Error('src/model/shipped.ts must say SHIPPED_BELIEF: null or a new URL of belief.safetensors')
  const named = line[1] !== 'null'
  const file = join(models, folder, 'belief.safetensors')
  const there = existsSync(file)
  if (named && !there) throw new Error(`models/${folder}/belief.safetensors is missing; SHIPPED_BELIEF names it`)
  if (there && !named) throw new Error(`models/${folder}/belief.safetensors is there, but SHIPPED_BELIEF does not name it`)
  if (there) {
    const notes = join(models, folder, 'MODEL.md')
    const sha = createHash('sha256').update(readFileSync(file)).digest('hex')
    if (!existsSync(notes) || !readFileSync(notes, 'utf8').includes(sha)) throw new Error(`models/${folder}/MODEL.md does not name the SHA-256 of belief.safetensors, ${sha}`)
  }
  const signals = JSON.parse(readFileSync(join(models, folder, 'signals.json'), 'utf8'))
  readSignals(signals)
  const measured = signals.weights?.sha256
  const sha = createHash('sha256').update(readFileSync(join(models, folder, 'model.safetensors'))).digest('hex')
  if (measured !== sha) {
    throw new Error(`models/${folder}/signals.json was measured on weights with SHA-256 ${measured}; the shipped weights have ${sha}`)
  }
  return folder
}

export function shippedCheck(): Plugin {
  return {
    name: 'shipped-model-check',
    apply: 'build',
    buildStart() {
      checkShipped(
        fileURLToPath(new URL('./src/model/shipped.ts', import.meta.url)),
        fileURLToPath(new URL('../../models', import.meta.url)),
      )
    },
  }
}
