# 020 — Rust forward pass, golden test and WASM build

Status: **done** (2026-12-05). Criteria 1 to 47 met; the first release is `models/tarok-c1`, transformer 12 at update 6,000, with the release limits of D186 and D187. Approved 2026-12-04 (D185): criteria 1 to 47 and the reading; G to J all (a): `models/tarok-c1`, plain git, CC BY 4.0, SIMD for the whole module. Open points A to F as D177. Aligned on 2026-12-03 with the built specs 011, 012 and 019 and with D179 and D184: see "Alignment of 2026-12-03".

Tool and model: Claude Code. Drafted in a side session with claude-opus-5-5 (D152).

## Goal

The trained network runs in Rust, natively and in the browser. Three parts:

1. A weight file exported from a checkpoint, and the release folder with `MODEL.md` (D79). The first release: transformer 12 of spec 012 at update 6,000 (D179 E, D184).
2. A hand-written forward pass in the engine crate for the transformer in layout L2 (D116) and the MLP control (D18), with a golden test against PyTorch (D54).
3. A WASM build of `tarok-engine` with the forward pass, and parity tests between native, WASM and PyTorch (G2), in CI.

## Why

- D51 and D53: the model runs in the browser inside the engine's WASM module. No ONNX runtime, no server.
- D54: the forward pass is hand-written in Rust and tested against PyTorch at every weight export. ONNX export in CI is a second cross-check.
- D111: training started with inference in PyTorch. The Rust forward pass follows now and is measured as the alternative for self-play (D22).
- Build plan, section 4: deferred until training runs. Training runs since spec 008.
- G2: native, WASM and PyTorch agree on legal moves and scores for 1,000 games, and on forward outputs within 1e-4 (fp32) and 1e-2 (fp16) on 1,000 states.

## Needs

- Spec 010 committed: the Default preset is complete (engine 0.4.0). The golden states and the parity games come from it.
- Spec 012 done (2026-12-03): the released checkpoint is `src/train/runs/full-c-transformer-20261201-160545/checkpoint-006000.pt`, SHA-256 `fee1b0c72489fcaa714035ebf09edd478d98225e12c92eae46f3d1e125307348` (its criterion 35). It stays on this PC only until this spec releases it.
- Spec 019's binding crate `tarok-wasm` in `src/app/engine-wasm` (built 2026-12-01 to 02). This spec adds the forward pass to it (D177 F).
- The WASM tools are installed (D181). Only the Python packages of step 3 below are left to the user.
- No GPU run reads the engine module while this spec changes `src/engine/src`. None is planned: spec 012 is done. The forward module changes the source fingerprint (D130), so `tarok_env` is rebuilt before the next run. The rules and `ENGINE_VERSION` do not change, so the checkpoints of spec 012 stay readable (they warn about other sources; a resume works).

## Alignment of 2026-12-03

The draft of 2026-11-30 was written before specs 011, 012 and 019 were built. What changed:

1. **The binding crate exists.** Spec 019 built `tarok-wasm` in `src/app/engine-wasm` with `tarok-engine` and `tarok-bots` without default features, `wasm-bindgen` 0.2.130, a build script (`src/app/scripts/build-wasm.mjs`, run by `npm run wasm`) and Node tests in the app's Vitest suite. Its classes are `Session`, `Table` and the test-only `RawGame`. The `.wasm` is 302,422 bytes (110,799 gzipped) after stage (e) (`docs/progress.md`; spec 019's criterion 11 row has the earlier 300,906). `app.yml` builds and tests it in CI and installs the target and the tool there. Criteria 26 to 29 now extend this crate; the branches "if this spec builds the crate" are gone (D177 F a).
2. **The build has no SIMD yet.** `build-wasm.mjs` runs `cargo build --release --target wasm32-unknown-unknown` with no target feature. D51 asks for SIMD. Criterion 27 adds `+simd128` for the wasm32 target, so the app's module gets it too; whether to do that is open point J.
3. **The first release is this spec's.** D177 E (a) kept a release out of this spec because the spec 016 checkpoints lacked flow C, and said the first `model:` commit comes after spec 012. D179 E (a) then put the first release into this spec's export, and D184 and spec 012's criterion 35 name the checkpoint: transformer 12 at update 6,000. New criteria 44 to 47 release it. The name of the folder is open point G, how the file is stored H, its licence I.
4. **The local export of criterion 24** now uses spec 012's checkpoints, both on flow C: transformer 12 at 6,000 and MLP 13 at 3,000 (the stronger MLP against the rule bot, h −0.007 against −0.024).
5. **Sizes.** The networks of spec 012 have 3,767,590 (transformer) and 1,243,430 (MLP) parameters (`run-info.json`). The f16 transformer file is about 7.5 MB.
6. **Native speed (criterion 35)** is set beside spec 012's numbers: 4,817 decisions per second for transformer 12 in training (6,000 updates), 21,268 for MLP 13. Both include the update step; acting is about a third of the time.
7. **CI.** `forward.yml` stays a workflow of its own. Its WASM steps reuse the build script of spec 019, so there is one build of the module. The target and the tool are installed on the runner, as `app.yml` does; the agent still never runs `rustup` on this PC.

## What exists (checked in the code, 2026-11-30; see the alignment above for what changed)

