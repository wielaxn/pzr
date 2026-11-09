# player_motion harness

The player's movement and animation, update by update, ours against the stock, from a key script, with no recording. Started 2026-11-08
(owner request; plan `docs/plans/motion-oracle.md`). It closes no ledger row by itself: it is the measuring tool the locomotion and animation
work uses (A and D reversals, starts, stops, turns). Python 3.11+, numpy and Pillow for `frames.py`.

## One command each

```
# 1. the stock capture (needs the client lock, a hidden display, about 4 GB; ~3 minutes for a session of a dozen scenarios)
python3 tools/oracle/player_motion_stock.py --scenarios core --repeat 2 --out .local/golden/player_motion/<set>
ln -sfn <set> .local/golden/player_motion/current        # what the runner compares against

# 2. ours + compare (no window, a second or two per scenario)
python3 tools/parity.py run player_motion                # probe (ours), then compare against .local/golden/player_motion/current
python3 tools/parity/player_motion/compare.py --golden .local/golden/player_motion/<set> --ours .local/engine/new/player_motion --scenarios reversal_run_da

# 3. the pictures of chosen updates, stock beside ours on a flat background, with the numbers
python3 tools/parity/player_motion/frames.py reversal_run_da --range 60:100:2 --gif
```

`parity.py run player_motion` never starts the stock; without a golden it is BLOCKED (exit 3). `--fresh` reruns ours and the compare.

## The script

JSON lines (`scripts.py` holds the catalog and the format; `crates/apps/client/src/logic/input_script.rs` reads the same file):

```
{"kind":"scenario","name":"reversal_run_da","actor":"player","start":[10690.5,9377.5,0],"facing":[0.7071,0.7071],"settle":120,"updates":340}
{"u":0,"keys":"RD"}        {"u":70,"keys":"RA"}        {"u":140,"keys":"RD"}        {"u":280,"keys":""}
```

Keys: `W A S D` forward left backward right, `R` run, `P` sprint, `C` sneak (held while present). A line replaces the set from update `u` on.
Update 0 is the first update after the settle (120 updates of standing still after the placement, both sides); the line of update `u` is the
state after that update ran. Both sides place the player at `start` facing south-east, stand `settle` updates, then play the script.
Our side: `pz-client --single-player --input-script FILE --position-log OUT --exit-after-script` (no window; `docs/dev/running-the-client.md`).
The stock side: `tests/oracle/player_motion/replay.lua`, a script of the client mod `pzr_motion`, run by `tools/oracle/client_motion.py`.

## Logs

One file per scenario run, the family of `--position-log` (`pzr-position-log/1`; `tools/position_log_summary.py`): a header, one `update` line
per update, an `end` line. Shared fields: `n`, `su` (stock only: ours is `n - 1 - settle`), `keys`, `gait`, `sneak`, `pos`, `facing`, `body`
(radians, east 0, south a quarter turn), `speed`, `anim`. `anim` holds what each side can say: the action `state`, the base node, `layers`
(nodes with weights and tracks with clip, time, weight or share), `root_motion`, `vars`; the stock adds the animator's own text parsed into
`layers`, `tracks` (layer, index, clip, time, weight), `debug_vars` and `flags`. `logs.py` turns both into one record per update.

## Metrics and tolerance

`metrics/player_move.py`: per-update position, speed, body angle and track-weight errors against the stock's mean run; the node sequence and
the update of each node switch; and per run: reversal time (+90 percent to -90 percent of the steady speed along the axis), lowest speed in the
reversal, overshoot, steady speed, stop distance and updates, displacement in the 20 updates after a start, updates spent in turn nodes.
`compare.py` takes the stock's repeated runs of a scenario (several in one session, and sessions given with `--noise-from`) as the noise
of each metric and passes ours when it is within `max(floor, 2 x noise)` of the stock mean. Floors are the metric's resolution
(`FLOORS`), fixed in code; they are never raised to make a run pass. Measured noise of the stock: see `docs/parity/oracle.md`, "Player motion". The stock's time step follows the real frame time, so a stock
run is **clean** only when every update had the 60-a-second step: the replay repeats an unclean scenario (up to four times), the log's end line
says `hitches`, and `compare.py` uses clean runs only (a scenario with none is listed as skipped). Run the stock capture when the machine is quiet.

## Frames

