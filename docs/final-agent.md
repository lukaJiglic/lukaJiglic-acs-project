# The final agent: from the release to the demo

The final agent is frozen on 2027-01-05 (D268, D312). This is the list from its weights to the demo on 11 January. Every step says who does it and what shows that it is done. NAME is the folder of the release, for example `tarok-c7`. Commands are for cmd, from the root of the repository.

If no new network is released, the final agent is `tarok-c6`. Then steps 1 to 3 fall away and the rest stays: the numbers are read again and the seeds stand.

If only the search changes (spec 046) and the weights stay, step 2 falls away too, but for the golden file. The three steps of `strength.json` are played again, all tests of step 3 run, and the time of a move is measured again: more draws cost time on the phone. The demo's sentence about 128 deals in `docs\demo.md` then needs the new numbers; the app's own sentence takes them from the search.

## 1. The release (the agents session)

The folder `models\NAME` holds five files, as `models\tarok-c6` does:

The training commands run in `src\train` with the venv active.

- [ ] `model.safetensors` and `MODEL.md` from `python -m tarok_train.export`; the golden check is met. By hand into `MODEL.md`: the sections after it, with the lines "Steps of the app" in the form of `tarok-c6`. The test `net-level.test.ts` reads them.
- [ ] `strength.json` from `python tools\write_strength.py`: three steps against `rule-v0`, 10,000 deals each, seed 40100. The strongest step is played with the search that the app uses.
- [ ] `signals.json` from `python -m tarok_train.signals --record FILE`, measured on this very file. The app's build compares the SHA-256.
- [ ] `coach.json` from `python -m tarok_train.coach_rates --record FILE`, on the record of the signals. If a limit of the coach (6, 9 and 13 points) no longer holds, it is changed in `src\app\src\explain\judge.ts`, and `GRADES_VERSION` in `stored-grades.ts` goes up.
- [ ] The match against `tarok-c6`, and the user's word for the release.
- [ ] A belief network goes into the folder as `belief.safetensors` (spec 054), at most 5.4 MB. `MODEL.md` names its SHA-256 too; the build and the tool compare it. The tools of steps 2 and 4 take the file from the folder by themselves. Every number of the release is then measured with it: the matches, the coach's limits, the check G11. A network that ends the drawn deals needs new code in the app: tell the app session before 5 January.

## 2. The name in the code (the app session, 10 minutes)

- [ ] `python tools\change_agent.py NAME --dry-run`, then without `--dry-run`. It refuses a folder whose files do not fit together. It writes the name, the SHA-256 and the lines of the levels screen into 37 files, and the line of the belief network, and lists the documents that still name the old agent.
- [ ] `GRADES_VERSION` in `src\app\src\explain\stored-grades.ts` goes up when the search changes. Stored grades go by the SHA-256 of the files, and without the belief network that is the same as before.
- [ ] With a belief network the agent searches by `exact-0.67-128-2` without any change of the code (`agent_card`, spec 046). Then the sentence about 128 deals in `docs\demo.md` changes.
- [ ] If the agent also searches at the talon and the discards (spec 047), no app code changes: the hint, the panel, the coach and the grades take its search. The coach's limits were measured in card play only, not for these moves. `node scripts/time-play.mjs 60 NAME` gives the time of the hint at the talon and the discards on a line of its own; each discarded card is a search of its own. On a busy PC it was 75 ms in the median, an upper bound.
- [ ] The golden files of the sessions: in `src\app\engine-wasm`, `set TAROK_WRITE_GOLDEN=1`, then `cargo test --release --test net_level`. Close the window after it, so that the variable is gone.
- [ ] The lessons: in `src\bots`, `cargo run --release --bin lessons -- check ..\app\src\lessons\klop.json` and the other five. Exit code 0 means that the new agent plays every taught move. If it does not, the step needs another deal or another text.
- [ ] The module: in `src\app`, `npm run wasm`.
- [ ] `python tools\report_data.py`: the generated files of the report name the agent, and CI compares them. Run it again after G11.

## 3. The tests (CI, about 20 minutes; D408)

- [ ] Commit, push the branch and let CI run every suite, the browser tests of both browsers included. On the PC only `npm run typecheck` in `src\app` and `python -m unittest discover -s tools\tests`, so that the processor stays free for the agents.
- [ ] Tests that look for a certain deal can miss it with a new agent. In the last change this was the deal for the pagat lesson and the two seeds of `tests\e2e\why.spec.ts`. The test names the search it needs.
- [ ] `src\app\tests\unit\rules.test.ts` and `src\app\engine-wasm\tests\rules.rs` say which rules the agent was trained and measured under. The tool writes the new name there; the lists must be those of the new `MODEL.md`.

