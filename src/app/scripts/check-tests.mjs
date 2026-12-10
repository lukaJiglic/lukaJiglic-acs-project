// Check of the tests (spec 019, criterion 66): wrong behaviours are put
// into the code one at a time; each must make a named test fail. The file
// is always restored. Prints a table for the spec's Results.
//
// Run from src/app after npm run wasm:  node scripts/check-tests.mjs
// (about 10 minutes: Rust mutations rebuild the crate's tests).
import { execSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const APP = fileURLToPath(new URL('..', import.meta.url))
const ROOT = join(APP, '..', '..')
const CRATE = join(APP, 'engine-wasm')

// Each run names what a caught mutation must print: the failing test itself,
// not a compile error, a missing file or a timeout.
const vitest = (file, name) => ({
  cwd: APP,
  cmd: `npx vitest run ${file}${name ? ` -t "${name}"` : ''}`,
  caught: (out) => / FAIL .*\.test\.ts > /.test(out) && (!name || out.includes(name.split(' ')[0])),
})
const cargo = (test) => ({
  cwd: CRATE,
  cmd: `cargo test --locked --test binding ${test}`,
  caught: (out) => out.includes(`test ${test} ... FAILED`),
})
// Spec 022: the net bot's tests in src/bots, and the level's in the crate.
const BOTS = join(ROOT, 'src', 'bots')
const bots = (test) => ({
  cwd: BOTS,
  cmd: `cargo test --release --locked --test net_bot ${test}`,
  caught: (out) => out.includes(`test ${test} ... FAILED`),
})
const netLevel = (test) => ({
  cwd: CRATE,
  cmd: `cargo test --release --locked --test net_level ${test}`,
  caught: (out) => out.includes(`test ${test} ... FAILED`),
})
const wasm = (file, name) => ({
  cwd: APP,
  cmd: `node scripts/build-wasm.mjs && npx vitest run ${file} -t "${name}"`,
  rebuild: true,
  caught: (out) => / FAIL .*\.test\.ts > /.test(out),
})

const M = [
  ['A hidden card in the view: seat 1\'s hand as a shown hand', 'engine-wasm/src/view.rs',
    'shown_hand: public.shown_hand().map(cards),', 'shown_hand: Some(cards(game.full().hand(Seat::ALL[1]))),',
    cargo('c05_views_do_not_depend_on_hidden_cards'), 'binding.rs c05_views_do_not_depend_on_hidden_cards (5)'],
  ['The talon shown before the engine shows it (also in berač)', 'engine-wasm/src/view.rs',
    'talon: public\n                .talon()', 'talon: Some(game.full().talon())',
    cargo('c05_no_talon_in_berac_solo_brez_and_valat'), 'binding.rs c05_no_talon_in_berac_solo_brez_and_valat (5)'],
  ['A radelc not settled at the end of the session', 'engine-wasm/src/session.rs',
    'pub const RADELC_LEFT: i32 = -70;', 'pub const RADELC_LEFT: i32 = 0;',
    cargo('c10_three_deals_end_with_radelci_settled'), 'binding.rs c10_three_deals_end_with_radelci_settled (10)'],
  ['A replay that does not check the bots\' actions', 'engine-wasm/src/table.rs',
    'if mv.slot != slot {', 'if mv.slot != slot && false {',
    cargo('c02_replay_refuses_actions_the_bots_did_not_take'), 'binding.rs c02_replay_refuses_actions_the_bots_did_not_take (2)'],
  ['A slot number wrapped at the boundary (65536 read as 0)', 'engine-wasm/src/wasm.rs',
    'x >= 0.0 && x <= f64::from(max)', 'x >= 0.0',
    wasm('tests/unit/wasm.test.ts', 'boundary would cut down'), 'wasm.test.ts "a number the boundary would cut down is refused" (3)'],
  ['An illegal bid enabled', 'src/components/table/ActionBar.vue',
    '          v-for="s in LADDER"\n          :key="s"\n          type="button"\n          class="btn btn-secondary"\n          :class="{ pass: s === 0 }"\n          :data-slot="s"\n          :disabled="!on(s)"',
    '          v-for="s in LADDER"\n          :key="s"\n          type="button"\n          class="btn btn-secondary"\n          :class="{ pass: s === 0 }"\n          :data-slot="s"\n          :disabled="!canAct"',
    vitest('tests/unit/table.test.ts', 'on 300 positions'), 'table.test.ts "on 300 positions from seeded deals" (4)'],
  ['Seats drawn counterclockwise', 'src/game/seats.ts',
    "['bottom', 'left', 'top', 'right']", "['bottom', 'right', 'top', 'left']",
    vitest('tests/unit/game.test.ts', 'criterion 34'), 'game.test.ts "user at the bottom, then left, top, right" (34)'],
  ['Illegal cards not dimmed', 'src/components/table/HandView.vue',
    "dim: mode !== 'none' && !legal.includes(slotOf(card) ?? -1)", 'dim: false',
    vitest('tests/unit/table.test.ts', 'two rows'), 'table.test.ts "two rows, taroks above … dimmed" (37)'],
  ['"Potrdi pred igranjem" ignored: one tap always plays', 'src/components/table/TableView.vue',
    'if (!confirmPlay.value || ui.lifted === card) {', 'if (true) {',
    vitest('tests/unit/table.test.ts', 'a tap lifts'), 'table.test.ts "a tap lifts, a second tap plays" (37)'],
  ['The mondfang line left out of the result', 'src/game/result.ts',
    "add('result.mondfang', p[7])", '',
    vitest('tests/unit/result.test.ts'), 'result.test.ts "500 deals, both levels" (48)'],
  ['A second kontra shown as "Kontra" again', 'src/game/bubbles.ts',
    'levels[e.value]++', '',
    vitest('tests/unit/game.test.ts', 'Re'), 'game.test.ts "a second kontra on the same target is Re" (36)'],
  ['The bots act without the speed\'s delay', 'src/stores/game.ts',
    'await sleep(SPEEDS[useSettings().speed.value].botDelayMs)', '',
    vitest('tests/unit/session.test.ts', 'criterion 47'), 'session.test.ts "each bot step waits for the bot delay" (47)'],
  ['The session not written after an action', 'src/stores/game.ts',
    'await sessions.saveCurrent(record)', '',
    vitest('tests/unit/session.test.ts', 'criterion 52'), 'session.test.ts "each action leaves the store holding the latest snapshot" (52)'],
  ['A session not restored ("Nadaljuj" does nothing)', 'src/stores/game.ts',
    "const st = await this.request<TableState>({ kind: 'restore', snapshot: cur.snapshot })",
    "const st = await this.request<TableState>({ kind: 'start', seed: cur.id, level: cur.level })",
    vitest('tests/unit/session.test.ts', 'criterion 49'), 'session.test.ts "two stores, one restored from the other\'s storage" (49)'],
  ['A session of another engine closed without a notice', 'src/stores/game.ts',
    "this.notice =\n          err.code === 'otherEngine' ? 'strip.otherEngine' : err.code === 'otherModel' ? 'strip.otherModel' : 'strip.unreadable'",
    'this.notice = null',
    vitest('tests/unit/session.test.ts', 'criterion 53'), 'session.test.ts "otherwise it is closed with a one-line notice" (53)'],
  ['The partner mark shown before the partner is public', 'src/components/table/SeatBox.vue',
    'const partner = computed(() => props.view.partner === props.seat)',
    'const partner = computed(() => props.view.calledKing !== null && props.view.declarer !== props.seat)',
    vitest('tests/unit/table.test.ts', 'partner mark'), 'table.test.ts "the partner mark shows only once the engine makes the partner public" (36)'],
  ['Suit cards sorted low to high', 'src/game/cards.ts',
    'sort((a, b) => suitOf(a) - suitOf(b) || b - a)', 'sort((a, b) => suitOf(a) - suitOf(b) || a - b)',
    vitest('tests/unit/game.test.ts', 'criterion 37'), 'game.test.ts "two rows, taroks above and suits below, sorted" (37)'],
  ['"Potrdi pred igranjem" off by default', 'src/lib/settings.ts',
    "confirmPlay: true, installHintDismissed", "confirmPlay: false, installHintDismissed",
    vitest('tests/unit/settings.test.ts', 'Potrdi'), 'settings.test.ts "switches Potrdi pred igranjem" (55)'],
  ['Colour literals let through the style check', 'scripts/check-style.mjs',
    "if (COLOUR.some((re) => re.test(line)) || NAMED_IN_VALUE.test(line)) {", 'if (false) {',
    vitest('tests/unit/style.test.ts', 'criterion 19'), 'style.test.ts "finds hex, rgb, hsl and named colours" (19)'],
  ['Card ranks swapped (dama and kaval)', '../assets/cards/generate.py',
    'COURTS = [("F", "fant"), ("C", "kaval"), ("D", "dama"), ("K", "kralj")]',
    'COURTS = [("F", "fant"), ("D", "dama"), ("C", "kaval"), ("K", "kralj")]',
    { cwd: ROOT, cmd: 'python -m unittest discover -s src/assets/cards', caught: (out) => /^FAIL: test_/m.test(out) },
    'test_cards.py Criterion14Marks and the --check of criterion 13'],
  // Spec 022, criterion 29 (rows 21 to 27).
  ['022: the network gets an all-true mask', '../bots/src/net.rs',
    '    write_mask_legal(legal, &mut mask);', '    mask.fill(true);',
    bots('c01_the_encoder_from_the_views_writes_what_the_game_encoder_writes'),
    'net_bot.rs c01_the_encoder_from_the_views_writes_what_the_game_encoder_writes (022: 1)'],
  ['022: argmax instead of a draw', '../bots/src/net.rs',
    '    let p = probabilities(logits, legal);\n    let mut sum = 0.0;',
    '    let mut p = probabilities(logits, legal);\n    p.sort_by(|a, b| b.1.total_cmp(&a.1));\n    p.truncate(1);\n    let mut sum = 0.0;',
    bots('c06_the_draws_follow_the_policy'), 'net_bot.rs c06_the_draws_follow_the_policy (022: 6)'],
  ['022: the cache kept across deals', '../bots/src/net.rs',
    'impl NetBot {\n    pub fn new(model: Arc<Model>, key: Key) -> NetBot {\n        let seat = model.new_seat();',
    'thread_local! { static KEPT: std::cell::RefCell<Vec<SeatAgent>> = const { std::cell::RefCell::new(Vec::new()) }; }\n' +
      'impl Drop for NetBot { fn drop(&mut self) { let s = std::mem::replace(&mut self.seat, self.model.new_seat()); KEPT.with(|k| k.borrow_mut().push(s)); } }\n' +
      'impl NetBot {\n    pub fn new(model: Arc<Model>, key: Key) -> NetBot {\n        let seat = KEPT.with(|k| k.borrow_mut().pop()).unwrap_or_else(|| model.new_seat());',
    bots('c03_c05_the_same_key_and_decisions_give_the_same_actions'),
    'net_bot.rs c03_c05_the_same_key_and_decisions_give_the_same_actions (022: 3, 7)'],
  ['022: the view of another seat encoded', '../bots/src/net.rs',
    'encode::write_tokens_views(public, own.seat(), &mut tokens);',
    'encode::write_tokens_views(public, tarok_engine::Seat::ALL[(own.seat().index() + 1) % 4], &mut tokens);',
    bots('c01_the_encoder_from_the_views_writes_what_the_game_encoder_writes'),
    'net_bot.rs c01_the_encoder_from_the_views_writes_what_the_game_encoder_writes (022: 1)'],
  ["022: the model's hash not checked at restore", 'engine-wasm/src/session.rs',
    '(Some(found), Some(m)) if found.sha256 != m.sha256 => {', '(Some(found), Some(m)) if false && found.sha256 != m.sha256 => {',
    netLevel('c12_c13_restore_needs_the_same_model'), 'net_level.rs c12_c13_restore_needs_the_same_model (022: 12)'],
  ['022: the weights left out of the precache', 'pwa.config.ts',
    'webmanifest,safetensors}', 'webmanifest}',
    vitest('tests/unit/precache.test.ts', 'safetensors'), 'precache.test.ts "the PWA options take .safetensors up to 16 MiB" (022: 16)'],
  ["022: letter NA sharing letter A's stream", '../bots/src/net.rs',
    'stream: key.stream_with_letter(net_letter_index(key)),', 'stream: key.stream(),',
    bots('c04_the_letters_a_and_b_keep_their_streams_and_net_has_its_own'),
    'net_bot.rs c04_the_letters_a_and_b_keep_their_streams_and_net_has_its_own (022: 4)'],
  // Spec 023, criterion 17 (rows 28 to 31).
  ['023: a wrong winner in one trick', 'src/game/review.ts',
    '    winner: t.winner,\n    gift: t.gift,', '    winner: i === 0 ? (t.winner + 1) % 4 : t.winner,\n    gift: t.gift,',
    vitest('tests/unit/review.test.ts', 'criterion 4'), 'review.test.ts "criterion 4: every trick …" (023: 4)'],
  ['023: the difference shown already rounded', 'src/components/table/ResultView.vue',
    'exact: signed(d.exact)', 'exact: signed(d.rounded)',
    vitest('tests/unit/review.test.ts', 'criterion 5'), 'review.test.ts "criterion 5: the difference before and after rounding …" (023: 5)'],
  ["023: an announcer's seat swapped", 'src/game/result.ts',
    '{ seat: t(`seat.${by}` as Key) }', '{ seat: t(`seat.${r.declarer ?? by}` as Key) }',
    vitest('tests/unit/review.test.ts', 'criterion 14'), 'review.test.ts "spec 023, criterion 14: the reported kralji case" (023: 14)'],
  ['023: the review of the previous deal shown for the current one', 'src/components/table/TableView.vue',
    '      review.value = null\n      return\n    }\n    if (review.value?.record === record) return',
    '      return\n    }\n    if (review.value) return',
    vitest('tests/unit/review.test.ts', 'Naslednja igra'), 'review.test.ts "after Naslednja igra the sheet reviews the new deal" (023: 17)'],
]

// Optional: only the given numbers, e.g. node scripts/check-tests.mjs 8 12
const only = process.argv.slice(2).map(Number)
/** Runs a command; returns whether it passed and all it printed. */
function exec(run) {
  try {
    const out = execSync(run.cmd, { cwd: run.cwd, stdio: 'pipe', timeout: 900_000, encoding: 'utf8' })
    return { ok: true, out }
  } catch (e) {
    return { ok: false, out: `${e.stdout ?? ''}${e.stderr ?? ''}` }
  }
}

// A file being mutated is put back also on Ctrl+C.
let restoring = null
process.on('SIGINT', () => {
  if (restoring) writeFileSync(restoring.file, restoring.original)
  process.exit(130)
})

const rows = []
for (const [i, [what, rel, from, to, run, test]] of M.entries()) {
  if (only.length && !only.includes(i + 1)) continue
  const file = join(APP, rel)
  const original = readFileSync(file, 'utf8')
  if (!original.includes(from)) throw new Error(`#${i + 1}: text not found in ${rel}`)
  // The test passes on the code as it is.
  const base = exec(run)
  if (!base.ok) throw new Error(`#${i + 1}: the test fails without the mutation:
${base.out.slice(-2000)}`)
  let result
  try {
    restoring = { file, original }
    writeFileSync(file, original.replace(from, to))
    result = exec(run)
  } finally {
    writeFileSync(file, original)
    restoring = null
  }
  if (run.rebuild) execSync('node scripts/build-wasm.mjs', { cwd: APP, stdio: 'pipe' })
  const caught = !result.ok && run.caught(result.out)
  const verdict = caught ? 'fails' : result.ok ? '**passes**' : '**breaks otherwise**'
  rows.push(`| ${i + 1} | ${what} | ${test} | ${verdict} |`)
  console.log(rows.at(-1))
}
console.log('\n| # | Wrong behaviour | Test | Result |\n|---|---|---|---|\n' + rows.join('\n'))
const missed = rows.filter((r) => r.includes('**')).length
process.exit(missed ? 1 : 0)
