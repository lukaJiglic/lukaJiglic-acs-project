// The rules screen SC-07 (spec 036, criteria 22 to 24): the toggles of
// docs/planning/rule-switches.md section 2, without the 3-player ones
// (S36 to S39), in its groups. The twelve T0 toggles and the switch S6/S7,
// one row (D247), can be changed; every later toggle shows the value the
// app plays. The engine is the source of the T0 letters and
// the presets: tests/unit/rules.test.ts checks this file against
// rulesCatalog() of the WASM module.

/** The text form's toggles, in the engine's order (`Rules::TOGGLES`). */
export const ENGINE_TOGGLES = ['S6', 'S14', 'S15', 'S18', 'S22', 'S25', 'S26', 'S28', 'S29', 'S31', 'S32', 'S33', 'S40', 'S41'] as const
export type EngineToggle = (typeof ENGINE_TOGGLES)[number]

/** A rule set: each engine toggle's letter. */
export type RuleValues = Record<EngineToggle, string>

export const DEFAULT_RULES: RuleValues = {
  S6: 'b',
  S14: 'a',
  S15: 'a',
  S18: 'a',
  S22: 'a',
  S25: 'a',
  S26: 'a',
  S28: 'b',
  S29: 'a',
  S31: 'a',
  S32: 'a',
  S33: 'a',
  S40: 'a',
  S41: 'b',
}

export type PresetName = 'default' | 'pagat' | 'majority' | 'taroknet'
export const PRESET_NAMES: PresetName[] = ['default', 'pagat', 'majority', 'taroknet']

/** Each preset's letters (spec 036, reading 19; the engine's `Rules::preset`). */
export const PRESETS: Record<PresetName, RuleValues> = {
  default: { ...DEFAULT_RULES },
  pagat: { ...DEFAULT_RULES, S6: 'a', S28: 'a', S40: 'b', S41: 'a' },
  majority: { ...DEFAULT_RULES, S6: 'a', S14: 'b', S25: 'b', S29: 'b', S40: 'b', S41: 'a' },
  taroknet: { ...DEFAULT_RULES, S14: 'b', S15: 'b', S18: 'b', S25: 'b', S26: 'b', S29: 'b', S31: 'b', S40: 'b', S41: 'a' },
}

export const PRESET_LABELS: Record<PresetName | 'custom', string> = {
  default: 'Default',
  pagat: 'pagat.com',
  majority: 'Večina virov',
  taroknet: 'Tarok.net',
  custom: 'Po meri',
}

/** The scoring toggles (D47; S41 of spec 041): a network covers them by `trained_rules` (reading 15). */
export const SCORING: EngineToggle[] = ['S15', 'S22', 'S25', 'S26', 'S28', 'S29', 'S31', 'S32', 'S33', 'S41']

export interface Option {
  letter: string
  label: string
}

/**
 * One row of the screen. `kind`: "t0" can be changed; "later" shows
 * `plays`, the value the app plays, with the tag "še ni na voljo".
 */
export interface ToggleRow {
  id: string
  name: string
  line: string
  options: Option[]
  kind: 't0' | 'later'
  /** A later toggle's value in the app (rule-switches.md section 7). */
  plays?: string
}

export interface RuleGroup {
  id: string
  title: string
  rows: ToggleRow[]
}

const later = (id: string, name: string, line: string, options: Option[], plays: string): ToggleRow => ({
  id,
  name,
  line,
  options,
  kind: 'later',
  plays,
})
const t0 = (id: EngineToggle, name: string, line: string, options: Option[]): ToggleRow => ({
  id,
  name,
  line,
  options,
  kind: 't0',
})
const o = (letter: string, label: string): Option => ({ letter, label })

