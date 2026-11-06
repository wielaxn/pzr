# Navigation research: working notes

**FINAL STATE (2026-11-06): the owner ended the navigation research; the spec is final for this build and its "Known gaps and parity bars" section lists what was left and what it would take. Nothing needs to run. The rule the follower must use is N35 (check about every 10.5 s), which supersedes the corner renewal of N22.** Written 2026-11-05 and refreshed 2026-11-06 by the spec writer / harness author doing the path-finding pass (Track C, oracle only: the decompiled source, `../pzr-reference` and the
shipped Lua's behaviour were not read). Refresh this file after each round. It is plain notes for a fresh agent; the spec is `spec/sim/navigation.md` (rules N1 to N35 and "Known gaps and parity bars" at its end), the questions are the `sim.nav.*` entries of `spec/QUESTIONS.md`. Nothing here is committed. Local data lives under `.local/`.

## What exists

| File | What |
|---|---|
| `spec/sim/navigation.md` | The spec. N1 to N6 first pass; N7 to N15 second pass (corner points, clearance, diagonals, zombie route, player route, crossing table, levels, characters, limits); N16 to N22 the client part; **N23 to N27 third pass (2026-11-06)**: ties, the thumpable corner, the search window, animals and costs, vehicles. |
| `tests/sim/gen_navigation.py`, `tests/sim/gen_spiral.py` | Generators of the case files in `tests/sim/cases/navigation/` (generated, ignored by git; `python3 tools/regen_tables.py` makes them; `--check` must say ok). New groups of the third pass: `arena_ties`, `arena_diag_pieces`, `arena_vehicle_hulls`, `arena_cost_series`, `arena_animals`, `arena_window_hook`, `arena_window_pocket`. A scenario line may carry `setup.arena.origin` [x, y] (and `height`) to name absolute squares (the window files do); `navq.py` then runs the cases in groups with `Nav.runMany`. |
| `tests/oracle/zombies/navlib.lua` | The one builder shared by the server probes and the client trials (canonical copy; the client gets it with `client_motion.py --extra-lua`). Pieces: `Nav.KINDS`, `Nav.COMPOSITE`. New in the third pass: `Nav.quiet` (default true: the walker is made `useless` so it does not route to a player it sees: see the trap below), animals through the game's animal definition (kind `cow`, `hen`, ... or `type:breedIndex`), vehicle pose lines (kind `vehicle`: position, yaw, forward vector, extents, centre-of-mass offset), thumpable flags (`thumpable`, `health`, `north`, `corner`, `blockall` on kinds `wall` and `block`), `Nav.runMany`, dropped items ignored as ground cover. |
| `tests/oracle/zombies/navrun.py`, `navq.py`, `navgolden.py`, `navmin.py`, `navmin2.py` | The persistent debug-mode scratch server, the job submitter, the golden recorder, and two arena shrinkers (`navmin2.py` shrinks a case whose corner list differs from the model: unfinished, the queue waits made it time out). `navgolden.py` has `--attach` and a bot place per case file (`BOT_AT`); the window files need the bot near their block. |
| `tests/oracle/sim/model_paths.py` | Models: `run_is_clear`, `octile_steps`, `zombie_length`, `grid_route` (A*, single-precision key, row order: N23), `smooth_once`, `player_route_length`, arenas of (width, height), **`thump_block_allows_diagonal` (N24)**, **`vehicle_hull`, `vehicle_run_is_clear`, `vehicle_route_length` (N27, exact on 616 of 616)**. |
| `tests/oracle/sim/check_paths.py`, `path_expectations.py` | The checker: sections N1-N3, N8 to N15, **N23 (ties, at least 92 percent of corner lists), N24, N27**. Goldens `NAV2_<stem>-<run>`. |
| `tests/oracle/motion/zfollow*.lua` | Client trials; `zfollow3.lua` is the third round (below); `zfollow_lib.lua` now takes `extra = {{x, y}, ...}` zombies in a trial. |

Research scripts of this round are in the session scratch only (the fitting harnesses for ties and windows, `.local/nav/r2/*.py`, `.local/nav/r2/*.lua`; ignored by git): the fit
of the tie order (`jfit*.py`: heap and arithmetic variants over 1,817 routes), `wfit.py`/`f2fit.py`/`hxfit.py` (chunk-window hypotheses), `vfit.py`, `vmodel.py` (the vehicle fit).

## Fourth pass (2026-11-06, later): what was added

- `arena_tie_hook` (400 requests, designed ties; model 360), `arena_chunk_scan` (2,232 requests, 0 deviations), `arena_stairs_flights` (21), `hook_shift` (research), `tie_places` (research: the same shapes at six places of block A and six of block B), client runs I and J (renewal check about every 10.5 s, N35). Case files are in the generator; the research runs are in `.local/nav/results` and the queue `.local/nav/queue/*.out`.
- The server of this pass was started with `resource_guard.py run --role nav --label navserve2 -- python3 tests/oracle/zombies/navrun.py serve --debug`; the bot at the spawn works for block A (19 by 24 at 10619, 9404); the tall block B needs it within about 60 squares.
- Ideas not run: a set of long routes in the tall block with the turn at every chunk phase (about 3,000 requests) for the window shape rule (N25); the client's detour length (a 28-square route in a one-ended wall never started).

## Answers of the third round (2026-11-06), with where the evidence is

- **Ties (N23):** 92.7 percent of 1,817 corner lists; nothing tried does better than 0.3 percent more. See the spec for the variants; the fit data are `.local/nav/results/ties2.jsonl` (research; the golden is `NAV2_arena_ties`).
- **Thumpable corner (N24):** rule found, 704 of 704 (`NAV2_arena_diag_pieces`).
- **Vehicles (N27):** hull = script extents x 1.82 (model scale of all 11 scripts), centred at the vehicle position plus the centre-of-mass offset along the forward vector, rotated by the vehicle's actual yaw (the debug spawn adds a random yaw of up to about 12 degrees, so read the pose: kind `vehicle` lines), outline grown by 0.15, squares overlapping the outline's bounding box are blocked, straight run clear when the 0.3 box misses the hull, else shortest route through free boundary squares and the four outline corners: 616 of 616 (`NAV2_arena_vehicle_hulls`). The corner points of such a route are re-cut every 0.3 along the outline; only the length is modelled.
- **Position-dependent routes (N25):** two different things. (1) A zombie that sees the bot routes to it by itself (artifact; `Nav.quiet` fixes it). (2) A real window effect, not explained: 60 of 3,031 requests, all with start and goal chunks different in both axes. Fit attempts are in the spec. The designed scan that would settle it is described there.
- **Costs above 40 (N28), animals (N26), stairs (N29):** goldens `NAV2_arena_cost_series` (444 of the 506 cases of the file; the extra cases were run as research: `series_extra*`, `series_refine`), `NAV2_arena_animals`, `NAV2_arena_stairs`; checker sections N26, N28, N29. Stairs are built from the tiles 64 to 66 (west) and 72 to 74 (north) of the stairs tile set plus upper-floor squares made by the probe (`upperfloor` kind); new stairs are seen late (ask 80 updates later). The zombie pays about 40 per stairs, the player and animals a few.
- **Client (N30 to N35):** runs E `zfollow3-20261106T031928Z-910877` (rings, doors, lanes; the player died in the lane trial, only the trials before it are valid), F `zfollow3b-20261106T061005Z-cace0c` (valid: corner speeds, unlocked doors; its l1 trials never started), G `zfollow3c` and H `zfollow3d` (design faults: both ends of the wall open, the zombie took the short way; kept as examples of what not to build), I `zfollow3e-20261106T063226Z-12289d` (valid: the box, no jump and jumps at 5 to 7.7 s) and J `zfollow3f-20261106T063723Z-52775c` (valid: jumps at 10 to 24 s). Reports: `zfollow3_report.py`, `zfollow3b_report.py`; the renewal analysis of I and J (path object changes and the turn after a jump) was done with inline scripts: the path object is the `pid` of the watch events, a new route shows as a new `pid`, the turn is the first velocity reversal after the jump event.
- Not reached in this round (or left open on purpose): see the open list at the end of the spec.

## How to run

- Server round: `python3 tests/oracle/zombies/navgolden.py [--attach] [stem ...]` (waits for 8 GB free memory and a slot; one navgolden at a time, it uses port 27720). For interactive work start the server once: `python3 tools/oracle/resource_guard.py run --role nav --label navserve -- python3 tests/oracle/zombies/navrun.py serve --debug` in the background (it waited about 30 s for a slot on 2026-11-05; with the other agents busy a slot can take an hour), wait for `serving` in its log, then `python3 tests/oracle/zombies/navq.py cases NAME FILE` or `navq.py lua NAME FILE.lua`. Jobs run **in the order of their names** and only one at a time: a long job blocks the rest. Stop the server with `touch .local/nav/queue/STOP`. Move the bot: write `x y` into `.local/nav/queue/NAME.move`.
- Check: `python3 tests/oracle/sim/check_paths.py` (0 differ expected); tables: `python3 tests/oracle/sim/path_expectations.py learn`.
- Case files: `python3 tools/regen_tables.py` (or `python3 tests/sim/gen_navigation.py`); `python3 tools/regen_tables.py --check`.
- Client: `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zfollow3 --script tests/oracle/motion/zfollow3.lua --extra-lua tests/oracle/zombies/navlib.lua --seconds 2700 --lock-wait 3600` in the background; log `.local/nav/client*.log`; the client counts as a server for the guard (3 at a time machine-wide): it can wait an hour. Report: `python3 tests/oracle/motion/zfollow_report.py .local/motion/<run>/mod_output.jsonl [tag-prefix]`.
- Before reporting: `cargo xtask check-tree`, `cargo xtask check-silence`, `python3 tests/oracle/sim/check_paths.py`, `python3 tools/regen_tables.py --check`, `python3 tools/spec_names.py --check`, and `grep -nE "[A-Za-z_]+\.[a-zA-Z_]+\(|\bIso[A-Z]" spec/sim/navigation.md` (nothing but the word reflection).

## Traps hit

- **A zombie that can see a player routes to it by itself** (zombie AI inside the same update) and overwrites a probe's `pathToLocation`: the answer is a straight run to the player's square. Seen as "anomalies" near the bot in the first pass. `Nav.quiet` (default) switches the walker's mind off.
- **Dropped items** left by removed zombies (`IsoWorldInventoryObject`) made the block finder reject clear blocks and made the later jobs answer `noarena`. They are ground cover now. If a job answers `noarena`, dump the loaded area (`grid.lua`-style clear map) before suspecting anything else.
- **Python 3.14 `multiprocessing` starts workers with `forkserver`**: data set in `__main__` is not inherited. Use `multiprocessing.get_context("fork")` for the fit scripts.
- **A stale path finder** (objects removed without telling the square): `Nav.refresh`; unchanged from the first pass.
- **Cleaning real map squares**, **failed answers carry the previous request's data**, **pieces seen late** (lit campfire), **animal with no definition** (now built through the definition, works), **overriding a global engine function in the client**, **god mode and the client player**: unchanged, see the spec's Harness section and the first-pass notes in git history of this file.
- **Thumpable walls as pocket walls cross at cost 20**: a pocket of `wall` pieces is not sealed for a zombie once the detour exceeds 20; use `mapwall` for sealed shapes.
- **The window effect needs fixed squares**: the arena finder takes whatever clear block is nearest the bot, so a result is only comparable with another at the same place; the window files name their squares (`origin`).
- **The protocol bot can die** (it did, during the window and vehicle runs): then it stops moving (the move script still prints success), chunks stop loading around it and later jobs answer `noarena` or `no square for sprite`. Check with a probe that reads `isDead` and the real position; revive with `getBodyDamage():RestoreToFullHealth()` and `setHealth(1.0)` from a Lua job, then move it in hops of at most 60 squares (a long single walk fails against buildings).
- **zsh does not split unquoted variables** (`set -- $p` gives one argument) and `pkill -f 'movebot.sh'` kills the shell whose own command line holds the pattern: use arrays and `[m]ovebot`-style patterns.
- **Slots**: other agents keep two of the three server slots busy; a client waits behind them. Do not run `sleep` over 60 s; poll with `timeout N bash -c 'until ...'`.

## Decisions and why

- Goldens recorded by one `navgolden.py` run per case file; tables in `path_tables.json`; the checker is a regression lock plus real predictions (N8 to N11, N23 to N27).
- Zombie route length is exact; the player route length is exact for 98.6 percent of random routes.
- The window effect is documented as a measured deviation (98.0 percent of lengths unaffected) and the engine is told to ignore it: the alternative (a guessed window) would be worse than none.
- The tie model is the best A* found (92.7 percent) and says so; the checker holds 92 percent.

## Checker coverage

Covers N1-N3, N8 (3,094 routes), N9 (536), N10 (360), N11 (360), N12 tables, N13-N15, N23 (1,500 routes), N24 (704), N27 (616). Does not cover: corner points other than the corner lists of N23, the window files (the golden is read by research scripts only), the client rules, the exploration-only facts.

## Final checklist (2026-11-06)

- Server and client jobs: none left running. Goldens: `.local/golden/zombies/NAV2_*` (arena_ties, arena_tie_hook, arena_diag_pieces, arena_vehicle_hulls, arena_cost_series, arena_animals, arena_stairs, arena_stairs_flights, arena_window_hook, arena_window_pocket, arena_chunk_scan and the second-pass files); `check_paths.py` sections N1 to N29 all 0 differ.
- If a future pass restarts: the two experiments named in the spec's gaps 2 and 5 are the only ones with a stated plan; everything else needs the closed library.
