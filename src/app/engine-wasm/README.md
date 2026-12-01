# src/app/engine-wasm

The crate `tarok-wasm`: the rules engine and the bots of Tarok trener for the browser (spec 019, stages a and d). It depends on `src/engine` and `src/bots` by path, without their default features: no threads, no arena. No file in those folders is changed by it.

- `src/table.rs`: one deal. The user at engine seat 0; seats 1, 2, 3 (left, top, right on screen) played by `silent-random` ("Naključni") or the rule bot v0 ("Pravila").
- `src/session.rs`: the session with totals, radelci and the −70 settlement; the snapshot that a restore replays from the seeds.
- `src/view.rs`: what the user's seat may see (D94).
- `src/wasm.rs`: the wasm-bindgen layer: `Session`, `Table`, `RawGame`, `engineVersion()`.
- `tests/binding.rs`: native tests of criteria 1 to 7, 9 and 10. `tests/golden.rs`: the native half of the parity test (criterion 8) against `tests/golden/parity.json`.

## Commands (cmd)

Once per machine (spec 019, "User actions"):

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

Native checks, from `src\app\engine-wasm`:

```
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release
```

The browser module, from `src\app` (writes `src\engine\pkg`, not committed):

```
npm run wasm
```

Write the golden file again after a deliberate change, from `src\app\engine-wasm`:

```
set TAROK_WRITE_GOLDEN=1
cargo test --release --test golden
```
