// Precache check of spec 022, criteria 16 and 28.
//
//   16: the released weights are in the service worker's precache manifest,
//       byte for byte the file in models/.
//   28: the precache total (app shell plus weights) is at most 15 MB (G14).
//
// Run from src/app after a build:  node scripts/check-precache.mjs [dist]
// Exit code 1 when a check fails. The functions are also used by
// tests/unit/precache.test.ts on good and bad samples.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, statSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const APP = fileURLToPath(new URL('..', import.meta.url))
export const MODEL = join(APP, '..', '..', 'models', 'tarok-c6', 'model.safetensors')
/** G14: the download of the app, weights included. */
export const LIMIT_BYTES = 15_000_000

/** The URLs of the precache manifest in a generated sw.js. */
export function precacheUrls(swText) {
  return [...swText.matchAll(/\burl:\s*"([^"]+)"/g)].map((m) => m[1])
}

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')

/** The problems of a build folder; an empty list when it passes. */
export function check(dist, model = MODEL, limit = LIMIT_BYTES) {
  const problems = []
  const sw = join(dist, 'sw.js')
  if (!existsSync(sw)) return { problems: [`${sw} is missing: build first`], total: 0, urls: [] }
  const urls = precacheUrls(readFileSync(sw, 'utf8'))
  let total = 0
  for (const url of urls) {
    const file = join(dist, url)
    if (!existsSync(file)) problems.push(`${url} is in the manifest but not in the build`)
    else total += statSync(file).size
  }
  const weights = urls.filter((u) => u.endsWith('.safetensors'))
  // The belief network beside it, where the release has one (spec 054).
  const released = [model, join(dirname(model), 'belief.safetensors')].filter((f) => existsSync(f))
  if (weights.length !== released.length) {
    problems.push(`the precache holds ${weights.length} weight files; it must hold the ${released.length} of the release`)
  } else {
    const held = weights.map((w) => sha(readFileSync(join(dist, w))))
    for (const f of released) if (!held.includes(sha(readFileSync(f)))) problems.push(`${weights.join(', ')} is not the bytes of ${f}`)
  }
  if (total > limit) problems.push(`the precache total ${total} bytes is over ${limit} (G14)`)
  return { problems, total, urls }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const dist = join(APP, process.argv[2] ?? 'dist')
  const { problems, total, urls } = check(dist)
  console.log(`precache: ${urls.length} files, ${total} bytes (${(total / 1e6).toFixed(2)} MB; limit ${LIMIT_BYTES / 1e6} MB)`)
  for (const p of problems) console.error(`  ${p}`)
  process.exit(problems.length ? 1 : 0)
}