`frames.py` pauses the stock after update N (game speed 0), takes the screenshot, hides the player through the API and takes it again;
our window client plays the script one update a frame, holds after update N (`--step-to N --capture`) and writes its picture with and without
the character. The pair gives an exact mask of the character on any scenery, so both sides are cut out and laid on one flat colour
(`--background grey|white|black`) at the same zoom (1.0) and window (1280 by 720, the camera follows the player on both). A sheet per update:
stock | ours | difference heat-map, the numbers of both logs, the overlap of the two silhouettes as drawn and with the centroids matched.
The stock runs with `-debug` for these (the lighting-off debug option: the clothes colour is not modulated by the light). Per-bone angles are
not available (see the gap list in `docs/parity/oracle.md`).

## How to add a kind of actor or event

1. Script: a line `{"u":40,"event":"spawn","kind":"zombie",...}`; `scripts.py` `EVENTS` lists every event, who can run it and what is missing.
   A script with an event neither side can run fails, naming it (stock: `lua_table`; ours: `InputScript::parse`).
2. Stock handler: a case in `tests/oracle/player_motion/replay.lua` (its `snapshot` and the event step), using the Lua API the entry in `EVENTS` names.
3. Our handler: the event in `crates/apps/client/src/play/script_run.rs` (and `script_window.rs`) calling the simulation.
4. Metrics: a module in `metrics/` (`zombie_walk.py`, `vehicle_drive.py`, `animal_move.py`, `use_item.py`) with `KIND`, `NEEDS`, `FLOORS`,
   `measure`, listed in `metrics/__init__.py`; the log lines of the actor carry `"actor":"<kind>:<id>"`.
Frame isolation works for any actor the camera follows (`frames.py` hides the actor through the API for the mask).
Stubs, each with the Lua API names it would need: `docs/parity/oracle.md`, "Player motion", the table of events.

## The aim grid

`aim_*`, `noaim_*`, `pan_*`, `armed*_*`, `aimui_*` scenarios (the pointer, the right button or the pan key, a weapon, the HUD):
`python3 tools/oracle/player_motion_stock.py --scenarios aim_core,aim_more,aim_e --size 1920x1080 --out .local/golden/player_motion/<set>`, then
`python3 tools/parity/player_motion/aim_table.py .local/golden/player_motion/<set>` prints the steady speed by the angle between the move
direction and the facing. Script lines `{"u":-50,"mouse":[0,-400],"button":"right"}` (`"pan"`, `"none"`; `"screen":[x,y]` for an absolute pixel).
The stock moves a real pointer (steady states only); the aim is measured from a point 93 pixels above the feet. Our player has no aim input
yet: the script side is ready (`ScriptKeys.aim`, `.pan`, `.pointer`, `.screen`), the plugin side is the aim work.

## Bone dumps and the pose grid (2026-11-09)

`pose_*` scenarios (`scripts.py`: `pose_aim_<pointer>_<keys>`, `pose_aimnt_...` with the stock's spine twist switched off, `pose_walk_...` without the aim, `pose_armed<weapon>_...`, `pose_turn_...` and `pose_turnnt_...`;
groups `pose`, `pose_grid`, `pose_turn`, `pose_armed`) carry their shot updates in their first line (`shots`) and, for `nt`, `"notwist":true`. With the java agent of `.local/oracle-hooks/` every shot also writes the player's bones:

```
JAVA_TOOL_OPTIONS="-javaagent:$PWD/.local/oracle-hooks/bonedump2.jar=$PWD/.local/oracle-hooks/out/pose-a" \
  python3 tools/oracle/player_motion_stock.py --scenarios pose_turn,pose_grid --size 1920x1080 --debug --label pmpose --seconds 5400 --out .local/golden/player_motion/pose-a
python3 tools/parity/player_motion/twist_check.py .local/oracle-hooks/out/pose-a            # rebuild every dump from its tracks and compare (animation-clips AC19b, AC20b)
```

About 20 seconds a scenario (118 scenarios: about 40 minutes behind the client lock; the dumps of a finished run are copied to `.local/golden/player_motion/pose-a/bones/`). `--size 1920x1080` because the pointer is 400
pixels from the player. The picture pair of a shot (`_bg` hides the player) and `frames.py` give the silhouette comparison with ours once our player has the twist: `frames.py pose_aim_s_w --updates 90` is the case of the first report.
The hook table and how to build the agent: `.local/oracle-hooks/hooks.md`; the findings: `docs/parity/oracle.md`, "Bone dumps".