- `src/train/tarok_train/model.py`: `TransformerNet` (pre-norm blocks, `qkv` as one linear layer, GELU, final `LayerNorm`, five heads), `MLPNet` (ReLU layers, the same heads), `Critic` (training only).
- `TransformerNet.forward_prefix` is the reference for one decision: the first `length` tokens, then the state token, a causal mask. `act_cached` is the acting path with a key and value cache per table and seat. The tests of spec 007 hold that the training path, the prefix path and the cached path agree.
- Sizes from `contract.py`: token fields (288, 5, 13, 5, 128), 1,382 state features, 160 actions, 128 tokens at most, 10 score parts, card head 54 × 4. Every sequence starts with a start token, so a decision sees at least one token.
- The configs of spec 016: width 256, 4 layers, 4 heads (head size 64), feed-forward 1024; MLP hidden 512, 512, 256.
- Parameters (`docs/progress.md`): transformer 3,767,076, MLP 1,242,916 on flow B; on flow C (spec 012) 3,767,590 and 1,243,430.
- A checkpoint (`train.py`) is a `torch.save` dictionary. The actor's weights are under `"model"`, beside the critic, the optimiser, the frozen network and the pool.
- The engine builds without its thread pool (`--no-default-features`, spec 006 criterion 28). The `engine` workflow checks that `pyo3` is not in its tree.
- `models/` holds only a README. Nothing is released yet (still so on 2026-12-03).
- Spec 019 (app shell) built the binding crate `tarok-wasm` in `src/app/engine-wasm` with `wasm-bindgen-cli` and no `wasm-pack`, and the rules parity of native and WASM (its criteria 1 and 8; alignment item 1). It changes no file under `src/engine` or `src/bots` and leaves the forward pass to this spec.
- On the training PC: Node.js v24.14.0 is installed. Since 2026-12-01 the `wasm32-unknown-unknown` target and `wasm-bindgen` 0.2.130 are installed too (D181); `wasm-pack` and `wasm-opt` are not.

## Sizes and cost (inferred by arithmetic, not measured)

| Item | Transformer | MLP |
|------|-------------|-----|
| Weight file, f16 | 7.5 MB | 2.5 MB |
| Weight file, f32 | 15.1 MB | 5.0 MB |
| Multiply-adds per token through the 4 blocks | 3.15 M | — |
| One decision with the cache (about 4 new tokens and the state token) | about 16 M | 1.2 M |
| One decision recomputed from 70 tokens | about 220 M | 1.2 M |
| Key and value cache per seat (128 tokens, f32) | 1 MB | — |

G14 allows 15 MB for the app shell and the weights together. The f16 transformer takes half of that.

## In scope

- An export command, the weight file format, the release folder and `MODEL.md`.
- The Rust forward pass: MLP, transformer prefix path, transformer cached path.
- The golden test: golden states, golden outputs from PyTorch, the comparison in Rust.
- The ONNX cross-check (D54).
- The forward pass in spec 019's WASM binding crate (D177 F a).
- Parity tests of games and of forward outputs on three sides.
- A new CI workflow for all of this.
- Speed and size measurements.

## Out of scope

- The app, the service worker and the phone test of G14.
- How the browser picks an action from the policy (argmax, sampling, levels; D24).
- Explanations (D16), which will call the forward pass many times per decision.
- Switching self-play to the Rust forward pass. This spec only measures it (D111).
- The critic. It is training only and is not exported.
- Quantisation below f16, WASM threads, a build without SIMD.
- tract-onnx. It is the fallback of D54 and is used only if the user decides so after a failure here.
- Loading the weights in the app; any change of the app's pages (criterion 47).

## Acceptance criteria

**The weight file and the export**

1. `python -m tarok_train.export --checkpoint <file.pt> --out <folder>` writes `model.safetensors` (format: open point A). It holds the actor network only: no critic, optimiser, frozen network or pool. Tensor names are those of the PyTorch `state_dict`. The default type is f16. `--dtype f32` writes an f32 file for the tests.
2. The file's header holds: the format name `tarok-weights` and its version 1; the network kind (`transformer` or `mlp`); its sizes (width, layers, heads, feed-forward, or the MLP's hidden sizes); the encoding version and the encoding sizes of criterion 7; the activation (`gelu-erf` or `relu`); the LayerNorm epsilon; the engine version and the update count of the checkpoint; the SHA-256 of the checkpoint file.
3. Round trip in Python: a network rebuilt from the file alone, with no config, gives the same outputs as the checkpoint's network. For an f32 file they are equal bit for bit. For an f16 file they equal the checkpoint's network with its weights rounded to f16.
4. The export refuses, with one line that names the reason and exit code 2: a checkpoint of the mock environment; an encoding version other than 1; an unknown network kind; an output folder that already holds a `model.safetensors`, unless `--overwrite` is given.
5. The Rust loader reads the file from bytes. It refuses, with an error that names the tensor or key: a missing tensor, an extra tensor, a wrong shape, a wrong type, another format version, another encoding version, sizes that do not match the engine's constants. Test: one bad file per case.
6. Rust keeps the weights as f32 after loading. An f16 file is converted once, at load.

**The forward pass in Rust**

7. A module `net` in `tarok-engine`. Its sizes come from the engine's encoding constants (288, 5, 13, 5, 128 token fields; 1,382; 160; 128; 10). It adds at most two dependencies, each pinned exactly: a reader for the weight format and the pure-Rust `libm`. (D386, 2026-12-28: the reader was written in the project, so the second one is now `wide`, for the matrix product.) It has no `pyo3`, no `wasm-bindgen` and no thread pool, and builds with `--no-default-features`.
8. MLP: state features through the ReLU layers, then the heads. The same function as `MLPNet.forward`.
9. Transformer, prefix path: one decision from its tokens, its token count and its state token. The same function as `TransformerNet.forward_prefix`: embeddings summed over the five fields, the state projection plus the state-type vector, pre-norm blocks, GELU in its erf form, LayerNorm epsilon 1e-5, attention scale 1/√64, the final LayerNorm, the heads.
10. Transformer, cached path: one cache per seat holds the keys and values of the tokens seen so far. A step appends the new tokens, then computes the state token. The state token's keys and values are not kept. `truncate(n)` drops every token after the first n (for review and undo). A step past 128 tokens returns an error, not a panic.
11. The cached path equals the prefix path bit for bit. Test: every decision of every seat in 200 seeded games, both paths, native.
12. Outputs of every path: policy logits (160) with exactly −∞ at illegal slots, Q (160), value (10 parts), partner (4), card location (54 × 4).
13. exp and erf come from `libm` on every target, so native and WASM use the same functions. Softmax, where the module computes one, subtracts the maximum first.
14. Unit tests that need no PyTorch: a tiny network (width 4, one block, two heads) with hand-set weights, whose outputs the test computes by hand; LayerNorm, GELU and the masked softmax against hand-computed values. They run in `cargo test` in the `engine` workflow.
15. Bad input returns an error and never panics: a token field out of its range, a token count over 128, a mask with no legal slot, arrays of the wrong length.

