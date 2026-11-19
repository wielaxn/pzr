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
6. Move the ledger rows your change touches: `implemented` with a code path and a test, `verified` only with a golden comparison of
   our code against the stock and its run (our code, not a spec model), `spec-verified` only for a spec model. Add a
   `// ledger: ID` tag at the test (conventions, "Ledger tags"), a dated note on the row, then run
   `python3 tools/check_ledger.py --changed` and `python3 tools/ledger_counts.py --write`, and name the rows in the roadmap entry.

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
