# Parity workflow

A harness runs one scenario against the oracle and against our engine, then compares the recorded outputs.
Pattern modelled on Horizon's `docs/parity-workflow.md` and `tools/parity.py`.

## Parity tiers

| Tier | Applies to | Comparison |
|---|---|---|
| 1. Exact | Data parsing, fixed rules, geometry, formats, API surface | Equal after canonical encoding |
| 2. Statistical | Anything that rolls random numbers or depends on frame timing: AI, spawning, hearing, pathfinding results, loot | Distributions from N runs per side agree within stated tolerances |
| 3. Free | Performance, memory, rendering internals, threading | No comparison. Visual checks only where a player would notice |

Rules:

- Do not require identical random-number order. Matching the original's draw order is only possible by reading
  its code, and it would pin our implementation to that code.
- A difference that only an analyst would find does not fail a harness. A difference a player or mod author
  would notice does. Parity that is cheap to get is always taken.
- Tolerances are written down per harness with the reason, and loosened only with a note.

## Harness anatomy

```
tools/parity/<name>/
  scenario.toml     the shared scenario (see oracle.md)
  compare.py        loads both outputs, applies the tier's comparison, prints a verdict
  README.md         what behaviour this covers and which ledger rows it closes
crates/<package>/examples/<name>.rs      our engine's side (a probe of the package that owns the behaviour): runs the scenario, writes the snapshot
```

The oracle side needs no per-harness code beyond the scenario, because the scenario mod is generic.

## Statistical comparison

- Default test: two-sample Kolmogorov-Smirnov on continuous outputs, chi-square on counts. Choose N so the
  test has useful power; record N and the significance level in the harness README.
- A harness passes only if it passes on repeated runs. Rerun a failing harness before reporting it as failed.
- Keep a list of harnesses known to be flaky with the reason. Fix the cause, then remove the entry.

## Runner

`tools/parity.py` (built; usage, schema and cache rules in [runner](runner.md)):

- Runs the harnesses whose inputs changed, or that never passed.
- Tracks each harness's dependencies (scenario, compare script, our crates it exercised) and caches passes.
- Caches oracle outputs by build, scenario and tick rate so only our side reruns after a Rust change.
- Selects harnesses from a list of changed files.
- Prints a verdict per harness and a summary.

## Adding behaviour

1. A spec writer adds or updates the spec and its provenance entry ([spec guide](spec-guide.md)).
2. The spec writer writes the scenario and records a golden run.
3. An implementer builds from the spec; the harness compares.
4. The ledger row ([ledger](ledger.md)) moves to verified when the harness passes.

Never delete a harness or loosen its tolerance to make a change pass. The harnesses are the specification.