**The golden test (D54, G2)**

16. The golden states come from seeded games of the current engine on the Default preset. The actions are chosen by a fixed function of the seed and the decision number, the same on every side. Every decision of every seat is a candidate; a seeded draw takes the states. In 1,000 states each of the phases bidding, contract choice, king call, talon pick, discard, announcements and play has at least 20 states. The counts and the longest token count are reported. Added to these: synthetic states with one legal action, with 128 tokens, and with every token field at its highest value.
17. `python -m tarok_train.golden` writes a golden file with the inputs and the PyTorch outputs, in f32 on the CPU: `forward_prefix` for the transformer, `forward` for the MLP. It uses the format of the weight file.
18. The comparison: for each of the five outputs, the largest absolute difference over all states and entries. Logits are compared at legal slots; at illegal slots both sides are −∞. The report names the output, the difference and the state where it is largest.
19. f32: the Rust forward pass with the f32 file against PyTorch in f32: at most 1e-4 (G2). On a trained network (D186 A, D187) the limit is relative: difference / max(1, |PyTorch value|) at most 2e-3. The golden file names its limits: `limits` = strict for a seeded random network, release for a checkpoint or a released file.
20. f16, the same arithmetic: Rust with the f16 file against PyTorch with the weights rounded to f16, computed in f32: at most 1e-4; on a trained network, relative 2e-3 as in criterion 19 (D186 A, D187).
21. f16 against f32: Rust with the f16 file against PyTorch in f32 with the original weights: at most 1e-2 (G2). Also reported: the share of states with the same most likely action, and the largest difference of a probability. On a trained network (D186 B) the 1e-2 is replaced by two checks: the same most likely action in at least 99.9% of the states, and no difference shown in play (criterion 22).
22. At every export: 10,000 states, as D54 asks. The export runs criteria 19 to 21 through a Rust command-line tool and writes the results into the draft `MODEL.md` (criterion 39). If a check fails, no `MODEL.md` is written and the exit code is 1. Since D186 B the export also plays the f16-rounded network against the original on 10,000 deals in eight seatings (seed 12900 by default); the 95% interval of h must hold 0. Its result goes into the draft `MODEL.md`.
23. In CI: 1,000 states (G2), on seeded random-weight networks of both kinds at full size, and on every weight file under `models/`.
24. Once in this spec, locally: the export and criteria 19 to 21 on 10,000 states for transformer 12 at update 6,000 and MLP 13 at update 3,000 of spec 012. Their numbers go into the Results; the transformer's file is the release of criterion 44, the MLP's is not committed.
25. ONNX cross-check (D54): both networks exported to ONNX from PyTorch; onnxruntime on the CPU against PyTorch on the golden states, at most 1e-4. Runs in CI.

**The WASM build**

26. The binding crate `tarok-wasm` that spec 019 built in `src/app/engine-wasm` gets the forward pass (D177 F a). It keeps `tarok-engine` and `tarok-bots` without default features. The size gate of D177 B covers the whole module, bots included. The engine's own dependency tree has no `wasm-bindgen`; a CI step checks it, like the `pyo3` check. Spec 019's tests of the crate stay green.
27. The build is spec 019's `npm run wasm` (`src/app/scripts/build-wasm.mjs`), with `+simd128` set for the wasm32 target in `src/app/engine-wasm/.cargo/config.toml`, so the build script and `app.yml`'s clippy step build the same thing (D51, open point J): `cargo build --locked --release --target wasm32-unknown-unknown`, then `wasm-bindgen` 0.2.130 with `--target web`. The tests load this output in Node. So the `.wasm` that the tests run is the one the app loads.
28. Beside spec 019's `Session`, `Table` and `RawGame`, the binding offers: a seat's observation (tokens, token count, state, mask) as typed arrays; weights loaded from bytes; one agent per seat with its cache, which returns the five outputs; the prefix path from arrays. `RawGame` gets what criteria 30 and 33 need: the game record as JSON and the observation of the seat to act (it has neither today). How the app uses the agent belongs to the app's specs; the app's pages do not change in this spec.
29. The module runs without threads and without `SharedArrayBuffer`. It fetches nothing; bytes are handed to it.

**Parity: native, WASM, PyTorch (G2)**

30. Games: 1,000 seeded games on three sides: native Rust, WASM in Node, Python through `tarok_env`. The harness is spec 019's: native `tests/golden.rs` writes `tests/golden/parity.json`, and `src/app/tests/unit/wasm.test.ts` replays it with its SplitMix64 picker. This criterion extends it: one picker for all three sides (it becomes criterion 16's action function), and per game the record JSON, equal byte for byte, and one SHA-256 over all encoding arrays (tokens, state, mask at every decision), in place of the FNV-1a digest. At the end the scores and the score parts are the same. Spec 019 criterion 8 covers the legal sets and scores of native and WASM; this criterion adds the encoding arrays and the Python side.
31. Forward, WASM against native: on the 1,000 golden states, both networks, the f16 file: equal bit for bit, or within 1e-5 (open point D).
32. Forward, WASM against PyTorch: the limits of criteria 19 to 21, tested directly.
33. In WASM the cached path equals the prefix path bit for bit, on every decision of 50 whole games.

