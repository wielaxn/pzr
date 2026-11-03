# Follow-up experiments (oracle)

Invented scripts and a probe answering the implementer's questions of 2026-11-03 (specs: craft-recipes R6, N3, L3,
T2, T3, V4, V7; fluids E1; item-derived-properties C5a, C5b, C6).

```
PZR_MODS=.local/scratch/recipe_mods python3 tests/oracle/item_scripts/make_mod.py T29 \
    e19a.txt=tests/oracle/followup/scripts/e19a.txt e19b.txt=tests/oracle/followup/scripts/e19b.txt
python3 tools/oracle/run.py --scenario explore --probe-lua tests/oracle/followup/probes/followup.lua \
    --extra-mod .local/scratch/recipe_mods/T29 --timeout 400
```

| Experiment | Scripts (mod) | Covers | Run |
|---|---|---|---|
| E19 | e19a, e19b (`T29`) | first indexed xpAward read (`X` lines), hashes of the six unused tags (`T`), lines naming them, container whitelist/blacklist and their merge, Durability materials, energy colours (`E`), 4000 initial-amount reads (`S`) and 300 instances (`I`) per container | `20261103T135848Z-bf2c3c` |
| E19 X5 | e19_dup_prop (`T30`), probe `../craft_recipes/probes/recipes.lua` | two `Prop1` inputs in one recipe | `20261103T140354Z-5b72ed` (world did not load) |