export const GROUPS: RuleGroup[] = [
  {
    id: 'dealing',
    title: 'Deljenje',
    rows: [
      later('S1', 'Obvezni klop', 'Kdaj se namesto licitacije igra klop.', [o('a', 'po deljenju brez taroka in pri vsoti 0'), o('b', 'nikoli'), o('c', 'tudi pri vsakih 500')], 'b'),
      later('S2', 'Igralci za mizo', 'Ali za mizo sedi pet igralcev in delivec počiva.', [o('a', 'štirje'), o('b', 'pet, delivec počiva')], 'a'),
    ],
  },
  {
    id: 'bidding',
    title: 'Licitacija in igre',
    rows: [
      later('S3', 'Višja igra', 'Ali sme zmagovalec licitacije igrati višjo igro.', [o('a', 'da'), o('b', 'ne, samo licitirano')], 'a'),
      later('S4', 'Klop', 'Ali se igra klop, ko vsi rečejo naprej.', [o('a', 'da'), o('b', 'ne')], 'a'),
      later('S5', 'Pikolo', 'Igra, v kateri igralec pobere natanko en štih.', [o('a', 'ne'), o('b', 'da, 70'), o('c', 'da, 35')], 'a'),
      t0('S6', 'Odprti berač in barvni valat', 'Berač z odprtimi kartami in valat, v katerem barve pobijejo taroke.', [o('a', 'vključeno'), o('b', 'izključeno')]),
      later('S8', 'Vrednost barvnega valata', 'Koliko je vreden barvni valat.', [o('a', '125'), o('b', 'po igri: 125, 150, 175, 250')], 'a'),
      later('S9', 'Barvni valat s partnerjem', 'Ali se igra s partnerjem lahko zviša v barvni valat.', [o('a', 'ne'), o('b', 'da')], 'a'),
      later('S10', 'Barve pred taroki', 'Ali mora igralec v barvnem valatu najprej igrati barve.', [o('a', 'ne'), o('b', 'da')], 'a'),
      later('S11', 'Vrednost valata', 'Koliko je vreden valat.', [o('a', '500, tihi 250'), o('b', 'po igri')], 'a'),
    ],
  },
  {
    id: 'talon',
    title: 'Kralj in talon',
    rows: [
      later('S12', 'Klicani kralj v talonu', 'Kaj velja, ko je klicani kralj v talonu.', [o('a', 'igralec igra sam'), o('b', 'kot a, plus 5 točk'), o('c', 'mora vzeti kup s kraljem')], 'a'),
      later('S13', 'Klic s štirimi kralji', 'Koga kliče igralec, ki ima vse štiri kralje.', [o('a', 'svojega kralja'), o('b', 'karto trule'), o('c', 'četrtega kralja')], 'a'),
      t0('S14', 'Taroki med založenimi', 'Ali smeš založiti taroke.', [o('a', 'dovoljeno, pokazani'), o('b', 'samo, ko drugače ne gre')]),
    ],
  },
  {
    id: 'announcements',
    title: 'Napovedi in kontra',
    rows: [
      t0('S15', 'Kralj ultimo', 'Bonus za zadnji štih s klicanim kraljem.', [o('a', '10 / 20'), o('b', '10 / 20, igralec 25 / 50')]),
      t0('S41', 'Kdo zapiše pagat ultimo', 'Kdo zapiše točke za pagat ultimo, dobljen ali izgubljen, tihi ali napovedan.', [o('a', 'vsa stran'), o('b', 'samo, kdor ga je igral')]),
      later('S16', 'Izgubljen tihi pagat ultimo', 'Kdo plača, ko pagat pade v zadnjem štihu brez napovedi.', [o('a', 'vsa stran, 25'), o('b', 'samo imetnik pagata'), o('c', 'šteje samo kot izguba')], 'a'),
      later('S17', 'Bonusi v solo brez', 'Ali v solo brez štejejo trula, kralji in ultimo.', [o('a', 'ne'), o('b', 'da')], 'a'),
      t0('S18', 'Stopnje kontre', 'Kako daleč gre podvajanje.', [o('a', 'štiri, do ×16'), o('b', 'dve, do ×4')]),
      later('S19', 'Kontra v klopu', 'Ali sme kdo podvojiti klop.', [o('a', 'ne'), o('b', 'ena stopnja'), o('c', 'poraženec plača 140'), o('d', 'kontra in re')], 'a'),
      later('S20', 'Neuspela kontra', 'Kdo plača kontro, ki ne uspe.', [o('a', 'vsa stran'), o('b', 'kdor je rekel kontra'), o('c', 'drugi dobijo razliko')], 'a'),
      later('S21', 'Tihi bonusi pod kontro', 'Ali kontra na igro množi tudi tihe bonuse.', [o('a', 'ne'), o('b', 'tihi valat da')], 'a'),
    ],
  },
  {
    id: 'play',
    title: 'Igranje',
    rows: [
      t0('S22', 'Mond v štihu s trulo', 'Ali mond plača, ko štih s trulo pobere pagat.', [o('a', 'mondfang velja'), o('b', 'brez mondfanga')]),
      t0('S40', 'Trula v enem štihu', 'Kdaj pagat pobere štih s škisom in mondom.', [o('a', 'samo, če pade zadnji'), o('b', 'v vsakem vrstnem redu')]),
      later('S23', 'Mond na izhodu v klopu', 'Ali sme igralec v klopu izigrati mond pred škisom.', [o('a', 'da'), o('b', 'ne')], 'a'),
    ],
  },
  {
    id: 'scoring',
    title: 'Točkovanje',
    rows: [
      later('S24', 'Prag za zmago', 'Koliko točk potrebuje igralčeva stran.', [o('a', '36 točk'), o('b', '35 točk in ena karta')], 'b'),
      t0('S25', 'Zaokroževanje', 'Ali se razlika zaokroži na 5.', [o('a', 'na 5, tudi v klopu'), o('b', 'točno')]),
      t0('S26', 'Delež partnerja', 'Koliko zapiše partner.', [o('a', 'enako kot igralec'), o('b', 'polovico')]),
      later('S27', 'Način točkovanja', 'Kako se zapišejo rezultati.', [o('a', 'na papir'), o('b', 'za denar'), o('c', 'proti povprečju mize')], 'a'),
      t0('S28', 'Poln v klopu', 'Kdaj je igralec v klopu poln.', [o('a', 'več kot 35 točk'), o('b', '35 točk ali več')]),
      t0('S29', 'Mondfang', 'Kazen za izgubljen mond.', [o('a', '−20'), o('b', '−21')]),
      later('S30', 'Mond, ki ga ujame partner', 'Kdo plača, ko mond ujame partnerjev škis.', [o('a', 'imetnik'), o('b', 'oba')], 'a'),
      t0('S31', 'Solo brez', 'Ali solo brez šteje razliko.', [o('a', '80'), o('b', '80 in razlika')]),
    ],
  },
  {
    id: 'session',
    title: 'Seja in radelci',
    rows: [
      t0('S32', 'Radelci', 'Kdaj vsi dobijo radelc.', [o('a', 'klop, berač in višje, vsak valat'), o('b', 'samo klop'), o('c', 'brez radelcev')]),
      t0('S33', 'Brisanje radelca', 'Kako se radelc porabi.', [o('a', 'samo ob zmagi'), o('b', 'po naslednji igri')]),
      later('S34', 'Neporabljeni radelci', 'Koliko stane radelc, ki ostane ob koncu seje.', [o('a', '−100'), o('b', 'nič'), o('c', '−40'), o('d', '−70')], 'd'),
      later('S35', 'Konec seje', 'Kdaj se seja konča.', [o('a', 'krog škisa'), o('b', 'določeno število iger'), o('c', 'ko jo končaš')], 'c'),
    ],
  },
]

