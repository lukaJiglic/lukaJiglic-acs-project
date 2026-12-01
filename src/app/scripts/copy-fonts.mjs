// Copies the self-hosted fonts (spec 019, criterion 20) from the pinned
// @fontsource packages into src/fonts, with one OFL.txt for all three.
// Latin and Latin Extended only (č, š, ž). Run from src/app:
//   node scripts/copy-fonts.mjs
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const APP = fileURLToPath(new URL('..', import.meta.url))
const OUT = join(APP, 'src', 'fonts')
const FONTS = [
  ['playfair-display', ['700-normal']],
  ['lora', ['400-normal', '400-italic', '700-normal']],
  ['space-mono', ['400-normal', '700-normal']],
]

mkdirSync(OUT, { recursive: true })
const licences = []
for (const [pkg, styles] of FONTS) {
  const dir = join(APP, 'node_modules', '@fontsource', pkg)
  for (const style of styles) {
    for (const subset of ['latin', 'latin-ext']) {
      const name = `${pkg}-${subset}-${style}.woff2`
      copyFileSync(join(dir, 'files', name), join(OUT, name))
    }
  }
  const version = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8')).version
  licences.push(`==== ${pkg} (from @fontsource/${pkg} ${version}) ====\n\n${readFileSync(join(dir, 'LICENSE'), 'utf8').trim()}\n`)
}
writeFileSync(join(OUT, 'OFL.txt'), licences.join('\n'), 'utf8')
console.log(`copied fonts to ${OUT}`)
