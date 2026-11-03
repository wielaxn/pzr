# Miscellaneous formats and mod layout experiments (oracle)

Evidence behind `spec/data/misc-formats.md` and `spec/data/mods-layout.md`. All invented mods start with `zzm`. Python 3
standard library only. Port used by the writer: 16501.

```
python3 tests/oracle/misc/check_misc.py                    # 22 checks of the stock files (no game run)

# profanity word check (3,748 inputs): generate, run, compare
python3 tests/oracle/misc/profanity_ref.py gen /tmp/prof.lua /tmp/prof_tests.json
python3 tools/oracle/run.py --scenario explore --probe-lua /tmp/prof.lua --port 16501
python3 tests/oracle/misc/profanity_ref.py check /tmp/prof_tests.json .local/golden/explore/<run>/snapshots.jsonl

# mods: sets main | edge | over | oneof | prof | cycle (cycle kills the server by design)
ARGS=$(python3 tests/oracle/misc/mods_gen.py .local/scratch/misc_mods main)
python3 tools/oracle/run.py --scenario explore --probe-lua tests/oracle/misc/probes_mods.lua ${=ARGS} --port 16501
python3 tests/oracle/misc/mod_ref.py check .local/scratch/misc_mods <snapshots.jsonl> --dup zzm_dupid=zzm_dup2
```

Runs of sets `main` and `edge` end up under `golden/explore/discarded/` because the game's `required mod "..." not found`
warning (provoked on purpose) is a fatal log pattern of the runner; the probe lines are complete. Probes: `probes_mods.lua`
(all mod getters, enabled list, Lua markers), `probes_over.lua`, `probes_oneof.lua`, `probes_prof_overlay.lua`,
`probes_workshop.lua` (tags and `workshop.txt`), `probes_fonts.lua` (no font metric on the server), `probes_cycle.lua`.
The scratch mods write a few fake `.png` files at run time only; nothing under this folder is game material.
