// Spec 050, criteria 13 and 14: the code of a rule set.
import { describe, expect, it } from 'vitest'
import { CODE_VERSION, readRulesCode, ruleChanges, rulesCode } from '../../src/lib/rules-code'
import { DEFAULT_RULES, ENGINE_TOGGLES, PRESET_NAMES, PRESETS, ROWS, rulesText, type RuleValues } from '../../src/lib/rules'
import { loadModule } from './engine-helper'

/** A small fixed generator, so a failure repeats. */
function random(seed: number): () => number {
  let s = seed
  return () => {
    s = (s * 1103515245 + 12345) % 2147483648
    return s / 2147483648
  }
}

function randomRules(next: () => number): RuleValues {
  const out = { ...DEFAULT_RULES }
  for (const id of ENGINE_TOGGLES) {
    const options = ROWS[id].options
    out[id] = options[Math.floor(next() * options.length)].letter
  }
  return out
}

describe('criterion 13: rules to a code and back', () => {
  it('every preset comes back unchanged', () => {
    for (const name of PRESET_NAMES) expect(readRulesCode(rulesCode(PRESETS[name]))).toEqual({ values: PRESETS[name] })
  })

  it('1,000 random sets come back unchanged, and the engine takes each', () => {
    const { Session } = loadModule()
    const next = random(50)
    const seen = new Set<string>()
    for (let k = 0; k < 1000; k++) {
      const values = randomRules(next)
      const code = rulesCode(values)
      seen.add(code)
      const back = readRulesCode(code)
      expect(back).toEqual({ values })
      if (k % 20 === 0) new Session(1n, 'rules', rulesText(values)).free()
    }
    expect(seen.size).toBeGreaterThan(900)
  })

  it('holds the version, one letter for each toggle, and a check sign', () => {
    const code = rulesCode(DEFAULT_RULES)
    expect(code).toHaveLength(1 + ENGINE_TOGGLES.length + 1)
    expect(code[0]).toBe(CODE_VERSION)
    expect(code.slice(1, -1)).toBe(ENGINE_TOGGLES.map((id) => DEFAULT_RULES[id]).join(''))
  })
})

describe('criterion 14: a wrong code', () => {
  const code = rulesCode(PRESETS.majority)

  it('case, spaces and dashes do not matter', () => {
    expect(readRulesCode(` ${code.slice(0, 5).toUpperCase()} - ${code.slice(5)}\n`)).toEqual({ values: PRESETS.majority })
  })

  it('one wrong sign, two swapped ones, a missing and an added one are found', () => {
    for (let i = 1; i < code.length; i++) {
      for (const sign of 'abcd2x') {
        if (sign !== code[i]) expect(readRulesCode(code.slice(0, i) + sign + code.slice(i + 1)), `${i} ${sign}`).toEqual({ error: 'unreadable' })
      }
      if (i + 1 < code.length && code[i] !== code[i + 1]) {
        expect(readRulesCode(code.slice(0, i) + code[i + 1] + code[i] + code.slice(i + 2)), `swap ${i}`).toEqual({ error: 'unreadable' })
      }
      expect(readRulesCode(code.slice(0, i) + code.slice(i + 1)), `without ${i}`).toEqual({ error: 'unreadable' })
    }
    expect(readRulesCode(code + 'a')).toEqual({ error: 'unreadable' })
  })

  it('nothing and nonsense are unreadable', () => {
    for (const text of ['', '   ', 'pravila', '1', '0' + code.slice(1), '<b>']) expect(readRulesCode(text), text).toEqual({ error: 'unreadable' })
  })

  it('a later version says so', () => {
    expect(readRulesCode('2' + code.slice(1))).toEqual({ error: 'newer' })
    expect(readRulesCode('2abcabcabcabcabcabcabcabc')).toEqual({ error: 'newer' })
  })
})

describe('criterion 14: the toggles that would change', () => {
  it('names each with the option before and after, in the order of the screen', () => {
    expect(ruleChanges(DEFAULT_RULES, DEFAULT_RULES)).toEqual([])
    const changes = ruleChanges(DEFAULT_RULES, PRESETS.pagat)
    expect(changes.map((c) => c.id)).toEqual(['S6', 'S41', 'S40', 'S28'])
    expect(changes[0]).toEqual({ id: 'S6', name: ROWS.S6.name, from: 'izključeno', to: 'vključeno' })
  })
})
