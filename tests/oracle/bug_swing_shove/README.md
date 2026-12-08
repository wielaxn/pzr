# BUG-DOUBLE-SWING and BUG-SHOVE-LOOK: the attack press and the shove, ours against the stock (2026-11-23)

Harness author, nothing committed from `.local/`. Task text: `docs/plans/agent-queue.md`, "Owner bug reports, 2026-11-23" and the task BUG-SWING-FIX. Spec text: `spec/sim/weapon-melee.md`,
"Measured on the stock: the attack press with a held camera input, running and the shove's picture". Goldens: `.local/golden/bug_swing_shove/` (stock: `stock-a` family A, `stock-b` B, `stock-c` C and D, `stock-g` G, `stock-f4` the random sequences (valid for seeds 1 to 3), `stock-s3` the shove pictures (valid), `stock-s2` the shove with the pointer fixed and `D_swings150`;
void or partly void: `stock-f`, `stock-f8`, `stock-f3` (random sequences whose stock aim input died: see Validity) and `stock-s` (shove pictures with an uncontrolled pointer and facing); ours: `ours-a`, `ours-b`, `ours-c`, `ours-g`, `ours-f4`, `ours-s3`, `ours-s2`, `ours-f8`; `sheets/`: contact sheets (`s3`, `s3aim`, `s2` are the valid ones)).

"Pan" is the owner's word for the CAMERA PAN: a held camera input. Two inputs pan the camera, and both are run on both sides: the **aim input** (right mouse button, or the aim key
Left Control; it also aims and slows the walk to the strafe speed) and the **pan key** (`PanCamera`, unbound by default, bound to `P` in these runs on both sides; it does not aim).
The attack click (left button) is only accepted while the aim input is held. The shove key is Space.

## What is here

