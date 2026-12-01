// Motion rules (spec 019, criteria 22 and 23; the user's global notes).
// GSAP for entrances and card moves; CSS for hover and press.
import { gsap } from 'gsap'

/** Stagger between Home tiles, in seconds: 40 to 70 ms feels natural. */
export const STAGGER_S = 0.055

export function prefersReducedMotion(): boolean {
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

/**
 * A GSAP transform creates a stacking context and traps the z-index of an
 * absolute, fixed or sticky child. Animate leaves only: this throws otherwise.
 */
export function assertAnimatable(el: Element): void {
  for (const child of el.querySelectorAll('*')) {
    const style = getComputedStyle(child)
    const positioned = style.position === 'absolute' || style.position === 'fixed' || style.position === 'sticky'
    if (positioned && style.zIndex !== 'auto' && style.zIndex !== '') {
      throw new Error(`GSAP target holds a ${style.position} child with a z-index`)
    }
  }
}

/** The staggered entrance of a row of tiles; instant with reduced motion. */
export function enterStagger(els: Element[]): void {
  els.forEach(assertAnimatable)
  if (prefersReducedMotion() || els.length === 0) return
  gsap.from(els, {
    opacity: 0,
    y: 18,
    duration: 0.5,
    ease: 'back.out(1.6)',
    stagger: STAGGER_S,
    clearProps: 'transform,opacity',
  })
}
