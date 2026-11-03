# Fluid experiments (oracle)

Invented fluid and energy scripts, a probe and a rule checker; evidence behind `spec/data/fluids.md` (experiment E18).

```
PZR_MODS=.local/scratch/recipe_mods python3 tests/oracle/item_scripts/make_mod.py T28 \
    e18a_fluids.txt=tests/oracle/fluids/scripts/e18a_fluids.txt e18b_fluids.txt=tests/oracle/fluids/scripts/e18b_fluids.txt
(echo 'MARKS = { "Zz" }'; cat tests/oracle/fluids/probes/fluids.lua) > /tmp/p18.lua
python3 tools/oracle/run.py --scenario explore --probe-lua /tmp/p18.lua --extra-mod .local/scratch/recipe_mods/T28
python3 tests/oracle/fluids/check_rules.py        # stock rules against the newest golden fluids_dump
```

| Experiment | Scripts (mod) | Covers | Run |
|---|---|---|---|
| E18 | e18a_fluids, e18b_fluids (`T28`) | merging two definitions, unknown category and bad number (removed), unknown key, `color` and `r`/`g`/`b` colours, default colour and name, display name lookup, poison Mild, filter text with fluid names, modded energy | `20261103T132648Z-f24a62` |
