# Navigation research: working notes

Written 2026-11-05 by the spec writer / harness author doing the path-finding pass (Track C, oracle only: the decompiled source, `../pzr-reference` and the
shipped Lua's behaviour were not read). Refresh this file after each round. It is plain notes for a fresh agent; the spec is `spec/sim/navigation.md`
(draft, rules N1 to N22), the open questions are the `sim.nav.*` entries of `spec/QUESTIONS.md`. Nothing here is committed. Local data lives under `.local/`.

## What exists

| File | What |
|---|---|
| `spec/sim/navigation.md` | The spec. N1 to N6 are the first pass (open ground, edge walls, thumpable pieces, sealed rooms). N7 to N15 are the second pass (corner points, clearance, diagonals, zombie route, player route, crossing table, levels, characters, limits). N16 to N22 are the client part (how a zombie follows a route). |
| `tests/sim/gen_navigation.py`, `tests/sim/gen_spiral.py` | Generators of the 21 case files in `tests/sim/cases/navigation/` (generated, ignored by git; `python3 tools/regen_tables.py` makes them). |
| `tests/oracle/zombies/navlib.lua` | The one builder shared by the server probes and the client trials. Canonical copy; the client gets it with `client_motion.py --extra-lua tests/oracle/zombies/navlib.lua`. Builds pieces (see `Nav.KINDS` and `Nav.COMPOSITE`), asks routes, reads corner points by reflection (server in debug mode only), removes pieces and tells the path finder the squares changed (`Nav.refresh`). |
| `tests/oracle/zombies/navrun.py` | Persistent scratch stock server (debug mode) with the zombie probe mod and one protocol bot; runs Lua blocks from a queue folder (`.local/nav/queue`). Modes: `serve`. A `NAME.move` file with `x y` moves the bot. |
| `tests/oracle/zombies/navq.py` | Submits a job to that server: `navq.py cases NAME FILE.jsonl|FILE.json` (arena or map cases) or `navq.py lua NAME FILE.lua` (a probe script after the library). Writes `.local/nav/results/NAME.jsonl`. |
| `tests/oracle/zombies/navgolden.py` | Starts the server behind the resource guard, runs every case file (moves the bot to the right place for the `map_*` files), writes the goldens `.local/golden/zombies/NAV2_<file>-<run>/lines.jsonl`. Calls `regen_tables.ensure_present` first. |
| `tests/oracle/zombies/navmin.py` | Shrinks an arena where the model is wrong to a few obstacles (asks the oracle). |
| `tests/oracle/zombies/arena.lua`, `zrun.py arena` | The first-pass probe (no corner points); goldens `NAV_*`. Kept for rules N1 to N6. |
| `tests/oracle/sim/model_paths.py` | Models: `run_is_clear` (swept box 0.3), `octile_steps`, `zombie_length`, `grid_route` (A* guided by straight distance, FIFO ties, rows order), `smooth_once`, `player_route_length`, `player_length` (visibility bound), `octile` (first pass). |
| `tests/oracle/sim/check_paths.py` | The checker. Sections N1-N3, N8, N9, N10, N11, N12, N13-N15. Reads `path_tables.json` (measured tables) through `path_expectations.py`. |
| `tests/oracle/sim/path_expectations.py` | `learn` rewrites `path_tables.json` from the newest goldens (review the diff against the spec before trusting it). |
| `tests/oracle/sim/fit_random.py`, `astar_fit.py`, `nav_results.py`, `nav_table.py` | Research helpers on exploration results in `.local/nav/results/` (not goldens). |
| `tests/oracle/motion/zfollow.lua`, `zfollow_repath.lua`, `zfollow_lib.lua`, `zfollow_report.py` | Client trials and their report. |
| `tools/oracle/client_motion.py` | Gained `--extra-lua FILE` (repeatable). |

## Answers, with the evidence behind them

Goldens: `.local/golden/zombies/NAV2_<file>-<run>` (22 files: 21 from the run of 2026-11-05 19:35 with 5,477 route requests, plus `arena_vehicles` from `navgolden.py --attach` at 23:18; the file stem is the case file). Exploration runs of the
same builder are in `.local/nav/results/*.jsonl` (not goldens; the names are in the spec only where used).

- Corner points readable (debug server, reflection on the private route list): N7. Flags seen 0, 65536, 8.
- Straight run needs 0.3 clearance, box not disc, same for both kinds (N8): files `arena_los_square`, `arena_los_wall`, `arena_los_tight`; 3,094 of 3,094; half width in (0.290, 0.300].
- Diagonal step rule (N9): `arena_corner` (walls on the four corner arms, and full-square thumpables), `arena_corner_solid`. Thumpable-block quirk table in `path_tables.json`.
- Zombie route = straight if clear else shortest 8-neighbour steps (N10): `arena_random` 360 of 360 (field arena).
- Player route = zombie grid route smoothed once (N11): `arena_random`, 355 of 360.
- Crossing table (N12): `arena_lines` (lines of one piece), `arena_openings` (sealed room, one opening), `arena_loops`, `arena_hairpin`, `arena_farroom`, `arena_spiral` (costs by flip point), `map_openings` (22 real openings, 3 states each). Costs: zombie thump wall 20; player open window 20; player bush 5; closed window for player > 40 (last resort); tall fence, map wall, solids blocked.
- Vehicles (N12 note): `arena_vehicles` (4 kinds x 2 facings, 112 routes). Corner points sit about 0.3 off the hull; the debug spawn leaves the vehicle a few degrees off axis.
- Levels and stairs (N13): `map_levels` (two stairs near 10835,9799 and 10910,9750).
- Characters and fire ignored (N14): `arena_characters`. Limits and failures (N15): `map_distance`, `arena_failures`; the concurrency numbers (8 then 4 per update) are an exploration run (script in the spec text, not a case file).
- Client (stock option 3 unless said): runs `.local/motion/zfollow-20261105T202550Z-e04fa7` (A, valid), `zfollow-20261105T211907Z-326c6c` (B, flagged invalid because the player died in the last trial, t13; trials t01 to t12 were all finished before), `zrepath-20261105T214551Z-071f1f` (C, valid, t13 and t11b), `zrepath2-20261105T235255Z-d49a7e` (D, valid, t14 jump trials; N22 final).

## Open, and the plan

1. **Re-path (N22) is DONE** (run D `zrepath2-20261105T235255Z-d49a7e`, valid: the zombie walks its route to the next corner, 8 of 8 jumps); what is left of it: a route with a long straight piece (20 squares) and a jump half-way. How run D was started (for the same family): (`python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zrepath2 --script tests/oracle/motion/zfollow_repath.lua --extra-lua tests/oracle/zombies/navlib.lua --seconds 1500 --lock-wait 3600`, log `.local/nav/client8.log`). Read the jump trials with `zfollow_report.py` and the `jump` events: the turn delay of the zombie after the player is put on the west side, for 8 phases; the largest delay bounds the period.
2. Tie order of the grid route (sim.nav.tiebreak.001): tie arenas were built (a single solid or a wall of three edges halfway, 12 start/goal pairs, both kinds: 21 of 24 match the model; the misses go round the south/east tip when the start is west/north); a local search found nothing better than 297 of 317 corner lists. Next: a direction-dependent tie rule (east-going and south-going routes take the larger-coordinate side, west-going and north-going the smaller) in `model_paths.astar`; the arenas are easy to rebuild (see the spec N10 text).
3. The position-dependent long routes (sim.nav.townblock.001 and sim.nav.spiral.001 are one phenomenon, spec Q2 and Q3): 6 of 27 small arenas of the minimal four-obstacle case (`q2small`, 10 starts) gave a longer route for some starts, at no common chunk phase; the 13 by 13 spiral crosses a thumpable wall at 15, 17 or 21 depending on the row of the arena corner (9264 to 9266: 15, 9267: 17, 9268 to 9270: 21). Plan: the same case with the objects moved by one square against the same absolute squares (does it move with the coordinates or the objects), at the edge of the loaded area, and with the number of loaded chunks changed (second bot far away). The scripts used are in the session scratch only; recreate from `Nav.findBlock(N, z, phase, height)` (the `phase` and `height` spec fields) and `q2small` (15 wide, 8 high, walls (13,4),(13,5),(13,6) W and a solid at (13,3), queries (x,2)->(13,4) for x in 0..9). The full-square thumpable (sim.nav.thumpblock.001) needs the piece with each flag varied; `navmin.py` shrinks a failing arena.
4. Vehicle hull rule (sim.nav.vehicle.001): fit the corner points of `arena_vehicles` against the extents in the vehicle scripts of the user's install (data files, class A) and add trucks and buses; the server's debug vehicle spawn function takes a script name and a facing (see the vehicle branch of `Nav.add`).
5. Animals (sim.nav.animals.001): the animal constructor given a type name and a breed name (cow and angus, chicken and leghorn) creates an animal with no definition; the server then throws an error at every update. Find the way the shipped code makes a valid one (its definition object), then run `arena_*` with the animal as the walker (`newActor` has a stub for kinds cow, chicken, sheep).
6. Stairs cost and kinds (sim.nav.levels.001); costs above 40 (spiral is the tool but it stops at 41 and shows the early thump quirk).
7. Client: the zombie not taking the thumpable-wall route, doors never opened by a lone zombie, speeds by walk type (QUESTIONS sim.nav.follow.*).

Order of the remaining rounds: 3 (with a second bot), then 4 and 5, then 6 and 7. Done since the interim draft: spirals of 7 to 13 and 12 (Q3 table), small-arena places scan (Q2), vehicles golden, the `--attach` option of `navgolden.py`.

## How to run

- Server round (about 40 minutes for everything): `python3 tests/oracle/zombies/navgolden.py [stem ...]` (waits for 8 GB free memory and a slot; one navgolden at a time, it uses port 27720 and the cache dir `.local/scratch/zed-*`).
- Interactive server: `python3 tools/oracle/resource_guard.py run --role nav --label navserve -- python3 tests/oracle/zombies/navrun.py serve --debug` in the background, wait for `serving` in its log, then `python3 tests/oracle/zombies/navq.py lua NAME file.lua` or `navq.py cases NAME file.jsonl`. Stop it with `touch .local/nav/queue/STOP`. To move the bot: write `x y` into `.local/nav/queue/NAME.move` and wait for `NAME.mout`.
- Check: `python3 tests/oracle/sim/check_paths.py` (0 differ expected); refresh the tables after a deliberate change with `python3 tests/oracle/sim/path_expectations.py learn`.
- Case files: `python3 tools/regen_tables.py` (or `python3 tests/sim/gen_navigation.py`).
- Client: the command in item 1; the report `python3 tests/oracle/motion/zfollow_report.py .local/motion/<run>/mod_output.jsonl [tag-prefix]`.
- Before reporting: `cargo xtask check-tree`, `cargo xtask check-silence`, `python3 tests/oracle/sim/check_paths.py`, `python3 tools/regen_tables.py --check`, and grep `spec/sim/navigation.md` for method-style names (`grep -nE "[A-Za-z_]+\.[a-zA-Z_]+\(|\bIso[A-Z]" spec/sim/navigation.md` must find nothing but the word reflection).

## Traps hit

- **A stale path finder.** Taking objects off a square with the object's own removal leaves the square blocked for the path finder until the square is told it changed (`Nav.refresh`: recalc plus the changed flag). Without it, whole runs gave wrong answers (goal squares that failed). The library now refreshes after every removal and sweeps the arena at the end; a stale arena shows as `Failed` on a plain open square.
- **Cleaning real map squares.** Removing "everything but the floor" from a square deletes the map's own objects (it removed a stairs once). The library records the objects a square had before building and removes only the extras.
- **Failed answers carry the previous request's length and corner points** (the readers are left over). Ignore them.
- **Pieces seen late.** A lit campfire was seen by the path finder about 5 updates after lighting; the case files set `settle`. Thumpables, doors, windows and solids were seen at once.
- **Animal with no definition** throws every update and stalls the server (restart it).
- **Arena size.** The clear block must be free, outdoors, no room, no trees; plain grass overlays are allowed (`Nav.groundCover`). In the field north of the town a block of 14 (checked 16) exists; 16 or more squares do not. The town block at 10626, 9412 differs from the field by one route (Q2), so the goldens of `arena_random` are recorded in the field (`FIELD` in `navgolden.py`).
- **Overriding a global engine function in the client breaks the game's zombies.** The first client run replaced `getOnlinePlayers` for good so the builder could find "the player"; zombies then never targeted the player. `zfollow_lib.lua` installs the stand-in only around the builder calls.
- **God mode does not always save the client player**: zombies that reach it killed it in two runs and the runner flags the run invalid (`player_dead_rows`). Trials now stop before the lunge (distance 4, or past the barrier).
- **Waits.** The resource guard waits for 8 GB free; the client lock was held by other agents for up to an hour. Run client jobs in the background and poll their log (`.local/nav/client*.log`).
- **Position-dependent results.** The same arena gives a different route length at some places (spec Q2, Q3). Always say where the arena stood (the `arena` line of a result has its corner); a golden is only comparable to a golden of the same place. `navgolden.py` records in the field arena (10584, 9264).
- **Do not `sleep` long in one command**; poll with `timeout N bash -c 'until grep ...'`.
- The cap on the objects of an arena was met only in the spiral (196 pieces): fine. The first run of the old probe lost nine cases to a full arena spot; the library removes objects after each case.

## Decisions and why

- Goldens recorded by one `navgolden.py` run per case file, tables in `path_tables.json` generated from them: the checker locks the measured tables (it is a regression lock plus the model checks N8 to N11, which are real predictions).
- Zombie route length is exact; the player route length is exact for 98.6 percent of random routes, the rest are ties of the grid route (documented, `PLAYER_RANDOM_MAX_DIFFER_SHARE` = 3 percent).
- Half width 0.3 taken as the box rule (interval (0.290, 0.300]).
- Spec contains no class or method names; the probes carry the call names.
- Run B of the client is used only for trials that finished before the player died; run C is the valid repeat for the re-path trials.

## Checker coverage

Covers: the N1-N3 first goldens, N8 (3,094 routes), N9 (536), N10 (360), N11 (360, 3 percent allowed, plus the visibility bound), N12 tables (364 rows), N13-N15 (56 rows). Does not cover: corner points (only lengths), the tie order, the client rules N16 to N22 (the report script prints them; no checker), the exploration-only facts (concurrency counts, the exact tight-clearance list beyond `arena_los_tight`, animals).
