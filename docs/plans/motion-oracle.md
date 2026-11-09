# The motion oracle: stock against ours, per update, without recordings (owner request, 2026-11-08)

Goal: check what an actor does in the real game against what it does in our client, from a script, with no screen recording. The owner kept recording both and comparing by eye; this replaces that. First case: the player's movement animations (the A and D reversal, starts, turns, stops). Later cases: zombies, animals, vehicles, and using things.

Owner decisions that shape it:

- **Lua first, Java only for gaps.** The stock side is a client mod using the Lua-visible API (`tools/oracle_mod/client_mods/`, the way `PzrMotion.lua` and `client_motion.py` work today). A Java agent loaded at launch (never modifying the install on disk) is added only for what Lua cannot do, as a thin layer, and each gap is listed with its evidence.
- **Isolate every update.** Both sides can pause at update N of a script and capture that frame at the same zoom and window size, with the actor at the same screen position (both cameras follow it).
- **No background.** Captures on a flat white, black or grey field, so the diff is about the actor only. The fallback that works on any scenery: capture the same update with and without the actor (hidden through the API, world paused) and take the difference as an exact mask.
- **Later kinds are additions, not rewrites.**

Clean-room: the agent may read the decompiled game for hook points (class E reads), but no class, method or field names from it appear in committed files; a Java part keeps its hook table in `.local/oracle-hooks/`. Nothing from the game is committed (goldens go to `.local/golden/player_motion/`). Audio is silenced, runs use scratch directories and the client lock.

## Phase 1: the player's movement (first delivery, in progress)

1. A survey of the existing Lua tooling and the stock's own run-to-run noise (two identical runs); the noise sets every tolerance.
2. The stock mod: a key script (JSONL, held keys per update) applied at update granularity, and a per-update state log in the family of our `--position-log` (`pzr-position-log/1`): position, body angle, facing, speed, gait, animation state, layer nodes, tracks with clip, weight, speed and time, root motion, animation variables. What Lua cannot give is listed as the gap list.
3. Our side: `pz-client --single-player --input-script FILE --position-log OUT --exit-after-script`, headless, writing the same lines.
4. The harness `tools/parity/player_motion/` (`python3 tools/parity.py run player_motion`, `--fresh` to re-capture the stock): scenarios and metrics per update: position error, speed profile (reversal time from +90 percent to -90 percent of run speed, minimum speed, overshoot), body angle over time, node sequence and weights, root motion, distance after a stop, the first 20 updates after a start or a turn. Scenarios: D then A at run with a 70-update period (walk and sprint too), A or D from rest, W and S likewise, diagonal pairs, starts in 8 directions, stops from each gait, the 8 by 8 turn pairs, a wall stop, sneak.
5. Frame isolation: `tools/parity/player_motion/frames.py SCRIPT --range a:b:step` writes a contact sheet per update (stock, ours, difference), the numbers of both sides under each pair, and a movie of a range; a pose-only mode (silhouette overlap per update) because the stock character is clothed and ours is not; a per-bone angle table per update if the hooks allow.
6. The plain-background capture (white, black or grey) on both sides: `--background` for the client (harness only), lighting off on the stock side.

Done when: the D and A reversal scenario runs on both sides from one command and prints the table, and `frames.py` produces the sheets.

## Phase 2: the generic actor and event layer (design now, fill in as cases arrive)

- A script step and a log line address an actor by kind and id (`player`, `zombie:<spawn index>`, `animal:<type>`, `vehicle:<type>`); the log schema is shared with kind-specific extras (vehicle: speed, steering, wheels, engine and gear; animal: type and state; zombie: walk type, target, state).
- Script events beyond keys: spawn an actor at a place with attributes, equip or use an item, a timed action, an attack, open or close a door, enter or exit a vehicle, weather and time of day, set a variable. Unsupported events fail clearly with the capability list printed.
- A registry of metric modules per kind (`metrics/player_move.py`, later `zombie_walk.py`, `vehicle_drive.py`, `animal_move.py`, `use_item.py`), each declaring the log fields it needs and the source of its tolerance.
- Frame isolation and the plain background for any actor.
- The README says how to add a kind: four touch points (the script event, the stock Lua handler, our handler, the metric module). Stubs list the Lua API names each future case needs.

Phase 1 must not wait for phase 2. Phase 2 starts as the registry and the stubs only.

## Phase 3: the later cases (each when the feature exists on our side)

- Zombies: walk types, the lunge and the fight (phase 4e of `docs/plans/to-playable.md` for drawing; the simulation exists).
- Animals: after the animal plugin (M10).
- Vehicles: after the vehicle plugin (M11): drive input, steering, wheel rotation, doors.
- Using things: eating, equipping, attacking, doors and containers, climbing, crafting: after the player's timed actions and the Lua client role.
- The camera and the cutout rules can use the same frame isolation for their own checks.

## Status

Phase 1 (harness author, 2026-11-08; details in `tools/parity/player_motion/README.md` and `docs/parity/oracle.md`, "Player motion"):

- **Done.** The stock replay mod (`tests/oracle/player_motion/replay.lua`, Lua only) with update-exact input and the per-update log; the stock driver
  `tools/oracle/player_motion_stock.py`; our `--input-script` replay (no window) and the same script in the window with `--step-to` and `--capture`
  (`crates/apps/client`); `tools/parity/player_motion/` (catalog of 400+ scenarios, `compare.py`, metric registry, `frames.py`, `aim_table.py`,
  `keys_latency.py`); tests (`cargo test -p pz-client --test input_script`, `python3 -m unittest tests/test_player_motion.py`).
- **Lua gap list** (evidence in oracle.md): real key events are not update-exact (hence auto-walk input), the key path itself is not exercised
  (`pressedMovement` stays false), no turbo, no bone transforms (the animation player is not Lua-visible), no aim input without a real pointer.
  The stock's time step follows the real frame time, so a stock run with a slow frame is not clean: the replay checks every step and repeats a
  run until it is clean, the compare drops unclean runs.
- **Java was not needed** for the movement case. The one Java piece that would pay is a hook that dumps the bone transforms after each update (per-bone
  angle table); not built (a thin java agent reading `.local/oracle-hooks/` would do it; about a day with the debugging).
- **Not done.** Per-bone angle error; aim, strafe and sneak-aim in our player (the aim agent); wall stop scenario; the zombie, vehicle, animal and
  item-use kinds (events refused with a capability table, stubs listed in oracle.md).