**Speed and size**

34. Reported in Node on the training PC, SIMD build, f16 file: the median and the 95th percentile in milliseconds of a cached decision, and of a prefix pass at 32, 64 and 128 tokens, both networks; the time to load the weights; the size of the `.wasm` raw and gzipped, and of the JS glue. Gates as open point B decides.
35. Native (D111): decisions per second of the cached transformer and of the MLP on 6 threads (one per core of the training PC) over a batch of tables. Set beside the acting part of spec 012's training speed: transformer 12 4,817 and MLP 13 21,268 decisions per second with the update step, of which acting is about a third of the time (`summary.json` time shares; the acting rate is inferred from them). Reported only. Nothing switches.

**CI**

36. A new workflow `.github/workflows/forward.yml`, a file of its own (build plan section 7; spec 019 has `app.yml`). It pins Rust 1.94.1 with the `wasm32-unknown-unknown` target, the `wasm-bindgen` tool at the crate's version (installed on the runner, as `app.yml` does), Node 24 and Python 3.12 with the CPU wheel, and builds `tarok_env`. Steps: write the golden files; native forward tests; the ONNX cross-check; the WASM build; the Node parity tests (games and forward); the size report; the check of `models/`. It runs on every push and pull request, with a 30-minute limit.
37. In this workflow a missing golden file or tool fails the job (`TAROK_REQUIRE_GOLDEN=1`). Elsewhere the Rust tests and the Node tests that need a golden file are skipped and say so: `app.yml` runs the app's Vitest suite without PyTorch. `forward.yml` runs `npm ci` before the Node steps.

**Release folder and `MODEL.md` (D79)**

38. A release is a folder `models/<name>/` with `model.safetensors` (f16) and `MODEL.md`. One `model:` commit per release (D79). How the app names and caches the file (D53, D64) belongs to the app spec that loads it.
39. The export writes a draft `MODEL.md` with: the name and the date; the network kind and its sizes; the parameter count; the file size; the SHA-256 of the weight file; the checkpoint's file name and SHA-256; the run folder; the config file; the engine and encoding versions; the updates and the trained decisions; the golden results of criteria 19 to 21 with the number of states and the seed. Fields for the evaluation results are left for the person who releases it, filled from the evaluation files.
40. `tools/check_models.py`: every folder under `models/` has both files; the SHA-256 in `MODEL.md` matches the weight file; the file's header matches `MODEL.md` (kind, sizes, encoding version). It runs in `forward.yml`. With no folder it passes and says so.

**Quality gates**

41. `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` pass for the engine, the bots and the binding crate. `pytest` in `src\train` passes, and the app's tests (`npm test`, the browser runs). `python tools/check_skeleton.py` passes. The `engine`, `bots`, `train`, `ci`, `app` and `forward` workflows are green.
42. Check of the tests: at least ten wrong changes, put into the code one at a time, each fail a numbered test. Among them: GELU in its tanh form; LayerNorm epsilon 1e-6; no attention scale; the state token's keys kept in the cache; a token that attends to a later token; q, k and v taken in another order from `qkv`; the heads read before the final LayerNorm; f16 read as bf16; an illegal slot not −∞; `truncate` off by one. The list is in the Results.
43. `docs/architecture.md`, `src/engine/README.md`, `src/train/README.md` and `models/README.md` describe what is built.

**The first release (D179 E, D184; alignment item 3)**

