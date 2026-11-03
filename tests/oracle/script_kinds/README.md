# Script kind experiments (oracle)

Invented evolved recipe, fixing, timed action, model, sound, vehicle, vehicle template, mannequin and sound timeline
scripts, a probe and rule checkers; the evidence behind `spec/data/evolved-recipes.md` (E24), `fixing.md` (E25),
`timed-actions.md` (E26), `models.md` (E27), `sounds.md` (E28), `vehicles.md` (E29) and `small-kinds.md` (E30).
Names start with `Zz`.

```
export PZR_MODS=.local/scratch/script_mods
T=tests/oracle/script_kinds/scripts
python3 tests/oracle/item_scripts/make_mod.py T30 e24a_evolved.txt=$T/e24a_evolved.txt \
    e24b_evolved_items.txt=$T/e24b_evolved_items.txt e24c_evolved_second.txt=$T/e24c_evolved_second.txt \
    e24d_evolved_module.txt=$T/e24d_evolved_module.txt
(echo 'KIND = "evolved_recipe"'; echo 'MARKS = { "Zz", "RicePot", "RicePan", "PastaPot", "PastaPan", "Roasted", "Stir fry" }'; \
    cat tests/oracle/script_kinds/probes/scripts.lua) > /tmp/p24.lua
python3 tools/oracle/run.py --scenario explore --probe-lua /tmp/p24.lua --extra-mod .local/scratch/script_mods/T30
```

E25 (`T31`: `e25a_fixing.txt`, `e25b_fixing_second.txt`; header `KIND = "fixing"`, `MARKS = { "Zz" }`) and E26 (`T32`:
`e26a_timedactions.txt`, `e26b_timedactions_second.txt`; `KIND = "timed_action"`), E27 (`T33`: `e27_models.txt`,
`e27b_models_second.txt`; `KIND = "model"`, `MARKS = { "Zz" }`) and E28 (`T34`: `e28_sounds.txt`; the probe calls
`PzrScriptsDump.marked` for kinds `sound` and `sound_category` with `MARKS = { "Zz" }`) run the same way.
Then `python3 tests/oracle/script_kinds/check_experiments.py --e24 RUN --e25 RUN --e26 RUN --e27 RUN --e28 RUN` (126 expectations) and, for
the stock rules against the newest golden `scripts_dump`, `python3 tests/oracle/script_kinds/check_rules.py`.

| Experiment | Scripts (mod) | Covers | Runs |
|---|---|---|---|
| E24 | e24a to e24d (`T30`) | evolved recipe keys, case-sensitive keys, bad values, merging over three files, templates and names, the item `EvolvedRecipe` entry forms, renames, items of two modules, display name lookup, last entry without comma | `20261103T175953Z-772523` |
| E24 X1, X2 | e24x1, e24x2 (`T3X1`, `T3X2`) | an item names a recipe that does not exist or that is disabled: the world does not load (discarded runs by design) | `20261103T173934Z-5a92e5`, `20261103T174334Z-d412b2` |
| E25 | e25a, e25b (`T31`); X1 `e25x1` | fixing forms of `Fixer`, `GlobalItem`, `Require`, `ConditionModifier`, bad values, merging, `getFixes`; a fixing with no `Require` (X1 run: `20261103T174851Z-d524b6`, `getFixes` fails) | `20261103T175632Z-d8f449`, `20261103T174937Z-f7c60c` |
| E26 | e26a, e26b (`T32`) | timed action keys, case-insensitive keys, bad values, strain rules, merging, last entry without comma | `20261103T175653Z-0a1c55`, `20261103T175008Z-2b0218` |
| E27 | e27, e27b (`T33`) | model keys, case rules, bad values, attachments (ids, vectors, merging by id), a model defined twice over two files, file name, tag text removed from the name | `20261103T180655Z-34c3c4` |
| E28 | e28 (`T34`) | sound keys, the entry reader (`=` rules), bad values, clips, a sound defined twice, sounds without clips, category lists and their order | `20261103T181506Z-4c9e2d` |

## Vehicles and templates (E29), mannequins and sound timelines (E30)

```
export PZR_MODS=.local/scratch/script_mods
T=tests/oracle/script_kinds/scripts
python3 tests/oracle/item_scripts/make_mod.py T36 e29a_vehicles.txt=$T/e29a_vehicles.txt \
    e29b_vehicle_templates.txt=$T/e29b_vehicle_templates.txt e29c_vehicles_second.txt=$T/e29c_vehicles_second.txt \
    e29d_models_adjacent.txt=$T/e29d_models_adjacent.txt
(echo 'KIND = "vehicle"'; echo 'MARKS = { "Zz" }'; cat tests/oracle/script_kinds/probes/scripts.lua) > /tmp/p29v.lua
(echo 'KIND = "vehicle_template"'; echo 'MARKS = { "Zz" }'; cat tests/oracle/script_kinds/probes/scripts.lua) > /tmp/p29t.lua
python3 tools/oracle/run.py --scenario explore --probe-lua /tmp/p29v.lua --extra-mod .local/scratch/script_mods/T36
python3 tools/oracle/run.py --scenario explore --probe-lua /tmp/p29t.lua --extra-mod .local/scratch/script_mods/T36
python3 tests/oracle/script_kinds/check_vehicles.py --mod .local/scratch/script_mods/T36/42/media/scripts \
    --vehicle-run RUN_V --template-run RUN_T
```

`check_vehicles.py` without arguments recomputes the 241 stock vehicles and 69 templates against the newest golden
`scripts_dump`; with `--mod` it recomputes the invented vehicles with the reference reader `vehicle_reader.py` (a Python
reader written from `spec/data/vehicles.md`) and expects the vehicles whose reading fails, or that are disabled, to be
absent. E29d is a model script run with `KIND = "model"`, `MARKS = { "ZzMd" }` (the block reader skips the character
after a closing brace). E30 (`e30_small_kinds.txt`, mod `T37`, kinds `mannequin` with marks `Zz`, `zz` and
`sound_timeline` with mark `ZzTl`) is checked by `check_experiments.py ... --e30m RUN --e30t RUN` (143 expectations in
all). `check_characters.py` recomputes the mannequin, sound timeline, trait and profession lines of the golden.

| Experiment | Scripts (mod) | Covers | Runs |
|---|---|---|---|
| E29 | e29a to e29d (`T36`) | vehicle entry rules (equals, commas, empty values), key case, ignored stock keys, number and vector forms, scale and shadow defaults, derived crawl offsets, item type suffix, templates (`template`, `template!`, partial forms, errors, nesting, replacement, bad template text), part and passenger merging and glob ids, physics shape limits, skins, lightbar, lists, tables, containers, wheels, models, the skipped character after a closing brace | vehicles `20261103T185106Z-195bcb`, templates `20261103T185130Z-bc78d9`, model `20261103T185234Z-83600d` (earlier versions of the scripts: `20261103T184544Z-e49191`, `20261103T184608Z-fe1708`) |
| E30 | e30 (`T37`) | mannequin keys, boolean words, repeats, sound timeline positions | `20261103T185926Z-998879`, `20261103T185948Z-0360a9` |
