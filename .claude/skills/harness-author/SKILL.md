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

## Standing rules (owner decisions, 2026-11)

- **No tombstones** (`docs/dev/conventions.md`): when something is replaced or renamed, delete it and its trace. No "previously" comments, no retired-name lists, no tests that assert a removed name is absent, no compatibility shims.
- **Sound is on by default** in our client: every client you start passes `-nosound` (before `pzr`) or sets `PZR_AUDIO=nosound`; the stock game uses `silent_audio_env`. Scratch directories, never `~/Zomboid`.
- **No windows on the owner's screen.** SDL3 opens a Wayland window when `WAYLAND_DISPLAY` is set, even with a private `DISPLAY`. Start a window client only through the harness helpers (`tools/parity/client_window/run_client.py`: private Xvfb, `client_env` removes `WAYLAND_DISPLAY`), or give a window-less run (`pzr script FILE --then-exit`, offscreen examples). Never run `pz-client` or a window example straight from the shell. `.claude/settings.json` points `DISPLAY`, `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR` at nothing so an unguarded start fails instead of popping a window.
- **Audio is a dedicated pass** (`docs/dev/conventions.md`, "Audio is a dedicated pass"): do not wire sound into a feature yourself; list a missing sound as an open item in your report. No new player or character pass (player, animation, clothing, character look) starts until the pass has run: if your task is one, stop and say so.
- **Derived or fitted** (`docs/dev/conventions.md`): mechanism before fit; mark every constant `derived` or `fitted` (code comment `fitted:` and the ledger note `fitted:`); check fitted constants on held-out stock runs and report fit and hold-out numbers apart; ask of every stock capture what else was happening (pause double steps, obstacles, hitches, rounded positions, seen memory, lit or not, player state) and say what you checked; never copy the quirk of the measurement.
- **The client lock** `.local/client.lock` is contended: work headless or offscreen where you can, wait at most once, batch stock runs, stop your own waiting runs before you report.
- **At most 3 agents run at once**; stay out of files other running agents own, and check your own crates with `-p` when the workspace gates fail for someone else's work in progress.
- Never commit or push. Never put game material, the owner's names or recording paths into repo files.

## Progress log

When you finish or stop, update the step you worked on in `docs/plans/roadmap.md` and append a dated log entry
(your role, what changed, paths, evidence, what is left).

- **Never launch the game through Steam** (no `steam://`, `steam -applaunch`, start scripts of the real install): it opens a dialog on the owner's screen. Stock runs only through `tools/oracle/*` on `.local/oracle-install` (AGENTS.md).

- **Final report rule (owner, 2026-11-12): nothing important lives only in the final report.** Before you send it, copy every "not done", "not run", "needs review", "differs from the brief" and "owner decision" item into a file the next agent reads: an open question in `spec/QUESTIONS.md` (behaviour you could not decide or measure), a status paragraph and task line in `docs/plans/agent-queue.md` (work left, with its gate), a registry row (`docs/parity/deviations.md` for a difference from vanilla, `docs/parity/fixes.md` for a fix or quirk), and the dated roadmap log entry. Put the items that need the OWNER's judgement under a heading "Needs owner review" at the end of your queue status paragraph (one line each: the decision, the options, your recommendation). Say in the final report where each item was written. A report whose "not done" list is not in those files is not finished.
