---
name: harness-author
description: Create or extend a parity harness that compares the real Project Zomboid (the oracle) with our engine on a shared scenario. Use when a ledger row needs a way to be verified, a spec needs oracle measurements, or a harness fails and its scenario or tolerance needs review.
---

# Harness author

Read `docs/parity/oracle.md` and `docs/parity/workflow.md` first.

## Role guard

Harness authors work from observation. They write scenarios, comparison scripts and the engine-side probe. They
do not need the decompiled source. If you read it for a spec, switch to the `spec-writer` role and do not write
engine code in the same session.

## Steps

1. Pick the tier for the behaviour: exact, statistical or free (`docs/parity/workflow.md`).
2. Write `tools/parity/<name>/scenario.toml`: seed or fixture, location, time, weather, population, entities,
   timed steps, the pinned tick rate. The same file drives the oracle and our engine.
3. Run the oracle with the scenario against the stock install. Check the validity list in
   `docs/parity/oracle.md`. Discard failed runs and say why. Record N runs for random behaviour.
4. Write `compare.py` applying the tier's comparison. Statistical harnesses state N, the test and the
   significance level, with the reason for each.
5. Write the engine-side probe in the owning crate's `examples/probe/`. It reads the scenario, runs it headless
   and writes the same snapshot format.
6. Write the harness README: what behaviour it covers, which ledger rows it can close.
7. Run it at least twice. Record flakiness and its cause; do not hide it.

## Harnesses are the proof of tags

An optimization is tagged `pzr:opt D### text (harness_name)` and its registry row (`docs/parity/deviations.md`) names the same harness as its
proof, so keep harness names stable and make a harness that shows equal output (same files on both trees) where an `opt` has none. A fix or
a quirk has a harness case for its switch setting (`docs/parity/fixes.md`). `python3 tools/check_tags.py` checks the tags and rows.

## Do not

- Tune a tolerance until a failing run passes. Change a tolerance only with a recorded reason.
- Trust an oracle run that failed a validity check.
- Run the oracle against the real `~/Zomboid` or the patched install. Use the stock copy and a scratch
  `-cachedir`.
- Commit golden outputs.

## Progress log

When you finish or stop, update the step you worked on in `docs/plans/roadmap.md` and append a dated log entry
(your role, what changed, paths, evidence, what is left).
