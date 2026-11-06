# Scenario generator: random scenarios run on both sides

Ledger id: sim.generator.001          Tier: exact for rule-based areas, statistical for dice (declared per scenario)
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/scenario-generator.md". Context: [sim-coverage](../../docs/parity/sim-coverage.md),
[scenario-format](scenario-format.md), [oracle-capabilities](oracle-capabilities.md).

## Purpose

The hand-written catalogue (about 1,760 cases planned, 1,869 written for items, body and skills so far) checks each rule at its boundaries. The
generator checks the combinations: random states and random sequences of calls, run on the oracle and on our engine, compared by the case's tier.
Measured value of the prototype (2026-11-05): in 1,500 random scenarios over items, body and skills it found one rule the hand-written cases had
missed (food weight when a food leaves an empty container), and no other difference; that is the sort of gap it is for.

## Design

1. **A scenario is the unit of exchange, the random generator is not.** The generator (seeded Python, `tests/sim/gen_random.py`) writes scenario files
   in the `pzr-sim-scenario/1` format. Both sides run the same file. Nobody matches random-number order: the Lua random functions are forced by the case
   (`setup.rng`, exact cases) or the case is statistical (`repeat`, free random).
2. **Vocabulary-driven.** A generator per area builds scenarios from the area's vocabulary: a list of state setters (create item, set age, set
   stat, add trait), actions (add item, update, advance the clock, transfer fluid) and reads, each with a range for its arguments that includes the
   boundaries (zero, negative, over capacity, exactly full). Ranges come from the spec's "Ranges and edge cases". A new spec adds its generator
   function and its model; nothing else changes.
3. **Random sequences, not random parameters only.** Each scenario applies two to eight actions in random order, with reads after, so state carried
   between actions (caches, remembered times, the order of items) is exercised.
4. **Tier per scenario.** A generator marks a scenario `exact` when every roll it can reach is forced or absent, and `statistical` otherwise with
   a `repeat` count from the sim-coverage rule (5 sigma, one percent shift). A scenario that reaches an unspecified area (a read the spec marks
   "source only" or "not covered") is not generated; the generator's vocabulary lists only specified reads. Tolerances are the case's (`rtol` for
   the fatigue read of the body area, nothing else so far).
5. **Both sides.** The oracle side: `python3 tools/oracle/sim.py --cases FILE --id NAME --bot` (about 20 seconds for 300 cases). The engine side: the
   same runner Lua (`tests/oracle/sim/runner/`) on the engine's Lua runtime, or a native runner that reads the same file and writes the same result
   lines. The comparator is `simcheck.compare`: per read, 32-bit float equality (or the case's tolerance), bool/string equality, error presence.
   Until the engine exists the second side is the spec's model (`tests/oracle/sim/model_*.py`, `check_random.py`), which tests the spec itself.
6. **Seeds and storage.** A run is `(area, seed, count)`; the file is regenerated, not stored: `.local/sim/random/<area>-<seed>.jsonl` is local and
   not committed. A failing scenario is minimised by hand today (copy the file, delete steps until the difference stays) and then committed as a fixed
   case under `tests/sim/cases/<area>/` with the rule it shows, in the same commit as the spec change that explains it. An automated minimiser
   (try every one-step removal as a batch of cases in one oracle run, keep the removals that leave the difference, repeat) is designed and not built.
7. **Coverage accounting.** Each generated scenario carries `rule: "random"`; a coverage report (not built) counts, over a run, which spec rules'
   reads were touched with non-trivial values, so seeds are chosen to cover every rule label at least a hundred times before a milestone.
8. **Quirk handling.** A difference that the registry already lists as a kept or introduced quirk is a pass only when the case runs under the `faithful`
   profile; the generator never turns the clean profile on.
9. **Budget.** 300 scenarios take about 20 seconds on the oracle; a nightly run of 10 seeds per area is 3,000 scenarios per area and costs about
   four minutes of server time per area. Oracle runs are serialised with other agents' servers (one server at a time per agent).

## Rules for adding an area

- The spec lists its reads, its setters and their ranges; the generator is written from the spec, not from the source.
- Every generator ships with a fixed seed regression: seed 1, 300 scenarios, 0 differences, recorded in the roadmap entry that adds it.
- Dice areas first measure the one-sided shift they must detect (one percent of the probability) and set `repeat` from it.

## What is built (prototype)

`tests/sim/gen_random.py` (areas items: containers with bags, worn and held layouts, food aging and states, fluids sequences, drainables; body: rates
with random traits, stats, multiplier, day length, place; skills: experience sequences with professions, traits and sandbox multipliers),
`tests/oracle/sim/check_random.py`, `tools/oracle/sim.py`. Results: items seed 1 (300) one gap, fixed in the spec; items seed 2 (600), body seeds 1 and 2
(300 each), skills seeds 1 and 2 (300 each): no difference.

## Not built

The automated minimiser; the coverage report; statistical scenarios (no dice area is specified yet); engine-side execution (needs `pz-lua`);
generators for climate, combat, zombies, population, vehicles and the rest of the catalogue as their specs land.
