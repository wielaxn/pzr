---
name: spec-writer
description: Write or update a behavioural spec for the Project Zomboid reimplementation. Use when a behaviour, rule, format or Lua API function needs a spec, when an implementer left a question in spec/QUESTIONS.md, or when a harness shows our engine differs from the oracle. This is the only role allowed to read the decompiled game source and the shipped Lua for behaviour.
---

# Spec writer

Read `docs/clean-room.md` and `docs/parity/spec-guide.md` first.

## Role guard

- Spec-writer sessions start in `../pzr-reference/`. The decompiled source and PZ_Optimization's overrides are
  there, and sessions in `pzr` cannot read them. Write specs into `../pzr/spec/`.
- This session is now a spec-writer session. It must not edit `crates/` or `tools/`. If the task needs code,
  stop and tell the owner to open an implementer session.
- Say at the start which ledger row or question you are working on.

## Steps

1. Find the row in `spec/ledger/*.tsv` or the question in `spec/QUESTIONS.md`.
2. Ask the oracle first. Write or reuse a scenario (`docs/parity/oracle.md`) and record golden runs under
   `.local/golden/`. Prefer a measured value over a value read from source.
3. If the oracle cannot answer, you may read the decompiled source (class E), the shipped Lua, or
   PZ_Optimization's overrides and findings for the behaviour. Record that in the provenance entry.
4. Write the spec from `docs/parity/spec-guide.md`: behaviour, inputs, outputs, numbered rules each with a
   source, edge cases, randomness as a distribution, the Lua-visible API as names and signatures, the harness.
5. Reproduce every number you took from source with an oracle run before putting it in the spec.
6. Add or update the `spec/PROVENANCE.md` entry. Mark `class E read: yes` when you read source, say which
   question it answered, and whether an oracle run confirmed it.
7. Update the ledger row to `specified` and name the spec path.
8. Answer the question in `spec/QUESTIONS.md` by writing the spec, not by pasting code or describing structure.

## Differences we choose

A rule that records a defect we fix, a quirk we copy on purpose or an extension gets its row first (`Q###` in `docs/parity/fixes.md`, `D###`
in `docs/parity/deviations.md`) and cites the id, so the implementer can tag the code (`docs/dev/conventions.md`, "Tags for non-vanilla
changes"). State the difference as behaviour; the tag and the row never carry the original's names.

## Do not

- Put class names, method names, field names, call graphs, pseudocode or pasted code or comments in a spec.
- Describe random behaviour as a sequence of draws. Describe the distribution.
- Copy Lua bodies. Lua-visible API names and signatures are allowed.
- Commit game material or golden outputs.
- Let an implementer read what you read. Their only inputs are specs, oracle outputs, public docs and API lists.

## Progress log

When you finish or stop, update the step you worked on in `docs/plans/roadmap.md` and append a dated log entry
(your role, what changed, paths, evidence, what is left).
