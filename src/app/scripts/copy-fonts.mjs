// Copies the self-hosted font (spec 035, criterion 4; spec 019, criterion 20)
// from the pinned @fontsource package into src/fonts, with its OFL.txt.
// Latin and Latin Extended only (č, š, ž). Run from src/app:
//   node scripts/copy-fonts.mjs
import { copyFileSync, mkdirSync, rmSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const APP = fileURLToPath(new URL('..', import.meta.url))
const OUT = join(APP, 'src', 'fonts')
const FONTS = [['atkinson-hyperlegible', ['400-normal', '700-normal']]]

rmSync(OUT, { recursive: true, force: true })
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
