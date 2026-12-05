# models

Released weight files (D79, D185): one folder per release, `models/<name>/`, with `model.safetensors` (the actor network in f16) and `MODEL.md` (the run, the config, the checkpoint and its SHA-256, the golden check, the evaluation, the licence). Releases are named `tarok-c1`, `tarok-c2`, ... and kept in plain git. Intermediate checkpoints are not kept in git.

The weights are licensed CC BY 4.0 (D185), as the cards and the texts.

A release is made with `python -m tarok_train.export` (spec 020): it writes the weight file, runs the golden check on 10,000 states with the release limits of D186 and the play check, and writes a draft `MODEL.md` when both pass. `python tools\check_models.py` checks every folder here: both files present, the SHA-256 in `MODEL.md` matches the file, the file's header matches `MODEL.md`. The workflow `forward.yml` runs it, and the golden check of every release.

`strength.json` (spec 022) holds a release's measured strength against `rule-v0`: h and points per deal with the 95% interval, the deals, and the match file it came from with its SHA-256. `python tools\write_strength.py --match <match file> --model models\<name>` writes it; `--check` compares. The app's setup sheet shows it as one line. The app precaches `tarok-c1/model.safetensors`, so a change in this folder also runs the app's workflow.
