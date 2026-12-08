# Zombie crowd probes on the stock client (ZOMBIE-CROWD, 2026-11-22)

Stock only, through `tools/oracle/client_motion.py` behind `tools/oracle/resource_guard.py` (client lock `.local/client.lock`, silent audio, scratch profile, private display; no Steam,
never the real `~/Zomboid`). `crowd_run.py` starts the sessions, one command each; every one waits for the client lock (`--lock-wait 21600`). The spec is `spec/sim/zombie-crowd.md`, the
questions are `spec/QUESTIONS.md` "ZOMBIE-CROWD", the queue task is ZOMBIE-CROWD in `docs/plans/agent-queue.md`. Ours is measured only through the existing tool
`tools/parity/client_window/window_checks.py crowd` (no new crate code).

| What | Command | Time |
|---|---|---|
| survivable session: blocks `sep`, `att`, `keys`, `trip`, `hurt` | `python3 tests/oracle/zombie_crowd/crowd_run.py suite NAME` (`--pilot`: one repeat of each cell, 9 minutes; `--blocks trip` runs one block) | about 25 minutes |
| one fatal drag-down cell (a player pulled down dies; one cell per session) | `python3 tests/oracle/zombie_crowd/crowd_run.py dd NAME --opt 2 --k 3 [--speed 3] [--keys none\|w\|shift_w\|space\|click] [--no-debug]` | 3 minutes |
| the whole drag-down matrix (62 sessions, each about 50 seconds with the boot) | `python3 tests/oracle/zombie_crowd/crowd_run.py plan [--only SUBSTRING] [--skip-done]` | about 62 minutes |
| the sessions run so far | `python3 tests/oracle/zombie_crowd/crowd_run.py list` (the manifest `.local/zcrowd/manifest.jsonl`) | |
| tables with 95 percent intervals | `python3 tests/oracle/zombie_crowd/crowd_report.py [RUN ...] [--part sep\|att\|keys\|trip\|hurt\|dd\|all] [--ours]` | seconds |

Run folders: `.local/motion/zcrowd_NAME-<id>/` (`mod_output.jsonl`, `result.json`, `client.log`; gitignored). A fatal cell ends with the player dead, so its `result.json` says
INVALID (`player_dead_rows`): expected, the rows are good. Goldens (`mod_output.jsonl` and `result.json` of each of the 69 runs, `manifest.jsonl`, `report_all.txt`) are in `.local/golden/zombie_crowd/`.

## What the blocks do