| File | What it is |
|---|---|
| `trials.py` | the trials, one list for both sides: timed steps in updates (key, pointer, button). Families `A` (the owner's steps and neighbours), `B` (hold, click before the pan, stop and release early), `C` (the click 0 to 11 updates after the aim input went down), `D` (40 swings at nothing), `F` (48 random input sequences from a seed: run, aim input and click; the stock is valid for seeds 1 to 3 only), `G` (a swing cut short by letting the aim input go, then the run stopped long after), `S` (the shove with empty hands, a frying pan and a bat, with no pan, the aim input and the pan key; every one starts with the aim input held a second at the pointer so that the facing is the same) |
| `ours_session.py`, `ours_run.py`, `ours_logger.lua` | our window client on a private Xvfb (`-nosound` in front of `pzr`, scratch home and cache, `WAYLAND_DISPLAY` removed, client lock), started from the menu into a solo game, real X input, `--position-log`, pictures; the Lua logger keeps the swing events of the Lua |
| `make_stock_trials.py`, `stock_suite.lua`, `stock_to_json.py` | the stock side: a suite of the motion oracle (`tools/oracle/client_motion.py`), real X input through the runner's key channel, one row per update with the animator's clip tracks, the state names and the attack variables, pictures with the world paused |
| `report.py`, `fuzz_report.py`, `sheet.py` | the tables (swings, their clips and updates), the search for a swing no click asked for, contact sheets |

## One command each

```
# ours (window client on a private display; ~35 s boot, ~10 s a trial; waits for .local/client.lock)
python3 tests/oracle/bug_swing_shove/ours_run.py --out .local/golden/bug_swing_shove/ours-x [--only REGEX] [--shots] [--binary COPY_OF_pz-client]

# the stock (only through the oracle tooling: client lock, private display, silent audio, scratch profile; never Steam)
python3 tests/oracle/bug_swing_shove/make_stock_trials.py --only REGEX [--shots 4,8,12 --repeat N]
python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label bug_swing_x \
    --script tests/oracle/bug_swing_shove/stock_suite.lua --lock-wait 21600 --seconds 3000
python3 tests/oracle/bug_swing_shove/stock_to_json.py .local/motion/bug_swing_x-RUNID          # writes stock.json beside mod_output.jsonl

# the tables
python3 tests/oracle/bug_swing_shove/report.py .local/golden/bug_swing_shove/ours-a/ours.json .local/golden/bug_swing_shove/stock-a/stock.json [--trial REGEX] [--detail NAME --range 90:180]
python3 tests/oracle/bug_swing_shove/fuzz_report.py .../ours-f/ours.json .../stock-f/stock.json
python3 tests/oracle/bug_swing_shove/sheet.py --ours DIR --stock DIR --out DIR --scale 1 --box 640,350,100 --centres "NAME=X,Y;..." --trials S_hands_none,...
```

The stock's trial file is read by the suite from `stock_trials.lua` (made by `make_stock_trials.py` from `trials.py`; regenerate it before a stock run, the runner copies it when it starts).
Our binary: copy `crates/target/release/pz-client` first so that another agent's build does not change it under a run (`--binary`). A stock run takes about 2 minutes to start and 10
seconds a trial (a 40-swing trial 80 seconds); a client run about 35 seconds to boot.

## How the input works and what it costs (read before comparing numbers)

- Both sides send REAL input events (xdotool on a private display). A step lands within a few updates of its time, not on it, and the stock's lands later than ours (the runner polls its
  request file every 20 ms: the stock's keys land 2 to 5 updates after the asked update, ours 0 to 2). Every run records the update each step was asked at and answered at;
  `report.py` prints the asked update. A 1-update question (the click 6 updates after the aim input) needs a repeat and the answered update.
- The stock steps by the real frame time: an update with a frame-time multiplier other than 0.5 is a hitch (`hitches` in `stock.json`); a trial with hitches is listed by `stock_to_json.py`.
  The clip times and counts of the trials listed are not exact; the swing counts are not affected.
- A trial with a picture (`@OFFSET` in its name) pauses the world after the update: the next update is a double step (README of player_motion). Those trials give pictures and clip
  times, not timing. Ours takes the pictures by the wall clock (about 0.2 s apart), so its offsets name the nominal update after the shove key; read the clip time in `ours.json`
  for the phase.
- Ours has no Lua access to the attack variables (`getVariableBoolean` returns false for the animation variables it keeps; `getCurrentStateName` is empty), and its
  `--position-log` carries no `initiateAttack` or `AttackAnim` (the variable list of `sample_player_position.rs` has 14 names, none of them an attack one). So the pending-press variable is not
  observable on ours from the outside: the swings are read from the clips and the events. **Gap** (listed in the queue task): put the attack variables in the position log, then the
  pending variable can be compared with the stock's `isInitiateAttack` per update.
- The stock's `isInitiateAttack` was never seen true at an update boundary (the press is taken in the same update); `isAttackStarted` and `AttackAnim` run for 35 updates, the melee delay of a one-hand swing
  runs 12 down to 0 in 24 updates after it.
- The player's clothes are random per game (start outfit); the character's look differs between the two sides in the pictures. Compare the pose, not the clothes.

## Validity

A stock run is VALID when the runner says so (no Lua error, no audio stream, the script reached its end). Stock trials with hitches are listed by `stock_to_json.py`; the counts do not depend on them.
**Stock quirk that voids the stock's random sequences:** in every run the stock's aim input stopped working at some trial and never came back in that client run (`isAiming` never true again): seed 13 with P as the pan key, seed 6 with F8, seed 4 twice without any pan key (once after a chord of the buttons, once without; cause not found, QUESTIONS `bug.stock.aimdead.001`). So the stock's `F_` rows are valid for seeds 1 to 3 only (`stock-f4`; `stock-f`, `stock-f8`, `stock-f3` are the other voided runs); ours is not affected (`ours-f4` complete). The stock evidence against a repeated swing is the structured families. A full stock fuzz needs a client restart every few trials. P is also the stock's key for the clothing protection panel: the pan key is F8 on both sides; `fuzz_trial` leaves the pan key out and does not chord.
**Facing:** the character keeps the facing the trial before left, on both sides; a shove picture is only comparable with the facing and the pointer fixed (the first sheets, made without, showed a body turning away in ours that was only a different facing). `S` trials now start with an aim prelude; `s3` is that run.
Ours: `ours.json` has `error` when the client died. Repeats: A, B, C, G, D once per side (the real input lands within 2 updates, the sweep C answers with the answered updates), F 48 seeds per side, S one picture per trial (9 offsets ours, 6 stock).
The run-to-run spread of the stock's swing: the clip lasts 44 to 55 updates (tracks over 0.001 weight), `OnPlayerAttackFinished` 33 to 37 updates after `OnWeaponSwing` in a swing of one trial family and 38 to 39 for a shove; that is the tolerance for lengths. Swing counts have no spread (31 of 31, 185 of 185).

## Where it is recorded

Spec `spec/sim/weapon-melee.md` (PB1 to PB8 and the Differences line of 2026-11-23), ledger rows `weapon.melee.press.held.001`, `.once.001`, `.finish.001`, `weapon.melee.shove.look.001` (notes on `weapon.melee.state.001` and `weapon.melee.events.001`), `spec/QUESTIONS.md` "BUG-SWING", the task BUG-SWING-FIX in `docs/plans/agent-queue.md`.