/** Every row by id. */
export const ROWS: Record<string, ToggleRow> = Object.fromEntries(GROUPS.flatMap((g) => g.rows).map((r) => [r.id, r]))

/**
 * Each preset's warning (reading 19, rule-switches.md section 4): what its
 * source does not say ("?" → the Default) and its T1 or T2 values the app
 * does not have (the Default holds). Majority's source does not settle S7,
 * but S6 and S7 are one switch (D247) and S6 is on there, so S7 is not
 * listed: the Default does not hold for it.
 */
export const PRESET_WARNINGS: Record<PresetName, { unknown: string[]; notInApp: string[] }> = {
  default: { unknown: [], notInApp: [] },
  pagat: { unknown: [], notInApp: ['S1', 'S24', 'S34', 'S35'] },
  majority: { unknown: ['S19', 'S20', 'S22', 'S31'], notInApp: ['S24', 'S34', 'S35'] },
  taroknet: {
    unknown: ['S3', 'S7', 'S10', 'S13', 'S16', 'S22'],
    notInApp: ['S8', 'S9', 'S11', 'S12', 'S19', 'S20', 'S24', 'S30', 'S34', 'S35'],
  },
}

/** The preset these values equal, or "custom" ("Po meri"). */
export function presetOf(values: RuleValues): PresetName | 'custom' {
  return PRESET_NAMES.find((p) => ENGINE_TOGGLES.every((id) => PRESETS[p][id] === values[id])) ?? 'custom'
}

