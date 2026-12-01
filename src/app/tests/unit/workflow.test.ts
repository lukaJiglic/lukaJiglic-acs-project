// @vitest-environment node
// Criterion 60: .github/workflows/app.yml runs the checks, then deploys.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

const yml = readFileSync(join(__dirname, '..', '..', '..', '..', '.github', 'workflows', 'app.yml'), 'utf8')

function block(name: string): string {
  const start = yml.indexOf(`\n  ${name}:`)
  if (start < 0) throw new Error(`no ${name} block`)
  const rest = yml.slice(start + 1)
  const end = rest.slice(1).search(/\n {2}\S|\n\S/)
  return end < 0 ? rest : rest.slice(0, end + 1)
}

describe('criterion 60: the app workflow', () => {
  it('runs on pushes and pull requests that touch the app, the engine, the cards or itself', () => {
    for (const trigger of ['push', 'pull_request']) {
      const b = block(trigger)
      for (const path of ['src/app/**', 'src/engine/**', 'src/bots/**', 'src/assets/cards/**', '.github/workflows/app.yml']) {
        expect(b, `${trigger} ${path}`).toContain(`'${path}'`)
      }
    }
  })

  it('runs the binding checks and the WASM build, lint, type check, unit and parity tests, the card check, browser tests, then the build', () => {
    const steps = [
      'cargo install wasm-bindgen-cli --version 0.2.130 --locked',
      'cargo fmt --check',
      'cargo clippy --locked --all-targets -- -D warnings',
      'cargo test --locked',
      'node scripts/build-wasm.mjs',
      'eslint . --max-warnings 0',
      'vue-tsc --noEmit',
      'vitest run',
      'generate.py --check',
      'playwright test',
      'vite build',
    ]
    let at = -1
    for (const step of steps) {
      const i = yml.indexOf(step)
      expect(i, step).toBeGreaterThan(at)
      at = i
    }
  })

  it('deploys to Pages only on a push to main, after the checks', () => {
    const deploy = yml.slice(yml.indexOf('\n  deploy:'))
    expect(deploy).toContain('needs: app')
    expect(deploy).toContain("if: github.event_name == 'push' && github.ref == 'refs/heads/main'")
    expect(deploy).toContain('actions/deploy-pages@')
    expect(yml).toContain('actions/upload-pages-artifact@')
  })
})
