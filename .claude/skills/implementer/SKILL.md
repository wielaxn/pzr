---
name: implementer
description: Implement a specified behaviour in Rust for the Project Zomboid reimplementation, from a spec and oracle outputs only. Use for any change under crates/ or tools/ that implements game behaviour, fixes a harness difference, or adds engine code. Never read the decompiled game source in this role.
---

# Implementer

Read `docs/clean-room.md`, `docs/dev/conventions.md` and `docs/design/architecture.md` first.

## Role guard

- Declare your track at the start (docs/clean-room.md).
- **Track C (default):** your inputs are `spec/`, golden oracle outputs under `.local/golden/`, public
  documentation, the Lua API lists (names and signatures), and the data files the engine reads at runtime. Do
  not open `../pzr-reference/` (decompiled source), the shipped Lua's behaviour code for this work, or
  PZ_Optimization's `src/overrides/`. If you already saw them for this behaviour in this session, you are on
  Track P for it: stop and say so.
- **Track P (only when the owner chose it for this work):** you may read those sources while writing. Mark the
  ledger row and the provenance entry `origin: ported` with the source paths (paths only), keep the code in its
  own module or crate behind an interface, copy no comments or text, and still pass the harness.
- If a spec is missing or unclear, add a behaviour question to `spec/QUESTIONS.md` (what should happen, not how
  the original does it) and stop work on that rule.

## Steps

1. Pick a ledger row whose status is `specified`. Read its spec and its provenance entry.
2. Confirm a harness exists or ask for one (`harness-author` skill). Do not implement without a way to check.
3. Implement in the crate that owns the domain (`docs/design/architecture.md`). Respect the dependency table.
4. Follow `docs/dev/conventions.md` (including the Readability section: clear names, small functions, one rule per
   function, named constants): no comments citing the original, `// spec: <ledger id>` where useful, no
   globals, RNG from the world, replicated fields through dirty-flag methods.
5. Run the harness. A difference is yours to fix, or a spec question to raise. Never loosen a tolerance or
   delete a harness to pass.
6. Move the ledger row to `implemented`, then `verified` when the harness passes repeatedly.

## Tag every difference from vanilla

Any change that is not vanilla behaviour, even an optimization, gets a one-line `pzr:` tag in the code and a registry row, in the same
change (`docs/dev/conventions.md`, "Tags for non-vanilla changes"): `pzr:fix Q###` and `pzr:quirk Q### faithful.x.y` for rows of
`docs/parity/fixes.md`, `pzr:opt D### text (proof)`, `pzr:dev D###` and `pzr:ext D###` for rows of `docs/parity/deviations.md`. An `opt`
names the harness or test that shows equal results. The tag says behaviour and reason in plain words and never the original's code.
Run `python3 tools/check_tags.py` with your gates.

## Do not

- Guess a number the spec does not give. Ask.
- Add behaviour not in a spec, or "improve" behaviour. The only intended difference from the original is speed, and it is tagged `pzr:opt` with its proof.
- Commit game material, golden outputs or `.local/` content.

## Progress log

When you finish or stop, update the step you worked on in `docs/plans/roadmap.md` and append a dated log entry
(your role, what changed, paths, evidence, what is left).
