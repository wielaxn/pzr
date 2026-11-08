# Harness sim_body

Exact-tier harness for the body, moodle and skill rules: ledger rows `sim.body.rates.001`, `sim.body.rates.002`,
`sim.body.moodles.001`, `sim.skills.xp.001`, `sim.skills.xp.002`, `sim.skills.strength.001`. Spec
`spec/sim/body-skills.md`; case format `spec/sim/scenario-format.md`.

## What is compared

The 670 committed cases in `tests/sim/cases/body/` and `tests/sim/cases/skills/` (four files) run on the oracle server
(golden results under `.local/golden/sim/<area>_<file>/`) and on the engine's Rust rules, directly and without Lua
(`cargo test -p pz-actors --test sim_cases`). Every read must agree; numbers compare as 32-bit floats unless a case gives a
tolerance.

| Group | Case file | Cases | Rows |
|---|---|---|---|
| rates | body/rates | 186 | body.rates.001, body.rates.002 |
| moodles | body/moodles | 110 | body.moodles.001 |
| xp | skills/xp | 324 | skills.xp.001, skills.xp.002 |
| strength | skills/strength | 50 | skills.strength.001 |

The experience cases need the professions' boosts, which the test reads from the newest `.local/golden/scripts_dump` run.

## How it runs

```
python3 tools/parity.py run sim_body
```

1. `compare.py --clear` removes the old report folder.
2. `cargo test -p pz-actors --test sim_cases` runs with `PZR_SIM_REPORT` naming the folder
   `.local/engine/sim/sim_body_report/`; each of the four tests writes `<group>.json` there and, in that mode, leaves
   the verdict to the compare script (without the variable each test asserts by itself).
3. `compare.py` checks the golden runs, reads the reports, prints one line per case file, and checks the test ran as many
   cases as the committed files hold (and that those add up to the spec's 670).

Exit status of `compare.py`: 0 all agree; 1 a case differs, a count does not match, or a report is missing; 3 BLOCKED.

## BLOCKED, not a silent pass

BLOCKED (runner exit status 1, `BLOCKED sim_body: ...`) when a golden run of a case file, or the scripts dump, is missing
or is not valid for the pinned build. No pass is recorded then.

## Pass cache and tolerances

As for [sim_items](../sim_items/README.md): `.local/golden/sim/body_*`, `skills_*`, `scripts_dump`, the case files, specs and
`tools/parity/sim_report.py` are declared `inputs`. Tolerances are the ones written into the cases: fatigue reads carry a
relative 1e-4 (spec B3, until the temperature spec removes the thermoregulator drift); nothing is added here.
