# tests/sim: sim scenario cases and their generators

`cases/<area>/*.jsonl` are scenario lines (format `pzr-sim-scenario/1`, [spec/sim/scenario-format.md](../../spec/sim/scenario-format.md)): steps only, no expected values.
The expected values are the oracle's golden runs under `.local/golden/sim/` (not committed) and the models in `tests/oracle/sim/`.

## Most of `cases/` is generated and not committed

Each area is written by a generator: `tests/sim/gen_<area>.py` (body, combat, fire_power_fluids, items, injury, move, navigation, population, skills,
temperature, time, tunables, zombies, clothing, crafting, vehicles, doors_containers), `tests/oracle/motion/make_cases.py` and `tests/oracle/noise/make_cases.py`.
The output is deterministic (checked: two runs give identical bytes, 2026-11-05), so it is listed in `.gitignore` (the block managed by `tools/regen_tables.py`)
and a fresh clone makes it:

    python3 tools/regen_tables.py                  # write every ignored generated file
    python3 tools/regen_tables.py --check --twice  # regenerate twice into a temporary tree, compare with disk and with each other; exit 1 on a difference
    python3 tools/regen_tables.py --list           # groups, generator, what each reads, ignored or kept

The runners call it for a missing file: `tools/parity.py run`, `tools/oracle/sim.py --cases`, `tests/oracle/sim/simcheck.py`, `check_vehicles.py`,
`tests/oracle/census/sweep.py`, `tools/parity/sim_report.py`. The Rust test helpers (`crates/*/tests/**`, `crates/libs/probe-kit`) only read the files; if one is missing they
name the path, and the command is the one above.

Four groups read a local golden dump of the install's data (`.local/golden/items_dump`, `recipes_dump`, `scripts_dump`, `tiles_dump`, and the sprite lists
`make_lists.py` writes into `.local/scratch/dc/`): clothing, crafting, vehicles, doors_containers. Their output was identical for the two newest dump runs.
Without the dump the tool says which one is missing; making a dump needs an oracle run (see `tools/oracle/README.md`).

## What stays committed here

- `cases/animals/`, `cases/loot/`: written by `gen_animals.py` and `gen_loot.py` from probe results of golden/sim, so a new oracle run could change them.
- `cases/items/_smoke.jsonl`, `cases/navigation/_probe.jsonl`: written by hand.
- `cases/skills/trait_names.json` (input of `gen_skills.py`) and `combat_keys.txt` (input of `gen_combat.py`): no script writes them.
- `spec/data/crop-stage-hours.tsv`, `crop-yields.tsv` (`gen_crops.py`, statistical) and `traits-professions.tsv` (`gen_trait_table.py`): spec tables, committed.
  `--check` compares them with their generators too, as information only.

A new generator: add a `Group` to `tools/regen_tables.py` (script, output files, what it reads), run `python3 tools/regen_tables.py --write-gitignore`, then `--check --twice`.
A file you write by hand inside a generated directory goes into `HAND_WRITTEN` there, or `--check` fails.
`gen_random.py` is separate: it writes seeded random scenarios to `.local/sim/random/` (see [spec/sim/scenario-generator.md](../../spec/sim/scenario-generator.md)).
