// Criteria 22 (stagger 40 to 70 ms) and 23 (GSAP rules, reduced motion).
import { afterEach, describe, expect, it, vi } from 'vitest'
import { gsap } from 'gsap'
import { assertAnimatable, enterStagger, STAGGER_S } from '../../src/lib/motion'
import { setReducedMotion } from './setup'

afterEach(() => {
  vi.restoreAllMocks()
  setReducedMotion(false)
  document.body.innerHTML = ''
})

function tiles(n: number): HTMLElement[] {
  return Array.from({ length: n }, () => {
    const el = document.createElement('div')
    document.body.appendChild(el)
    return el
  })
}

describe('criterion 22: staggered tiles', () => {
  it('the stagger lies in 40 to 70 ms', () => {
    expect(STAGGER_S).toBeGreaterThanOrEqual(0.04)
    expect(STAGGER_S).toBeLessThanOrEqual(0.07)
  })

  it('enterStagger runs one GSAP tween with that stagger', () => {
    const from = vi.spyOn(gsap, 'from')
    enterStagger(tiles(3))
    expect(from).toHaveBeenCalledTimes(1)
    const vars = from.mock.calls[0][1] as gsap.TweenVars
    expect(vars.stagger).toBe(STAGGER_S)
  })
})

describe('criterion 23: GSAP rules', () => {
  it('with prefers-reduced-motion the entrance is instant', () => {
    setReducedMotion(true)
    const from = vi.spyOn(gsap, 'from')
    const els = tiles(3)
    enterStagger(els)
    expect(from).not.toHaveBeenCalled()
    for (const el of els) expect(el.style.opacity).not.toBe('0')
  })

  it('refuses an element that holds an absolutely positioned child with a z-index', () => {
    const wrapper = document.createElement('div')
    const child = document.createElement('div')
    child.style.position = 'absolute'
    child.style.zIndex = '5'
    wrapper.appendChild(child)
    document.body.appendChild(wrapper)
    expect(() => assertAnimatable(wrapper)).toThrow(/z-index/)
    expect(() => enterStagger([wrapper])).toThrow(/z-index/)
  })

  it('refuses a fixed or sticky child with a z-index too', () => {
    for (const position of ['fixed', 'sticky']) {
      const wrapper = document.createElement('div')
      const child = document.createElement('div')
      child.style.position = position
      child.style.zIndex = '2'
      wrapper.appendChild(child)
      document.body.appendChild(wrapper)
      expect(() => assertAnimatable(wrapper), position).toThrow(/z-index/)
    }
  })

  it('accepts a leaf or a child without z-index', () => {
    const wrapper = document.createElement('div')
    const child = document.createElement('div')
    child.style.position = 'absolute'
    wrapper.appendChild(child)
    document.body.appendChild(wrapper)
    expect(() => assertAnimatable(wrapper)).not.toThrow()
  })
})
