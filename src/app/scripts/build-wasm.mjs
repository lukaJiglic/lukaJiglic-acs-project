// Builds the engine module for the browser (spec 019, criterion 1):
// cargo for wasm32-unknown-unknown, then wasm-bindgen 0.2.130 (no
// wasm-pack, reading 1). Output: src/engine/pkg (not committed).
// Run from src/app:  node scripts/build-wasm.mjs
import { execFileSync } from 'node:child_process'
import { readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { gzipSync } from 'node:zlib'

const APP = fileURLToPath(new URL('..', import.meta.url))
const CRATE = join(APP, 'engine-wasm')
const OUT = join(APP, 'src', 'engine', 'pkg')
const WASM = join(CRATE, 'target', 'wasm32-unknown-unknown', 'release', 'tarok_wasm.wasm')
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, stdio: 'inherit' })

const version = execFileSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).trim()
if (version !== 'wasm-bindgen 0.2.130') {
  console.error(`need wasm-bindgen 0.2.130, found "${version}"`)
  process.exit(1)
}
run('cargo', ['build', '--locked', '--release', '--target', 'wasm32-unknown-unknown'], CRATE)
run('wasm-bindgen', ['--target', 'web', '--out-dir', OUT, WASM], APP)

const out = join(OUT, 'tarok_wasm_bg.wasm')
const raw = statSync(out).size
const gz = gzipSync(readFileSync(out), { level: 9 }).length
console.log(`tarok_wasm_bg.wasm: ${raw} bytes, ${gz} bytes gzipped`)
