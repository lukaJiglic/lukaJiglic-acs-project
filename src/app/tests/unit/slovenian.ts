// The check of spec 053, criterion 3: words with č, š or ž in a text of the
// English app that are not terms of the game. Shared with the browser test.

/** The terms with such a letter, which stay Slovenian (reading 2), and the mark on the škis. */
const TERMS = /^(škis|berač|š)$/i

export function slovenianIn(text: string): string[] {
  return (text.match(/\p{L}+/gu) ?? []).filter((w) => /[čšž]/i.test(w) && !TERMS.test(w))
}
