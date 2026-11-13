# Probe inventory (SW1 of [lua-sweeps](../plans/lua-sweeps.md), 2026-11-12)

One row per oracle probe or script, so the sweeps (SW2: replay every probe in our engine and diff against its stock golden) know what exists. Written by a
harness author from the tree alone: no engine work, no cargo, no stock run, no client.

- `docs/parity/probe-inventory.tsv`: 1,439 rows = the 875 `.lua` files under `tests/oracle`, `tools/oracle_mod` and `tools/oracle` (the plan said 874; one was added since), the 494 Python scripts under `tests/oracle` and `tools/oracle` (168 of them `check*.py`; the brief said 153) and the 70 harness folders under `tools/parity/` (69 registered in the runner, plus `aim_ring`, which has no `scenario.toml`; this inventory's own folder is left out).
- `docs/parity/probe-inventory-goldens.tsv`: one row per folder under `.local/golden/` (48): run folders, valid, discarded, files, quality flags, how many probes and Python readers point at it.
- Regenerate both and the counts section below: `python3 tools/parity/probe_inventory/build.py` (deterministic; `--check` for a stale file, `--summary` to print the counts). The script reads `.local/golden`, `.local/ui`, `.local/motion` and `.local/lua-api/surface.txt` as files only; without them the columns say `unknown`.

## Columns

`path, area` (folder under `tests/oracle`; `oracle_mod/media` and `oracle_mod/client_mods` for the stock-side mod files; `parity_harness` for `tools/parity/*`), `kind`, `golden` (folder), `run_id` (newest valid run, empty when the folder has no run folders), `checker` (Python scripts whose code names that golden or its id), `our_runner` (a file of our side that names the probe: an example, a test, a harness folder, or the probe host's file list), `needs` (`client` when the probe uses client-only names (UI, options, texture or sound managers) or is run by a client tool; `player` when it uses the player or its body or the bot; `world` when it uses cell, squares, zombies or vehicles; `server` when it uses none of these), `engine_names_count` (engine names it calls, see below), `golden_quality`, `runnable_today`, `note` (the file's header comment), then `golden_match` (how the golden was found), `missing_names_count`, `missing_names`, `stock_host` (the tool that ran it on the stock) and `golden_valid_runs`. A column that could not be decided says `unknown`.

`runnable_today`: **yes** = a runner on our side names the probe, the golden has a valid run and the scan misses no engine name (it says nothing about whether the output matches); **after names** = a golden exists but names are missing, or no runner names the probe yet; **needs client** = the probe needs client-side Lua and no runner exists; **no golden** = no golden matched, or only discarded or invalid runs (the `golden_match` and `golden_valid_runs` columns say which); `n/a` = a shared library, a driver, a stock-side mod file or a script.

## Classes (one line each, assigned by a static scan of the file, so read the note column for the odd one)

- **harness**: runs a scenario against the oracle and against our engine and compares the two recorded outputs (`docs/parity/workflow.md`). All 70 harness folders; a Python script that reads a golden and our output (`--ours`, `engine_out`, `cargo run` in its text) and gives a verdict (12, for example `check_s1.py`, `check_oncreate.py`, `check_vision.py`); a Lua probe that a file of our side names and that has a golden with a valid run.
- **rule checker**: reads only the stock's output and a model or spec rule (192 Python scripts, almost all `check*.py`). It confirms the spec and says nothing about our engine until our side feeds it.
- **capture or runner tool**: records the stock or runs ours and compares nothing: every Lua probe that has no wired runner, the stock-side mod files, the drivers (`engine_driver.lua`, `engine_runner.lua`) and Python scripts that start the stock server or a client.
- **data tool**: prints or generates data (250 Python scripts: readers of the install's files, table makers, report printers).

## How a golden is matched (column `golden_match`), in this order, and what each is worth

1. `meta`: the `script` field of a sim run's `meta.json` names the probe's file. Exact.
2. `scratch copy: content`: the sim run played a joined copy under `.local/scratch/` (`world_wave`, `animals` session files) that holds the probe's whole text. Exact for the text; `... edited since` means only 90 percent of the probe's lines are in the played copy: the probe was changed after the run, so the golden may be stale.
3. `run record`: `result.json` of a client run under `.local/ui/` or `.local/motion/` names the script. These folders are the working runs of the client probes, not curated goldens (the curated ones are under `.local/golden/motion|screens|player_motion`); a run counts as valid when its record says so, or when it only failed because another script of the same batch errored (`batch`).
4. `name`: the probe's name equals a golden entry's name (for example `bridge/b01_basics.txt`, `motion/endur`). Likely, not proven.
5. `cited`: one doc, spec, script or roadmap line names the probe with exactly one golden folder or run id and no other probe. Weak; a line with several probes and several goldens is skipped (`cited but ambiguous`).
6. `scratch output`: files `.local/lua_vm/<stem>.*` and similar next to the probe's name (the VM probes): output exists, no curated golden.
7. `unknown`: none of the above. The explore scenario's `meta.json` does not record which probe it ran, so explore goldens (578 run folders) cannot be tied to a probe except by a citing line; this is the main cause of unknowns.

## Engine names

The scan strips comments and strings and collects: global calls that are `java` rows of `.local/lua-api/surface.txt`, method names after `:` or `.` that are a member of some class of the surface list, and class or enum names used as `Name.` or `Name:`. Names the probe, a library of its folder or the drivers (`ctx`, `P`, `Pz`) define are left out. A name counts as **implemented** when any hand-written class or global of `crates/` (`.method("..")`, `.static_fn("..")`, `.constant`, class files; any identifier-shaped string literal of `crates/plugins/runtime/lua_classes/src`, because some names are registered through helpers) or `.local/lua-api/implemented.txt` has it, by bare name (the class is not resolved). So the missing counts are a lower bound: a name another class implements hides a missing one, and a method on an object the probe makes through a missing factory is not seen. The scan reads the source text of `crates/` only (no build).

## Counts (written by `build.py`; the numbers move as the tree and `.local` move)

<!-- counts:begin (written by build.py) -->
Rows: 1439 = 875 Lua files + 494 Python scripts + 70 harness folders. Of the Lua files, 814 are probes under tests/oracle, 19 are shared libraries or drivers, 42 are stock-side tool files (tools/oracle_mod).

### By class

| kind | Lua | Python | harness folders | all |
|---|---|---|---|---|
| harness | 90 | 12 | 70 | 172 |
| rule checker | 0 | 192 | 0 | 192 |
| capture or runner tool | 785 | 40 | 0 | 825 |
| data tool | 0 | 250 | 0 | 250 |

### By area

| area | Lua | Python | harness | rule checker | capture or runner | data tool | probes runnable today | after names | needs client | no golden |
|---|---|---|---|---|---|---|---|---|---|---|
| ui | 134 | 14 | 73 | 5 | 66 | 4 | 45 | 29 | 58 | 2 |
| sim | 67 | 70 | 0 | 37 | 68 | 32 | 1 | 50 | 0 | 16 |
| motion | 62 | 25 | 1 | 1 | 61 | 24 | 0 | 32 | 6 | 22 |
| parity_harness | 0 | 0 | 70 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| render | 14 | 54 | 5 | 30 | 16 | 17 | 0 | 8 | 4 | 2 |
| tools/oracle | 0 | 59 | 0 | 10 | 10 | 39 | 0 | 0 | 0 | 0 |
| player | 42 | 10 | 1 | 8 | 41 | 2 | 0 | 19 | 6 | 17 |
| injury | 40 | 1 | 0 | 0 | 40 | 1 | 0 | 36 | 0 | 3 |
| items_wave | 33 | 2 | 0 | 0 | 34 | 1 | 0 | 27 | 0 | 5 |
| lua_vm | 30 | 5 | 1 | 1 | 30 | 3 | 1 | 23 | 0 | 5 |
| animals | 33 | 1 | 0 | 0 | 33 | 1 | 0 | 32 | 0 | 0 |
| options | 25 | 9 | 0 | 4 | 26 | 4 | 0 | 12 | 0 | 13 |
| oracle_mod/media | 33 | 0 | 0 | 0 | 33 | 0 | 0 | 0 | 0 | 0 |
| vehicles | 32 | 0 | 0 | 0 | 32 | 0 | 0 | 29 | 0 | 2 |
| erosion | 6 | 23 | 0 | 9 | 7 | 13 | 0 | 1 | 0 | 5 |
| appearance | 14 | 11 | 0 | 7 | 16 | 2 | 0 | 0 | 2 | 12 |
| camera | 18 | 7 | 2 | 5 | 17 | 1 | 0 | 2 | 0 | 15 |
| clothing | 24 | 1 | 0 | 0 | 24 | 1 | 0 | 19 | 0 | 4 |
| anim | 7 | 17 | 1 | 13 | 7 | 3 | 0 | 2 | 0 | 5 |
| skills | 22 | 2 | 0 | 0 | 22 | 2 | 0 | 17 | 0 | 3 |
| bridge | 23 | 0 | 0 | 0 | 23 | 0 | 0 | 18 | 3 | 1 |
| world_wave | 21 | 1 | 0 | 0 | 21 | 1 | 0 | 15 | 0 | 6 |
| pop_wave | 0 | 21 | 0 | 0 | 1 | 20 | 0 | 0 | 0 | 0 |
| doors_containers | 16 | 3 | 0 | 0 | 16 | 3 | 0 | 15 | 0 | 0 |
| crafting | 17 | 1 | 0 | 0 | 17 | 1 | 0 | 16 | 0 | 1 |
| translations | 7 | 11 | 0 | 1 | 7 | 10 | 0 | 0 | 0 | 7 |
| fire_power_fluids | 17 | 0 | 0 | 0 | 17 | 0 | 0 | 7 | 0 | 9 |
| loot | 12 | 5 | 0 | 5 | 12 | 0 | 0 | 12 | 0 | 0 |
| map | 3 | 14 | 0 | 9 | 3 | 5 | 0 | 3 | 0 | 0 |
| noise | 11 | 6 | 0 | 1 | 11 | 5 | 0 | 5 | 2 | 3 |
| maps | 4 | 11 | 0 | 6 | 6 | 3 | 0 | 0 | 0 | 4 |
| items | 10 | 3 | 11 | 0 | 1 | 1 | 4 | 6 | 0 | 0 |
| zombies | 6 | 7 | 1 | 1 | 8 | 3 | 0 | 3 | 0 | 2 |
| physics | 8 | 4 | 0 | 1 | 8 | 3 | 0 | 6 | 1 | 1 |
| misc | 7 | 4 | 0 | 1 | 7 | 3 | 0 | 0 | 0 | 7 |
| multiplayer | 0 | 11 | 0 | 8 | 0 | 3 | 0 | 0 | 0 | 0 |
| save | 10 | 1 | 0 | 1 | 10 | 0 | 0 | 10 | 0 | 0 |
| audio | 7 | 3 | 1 | 0 | 7 | 2 | 1 | 1 | 0 | 5 |
| sandbox_effects | 8 | 2 | 0 | 1 | 8 | 1 | 0 | 7 | 0 | 0 |
| combat_wave | 5 | 4 | 0 | 0 | 6 | 3 | 0 | 2 | 1 | 1 |
| oracle_mod/client_mods | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 |
| vision | 0 | 9 | 1 | 1 | 0 | 7 | 0 | 0 | 0 | 0 |
| item_scripts | 7 | 1 | 0 | 0 | 7 | 1 | 0 | 0 | 0 | 7 |
| radio | 2 | 6 | 0 | 1 | 3 | 4 | 0 | 0 | 0 | 2 |
| script_kinds | 1 | 7 | 0 | 6 | 1 | 1 | 0 | 0 | 0 | 1 |
| tiles | 4 | 4 | 0 | 2 | 4 | 2 | 0 | 0 | 0 | 4 |
| census | 1 | 6 | 0 | 3 | 1 | 3 | 0 | 0 | 0 | 1 |
| entities | 1 | 6 | 0 | 3 | 1 | 3 | 0 | 0 | 0 | 1 |
| world_interaction | 4 | 2 | 0 | 0 | 4 | 2 | 0 | 2 | 2 | 0 |
| ownership | 1 | 4 | 0 | 1 | 2 | 2 | 0 | 1 | 0 | 0 |
| traits | 4 | 1 | 0 | 1 | 4 | 0 | 0 | 3 | 0 | 0 |
| object_collision | 0 | 4 | 1 | 1 | 0 | 2 | 0 | 0 | 0 | 0 |
| population | 1 | 3 | 0 | 0 | 2 | 2 | 0 | 1 | 0 | 0 |
| cli | 0 | 3 | 0 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| craft_recipes | 2 | 1 | 0 | 1 | 2 | 0 | 0 | 0 | 0 | 2 |
| legacy | 1 | 2 | 0 | 1 | 1 | 1 | 0 | 0 | 0 | 1 |
| logging | 1 | 2 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 1 |
| lua_speed | 1 | 2 | 1 | 0 | 2 | 0 | 0 | 0 | 0 | 1 |
| player_motion | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 2 | 1 |
| traversal | 1 | 2 | 0 | 1 | 1 | 1 | 0 | 1 | 0 | 0 |
| fluids | 1 | 1 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 1 |
| mods | 1 | 1 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| protocol | 0 | 2 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 |
| cutout | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| followup | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1 |
| tests/oracle | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |

### Probes under tests/oracle: can they run on our side today

| runnable_today | probes |
|---|---|
| yes | 52 |
| after names | 473 |
| needs client | 87 |
| no golden | 202 |

### How the golden of a probe was found

| match | probes | meaning |
|---|---|---|
| meta | 308 | the sim run's meta.json names the probe file |
| run record | 219 | result.json of a client run under .local/ui or .local/motion names the script |
| unknown | 130 | no match found: ask the author or re-run |
| cited | 60 | a doc, spec or script line names the probe with one golden or run id (no other probe or golden on the line) |
| scratch copy: content | 34 | the run played a joined scratch copy that holds the probe's whole text |
| name | 28 | probe name equals a golden entry's name |
| scratch output | 24 | output files `.local/<tool>/<stem>.*` of the probe (not a curated golden) |
| scratch copy: content, edited since | 4 | same, but only 90 percent of the probe's lines are in the copy: the probe changed after the run |
| cited but ambiguous | 4 | cited with more than three goldens: not used |
| none | 3 | stock-side tool or no golden family |

### The 30 engine names that block most probes

Names are bare (the class is not resolved), counted over the 424 probes that have a golden, are not client-only and are not yet runnable; the second count is over all 814 probes.

| name | probes blocked | all probes using it |
|---|---|---|
| getObjects | 124 | 178 |
| removeFromSquare | 68 | 101 |
| transmitRemoveItemFromSquare | 53 | 85 |
| Vector2 | 49 | 91 |
| addVehicleDebug | 44 | 51 |
| getOverallBodyHealth | 44 | 51 |
| permanentlyRemove | 43 | 48 |
| getDef | 41 | 44 |
| getRoom | 41 | 53 |
| getMass | 40 | 44 |
| getData | 38 | 40 |
| getNumPartsBleeding | 38 | 41 |
| AnimalDefinitions | 37 | 40 |
| IsInfected | 37 | 40 |
| getBreeds | 37 | 40 |
| getGeneralWoundInfectionLevel | 37 | 40 |
| getInfectionMortalityDuration | 36 | 39 |
| getInfectionTime | 36 | 39 |
| getNumPartsBitten | 36 | 39 |
| getNumPartsScratched | 36 | 39 |
| removeFromWorld | 36 | 41 |
| refresh | 35 | 63 |
| AddSpecialObject | 34 | 46 |
| getCurrentStateName | 34 | 34 |
| getHoursSurvived | 34 | 35 |
| getMaxMilkActual | 34 | 35 |
| getMeatRatio | 34 | 34 |
| getMilkQuantity | 34 | 35 |
| isAlive | 34 | 36 |
| getAgeGrowModifier | 33 | 33 |

### Goldens that need a re-capture

| reason | probes |
|---|---|
| golden matched but no valid run (only discarded or invalid runs) | 39 |
| older sim tool | 30 |
| probe edited since the run (90 percent of its lines are in the played copy) | 4 |

### Rule checkers by the probes whose goldens they read (they become harnesses when our side feeds them)

| checker | class | probes whose golden it reads | of them with a runner or only names missing |
|---|---|---|---|
| tests/oracle/sim/check_injury.py | rule checker | 27 | 27 |
| tests/oracle/sim/check_items_wave.py | rule checker | 19 | 19 |
| tests/oracle/sim/check_vehicles.py | rule checker | 17 | 17 |
| tests/oracle/sim/check_clothing.py | rule checker | 15 | 15 |
| tests/oracle/sim/check_fpf.py | rule checker | 15 | 6 |
| tests/oracle/sim/check_animals.py | rule checker | 14 | 14 |
| tests/oracle/sim/check_doors_containers.py | rule checker | 13 | 13 |
| tests/oracle/motion/golden.py | rule checker | 10 | 8 |
| tests/oracle/sim/check_motion.py | rule checker | 10 | 8 |
| tests/oracle/items/check_s1.py | harness | 6 | 6 |
| tests/oracle/sim/check_loot.py | rule checker | 5 | 5 |
| tests/oracle/noise/golden.py | rule checker | 4 | 2 |
| tests/oracle/player/check_player_mine.py | rule checker | 4 | 4 |
| tests/oracle/sandbox_effects/b_check.py | rule checker | 4 | 4 |
| tests/oracle/sim/check_crafting.py | rule checker | 4 | 4 |
| tests/oracle/sim/check_lore.py | rule checker | 4 | 4 |
| tests/oracle/sim/check_noise.py | rule checker | 4 | 2 |
| tests/oracle/sim/check_paths.py | rule checker | 4 | 4 |
| tests/oracle/sim/check_population.py | rule checker | 4 | 4 |
| tests/oracle/sim/check_decay.py | rule checker | 3 | 3 |
| tests/oracle/sim/check_farming.py | rule checker | 3 | 3 |
| tests/oracle/traits/check_traits.py | rule checker | 3 | 3 |
| tests/oracle/player/check_creation.py | rule checker | 2 | 1 |
| tests/oracle/render/check_lighting.py | rule checker | 2 | 2 |
| tests/oracle/sim/check_edges.py | rule checker | 2 | 1 |

### Probes that already have a runner on our side

109 probes are named by a file of our side (an example, a test, a harness folder or the probe host's file list); of them 51 miss no engine name by the bare-name scan.


### First probes to wire for SW2 (no runner yet, an exact golden with a valid run, a checker that reads it, server side only; fewest missing names first)

| probe | golden | run id | checker | names | missing |
|---|---|---|---|---|---|
| tests/oracle/clothing/probes/c6b_second.lua | .local/golden/sim/clo_s5 | 20261105T184847Z-d1480a | tests/oracle/sim/check_clothing.py | 12 | 0 |
| tests/oracle/clothing/probes/c10_hands.lua | .local/golden/sim/clo_s1 | 20261105T173905Z-fec5a7 | tests/oracle/sim/check_clothing.py | 28 | 0 |
| tests/oracle/clothing/probes/c3_conflicts.lua | .local/golden/sim/clo_s1; .local/golden/sim/cl | 20261105T183032Z-539d66 | tests/oracle/sim/check_clothing.py | 21 | 1 |
| tests/oracle/noise/steps.lua | .local/golden/noise/steps |  | tests/oracle/noise/golden.py; tests/oracle/sim | 8 | 2 |
| tests/oracle/noise/react.lua | .local/golden/noise/react |  | tests/oracle/noise/golden.py; tests/oracle/sim | 10 | 2 |
| tests/oracle/player/probes/collide_matrix.lua | .local/golden/sim/player_collide_matrix | 20261108T043608Z-28679f | tests/oracle/player/check_collide_matrix.py | 11 | 2 |
| tests/oracle/clothing/probes/c7_wet.lua | .local/golden/sim/clo_s1 | 20261105T173905Z-fec5a7 | tests/oracle/sim/check_clothing.py | 35 | 2 |
| tests/oracle/sim/probes/k7_climate_days.lua | .local/golden/sim/k7_climate | 20261105T075047Z-ef43a2 | tests/oracle/sim/check_climate.py | 46 | 2 |
| tests/oracle/sandbox_effects/b_zz_end.lua | .local/golden/sim/sandbox_b_a; .local/golden/s | 20261112T003939Z-efcbf5 | tests/oracle/sandbox_effects/b_check.py | 17 | 3 |
| tests/oracle/clothing/probes/c2_items.lua | .local/golden/sim/clo_c2 | 20261105T171123Z-094036 | tests/oracle/sim/check_clothing.py | 26 | 3 |
| tests/oracle/items_wave/probes/it1_aging.lua | .local/golden/sim/r1_a | 20261106T025455Z-69c41b | tests/oracle/sim/check_items_wave.py | 20 | 4 |
| tests/oracle/player/interact_action_engine.lua | .local/golden/sim/player_interact_engine | 20261108T041504Z-2d58a4 | tests/oracle/player/check_player_mine.py | 23 | 4 |
| tests/oracle/sim/probes/lo21_decay_lazy.lua | .local/golden/sim/decay_d2 | 20261105T112741Z-55ecc4 | tests/oracle/sim/check_decay.py | 24 | 4 |
| tests/oracle/sim/probes/lo20_decay.lua | .local/golden/sim/decay_d1 | 20261105T112544Z-2b9f3b | tests/oracle/sim/check_decay.py | 26 | 4 |
| tests/oracle/skills/s4c_events.lua | .local/golden/sim/skills_s4c | 20261105T103331Z-51074e | tests/oracle/sim/check_skills.py | 31 | 4 |
| tests/oracle/clothing/probes/c11_zombie.lua | .local/golden/sim/clo_s3 | 20261105T183032Z-539d66 | tests/oracle/sim/check_clothing.py | 33 | 4 |
| tests/oracle/vehicles/probes/v29_alias.lua | .local/golden/sim/veh_v29 | 20261105T110514Z-1d45e9 | tests/oracle/sim/check_vehicles.py; tests/orac | 11 | 5 |
| tests/oracle/clothing/probes/c9_layers.lua | .local/golden/sim/clo_s1 | 20261105T173905Z-fec5a7 | tests/oracle/sim/check_clothing.py | 24 | 5 |
| tests/oracle/combat_wave/probes/m7_edges_list.lua | .local/golden/sim/combatw_b2 | 20261106T040657Z-7d779a | tests/oracle/sim/check_edges.py | 29 | 5 |
| tests/oracle/sim/probes/l1_light_climate.lua | .local/golden/sim/l1_clear; .local/golden/sim/ | 20261106T013552Z-5bc8a2 | tests/oracle/render/check_lighting.py | 30 | 5 |
<!-- counts:end -->

## Re-captures and wiring tasks that follow (also in the queue, `docs/plans/agent-queue.md`, "SW1 done")

Goldens to re-capture or to identify, one stock-capture task per family:

1. **screens, 74 runs** made before the 2026-11-04 mod fix carry the red ERROR box (roadmap 2026-11-04, `tools/oracle/lua_errors.py`); no probe row points at them (their scenes are Python scene files), but every picture comparison that uses them is suspect. Re-capture the scenes the render gates use.
2. **explore (578 run folders, 52 discarded)**: `meta.json` does not name the probe. About 130 probes have no findable golden for that reason (camera 15, player 15, motion 14, options 13, sim 10, appearance 9, item_scripts 6, audio 5, erosion 5, misc 5, and more). Task: make `tools/oracle/run.py` record the probe path and its sha256 in `meta.json` (the sim runner already records `script`), then re-run the explore probes that have no match.
3. **sim runs from joined scratch files** keep the joined file's path only: record the source paths of the joined probes in `meta.json` too (`tests/oracle/world_wave/join.py`, `animals/session.py`). Four probes were edited after their run (`an17_birth`, `an22_corpse`, `an8b_natural`, `wd_all`): re-run them.
4. **Probes whose only runs are discarded or invalid** (39: fire_power_fluids 9, motion 8, world_wave 5, items_wave 4, injury 2, player 2 and others): a re-run, after reading the discard reason in `discarded/*/NOTE` or `meta.json`.
5. **Older sim tool**: 120 sim run folders and the 10 `save` probes' goldens have no `resources` block in their meta (made before the resource guard of `tools/oracle/sim.py`). They are probably still right (same build, same jar); re-capture only when a sweep verdict differs.
6. **Client probes with 29 goldens of undetermined validity** (explore family-level cites, single files): identify first.

Rule checkers that become harnesses when our side feeds them (the "runner or only names missing" column of the table above counts the probes already near that): `check_injury.py` (27 probes' goldens), `check_items_wave.py` (19), `check_vehicles.py` (17), `check_clothing.py` (15), `check_animals.py` (14), `check_doors_containers.py` (13), `check_loot.py` (5), `check_crafting.py`, `check_lore.py`, `check_paths.py`, `check_population.py`, `check_decay.py`, `check_farming.py`, `check_skills.py`, `check_traits.py`, `sandbox_effects/b_check.py`, `player/check_player_mine.py`, `player/check_creation.py` (the creation rows test already produces our side). `items/check_s1.py` and `items/check_oncreate.py` already take `--ours` and have our side (the probe host `item_probe`); they are the two wired examples. What each needs is a probe host driver that gives the probes the stock driver's `ctx`, `newp`, `breathe` and `emit` (the items driver `tests/oracle/items/engine_driver.lua` and the sim runner driver `tests/oracle/sim/engine_driver.lua` are the two that exist).

## Limits of this inventory

- Class and `needs` are decided by text patterns, the golden match by names and citations: spot-check a row before acting on it. Nothing here was run.
- "yes" is not "passes". The probe host exists for the items probes only; the other families need the driver named above.
- The bare-name scan under-counts missing names (see above) and counts a few probe-local helper names that no drivers list excludes.
- The golden folders have mixed layouts (run folders with `meta.json`, loose files, `.local/ui` and `.local/motion` working runs); a golden of loose files has no run id and no validity flag (`golden_valid_runs` is 1 or `unknown`).
