---
name: version-port
description: Move the Project Zomboid reimplementation from the pinned game build to a newer build by comparing oracle outputs and shipped data, not decompiled source. Use when the game updates, when research-lock.json needs a new pin, or when asked what changed between two builds.
---

# Version port

Read `docs/versioning.md` first. Do not start until the engine works on the current pin, unless the owner says
otherwise.

## Role guard

This work mixes roles. Keep them apart: oracle and data comparison is harness work; changing specs is
spec-writer work (it may read class E to explain a difference, and logs it); changing engine code is
implementer work in its own session.

## Steps

1. Create a new stock oracle install for the new build. Do not overwrite the old one until the port is done.
2. Record the new pin in a copy of `research-lock.json` (Steam build id, jar SHA-256 and size, version
   constant). Keep the old pin.
3. Diff the shipped data and Lua files between builds as text. Group the changes: data tables, formats, Lua.
4. Rerun the data and format harnesses on the new install. List differences.
5. Rerun the oracle scenarios and compare new golden outputs with the old ones. List behaviour differences.
6. Write a report: what changed, per ledger row, with the evidence (diff or oracle run id).
7. Hand rows with behaviour changes to the `spec-writer` role. After specs update, implementers update the
   engine.
8. When all harnesses pass on the new build, replace the pin and archive the old golden outputs.

## Do not

- Diff decompiled sources to find changes. Use oracle differences first; read class E only to explain a
  difference an oracle run found, and log it in `spec/PROVENANCE.md`.
- Update the install mid-work on the old pin.

## Progress log

When you finish or stop, update the step you worked on in `docs/plans/roadmap.md` and append a dated log entry
(your role, what changed, paths, evidence, what is left).

- **Final report rule (owner, 2026-11-12): nothing important lives only in the final report.** Before you send it, copy every "not done", "not run", "needs review", "differs from the brief" and "owner decision" item into a file the next agent reads: an open question in `spec/QUESTIONS.md` (behaviour you could not decide or measure), a status paragraph and task line in `docs/plans/agent-queue.md` (work left, with its gate), a registry row (`docs/parity/deviations.md` for a difference from vanilla, `docs/parity/fixes.md` for a fix or quirk), and the dated roadmap log entry. Put the items that need the OWNER's judgement under a heading "Needs owner review" at the end of your queue status paragraph (one line each: the decision, the options, your recommendation). Say in the final report where each item was written. A report whose "not done" list is not in those files is not finished.