Tried on 2026-12-31 with `tarok-c7` in a copy: the tool, the golden files, the six lessons, every test of the module's crate and both demo seeds (92 and 18) pass with no change by hand. The unit and browser tests of the app were not finished with it.

## 4. The numbers (the app session, about an hour, 15 minutes of it on a quiet PC)

| What | Command | Where it goes |
|---|---|---|
| G4 | in `strength.json` | `docs\goals.md`; the report takes it by itself |
| G6 | run or not run for this agent | `docs\goals.md`, in one sentence |
| G8, G9, G10 | in `signals.json` | `docs\goals.md`; the report takes G8 and G9 by itself |
| G9 with a belief network | the agent session: `python -m tarok_train.belief_g9`, into `docs\eval\g9-NAME.json` | `docs\goals.md`, both numbers; the report takes them by itself and says TODO until the file is there |
| G11 | in `src\bots`: `cargo run --release --bin attribution -- ..\..\models\NAME\model.safetensors 270200 600 ..\..\docs\eval\attribution-NAME.json` | `docs\goals.md`; the report takes it by itself and says TODO until the file is there |
| G12 | in `src\bots`: `cargo test --release --test attribution c03 -- --nocapture` | `docs\goals.md` |
| G13 | in `src\app`: `npx vitest run tests/unit/explain-audit.test.ts`; the clauses of specs 025 and 027 added | `docs\goals.md`; by hand into `report\sections\results.tex` |
| G14, size | in `src\app`: `npm run e2e:build` | `docs\goals.md` |
| G14, first load | in `src\app`, after the publication: `node scripts/measure-load.mjs` | `docs\goals.md` |
| G14, move, quiet PC | in `src\app`: `npx playwright test net.spec.ts --project=chromium` and `node scripts/time-play.mjs 60` | `docs\goals.md`, spec 030 |
| Spec 027, criterion 9, quiet PC | in `src\app`: `node scripts/time-why.mjs NAME 98 48 3 101 102 103 104 105 106 107 108 109 110` | spec 027 |

G11 not met means that the panel must not show the cards of a choice (spec 027, criterion 6).

## 5. The demo (the app session, then the user)

- [ ] In `src\app\engine-wasm`: `cargo test --release --test demo_seeds -- --ignored --nocapture`. Each scan tries the present seed first. 92 stays if the first scan lists it with bid 4 and a win for seat 0. 18 stays if the second lists it with choice 5 and the swap 21 -> 15 (škis to tarok XVI), which the demo and the test name. Else pick new ones and write them into `docs\demo.md`, `src\app\tests\e2e\why.spec.ts` and `docs\manual-tests\phone-checks.md`.
- [ ] The user plays the script of `docs\demo.md` once with a clock.

## 6. The report and the publication (the app session drafts, the user signs)

The order matters: `--final` refuses a commit after the counted one that changes anything but `report\generated\`.

1. [ ] By hand: the sentences around the numbers in `results.tex` and `limitations.tex`, the 12,444 sentences of G13, the goals named in `abstract.tex` and the reasons in the paragraph "Goals" of `results.tex`, and the names in `README.md`, `models\README.md`, `docs\architecture.md` and `docs\encoding.md`. The agent's numbers and the counts of the goals come by themselves. A number that no longer fits its sentence is written as TODO.
2. [ ] The user: name and e-mail on the title page, the date and form of the lecturer's confirmation (R2), the lists of the AI-use declaration.
3. [ ] The name of the demo tag, `demo-2027-01-11`, in `report\sections\references.tex`.
4. [ ] The merge also brings b0ce620, 8c686e5 and 54c0038 (D409). A separate review of the diff, CI green on the branch, the user's word, the merge into `main`.
5. [ ] On the merge: `python tools\report_data.py`, a commit of `report\generated\` alone, the tag on that commit, the push of `main` and the tag.
6. [ ] `python tools\build_report.py`, then `python tools\check_report.py --final`: 0 failures. It finds every TODO, also in the generated files.
7. [ ] CI green on `main`, a look at the published page. The demo phone must be online once, so that the new version is stored.
