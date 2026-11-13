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
Our side: `pz-client pzr --position-log OUT script FILE --then-exit` (no window; `docs/dev/running-the-client.md`).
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

Ours writes the same dumps: `python3 tools/parity/player_motion/bone_dump_ours.py --scenarios armleft_pose --out .local/bonelog/armleft-ours` plays the scenarios headless with `pzr script FILE --bone-dump DIR` (at the head's `shots`), `twist_check.py DIR/dumps` rebuilds them and `python3 tools/parity/player_motion/bone_compare.py DIR/dumps .local/oracle-hooks/out/armleft-a --group arms` compares them with the stock's per update (largest bone differences, clip weights, twist angles; `--svg OUT.svg --png` a stick figure of the spine and arm chains of both). A live game's bones: `pzr --bone-log DIR` (docs/dev/running-the-client.md, "The bone log"). Read the comparison with the pause in mind: the update after a stock shot is a double step, so only the first dump of a run is clean (docs/parity/oracle.md, "Our bone dumps against the stock's").

About 20 seconds a scenario (118 scenarios: about 40 minutes behind the client lock; the dumps of a finished run are copied to `.local/golden/player_motion/pose-a/bones/`). `--size 1920x1080` because the pointer is 400
pixels from the player. The picture pair of a shot (`_bg` hides the player) and `frames.py` give the silhouette comparison with ours once our player has the twist: `frames.py pose_aim_s_w --updates 90` is the case of the first report.
The hook table and how to build the agent: `.local/oracle-hooks/hooks.md`; the findings: `docs/parity/oracle.md`, "Bone dumps".

**A paused shot costs the next update double steps (found 2026-11-10).** The update after a `shot` (the world is paused, the screenshots are taken, the world
runs on) carries two animation steps: the body angle moves twice its step (2 x 2.75 degrees running, 2 x 3.44 walking), the twist and the place move twice. In the
`pose_turn_*` scenarios (shots at updates 62, 64, 66, 68, 70, 72, 75, 80) that makes every second update of the turn a double step, hence an average step of 3.6 to
4.7 degrees an update that is not the game's: **read steps and speeds from scenarios without shots** (`turn_*`, `reversal_*`, `sneak_*`), and use the pose scenarios for
the bone dumps and pictures only. Their wall time shows it too (`ms` between two updates about 900 against 16).

**Sneak and standing-aim groups (2026-11-10).** `sneak` (speeds by gait and direction, sneaking turns), `sneakpose` (the same with bone dumps: run with the java agent and `--size 1920x1080 --debug`, as in "Bone dumps"), `standaim` (a standing player, the aim input pressed at update 1, the pointer 10 to 180 degrees round: when the body turns). The other states' twist switch is read by `tests/oracle/player_motion/twist_states.lua` (a script of its own, `client_motion.py --script`, with the agent: the switch is only in the dump, the twist angles step with the switch off too).

**Fences in the core stop and turn scenarios (found 2026-11-10).** The start place has a fence and a house wall four to six tiles north and north-east (y below 9373.3). A scenario that keeps going `D`, `W` or `WD` past update 45 (run) or 70 (walk) reaches it: the stock climbs the fence (`climbfence`, `vaultOverRun`), ours is stopped by the wall. `stop_run_d`, `stop_sprint_d` and `turn_run_d_w` are such scenarios: their stop distance, stop updates, `turn_node_updates` (the stock's "22 updates of turn nodes" in `stop_sprint_d` are the turn clip of the release after the climb), position and speed rows are not locomotion differences. `compare.py` prints an `obstacle <scenario>` line for them. The scenarios to read a stop from are `stopopen_<gait>_<a|s>` (south-west and south-east, open ground) and the `start_<gait>_a` and `start_<gait>_s` stops (run: 1.74 tiles in 41 updates and 1.09 in 29; sprint: 3.44, the end of `reversal_sprint_da`).

**Release and spam groups (2026-11-10).** `release_<gait>_<keys>_<staying>_g<gap>`: two keys held (`SA`, south) for 40 updates, one let go (`A` or `S` stays) and `gap` updates later the other (gap 0: both at once), at walk, run and sprint, gaps 0 to 12. `spam_<gait>_<period>`: `A` and `D` alternating every 10, 20, 30 or 45 updates, eight times, at run and sprint. `stopopen_<gait>_a`: a stop from a steady gait over open ground (south-west). `mash_<gait>_<period>`: A for 70 updates, D for 4, then D, W and S each `period` updates (1, 3, 10) for 120 updates: does the player freeze? `rest_<gait>_<n|e|s|w>` and `reststeady_<gait>_<e|s>`: a stop along a compass direction (two keys), after 40 and after 120 updates, and `keysmode_reststeady_*_e` the same through real key events. Group `owner2` is the set of release, spam and stop scenarios (32). The stock captures of 2026-11-11 are `.local/golden/player_motion/owner2-a` (owner2), `mash-a` (mash), `rest-a` (rest), `rest-b` (reststeady), `rest-c` (key events); compare with `compare.py --golden .local/golden/player_motion/<set> --ours <dir>`. **Same-update release against a real keyboard:** the replay lets go of both keys in one update, and the stock then keeps its facing and coasts the full distance (E at run: 1.812 tiles in 90 updates, 3.532 at sprint); with real key events the two keys go up in different updates, the facing turns 45 degrees to the one that goes up last, the turn-in-place clip plays and the player stops short (run 1.135, sprint 2.462, walk 0.266). Use `release_*_g<gap>` for the second.

**Heading and standing metrics (2026-11-11).** `heading_err_rms` and `heading_err_max` (radians) are the angle between the two runs' directions of travel (from the places, per update) over the updates in which both move faster than 0.8 tiles a second: they show a path that goes along another line than the stock's where `pos_err` only shows the sum (the snap of a turn-around's path was 61 degrees at worst before, 4.5 after: `reversal_run_da`). A stop (`stop_distance`, `stop_updates`) now ends at the first update from which the player stays under 0.05 tiles a second for 6 updates running (a stop clip's pause between a turn clip and the stop travel dips under it for one update: ours "stopped" 29 updates early in `release_run_sa_a_g1` to `g6` with the same travel as the stock, 0.75 to 1.2 tiles in 140 updates). The stock's logged `root_motion` (world vector of the update's movement, not the clip's local one) is what the heading analysis of the turn-around clips read.

## Per-frame capture at a high refresh rate (2026-11-11)

`crouch_<facing>` (8 facings; stand, crouch in place, stand, crouch-walk), `zoomframes_stand`, `zoomframes_walk` (wheel steps through the pointer path, `{"u":60,"wheel":1}`) and `keysmode_framestart`, `keysmode_framecrouch` (real key events) are in group `frames`; they carry `"frames":true`, which makes the replay write a `pmf` row for every drawn frame (the frame's time, the update counter, the place, the sneak flag, the first clip tracks, the zoom, the camera offsets, the screen place of the player and of a fixed tile). Run the stock at the owner's rate with `--refresh 165 --option frameRate=165 --option vsync=true --option uncappedFPS=false` (the compositor's rate alone does not lift the stock's 60 a second cap). Ours: `tools/parity/client_window/crouch_frames.py --hz 165 --out DIR` (paced display, real keys and wheel events, `--frame-trace` and `--position-log`; existing release build only). `frames_report.py --stock .local/motion/<run> --ours DIR [--json F]` prints per phase the frame interval, the frames that repeat the previous pose, the cv of the clip time step per frame, the step of the place and of a fixed tile, the crouch transition in updates and ms, the zoom runs and the key latencies. Findings and numbers: `docs/parity/oracle.md`, "Per-frame capture". The replay does not retry a `frames` scenario for hitches (the time step is the frame time, not 0.5).

## Circle after a run (2026-11-11)

The owner's report (running, then the direction keys walked round in a circle: the player sometimes crawls) as a harness: `circle_script.py LOG.jsonl --out FILE` turns any `pzr-position-log/1` (ours or the stock's) into a key script, one key set per update, that both sides play update-exact (a recorded bug replays as it happened: ours reproduced the owner's 16 slow stretches to the update); `scripts.py` has the generator `circle_<run|sprint>_<asdw|wdsa>_<n>` and `circle4_...` (groups `circle`, `circle8`, `circle4`, `circle_core`: run one way for 120 updates, then the ring of key sets with a key change every `n` = 4, 6, 8, 10, 14, 20, 30 updates, 4 laps, both rotation directions, run or sprint); `circle_report.py --stock DIR --ours DIR` counts crawl updates and stretches, turn-around updates, turn clip and run node births and the first differing update, and prints a per-update table (`--detail NAME --range a:b`). `probe.py --script FILE` and `player_motion_stock.py --script FILE` take the owner's script. Not in group `all`. Results and the open rules: `docs/parity/oracle.md`, "Circle after a run". Scenarios whose path meets the start field's fence or trees (the stock vaults, ours is stopped: `circle4_sprint_*`, `circle_sprint_asdw_6`) are marked `obstacle` and are not a locomotion comparison.

## Spamming A and D (2026-11-11)

The owner's report that the stock player makes forward progress when A and D are alternated quickly and ours does not, as a generator and a report: `scripts.py` has `adspam_<rest|lead>_<walk|run|sprint|sneak>_<face>_p<n>[_<variant>]` (groups `adspam`, `adspam_core`, `adspam_lead`, `adspam_var`; not in `all`): the body faces `se` (the resting facing, no prep), `e s w n sw ne` (a 30 update prep walk, then 45 updates standing; `lead`: the gait key and the facing's keys held 45 updates) and A and D alternate every `n` = 2, 3, 4, 6, 8, 12 updates for 150 updates (the gait key held); variants `g1` (one update with no direction key between two presses), `o1`, `o2` (both keys down 1 or 2 updates between two presses), `own` (the rhythm of the owner's log: A, A+D for 1, D, none for 2) and `d` (D first). The place is `ADSPAM_START`, open ground south-west, north-east and on three more sides (the walls of the scene start are 3.5 and 4 tiles away). The head's `window` is the alternation. `circle_script.py` (`--first-move-n`, `--last-n`, `--open-ground`) makes the update-exact script of a recorded log (`adspam_owner`). `adspam_report.py --stock DIR --ours DIR --scenarios adspam_core` prints net progress along the facing, the path, speed, crawl updates, turn flag updates, the clip that carries the travel, and the first differing update; `--detail NAME --range a:b` the per-update table. Results: `docs/parity/oracle.md`, "Spamming A and D".

## The locomotion matrix (2026-11-12)

`matrix.py` compares **every** stock scenario that has a clean golden (about 420 of the 495 names in `.local/golden/player_motion/*`), ours against the stock, per update: place, speed, body angle, facing, spine twist, turn flags, live nodes per layer, track weights, clip times, root motion; first divergence, maximum and rms per variable, crawl updates, animation holes, net progress; family tables and a ranked list of what differs; tolerances from the stock's own repeat noise in one table (`TOLERANCE`, `--noise`). One command: `python3 tools/parity.py run locomotion_matrix` (release build, play ours, compare, regression gate against `.local/matrix/baseline.json`), or `python3 tools/parity/player_motion/matrix.py` alone (about 3 minutes, report `.local/matrix/matrix.txt`, `matrix.json`; `--detail NAME --range a:b` for one scenario per update). Method, tolerances and results: `docs/parity/oracle.md`, "Locomotion and animation matrix"; harness folder `tools/parity/locomotion_matrix/`.

The idle blend's variant (AS39, D312): the stock's idle weights are one of two vectors per game start (X 0.989, 0.011, 0; Y 0, 0, 1). `idle_variant.py` reads a stock run's variant from its pure-idle updates and gives the client arguments that pin ours to it (`--set number.extra-idle-blend-variant=1|2`; 0 draws). `matrix.py` plays every scenario with the variant of the golden it compares with; `probe.py --idle-variant X|Y` pins a run of your own. Without a pin ours draws the variant from the world seed.

## The arm report: aim at max zoom, moving left (2026-11-12)

`armleft_<mode>_<pointer><distance>_<keys>_<gait>_z<zoom>[...]` (groups `armleft`, `armleft_core`, `armleft_rest`, `armleft_held`, `armleft_tap`, `armleft_rel`, `armleft_angle`, `armleft_pan`, `armleft_pose`; not in `all`, left out of the matrix): the zoom stepped in the settle (`zoomscroll` lines), the pointer in screen pixels from the chest at that zoom (head flags `zoomed`, `timed`; `replay.lua`), the aim button or the pan key, then the keys: held, tapped, released into walk, run or sprint, the sprint key pressed while aiming. `armleft.py` plays ours headless (no camera: zoom lines dropped, pointer scaled by the zoom) and reports ours against the stock per update (facing, body, twist target, clip weights, with one update of tolerance); `armleft_live.py` plays ours in the live client with real wheel, pointer, button and key events on a private display (real pan and zoom; `--zoom-levels` with the stock harness's ten levels); `leftover_check.py` rebuilds consecutive bone dumps with the leftover weight; `armleft_sheet.py` makes a contact sheet of the stock's pictures. Commands, results and gaps: `docs/parity/oracle.md`, "Aim moving left at max zoom". Pointer-driven: steady states and phases, not update-exact numbers.

## Recorded runs: a person's hands replayed on the stock and ours (2026-11-12)

A `--position-log` of a window run (keys, aim, pointer, wheel by hand) is turned into scripts both sides play, update by update, and the three logs are compared: the
recording itself, ours, the stock. Scenarios `owner_arm` (aim held, zoomed in, pointer below then above, A and D tapped, the aim released into a direction key) and
`owner_adadad2` (the aim, then the run key held and A and D spammed); groups `owner_arm`, `owner_adadad2`, `owner_rec`; not in `all`; the matrix compares them
(`recording` head flag, family `recording`). The recordings are not in the repository: `PM_RECORDINGS` (default `.local/recordings`) holds `arm.jsonl` and `adadad2.jsonl`, a scenario
exists when its file does.

```
python3 tools/parity/player_motion/recording_script.py LOG.jsonl --name owner_arm --out DIR [--fit] [--refine-from STOCKLOG] [--from-stock STOCKLOG]    # the scripts and the fit of the pointer track
python3 tools/oracle/player_motion_stock.py --scenarios owner_rec --repeat 3 --size 1280x720 --lock-wait 14400 --out .local/golden/player_motion/owner-a                 # the stock (client lock; ~4 minutes)
python3 tools/parity/player_motion/owner_replay.py --stock .local/golden/player_motion/owner-a --out .local/owner-replay/run-a [--binary COPY] [--window owner_arm=905:945]     # ours twice, then the report
python3 tools/parity/player_motion/owner_report.py --ours DIR/ours --ours-stock-aim DIR/ours-stockaim --stock GOLDEN --detail owner_arm --range 486:500                    # one scenario per update, the three logs side by side
python3 tools/parity/player_motion/matrix.py --golden $PWD/GOLDEN --scenarios owner_rec --out $PWD/.local/owner-replay/matrix-a --no-pose-check                          # the matrix gate (absolute paths)
python3 tools/parity/player_motion/owner_live.py --scenarios owner_arm --binary COPY --out DIR [--lock-wait 14400]                                                          # ours live (private display, real wheel, pointer, button, keys) to check the pointer track against the real camera
python3 tools/parity/player_motion/owner_live.py --compare DIR/owner_arm.jsonl RECORDING.jsonl                                                                           # the camera's pan and zoom and the aim at the same seconds
```

`recording_script.py` makes, from a row of the log per update `n` (script update `n - 1`): the keys (`keys` and the sneak flag, exact), the aim button (the flag's turn on minus the
11 updates of the button's 0.15 s gate on the stock's chain, `PRESS_LEAD`), the pointer as a window place (`screen` lines: the log's aim direction from the chest, the distance from the
pan: the pan follows its target by 0.6875 x zoom x dt of the rest, so the target is read `LOOK` updates ahead and inverted through the pan law of camera spec P3; the distance inside the
dead zone is unknown and is put on its edge), the wheel steps (from the zoom ramps' turning points, on the levels 0.5 to 2.0) and a headless form for ours (no camera: the aim direction
of each update, the length not played, no zoom lines; `HEADLESS_MIN_REACH`). Gaps, each printed by the fit report: the pointer's distance in the dead zone, its path across the chest
(a swing: on the log's own directions at a steady height), the aim device (button assumed), the wheel's exact count, the owner's options (his `options.ini` lines are not known). A second pass
(`--refine-from` a stock log of the first) places the pointer from the chest the stock really had (`cam.sx`, `cam.sy`). `--from-stock` makes ours' script from a stock run's own aim (its `Aim`
variable and facing per update), so that a difference left is not the pointer's. The stock's real pointer reached its player update-exactly in the first run (its `cam.mx`, `cam.my` equal
the script's place at the same update to a pixel).

`owner_report.py` prints per scenario: the pairs ours against the recording (what the script run does with the same input: the live client's own path), stock against the recording, ours against
the stock, ours with the stock's own aim against the stock, and the stock's repeats against its reference run (its own noise), each as first sustained divergence, largest sustained error,
rms and updates outside the tolerance of matrix.py, for place, speed, body, facing, twist target, clip weights, clip times, turn flags, live nodes and root motion, and the pose numbers:
the root layer's total weight (1 minus it is the weight the animator leaves to the previous pose) and the other layers'. Then the moments of the recording (the aim on and off, a jump of the
twist target of 40 degrees, the first key after the aim ended) with the largest error of each pair in a window round them, and matrix.py's verdict (status, severity small, visible or large, repeatability) twice:
ours with the recording's aim, and ours with the stock's own aim, on the stock's stretches before their first frame-time hitch (a long run has hitches; the matrix takes only clean runs, so the
stretches are cut and marked clean in `<out>/trunc`). The reference run of the stock is the one with the longest stretch before its first hitch.
