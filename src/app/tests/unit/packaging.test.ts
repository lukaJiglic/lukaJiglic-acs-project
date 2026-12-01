// Criterion 18: versions pinned exactly, a committed lock file, Node pinned.
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

const APP = join(__dirname, '..', '..')
const pkg = JSON.parse(readFileSync(join(APP, 'package.json'), 'utf8'))

describe('criterion 18: packages', () => {
  it('names the stack of D52', () => {
    const all = { ...pkg.dependencies, ...pkg.devDependencies }
    for (const name of ['vue', 'pinia', 'vite', 'typescript', '@vueuse/core', 'vite-plugin-pwa']) {
      expect(all[name], name).toBeTruthy()
    }
  })

  it('pins every version exactly', () => {
    const all = { ...pkg.dependencies, ...pkg.devDependencies }
    for (const [name, version] of Object.entries(all)) {
      expect(version, name).toMatch(/^\d+\.\d+\.\d+$/)
    }
  })

  it('has a lock file that matches package.json', () => {
    const lockPath = join(APP, 'package-lock.json')
    expect(existsSync(lockPath)).toBe(true)
    const lock = JSON.parse(readFileSync(lockPath, 'utf8'))
    expect(lock.lockfileVersion).toBe(3)
    const root = lock.packages['']
    expect(root.dependencies).toEqual(pkg.dependencies)
    expect(root.devDependencies).toEqual(pkg.devDependencies)
    for (const [name, version] of Object.entries({ ...pkg.dependencies, ...pkg.devDependencies })) {
      expect(lock.packages[`node_modules/${name}`]?.version, name).toBe(version)
    }
  })

  it('pins Node 24 in package.json and .nvmrc', () => {
    expect(pkg.engines.node).toBe('>=24 <25')
    expect(readFileSync(join(APP, '.nvmrc'), 'utf8').trim()).toBe('24')
  })
})
