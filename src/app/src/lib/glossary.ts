// "Slovar" (spec 053, criterion 7): the tarok terms, which stay Slovenian in
// both languages. The texts are in sl.ts and en.ts: `term.<id>` is the term,
// `term.<id>.text` its sentence.
export const GLOSSARY = [
  { id: 'cards', terms: ['tarok', 'skis', 'mond', 'pagat', 'trula', 'talon', 'stih', 'zalozeno'] },
  { id: 'contracts', terms: ['klop', 'tri', 'solo', 'berac', 'soloBrez', 'barvniValat', 'valat', 'klicaniKralj'] },
  { id: 'bonuses', terms: ['kralji', 'kraljUltimo', 'pagatUltimo', 'ultimo', 'kontra'] },
  { id: 'score', terms: ['razlika', 'radelc', 'mondfang'] },
] as const