All use the open grass field of `tests/oracle/motion/lib.lua` (25 by 25 squares round `CENTRE`, 4 blocked squares at 8 to 10 east), noon, the sandbox options Sight and Hearing at 2
(Normal), no zombie but the tracked ones (`M.quiet`), the player's hands empty. The zombies are made at an exact place (the spawn lands at a random point of its square, so the place
is set again and read back), tracked, and made aware of the player (`spotted`). Rows are the script's own events (no per-update `row`), so a session is 7 megabytes of rows:
`zinfo` (kinds and places), `options`, `zt` (every state change of every zombie with the update, from, to, distance to the player), `pt` (every change of the player's state or animation
state, the drag-down flag, dead, health, attackers), `s` (a sample every 6 updates: the player's place relative to `CENTRE` and every zombie as `index:x:y:state`), `wound`, `odd`, `keys_start`
and `keys_end`, `dd`, `dead`, `trial_end` (field `cell`).

| Block | Cells | What is read |
|---|---|---|
| `sep` | N = 5, 20, 50 zombies on spiral places 3 to 7 tiles round the standing player (the places of `window_checks.py crowd`), speeds shambler, fast shambler, sprinter in turn, 4, 3 and 2 repeats; N = 20 all shamblers and all sprinters, 2 each; 25 s; the player in god mode | pairs of zombies closer than 0.3 and 0.6, the nearest pair, the nearest zombie to the player, the player's move, the attackers, the ring's distances, at 2, 5, 9, 14, 20 s (the sample times of ours) |
| `att` | k = 1, 2, 3, 5, 8 shamblers evenly round the player at 2.5 tiles, 3 repeats, 35 s; god mode | the update of each attack start and end of each zombie: first attack, gap between one zombie's attacks, attack length, stagger-backs, the player's hit reactions |
| `keys` | k = 1 and 3 shamblers; from the first update the player is in the hit reaction of a bite: none, `w`, `shift`+`w`, `s`, `space` (shove, every second), click (every second), `ctrl`+click, 6 s; 3 repeats | the player's displacement, its states and animation states, the zombies' attacks |
| `trip` | 8 batches of 40 sprinters 8 to 12 tiles out, 7 s each, then two controls (five zombies made to trip with `setTripping`; the player sprinting into a standing zombie) | zombie-updates, walking updates, and every zombie that is tripping, bumped, falling, on the floor, in a state or animation state outside the known list, or with one of nine animation variables on (the first four sessions read the state and the flags only) |
| `hurt` | the player NOT in god mode; k = 1 and 2 shamblers at 2.5 tiles; 15 s or 3 wound changes; 6 repeats | every wound change of a body part (kind, bleeding time) with the attackers at that moment |
| `dd` (`crowd_dd.lua`) | the player not in god mode; ZombieLore.Strength 1, 2, 3 (drag-down at 2, 3, 6 attackers), k zombies evenly at 2.5 tiles (or one or more late, `radii`), speed option, keys from the first attack: none, `w`, `shift`+`w`, `space`, click; one cell per session, ends 300 updates after the death or at 3600 updates | first attack, first hit reaction, the update `isDeathDragDown` turns true with the attackers and distances, the update the player is on the ground, the update it is dead |

## Method rules learned (each cost a run)

- **The client's Lua is Lua 5.1** (Kahlua): `//`, `goto`, integer division, bit operators are syntax errors, and `Pz.dofile` then returns without a word (the run ended after one update). Check every file with `luac5.1 -p` (not `luac`, which is 5.4 here).
- **God mode only works in a client started with `-debug`** (`client_motion.py --debug`); without it `setGodMod(true)` is ignored (`isGodMod()` reads false) and the "invulnerable" player of earlier runs was a vulnerable one. `crowd_run.py` starts every session with `-debug`.
- **A Lua error in a `-debug` client freezes the world** (the REPL and the script stop answering): every call goes through `Pz.call` or a pcall; no method is called that may be missing (`sq:Is(IsoFlagType.solid)` threw).
- **A drag-down kills the player and nothing brings it back.** After `isDeathDragDown` turns true the hit reaction runs into a death even with the flag cleared, the zombies removed and the health restored; the animation stays in its death clip (`hitreaction-endDeath`) and the keys do nothing. Tried: restore health, `setDeathDragDown(false)`, `setHitReaction("")`, `changeState` to idle and to get-up, teleport, `setOnFloor`. So a drag-down cell is one per session, and a cell with a vulnerable player stops before the third wound (one shambler killed a naked player by a neck bite after 22 s).
- **God mode does not stop a drag-down death in the stock:** with the player's god mode off 3 shamblers (Strength Normal) pulled it down at 1.3 s; with god mode on (debug) no drag-down came with 3 or 8 zombies and the player lived 37 s in the bite reaction (the catalogue's rule ZC9, "not in god mode", holds).
- A `Pz.log` field named `kind` replaces the row's kind: the trial rows use `cell`.
- `setTripping(true)` on a zombie shows nothing in `isTripping` afterwards, so a trip detector has no positive control here (spec CR9).
- The player in god mode recovers from the bite reaction about a second after the zombies are removed; `L.recover` waits for it.
- Rows of the script are emitted at the update they are made (`n`), the first sample of a cell is its start (`t` = 0 is the update after the zombies were made aware).