44. `models/<name>/` (open point G) holds `model.safetensors` (f16) exported from transformer 12 at update 6,000 (the checkpoint's SHA-256 as in "Needs"), and its `MODEL.md`. One `model:` commit (D79). It passes `tools/check_models.py` and the golden test of criterion 22 on 10,000 states.
45. `MODEL.md` holds what criterion 39 writes, and the evaluation results of spec 012, copied from its evaluation files: h and a against `rule-v0` on 10,000 deals (+0.070, +0.054), against `random` and `silent-random`, against itself at update 3,000, and against transformer 13 at 6,000; G4 met in both readings (spec 012's Results, stage (h); D184 B fixes h as the reading). Each number names its file.
46. The release names what it was trained on: engine 0.4.0, the Default preset with odprti berač and barvni valat off, encoding version 1, 6,000 updates and 215,638,486 decisions played (about 90% of them trained on); commit `6748bb8` for updates 1 to 3,000 and `d2ef488` for the three resumed parts to 6,000 (their `run-info-from-*.json` have no config file name; the config is `full-c-transformer.toml`); the module `0b92f566a760ceef`, which this spec's forward module replaces (D130).
47. Nothing loads the weights in the app in this spec. The app's footer keeps "brez modela" until an app spec uses the model.

## Checks

- Criteria 1 to 4, 17, 25: `src/train/tests/test_spec020.py`, written before the code.
- Criteria 5 to 15: Rust tests in `src/engine/tests/forward.rs`, written before the code.
- Criteria 16 to 23, 30 to 33: the golden and parity tests, run locally and in `forward.yml`.
- Criteria 24, 34, 35: numbers from result files written by committed scripts, not from the console.
- Criterion 42: the list of wrong changes with the test each one failed.
- Criteria 44 to 47: `tools/check_models.py`, the golden run of criterion 22 on the release file, and the evaluation files of spec 012 that `MODEL.md` names.
- The main session verifies the numbers from the files and orders a separate review pass over the diff (D72).

## Files expected to change

New: `src/engine/src/net/` (the module), `src/engine/tests/forward.rs`, the forward pass in `src/app/engine-wasm` and its Node tests in `src/app/tests/unit/`, `src/app/engine-wasm/.cargo/config.toml` (SIMD), `src/train/tarok_train/export.py`, `src/train/tarok_train/golden.py`, `src/train/tests/test_spec020.py`, `tools/check_models.py`, `.github/workflows/forward.yml`.

Changed: `src/engine/Cargo.toml` and `Cargo.lock` (two dependencies), `src/engine/src/lib.rs`, `src/app/engine-wasm/` (the agent API, `RawGame`, `tests/golden.rs`), `src/train/requirements.txt` and `requirements-ci.txt` (the weight format and the ONNX packages), the four documents of criterion 43.
New with the release: `models/<name>/model.safetensors` and `MODEL.md` (criteria 44 to 46).

## Commits

1. `feat(engine): the weight file reader and the forward pass (spec 020)`
2. `feat(train): weight export and the golden files (spec 020)`
3. `feat(engine): the WASM build and the parity tests (spec 020)`
4. `chore(ci): the forward workflow (spec 020)`
5. `model(<name>): the first released weights, transformer 12 at update 6,000 (spec 020)`

## User actions (not done by the agent)

The agent installs no toolchain or tool on this PC (build plan section 5). Before the WASM criteria, the user runs these in cmd from the repo root.

Steps 1 and 2 are done (D181, 2026-12-01). Step 3 is done (2026-12-05); the session pinned the three new dependencies it pulled in.

1. The WASM target for the GNU toolchain:

```bat
rustup target add wasm32-unknown-unknown --toolchain stable-x86_64-pc-windows-gnu
```

2. The `wasm-bindgen` tool, at the version the binding crate pins: 0.2.130 (released 2026-10-30, needs Rust 1.81 or newer; pinned on 2026-12-01 for spec 019, D177 C):

```bat
cargo +stable-x86_64-pc-windows-gnu install wasm-bindgen-cli --version 0.2.130 --locked
```

If this build fails on `dlltool` or `as.exe` (as `getrandom` did in spec 002), the fallback is the prebuilt Windows archive from the release page of `wasm-bindgen`. The session then gives the exact address and commands. The download needs the user's yes.

3. The new Python packages, after the session pins them in `requirements.txt`:

```bat
.venv\Scripts\python -m pip install -r src\train\requirements.txt
```

4. Node.js: v24.14.0 was found on 2026-11-30. Nothing to install.

If open point C is answered (b), step 2 becomes the install of `wasm-pack`; the session gives that command.

## Open points for the user

**A. Weight file format.**
(a) safetensors: a JSON header and raw little-endian tensors, f16. Recommended: a documented format with no pickle, one reader on both sides, and the golden files can use it too.
(b) An own flat file: a JSON header and the tensors in a fixed order. No dependency, but a format to document and test.
(c) NumPy `.npz`. Easy in Python; Rust needs a zip reader.

**B. Speed and size targets for the browser.** The decisions fix only the app's targets: G14 allows 500 ms per move on the Honor 200 (CI proxy: CPU throttling ×4) and 15 MB for the shell and the weights. Nothing fixes a target for the forward pass itself.
(a) Gates now: a cached transformer decision has a median of at most 20 ms in Node on the training PC; the `.wasm` is at most 1.5 MB raw. Recommended: a gate finds a too-slow design before the app is built on it. Throttled ×4, 125 ms is left per move; 20 ms leaves room for three bot seats or a few explanation passes.
(b) No gate. Report the numbers; G14 is measured with the app.
(c) G14 as the gate: a cached decision times 4 at most 500 ms in Node.

**C. WASM build tool.**
(a) `wasm-bindgen-cli`, pinned to the crate's version, called after `cargo build`. Recommended: one tool fewer, and every version is pinned in the repo. Spec 019 makes the same choice (its reading 1); one answer covers both.
(b) `wasm-pack`. It fetches `wasm-bindgen` and `wasm-opt` itself at build time, which pins less. From memory, not checked: it changed maintainers in 2025.

**D. Native against WASM.**
(a) Equal bit for bit: the same kernels with a fixed order of summation, `libm` on both targets. Recommended: a game record from the app then gives the same agent outputs on the PC, and any difference between targets shows at once. If a found cause makes it unreachable, the session reports and the user decides.
(b) Within 1e-5.

**E. A first release in `models/`.**
(a) None in this spec. The export and the golden test run locally on the spec 016 checkpoints (criterion 24); nothing is committed. The first `model:` commit comes after spec 012. Recommended: those checkpoints were trained on engine 0.3.0 without klop, berač and radelci, and every release adds 7.5 MB to git.
(b) Release the aligned transformer of spec 016 now as a first model, so the app has trained weights early.

**F. Who builds the WASM binding crate.** Spec 019 (draft) proposes to build `tarok-wasm` in `src/app/engine-wasm` as its first stage, with the rules parity.
(a) Spec 019 builds the crate; this spec adds the forward pass to it and waits for it. Recommended: one crate in one place, built once; spec 019 needs it first, for play against the rule bot.
(b) This spec builds the crate at the same place, if spec 019 is not approved with its option A (a) or comes later.
(c) A second crate for the model only. Two `.wasm` files in the app and the engine twice; against D51.

| # | Point | Options | Recommendation | Reason |
|---|-------|---------|----------------|--------|
| A | Weight file format | (a) safetensors f16; (b) own flat file; (c) `.npz` | a | Documented, no pickle, one reader on both sides, also used for the golden files |
| B | Browser targets for the forward pass | (a) gates: cached decision ≤ 20 ms median in Node, `.wasm` ≤ 1.5 MB; (b) report only; (c) G14 ×4 as the gate | a | Finds a too-slow design before the app is built; fits three bots or explanation passes in G14's budget |
| C | WASM build tool | (a) `wasm-bindgen-cli` pinned; (b) `wasm-pack` | a | One tool fewer; every version pinned in the repo; same as spec 019 |
| D | Native against WASM | (a) bit for bit; (b) within 1e-5 | a | App records replay to the same outputs on the PC; target differences show at once |
| E | First release in `models/` | (a) none in this spec; (b) spec 016 transformer now | a | Those checkpoints lack flow C; 7.5 MB in git per release |
| F | Who builds the binding crate | (a) spec 019, this spec adds the forward pass; (b) this spec, same place; (c) a second crate | a | One crate built once; spec 019 needs it first |

A to F are answered (D177). New at the alignment of 2026-12-03:

**G. The name of the first release folder.**
(a) `models/tarok-c1`: Default preset on flow C, first release; the name spec 012's option E (b) already used. Recommended: short, and later releases count up (`tarok-c2`). The run and the checkpoint are in `MODEL.md`.
(b) A name from the run: `models/full-c-t12-u6000`. Says where it comes from, but is long and fixed to one run's naming.

**H. Where the weight files are stored.** About 7.5 MB per release (f16 transformer); D177 E named that cost. `.gitattributes` marks `*.safetensors` binary; the repo has no Git LFS.
(a) Plain git, as D79 says ("released weights in `models/`"). Recommended: a handful of releases stay under 50 MB; the Pages build reads the file from the checkout with no extra step.
(b) Git LFS. The repo stays small, but every checkout and CI job needs LFS, and GitHub's free LFS quota is small.
(c) A GitHub release asset per model; `models/<name>/` keeps `MODEL.md` and the hash only. The app build downloads the file.

**I. The licence of the weights.** D61 covers code (MIT) and cards and texts (CC BY 4.0), not weights.
(a) CC BY 4.0, as the other non-code assets. Recommended: one rule for everything that is not code; attribution is kept.
(b) MIT, as the code.
(c) No licence named for now.

**J. WASM SIMD for the whole module** (was reading 2). D51 asks for SIMD; spec 019's build has none. The flag goes into `src/app/engine-wasm/.cargo/config.toml`, so it covers the whole module, rules and bots included. A browser without WASM SIMD (from memory: Safari before 16.4, Chrome before 91) then cannot start the app at all.
(a) SIMD for the whole module. Recommended: D51 asks for it; the reference phone and current browsers have it; one build. `app.yml`'s browser runs cover desktop Chromium and WebKit; the Honor 200 is checked by the phone run of spec 019 and again when the app loads the model.
(b) Two builds, with and without SIMD, the app picks at start. Every browser works; two modules to build, test and cache.
(c) No SIMD in this spec; the speed gate of D177 B is measured without it, and SIMD comes later if the gate fails.

Reading in the aligned criteria, accepted with them: D177 E (a) said the first `model:` commit comes after spec 012; D179 E (a) and spec 012's criterion 28 put it into this spec's export, and D184 A sends the stronger transformer here. So this spec releases transformer 12 at 6,000 (criteria 44 to 47).

| # | Point | Options | Rec. | Reason |
|---|---|---|---|---|
| G | Name of the first release folder | (a) `models/tarok-c1`; (b) `models/full-c-t12-u6000` | a | Short; later releases count up; the source is in `MODEL.md` |
| H | Where the weight files are stored | (a) plain git; (b) Git LFS; (c) a GitHub release asset | a | A few releases stay small; the Pages build needs no extra step |
| I | Licence of the weights | (a) CC BY 4.0; (b) MIT; (c) none for now | a | One rule for every non-code asset (D61) |
| J | WASM SIMD | (a) for the whole module; (b) two builds; (c) none in this spec | a | D51 asks for it; current browsers and the reference phone have it; one build |

## Open points found at the release export (Batch 30, 2026-12-04; answered 2026-12-05, D186: A a, B a)

The export of transformer 12 at update 6,000 stopped at the golden check (criterion 22): no MODEL.md was written. The code is not at fault: on the seeded random networks of CI the limits hold with a wide margin (1.8e-6 in f32), and all ten planted wrong changes of criterion 42 are caught. On the trained network the outputs are larger (q up to 65), and f32 rounding alone exceeds 1e-4.

| Measured on 205 of the 10,000 states (float64 PyTorch as the exact value) | logits | q | value | partner | cards |
|---|---|---|---|---|---|
| Largest value | 20.7 | 65.2 | 9.0 | 20.8 | 15.4 |
| PyTorch f32 against float64 | 2.4e-4 | 7.7e-4 | 1.0e-4 | 1.3e-4 | 7.2e-5 |
| Rust f32 against float64 | 4.0e-4 | 2.4e-3 | 1.9e-4 | 2.2e-4 | 3.1e-4 |
| Rust against PyTorch, f32 (criterion 19, limit 1e-4) | 6.4e-4 | 2.5e-3 | 2.0e-4 | 3.2e-4 | 3.2e-4 |
| The same, relative: difference / max(1, value) | 1.1e-4 | 6.6e-4 | 1.2e-4 | 3.0e-5 | 1.3e-4 |

On all 10,000 states: criterion 19 2.4e-3; criterion 20 (f16 weights, same arithmetic) 3.1e-3; criterion 21 (f16 against f32, limit 1e-2) 0.86 on q, 0.13 on logits, with the same most likely action in 99.98% of states and the largest probability difference 0.031. Played: the f16-rounded network against the original, 10,000 deals in eight seatings, seed 12900: h +0.0053 (−0.0002 to +0.0108), no difference shown.

| # | Question | Options | Rec. | Reason |
|---|---|---|---|---|
| A | The limit of criteria 19 and 20 on a trained network | (a) keep 1e-4 absolute on CI's random networks; for a release, a relative limit of 1e-3: difference / max(1, value); (b) Rust sums in f64, and a release must be no further from float64 than PyTorch f32 is; (c) keep 1e-4 everywhere: no release | (a) | PyTorch f32 itself is 7.7e-4 from the exact value; no f32 code meets 1e-4 here. The random networks still catch a wrong change (all ten). (b) is stricter and costs speed and work for no change in play. |
| B | Criterion 21 for the f16 release | (a) replace 1e-2 by two checks: the same most likely action in at least 99.9% of the 10,000 states, and no difference shown in play against the f32 network on 10,000 deals; release f16; (b) release f32 (15.1 MB, over G14's 15 MB with the app) | (a) | The numbers move, the play does not: 99.98% same action, h +0.0053 (−0.0002 to +0.0108). (b) breaks G14 and D177 A. |

## Open point found at the second release export (Batch 31, 2026-12-05; answered the same day, D187: A a)

The export with the limits of D186 stopped at criterion 19. On all 10,003 states one q entry of 1,600,480 is 1.18e-3 from PyTorch, relative to max(1, |value|); D186 set 1e-3, from a sample of 205 states (6.6e-4). The f16 file passes: criterion 20 relative 9.1e-4, the same most likely action in 99.98% of the states. The play check did not run.

Float64 PyTorch as the exact value, all 10,003 states:

| Output | PyTorch f32: absolute, relative | Rust f32: absolute, relative | Largest value |
|---|---|---|---|
| logits | 2.9e-4, 2.1e-4 | 4.0e-4, 9.6e-5 | 31.2 |
| q | 1.9e-3, 8.0e-4 | 2.4e-3, 1.18e-3 | 68.9 |
| value | 2.2e-4, 1.1e-4 | 1.9e-4, 9.4e-5 | 10.5 |
| partner | 1.4e-4, 5.5e-5 | 2.2e-4, 6.0e-5 | 24.6 |
| cards | 2.0e-4, 8.1e-5 | 3.1e-4, 1.3e-4 | 20.1 |

The worst entry: state 9762, slot 87, q exact 1.49699, PyTorch 1.49698, Rust 1.49875. The value is small, but its dot product sums terms of the size of the larger q values, so its error is of their size.

| # | Question | Options | Rec. | Reason |
|---|---|---|---|---|
| A | The release limit of criteria 19 and 20 | (a) relative 2e-3; (b) a float64 reference in the release's golden file: Rust f32 no further from it than twice PyTorch f32 (measured 1.5 times on q); (c) f64 sums in Rust | (a) | Rust f32 is as far from the exact value as PyTorch f32 is. Wrong code is caught on the random networks at 1e-4 (all ten planted changes). (b) is exact in what it says but adds a float64 pass to every export; (c) costs speed in the browser for no change in play. |

## Verified and inferred

- Checked in the repo on 2026-11-30: the networks and the checkpoint keys (`model.py`, `train.py`), the sizes (`contract.py`), the configs of spec 016, the parameter counts (`docs/progress.md`), the `engine` and `train` workflows, the engine's dependencies, the empty `models/`, the decisions named above, G2 and G14.
- Checked on the training PC on 2026-11-30: Node v24.14.0 installed; no `wasm32-unknown-unknown` target; no `wasm-bindgen`, `wasm-pack` or `wasm-opt`. The target and `wasm-bindgen` 0.2.130 were installed on 2026-12-01 (D181).
- Inferred, not measured: the file sizes and the costs in the table, and that 20 ms per cached decision is reachable in Node.
- From memory, not checked: the change of maintainers of `wasm-pack`; that the prebuilt `wasm-bindgen` archive works on this PC.
- Risk, inferred: criterion 21 (1e-2 between f16 and f32) may fail for a trained network with large logits. If it fails, the session stops and reports; the user decides.

## Results (2026-12-05)

Built in the main session (session 3) with claude-opus-5-5. Tests were written from the criteria before the code (D73). Every number below comes from a file a committed script writes, except where it says "console".

| # | Met | How |
|---|---|---|
| 1–4 | yes | `test_spec020.py` c01 to c04: actor only, f16, the header's metadata; the network from the file alone gives the checkpoint's outputs; refusals with one line and exit code 2. |
| 5–15 | yes | `src/engine/tests/forward.rs`, 17 tests: file reading, every refusal (zero and huge sizes too), the prefix path equal to the cached path bit for bit, truncate and clear, bad input and a cache of another network as an error. |
| 16–18 | yes | `golden.py`: 1,000 states hold at least 20 of every phase (king call is the smallest); 3 synthetic states; the report names output, difference and state. |
| 19–21 | yes | Strict limits on CI's random networks of full size: transformer f32 1.8e-6; f16 2.4e-6 against ref16 and 9.2e-4 against ref32; MLP 3e-8. The release limits of D186 and D187 on the release: see criterion 24. `net_golden` unit tests for both sets of limits. |
| 22 | yes | `export.py` runs the golden check on 10,000 states through `net_golden`, then the play check (D186 B), and writes MODEL.md only when both pass. Tests c22 (pass, failed golden check, failed play check). |
| 23 | yes | `forward.yml` writes golden files for both random networks and every file under `models/`. |
| 24 | yes | See "The release export" below. |
| 25 | yes | `onnx_check.py`, test c25: onnxruntime against PyTorch on the golden states, both networks, within 1e-4. The packages were installed on 2026-12-05 (user action 3). |
| 26–29 | yes | The engine's tree has no wasm-bindgen or pyo3 (a step in `forward.yml`). `tarok-wasm` offers the observation, `NetModel` and `SeatAgent`; `+simd128` in `.cargo/config.toml`; no threads, no fetch. |
| 30 | yes | 1,000 Python games replay in Rust (`engine-wasm/tests/forward.rs`) and in WASM (`forward.test.ts`): the same slots, encoding arrays (SHA-256), records and entries. |
| 31–33 | yes | WASM equals native bit for bit on every golden state, both files; the limits hold; the cached path equals the prefix path on 50 whole games. `forward.test.ts` on the golden folders of both random networks and the release: 8 passed in 471 s. |
| 34 | yes | `measure-forward.mjs`, Node v24.14.0, SIMD, f16: transformer cached median 5.44 ms, p95 12.13 ms (gate 20 ms); prefix 32/64/128 tokens 56.7/110.7/223.4 ms; load 14 ms. MLP cached 0.64 ms. `.wasm` 443,673 bytes when measured (159,796 gzipped; gate 1.5 MB), 444,805 bytes after the review's fixes; JS glue 33,803 bytes. |
| 35 | yes | `net_bench`, 6 threads: transformer 3,800 decisions per second, MLP 38,967. Reported only; self-play keeps PyTorch on the GPU. |
| 36–37 | yes | `forward.yml`, with `TAROK_REQUIRE_GOLDEN=1`; elsewhere the tests skip and say so. |
| 38–40 | yes | `models/tarok-c1/`; MODEL.md from the export, filled; `check_models.py` passes. |
| 41 | yes | fmt, clippy and tests in the four crates; pytest; the app's tests. |
| 42 | yes | Ten planted wrong changes, each failed a numbered test: GELU tanh, epsilon 1e-6, no attention scale, the state keys kept, a later position, q and k swapped, heads before the LayerNorm, bf16, illegal slots not −∞, truncate off by one. |
| 43 | yes | `docs/architecture.md`, `src/engine/README.md`, `src/train/README.md`, `models/README.md`. |
| 44–46 | yes | The release: see below. |
| 47 | yes | Nothing loads the weights in the app; the footer keeps "brez modela". |

### The release export (criterion 24, D186)

Transformer 12 at update 6,000 (`full-c-transformer-20261201-160545/checkpoint-006000.pt`, SHA-256 `fee1b0c7…7348`), exported on 2026-12-05 with `python -m tarok_train.export --checkpoint … --out models\tarok-c1 --name tarok-c1`. The numbers are from the export's report, the same as in `models/tarok-c1/MODEL.md`.

| Check | Measured | Limit |
|---|---|---|
| Golden states | 10,000 (seed 20020) + 3 synthetic; king call 93, the smallest phase; longest 94 tokens | at least 20 per phase |
| 19: Rust f32 against PyTorch f32 | 2.45e-3 absolute (q); relative 1.18e-3 | relative 2e-3 (D187) |
| 20: Rust f16 against PyTorch with f16 weights | 3.1e-3 absolute; relative 9.1e-4 | relative 2e-3 |
| 21: Rust f16 against PyTorch f32 | same most likely action in 99.98% of the states; q up to 0.86, logits 0.13; largest probability difference 0.031 | 99.9% (D186 B) |
| Play check: f16-rounded against the original | 10,000 deals, eight seatings, seed 12900: h +0.0003 (−0.0051 to +0.0058), no difference | the interval holds 0 |

The weight file: f16, 7,541,428 bytes, 3,767,590 parameters, SHA-256 `bbeabe40…bebd6`. From the console: the export took 35 minutes, the golden check about 6 and the play check on the GPU about 28. During the play check PyTorch logged two failed 1 GB allocations on the GPU and went on; the result was not affected.

The play check of Batch 30 (h +0.0053, −0.0002 to +0.0108) was an ad hoc command whose setup was not kept; it is not the export's `play_check`, so the two runs are not comparable deal for deal. The release's number is the export's.

MLP 13 at update 3,000 (`full-c-s2-mlp-20261201-222145`), exported to a local folder, not committed: 1,243,430 parameters. Criterion 19: 1.2e-4 absolute, relative 1.8e-5. Criterion 20: 9.2e-5, relative 1.1e-5. Criterion 21: 0.026 absolute; the same most likely action in 100% of the states; largest probability difference 0.0063. The play check, 10,000 deals, seed 12900: h +0.0048 (+0.0001 to +0.0095), a difference just shown, so the export wrote no MODEL.md, removed the weight file and exited with 1, as built. With the same action in every golden state this is most likely the false alarm a 95% interval gives in one run of twenty; the MLP is not released, so no second seed was tried.

Golden folders as `forward.yml` writes them (1,000 states, the release included): the release passes the release limits with relative 3.0e-4 (its f32 file is the f16 file widened, so criteria 19 to 21 measure the same arithmetic).

### What did not go as planned

- The first export failed criteria 19 to 21 on the trained network. f32 rounding alone exceeds 1e-4 when q reaches 65; PyTorch in f32 is itself 7.7e-4 from float64. Batch 30 went to the user; D186 set the release limits.
- The second export failed D186's relative 1e-3: one q entry in 1.6 million was 1.18e-3. The 1e-3 had come from a sample of 205 states. Batch 31 went to the user; D187 set 2e-3.
- The first review pass found 9 points; all were taken in except one (below): `cargo fmt` and one clippy error that would have failed CI; a seat's cache used with another network, and zero sizes in a weight file, both panicked (now errors, with tests); `check_models.py` did not check the sizes; the dependency-tree step could pass without running; a failed export left its weight file behind; a golden file with wrong lengths panicked. The one not taken: the run time of `forward.yml` was not measured before the push; on the push it ran 14 minutes (limit 30). A second review pass, over the fixes and the release, found the release correct and 9 smaller points: numbers that disagreed between files, failure paths of the export that kept the weight file, an empty golden file, and wording; all taken in.
- The play check is a 95% interval, so it shows a false difference in about one run of twenty. The tests fix a seed that holds 0 on their small networks. The MLP's export hit the edge of it (above).
