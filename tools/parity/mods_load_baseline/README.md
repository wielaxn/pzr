# Harness mods_load_baseline

Exact-tier harness for the real Workshop mods (ledger rows `lua.mods.load.001`, `data.mods.real.001`; spec
`spec/mods/load-rules.md`; roadmap step 6.4; backlog HB-06, with HB-05 and HB-50 as its engine-side partners).
**Status: blocked until pz-lua and the mod manager exist.** It is `named_only` in `tools/parity/runner.toml`. The oracle side is
complete and checked today.

What it compares, per batch of mod ids (one stock dedicated server start each): for every mod folder the game found, the
mod id, whether the mod is available, which version folder the game chose; and the enabled list in order (requirements first).
The Lua error counts and the first error text of `.local/golden/mods_load/mods.tsv` are the baseline for HB-50 (our runtime
against the stock): they are recorded, not compared here.

## Making the golden (stock server, about 15 minutes for 233 items)

```
python3 tools/parity/mods_load_baseline/survey.py              # static survey of the Workshop folder -> survey.tsv, items.tsv
python3 tools/oracle/mods_load.py all --size 20                # batches b00.. ; a batch whose server dies is split in halves
python3 tools/oracle/mods_load.py batch --label base0 --ids "" # the stock without mods: its ERROR/WARN lines are subtracted
python3 tools/parity/mods_load_baseline/analyze.py --golden    # mods.tsv, summary.json and the consolidated run folder
python3 tools/parity/mods_load_baseline/compare.py --self-test # reference reader vs the stock server on the real mods
```

`mods_load.py` builds a scratch cache folder with a symlink to every mod folder (`mods/<folder>`; the Workshop folder is read
only and nothing is written there). Every batch lists only its own ids in `Mods=`; the other folders are present so `require` chains
across Workshop items resolve. **Measured limit of the symlink farm:** the mods that are enabled (the batch and what it requires)
are copied instead, because a symlinked enabled mod made the game's script loader fail on a path (it dies at start, see the
spec, section "Method"). The copies live in `.local/scratch/modsload-*` and are removed after each batch. The probe is
`tests/oracle/mods/probe_load.lua` (the `explore` scenario of the oracle mod).

Files under `.local/golden/mods_load/` (never committed): `survey.tsv` (one row per mod folder), `items.tsv`, `batches/<label>/`
(`snapshots.jsonl`, `server.log`, `meta.json` with the ids and the farm), `mods.tsv` (one row per mod id: outcome, availability, version
folder, requires, Lua file counts, Lua error count, first error class and text, shaders, models, Java classes, maps), `summary.json`,
and `<run id>/{meta.json,snapshots.jsonl}`, the consolidated run for the runner.

## Engine side (to build, step 6.4)

A probe `cargo run -p pz-lua --release --example mods_probe` that, for each `batch` of `batches/*/meta.json` (its `farm` maps farm
names to Workshop folders, its `ids` is the `Mods=` list), reads the same mod folders and writes
`.local/engine/mods_load.jsonl`, one line per batch:

```
{"batch": "b00", "active": ["id", ...], "mods": {"<farm folder>": null | {"id": "...", "available": true, "version_dir": "42.13"}}}
```

`null` is a folder the game finds but cannot use (an invalid `mod.info`); a folder with no `mod.info` in the chosen version folder or
in `common/` is absent from the dump on both sides. `active` leaves out the oracle's own mod `pzr_oracle`. Then
`python3 tools/parity.py run mods_load_baseline` (the compare exits 3 = blocked while no dump exists, 1 on any difference).

## Weaknesses

- Batches of 20 ids: a mod can only be judged on its own by the Lua errors that name it (`Lua((MOD:<name>))`); script and sprite
  warnings of the batch are not attributable to one mod (a solo rerun would be needed; done only for mods the batch split isolated).
- Duplicate ids (two Workshop items with one id) are tested in separate runs, see the spec.
- The client Lua of the mods is never run (the dedicated server does not load it); shaders, models and sounds are not exercised.
- Which Lua files ran is derived from the load rule (spec L2 to L5) and the survey counts, not logged by the game.