/** The text form the engine reads: every toggle, `S6=b,S14=a,…`. */
export function rulesText(values: RuleValues): string {
  return ENGINE_TOGGLES.map((id) => `${id}=${values[id]}`).join(',')
}

/**
 * The choice of SC-07 read back from storage. One from before S41 takes the
 * value of the preset it was, so that preset keeps its name; a set of the
 * user's own takes the Default's.
 */
export function storedChoice(stored: unknown): RuleValues {
  const values = cleanValues(stored)
  if (stored && typeof stored === 'object' && 'S41' in stored) return values
  const was = PRESET_NAMES.find((p) => ENGINE_TOGGLES.every((id) => id === 'S41' || PRESETS[p][id] === values[id]))
  return { ...values, S41: PRESETS[was ?? 'default'].S41 }
}

/** Values read back: an unknown toggle or letter falls back to the Default. */
export function cleanValues(stored: unknown): RuleValues {
  const out = { ...DEFAULT_RULES }
  if (!stored || typeof stored !== 'object') return out
  for (const id of ENGINE_TOGGLES) {
    const v = (stored as Record<string, unknown>)[id]
    const row = ROWS[id]
    if (typeof v === 'string' && row.options.some((op) => op.letter === v)) out[id] = v
  }
  return out
}

/**
 * The letters of a session's text form `S6=b,S14=a,…`. A text without S41,
 * and the empty one of an older session, is from before that switch: the
 * side wrote pagat ultimo (spec 041, criterion 5).
 */
export function valuesOfText(text: string): RuleValues {
  const pairs = text
    .split(',')
    .map((p) => p.split('='))
    .filter((p) => p.length === 2)
  return cleanValues({ S41: 'a', ...Object.fromEntries(pairs.map(([k, v]) => [k.trim(), v.trim()])) })
}

/**
 * The value the app plays for a later toggle. S16, who pays a lost silent
 * pagat ultimo, follows S41 (spec 041): its player, or the whole side.
 */
export function playedValue(row: ToggleRow, values: RuleValues): string {
  if (row.id === 'S16') return values.S41
  return row.plays ?? 'a'
}

/** Why a toggle cannot be changed now (D48), or null. */
export function greyedBy(id: string, values: RuleValues): string | null {
  if (id === 'S33' && values.S32 === 'c') return 'Brez radelcev to pravilo ne velja.'
  return null
}

/** What a model was trained on and what was measured (reading 14): each toggle's letters. */
export interface ModelRules {
  trained: Record<string, string>
  measured: Record<string, string>
}

/** A model whose file holds no lists: the Default of that time, with the side's pagat ultimo (S41 a). */
export const DEFAULT_MODEL_RULES: ModelRules = {
  trained: { ...DEFAULT_RULES, S41: 'a' },
  measured: { ...DEFAULT_RULES, S41: 'a' },
}

/**
 * The toggles whose chosen value carries the D98 note "agent ni učen s tem
 * pravilom" (reading 15): a scoring value outside `trained`, a play value
 * or the switch outside `measured`. Read from the loaded model.
 */
export function untrained(values: RuleValues, model: ModelRules): EngineToggle[] {
  return ENGINE_TOGGLES.filter((id) => {
    const list = SCORING.includes(id) ? model.trained : model.measured
    return !(list[id] ?? DEFAULT_RULES[id]).includes(values[id])
  })
}

/** The label of a row's letter. */
export function optionLabel(id: string, letter: string): string {
  return ROWS[id]?.options.find((op) => op.letter === letter)?.label ?? letter
}
