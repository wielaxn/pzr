# Turning audit: hard turns, A and D spam, load, and the fall and get-up states (2026-11-15)

Auditor (class E not read; stock values only from the oracle). Owner request of 2026-11-15: HEAVILY audit the player's turning: (1) hard turns (the sharp turn, pivot and reversal
states) happen far too often; (2) A and D (and the other direction keys) can still be spammed, and in a pattern while ENCUMBERED the character moves faster than an unencumbered one
walking; (3) the character can turn while it falls after a fence vault while encumbered. Second order (coordinator, same day): measure every fall and get-up case that TRV7
did not, with CHANGING keys, other gaits, loaded, and say how long the stock takes to get up. Nothing here fixes the engine.

Contents: 0 Method and validity | 1 Hard turn frequency | 2 A and D spam and load | 3 Falls and get-ups (own section) | 4 Our rules that are guesses or fitted | 5 Root causes, ranked |
6 Implementer tasks | 7 What is not measured.

## 0. Method and validity

**Corpus** (`tools/parity/turning_audit/gen.py`, seed 20261115, 578 scripts, settle 60, 240 updates, open ground south-west of the start place unless said): `rnd` 100 random direction-key
presses with human timing (a diagonal's two keys 0 to 3 updates apart, hold times 5 to 100 updates, one gait per script with 18 percent gait changes, walk, run, sprint, sneak), `ad` 144 (A and D
alternating at 1 to 12 presses a second, plain, `g1` = one update with no key between presses, `o1` = one update with both down; walk, run, sprint, sneak), `ws` 36 (W and S, 1 to 12 a second,
walk, run, sprint), `dg` 30 (the diagonal axes WD/SA and WA/SD at 2 to 12 a second), `qt` 24 (quarter turns A/S, S/D, D/W, W/A at 2, 5, 10 a second), `hold` 40 (hold, release with a gap of 1 to 60,
press another), `st` 9 (steady holds), `fence` 30 (a run or sprint at the fence north-east of the start place, then spam), `ob` 64 (walk, run, sprint, sneak into a tall wooden fence, a low wooden
fence, a tall metal fence and a fridge, then hold, reverse, quarter turn or release and press), and loaded copies `ld<N>_` (`ld1`, `ld2`, `ld4`: the A and D spam at 2, 4, 6, 8, 10, 12 a second and the
steady holds; `ld3`: 20 random scripts). The generator is also in the matrix catalog as the group `turnaudit` (`ta_` names, tools/parity/player_motion/scripts.py `turning_audit_catalog`).

**Stock** (`tools/oracle/player_motion_stock.py`, the motion oracle's replay with the head field `load` added to `tests/oracle/player_motion/replay.lua`: axes, then pencils to the exact share,
are put into the inventory until the heavy-load level asked for is reached: 1 at 1.02, 2 at 1.27, 3 at 1.52, 4 at 1.77 times the carrying limit): sessions A (rnd, hold, qt, dg), B (ad, ws, st), C (loaded
copies, fence, ob), the four fall sets, D (dg again), all behind the resource guard on the oracle copy, silent, scratch profile, the client lock; never Steam. The replay repeats a run that had a
frame-time hitch (up to 4 times); only the first clean run of a script is used (`analyse.py find_stock`).

**Ours**, two ways: (a) the client, `pz-client -nosound pzr --profile faithful script FILE --then-exit` on the real map (`run_ours.py`), the matrix's path; (b) the in-process player game of
`crates/plugins/simulation/animation/tests/support/player_game.rs` through the probe `crates/plugins/simulation/animation/tests/turning_audit_probe.rs` (flat floor, a character with an
inventory: this is the only way to load OUR character, see 6, LOCO-LOAD-HEADER). Validity of (b) against (a) on the 404 unloaded scripts: turn-node births 2,783 (client) against 2,805 (probe) over all classes, 337 of 404
runs equal to 0.05 tile over 300 updates (the others stand at a wall or fence that the flat floor has not), per class `ad` 1,642 against 1,658, `dg` 177 against 177, `hold` 79 against 77,
`rnd` 347 against 354, `ws` 186 against 185.

**What was happening (checked, and what it cost):**
- A scenario's leg wound carried into the next ones: session A's sprints through hedges wounded the stock character (WalkInjury 0.22, walk variable 0.50) from `dg_sprint_wdsa_r08` on; the
  20 scripts after it walked 8 percent slower than ours and looked like "ours faster". They are left out of every number (`analyse.py` skips a stock run with a nonzero WalkInjury) and
  `replay.lua` now restores health and endurance before every scenario (session D plays the diagonal spam again).
- The stock's loaded character reads the heavy-load level of the previous update (a few updates of settle are in every script).
- A paused shot costs a double step: no shots are used here.
- Position jumps of 0.06 to 0.09 tile in single stock updates (qt_run_wa_r02 u82, hold_sprint_017 u165) are the stock's map (a bump, a hitch); the speed errors above 0.3 tile/s are 341 of 34,560 updates.

## 1. How often the character turns hard: stock against ours (owner symptom 1)

**Answer: ours does not turn more often than the stock.** On the update-exact key scripts (the client, real map, 560 scripts with a clean stock run) a "hard turn" is the birth of a turn node
(`turn_<gait>_180*` while moving, `turn_idleTo<gait>_180*` from standing into a gait, `turn_idle_*` on the spot; `analyse.py`):

| class (scripts) | what | births stock | births ours | per second stock/ours | share of time in turn nodes | scripts: ours more / equal / less |
|---|---|---|---|---|---|---|
| ad (142) | A and D spam, 1 to 12 a second, 4 gaits, 3 variants | 1,631 | 1,622 | 2.87 / 2.86 | 58 % | 9 / 127 / 6 |
| ws (35) | W and S spam | 186 | 182 | 1.33 / 1.30 | 45 % | 4 / 28 / 3 |
| dg (29) | the diagonal axes | 175 | 175 | 1.51 / 1.51 | 50 % | 0 / 29 / 0 |
| qt (24) | quarter turns | 34 | 35 | 0.35 / 0.36 | 14 % | 1 / 23 / 0 |
| hold (38) | hold, release, press another | 75 | 75 | 0.49 / 0.49 | 14 % | 0 / 38 / 0 |
| rnd (96) | random presses with human timing | 366 | 336 | 0.95 / 0.88 | 33 % | 2 / 78 / 16 |
| fence (27) | run or sprint into the fence, then spam | 266 | 268 | 2.46 / 2.48 | 23 % | 3 / 23 / 1 |
| ob (61) | into tall and low fences and a fridge | 12 | 12 | 0.04 / 0.04 | 2 % | 0 / 61 / 0 |
| all (560) | | 2,749 | 2,708 | | | |

Of the 96 `rnd` scripts the 23 whose path meets an obstacle (stock and ours at least 0.5 tile apart: the stock vaults a fence or is held by a bush where ours is not) hold the whole
difference (stock 99 births, ours 71); on the 73 free runs it is 267 against 265. Distributions (per script: minimum, quartiles, maximum) of births are the same for both sides in
every class (`ad` [0, 3, 9, 14, 48] and [0, 3, 9, 14, 48]; `rnd` [0, 2, 4, 5, 12] against [0, 1, 3, 5, 12], obstacles again). Births per direction-key change: random presses 0.48 stock, 0.44 ours; A and D spam 0.44, 0.44.
Updates in turn nodes per birth: stock 20.5, ours 20.6 (`rnd`). By rate and gait, A and D spam (births per script, mean of the three variants, stock / ours): walk 9 to 25 from 2 a second up (25.5 / 25.5 at 10), run 10 to 18 from 2 to 10 a second and then 3 and 1 at 11 and 12 (the body no longer gets round), sprint 1 to 5 up to 9 a second and 10 to 12 from 10, sneak 12 to 19 from 2 to 10 and 5 at 11 and 12; the cells are equal to within two births except run 5 a second (17.7 / 21.0) and walk 11 a second (18.7 / 11.7), knife edges of the turn-around flag (AS25: the 90 degree comparison is decided by rounding noise). The full table is `analyse.py`'s output on `.local/turnaudit`.
Of 560 scripts 275 are equal at every update on place, facing, body angle and turn nodes; the first differences are place (91, mostly the stock's obstacles), body angle (48), facing (27), turn node (20).
The same classes in our in-process game (flat floor, same corpus) give the same counts (section 0, validity).

So the update-exact path gives no reason for the owner's impression: the stock itself spends 58 percent of an A and D spam in turn clips and starts about three a second; a random walk with
human timing starts about one a second. What is NOT measured: real key events (two keys down in different frames, key repeat, a frame that runs two updates) in our live client; the stock side has the
mode (`"input":"keys"`, the matrix family `keysmode_*`), our live side is `tools/parity/player_motion/owner_live.py` and `tools/parity/client_window/`, both behind the contended client lock (queue task LOCO-REALKEYS, section 6).
Our default profile `faithful-cosmetic` also has `extra-smooth-stop` (Q310) and `extra-wall-clearance` (Q302) on: both change movement (a released run glides instead of the turn-in-place clip; the player is kept 0.3 tile from walls), neither makes a turn; every number here is `--profile faithful`.

## 2. A and D spam and the load (owner symptom 2)

**What the stock does (measured, so vanilla):** a loaded character is slower by little, and spam keeps it close to its steady gait speed. Steady speed in tiles a second (S direction, 90 updates of a 200 update hold), stock | ours
(probe, flat floor): walk 2.168 | 2.182 unloaded, 2.051 | 2.049 at heavy-load level 1, 1.934 | 1.916 at 2, 1.641 | 1.651 at 4; run 4.219 | 4.224, 3.809 | 3.793, 3.340 | 3.363, 2.520 | 2.502; sprint 5.275 | 5.283, 4.806 | 4.826,
**3.341 | 4.826 at level 2**, 2.520 | 2.502 at 4. A loaded runner (2.5 to 3.8) is faster than an unloaded walker (2.17), and a loaded character that spams A and D keeps its run: path over 240 updates, A and D spam at 2 to 12 a second,
stock loaded / unloaded: run 0.97 (level 1), 0.88 (2), 0.70 (4); walk 0.96, 0.92, 0.82; mean speed with a direction key held 2.82, 2.53 and 2.01 tile/s for run (unloaded walking steady: 2.17). "Moves faster than an unencumbered
character walking" is therefore **vanilla** for a loaded character on the run key, and the spam is the same exploit as unloaded (section 1: the body cannot turn inside a press, the run goes on).

**The difference (confirmed, large): at heavy-load level 2 the stock cancels the sprint and ours does not.** Level 2 is the load between 1.25 and 1.5 times the carrying limit (stock limit 12, weight 15.3 here; ours reaches level 2 with the same share of the same limit).
Stock: the variable the sprint test reads is 0.35 (WalkSpeed and RunSpeed both read 0.35 while running or sprinting) and the character runs at 3.38 tile/s; ours: the walk variable 0.50 passes the test (`SPRINT_MINIMUM_WALK_VARIABLE` 0.4,
`player_gait.rs` feeds `variables.0.walk`), the character sprints at 4.83 tile/s (+43 percent). A and D spam path at level 2 on the sprint key: stock 8.59 tiles (births 5.8, run turn nodes), ours 15.08 (births 1.0, sprint nodes). Level 1 (run variable 0.50) and level 4
(0.05) agree, so the window is the loads whose run variable is under 0.4 but whose walk variable is not (level 2: 0.35 and 0.50; other loads of the run variable, a heavy bag for one, would do the same: not measured). Evidence: stock `ld2_ad_sprint_r*` and `ld2_st_sprint_*` in
`.local/turnaudit/stock/C` against `.local/turnaudit/probe` (ours), per-update table: `analyse.py --stock .local/turnaudit/stock/C --ours .local/turnaudit/probe --prefix ld2_ad_sprint_r08 --detail ld2_ad_sprint_r08` (from the first moving update the stock stays in `defaultRun` and never enters `defaultSprint`; ours enters `defaultSprint` one update after the first moving update). Cheapest confirmation: a character at level 2 with the sprint key on the stock and in `trip_keys.rs`-style unit test of `choose_gait` with walk variable 0.50 and run variable 0.35.

## 4. Our rules for turning and the falls: guesses, fitted values and their evidence (read of our code, 2026-11-15)

Files: `crates/plugins/simulation/player/src/logic/{turning,keys,gait,startup,speed}.rs`, `ecs/systems/{player_input,player_turning,player_step,player_gait,player_speed_variables}.rs`,
`crates/plugins/simulation/animation/src/logic/{turn_flags,player_variables,root_motion,node_selection}.rs`, `.../logic/traversal/*.rs`, `.../ecs/systems/apply_traversal_states.rs`.

| rule (where) | how known | evidence | verdict of this audit |
|---|---|---|---|
| eight key directions, forward wins over back, left over right (`keys.rs`, PL-I1) | measured (client-rates G3) | 8 stretches | equal in every script of this audit |
| the facing jumps to the key direction at once; the body angle follows by 0.15 rad x 0.5 x step delta (0.5 walk, 0.4 run, 0.375 sprint: 3.438, 2.750, 2.578 degrees an update) (`player_turning.rs`, `turning.rs` `STEADY_DEGREES_PER_UPDATE`, PL-T1, PL-T2) | measured (AC19), derived constants | clean reversals; here 275 of 560 scripts equal at every update | equal; **not gated by the locked states: see 5.1** |
| turn flags: `isTurning` over 1 degree, `isTurning90` latch over 65 degrees, turn-around starts over 110, goes on over 45, cancelled when the direction moved more than 90 degrees (`turn_flags.rs`, AS25) | source plus oracle, constants named in the spec | `turn_flag_log_replay.rs`; here the births of the turn nodes 2,749 against 2,708 (the difference is the obstacles) | equal. Open: does a turn that begins at 45 to 65 degrees latch (QUESTIONS `sim.player.isturning90.001`): the corpus never starts a turn there on its own, a `qt` run (90 degree turns) agrees |
| the turn clips and the node choice come from the install's animation sets (`node_selection.rs`) | data | `entries_on_data.rs` | equal; the stock adds `sneaklow` variants near an obstacle, ours has none (5.6) |
| sprint is put back to a run when the walk variable is under 0.4 (`gait.rs` `SPRINT_MINIMUM_WALK_VARIABLE`, PL-G4) | source only (unconfirmed) | none before this audit | **wrong input: 5.2** |
| load: heavy-load level from carried weight against the limit, 0.15 off both variables per level (`carrying.rs`, `levels.rs`, `base_speed.rs`, movement-combat V1) | measured (23 cases) | here steady speeds at levels 1, 2, 4 within 1 percent of the stock | equal |
| the modelled turning clip (`turning.rs` `CLIP_*`: 3 degrees an update, +1.5, at most 9, ease out) | fitted to the 135 and 180 degree turns of the golden (20 and 24 updates) | only used without the animation plugin (`PlayerSpeedSource` not `ClipTravel`) | not on the client's path; no finding |
| a standing aimer's body turn starts past 13.2 degrees (`AIM_TURN_STARTS_OVER_DEGREES`) | a point of a measured gap (10.3 no turn, 16.1 turn), not measured | QUESTIONS `sim.player.aim.standturn.001` | out of scope (aiming) |
| run to sprint start-up curves joined at the speed the player has (`startup.rs`) | unconfirmed (open question) | | no finding in the corpus (starts equal) |
| the get-up and knock-down: variables set on entry from the keys held then (`enter.rs`, TV28), the knock-down with a key held is the hit-reaction clip (D860), leaving the falling state clears the knocked-down flag (D471), the scramble tie rule is fitted from one measurement (`root_motion.rs`) | measured in TRV7 (12 trips, 16 falls), the tie rule fitted | `trip_keys.rs`, `fall_keys.rs` | see 3 and 5.3 to 5.5: the lengths agree except 3 cases |
| `extra-smooth-stop` (Q310), `extra-wall-clearance` (Q302), default on in `faithful-cosmetic` | our own extras, registered | `docs/parity/deviations.md` | not used by the matrix (`--profile faithful`); the owner's live play has both on |

## 3. Falls, stumbles, knock-downs and get-ups: stock against ours (own section; the coordinator's second order)

Method: `tests/oracle/traversal/fall_keychange.lua` (stock, real key events, models `fall_keys.lua` and `trip_keys.lua`) and the probe `turning_audit_falls` of `turning_audit_probe.rs` (ours, the same tags, flat floor with a hoppable fence at x 30 for the stumble; the stumble is forced by traits as in
`trip_keys.rs`, a fall by setting the height as in `fall_keys.rs`). One trial: the keys of the base case (the gait key and D, held 40 updates before) then ONE change at update T after the fall or the vault begins: `rev` (D to A), `quarter` (D to W), `diag` (S added), `gaitoff` (gait key
let go), `swap` (sprint to run key), `relpress` (all let go, pressed again 20 updates later), `tap` (D let go for 3 updates), `hold` (no change). Hard fall = 1.6 levels, light fall = 1.0, stumble = a fence vault that fails (clumsy, obese, fitness 0; trials that vault clean are played again).
Per update: state, the angle the character faces (`ang`) and the body angle (`aa`), the place. Reports: `fall_report.py` (`--md` for the table, `--detail TAG` per update), raw rows `.local/motion/fkstumble-*`, `fkhard-*`, `fkloaded-*`, `fklight-*`.

**The times (updates at 60 a second; zero = the drop or the vault's first update), unloaded, stock | ours:**

| case | airborne | landing (`falling`) or wall | knocked down or on back | get-up | control back at (from the drop or the vault's start) |
|---|---|---|---|---|---|
| light fall (1.0 level), sprint | 22 | 114 | none | none | 137 (ours 136) |
| hard fall (1.6), run held | 22 | 101 | 45 or 46 | 37 (scramble to the run) | 207 (ours 206) |
| hard fall, sprint held | 22 | 101 | 45 or 46 | **115** (ours 141) | 284 (ours **310**) |
| hard fall, sprint held but D let go for 3 updates at any time in the fall (`tap`) | 22 | 101 | 46 | 140 or 141 (ours 141) | 309 to 311 (ours 310) |
| hard fall, run key let go (`gaitoff` run) | 22 | 101 | 45 or 46 | 140 or 141 (ours 141) | 309 or 310 (ours 310) |
| hard fall, sprint key swapped for run (`swap`) | 22 | 101 | 45 or 46 | 28 or 29 (ours 37) | 197 to 199 (ours 206) |
| hard fall, every key let go at 110 (`relpress` t110) | 22 | 101 | **81** (ours **53**) | 37 (run) or 140 (sprint); ours 37 or 141 | |
| vault stumble, run | | | climb 38 (ours 36) | 37 | 75 (ours 73) |
| vault stumble, sprint | | | climb 120 (ours 118) | 37 | 157 (ours 155) |
| sprint into a tall wooden fence (`wall`, then `onback`) | | wall 52 to 129 | on back 129 to 243 | (the get-up is the end of the on-back clip) | 254 (ours 253: wall 51, on back 128, 241) |
| sprint into a tall metal fence | | | **no fall: the character stands against it in the sprint node** | | never down (ours: wall at 51, on back 128 to 241, control at 253) |

(ours in brackets where it differs; the stumble's climb is the vault clip, 38 and 120 updates.) "Getting up too fast", the owner's impression: **no case measured has ours getting up faster than the stock except the knock-down after a release (81 against 53 updates, 0.47 s)**; the sprint get-up
is 26 updates (0.43 s) slower in ours, the loaded run's 8 updates slower. The stock's get-up is short for a run (37 updates, 0.6 s) and for a stumble (37), long for a sprint (115 to 140) and after a walk (140).

**Turning while down (owner symptom 3): measured, confirmed.** Excess turn (the sum of the body angle's and the facing's updates in the states of the fall, the knock-down, the get-up, the climb of the stumble and the on-back state, above the same side's `hold` trial), stock | ours, in degrees:

| state in which the key changes | stock body / facing | ours body / facing |
|---|---|---|
| in the air and in the landing (`falling`) | turns: quarter +90 / +90, reversal +179 / +180 | the same (+91 / +90, +179 / +180) |
| from the landing's last updates into the knock-down (hard fall, T 110: knock-down starts at 124) | body stops at the lock: +28 / facing +90 | body goes on: +91 / +90, reversal +179 / +180 |
| during the stumble's climb and get-up (run T 10 and 40, sprint T 10 and 40, loaded) | **0 / 0 in all 17 trials with a key change** | quarter turn +49 / +90 (sprint), +100 / +135 (run), reversal +49 / +90, +88 to +91 / +225 |
| during the on-back state after a sprint into the wall (key set changed from S+A to S+D at 140) | frozen at 90 / 89 degrees until the get-up ends (update 243), then the facing jumps and the body turns 81, 66, 40 degrees at 244, 250, 260 | facing 0 at once, the body turns 89 degrees in 40 updates while lying (update 140 to 180) |

The stock's turn stops at the first update of the knocked-down state exactly (hard fall, run, `quarter` at 110: the body steps 2.75 degrees an update from 115 to 123, then stays at -72.5 degrees from update 124 on, the first knocked-down update; the facing had changed at 115). **Caveat on the stock's offsets:** the stock's real key events reach the game 1 to 3 updates after the call (`docs/parity/oracle.md`, `keys_latency.py`), here 5 (the change at T 110 shows at 115), ours is applied at T; the windows of the table are therefore up to 5 updates apart.

So the stock freezes the facing and the body in the knocked-down, get-up, vault-climb and on-back states and plays the turn AFTER control returns (a turn clip, a hard turn, from the new key direction: 36 updates for a 90 degree change); ours turns while down and has finished the turn when control returns (no turn clip after the fall). The landing state `falling` is not locked in the stock. Cause in our code: `player_turning.rs` reads the key intent in every state; the flag that says "this state ignores movement"
(`Locomotion.movement_ignored`, set by `apply_traversal_states.rs` for the knocked-down, get-up, on-ground, climb and window states) is read by `player_step.rs` (the step), `player_interact.rs` and `player_vault_start.rs`, not by `player_turning.rs`, `player_gait.rs` or `player_input.rs`.
Load does not change it in the stock (loaded stumble at level 3, sprint key: climb 38 and get-up 37, 0 / 0) and ours turns in the same way loaded.

**Keys read at a state's start, not during it (stock):** the get-up's length is decided at its start (stumble `relpress` T 40, keys let go inside the get-up and pressed again: 37, as ours); the knock-down's length is decided at its START too: all keys let go before the landing and pressed again 6 updates
into the knock-down: stock **81**, ours **53** (it ends as soon as a key is down: 7 updates after the press). Ours re-reads the keys during the knock-down, TRV7 made it read them at the get-up's start only.

**Loaded falls: what is valid.** At heavy-load level 2 the stock's hard fall (run key held) behaves as unloaded in the ten valid trials of the first run (knock-down 45 or 46, get-up **28 or 29** against 37 in ours, and 37 for the same unloaded run in the same session; TRV7 had 29 unloaded) and, in a third client start that played only the case that went wrong before (all keys let go at 110, pressed at 130), the knock-down is **80** (ours 53) and the get-up 37.
But a loaded character sometimes does not get up at all: the tenth trial of the first run (the one just named) and the very first trial of the second run (level 2, run, `hold`) landed after a 62 update fall (not 101) in `PlayerOnGroundState`, without a knock-down, and the character lay there for the 600 updates of the trial with the keys held; every later trial of those client starts began down, so the level 4 and sprint loaded fall rows are void (`fkloaded-*` after trial 9, all of `fkloaded2-*` after its first trial). Whether it is a random draw of the landing, the injury or the load is not known (QUESTIONS `sim.player.onground.stuck.001`); ours never lies: loaded knock-down 46 to 53, get-up 37.
Sit and lie states (the stock has get-ups from sitting on the ground, a bed and furniture: `getup/fromSitOnGround_*`, `fromOnBed_*`, `fromSitOnFurniture`): not built in ours, not measured on the stock. Hits and hit-reaction knock-downs by zombies or objects, a fall while the animal or vehicle is involved: not measured.

## 5. Root causes, ranked by what a player sees first

| # | difference | what a player sees | evidence | confidence | cause in our code |
|---|---|---|---|---|---|
| 5.1 | **turn input is accepted in the knocked-down, get-up, vault-climb and on-back states** (owner symptom 3) | the character turns while lying or stumbling, up to 180 degrees, and stands up already facing the new keys with no turn clip; the stock stays as it fell and turns after control returns | 17 of 17 stock stumble trials 0 / 0 degrees against +49 to +225; wall fall: stock frozen 100 updates (u 141 to 243), ours turned 89 degrees in 40 updates; hard fall: stock body stops at update 124 | high (measured, mechanism located) | `player_turning.rs` does not read `Locomotion.movement_ignored` (nor `player_gait.rs`, `player_input.rs`) |
| 5.2 | **sprint at heavy-load level 2** (owner symptom 2, part) | a character 25 to 50 percent over its carrying limit still sprints (4.83 tile/s) where the stock runs (3.38); A and D spam then covers 15.1 tiles in 240 updates against 8.6 | `ld2_ad_sprint_*`, `ld2_st_sprint_*` (stock C, probe) | high | `player_gait.rs` line 70 feeds `variables.0.walk` (0.50) to the PL-G4 test; the stock reads the variable it shows while running (0.35) |
| 5.3 | **a sprint into a tall metal fence knocks ours down** | ours: wall hit, on back for 113 updates, 190 updates lost; the stock: the character stops against the fence in the sprint pose and goes on | `ob_tallmetal_sprint_*` (stock C: node `defaultSprint` to the end at 10634.5; ours wall at 51); the tall wooden fence, the low fence and the fridge agree to 2 updates | high that it differs, cause unknown (which fences hit: QUESTIONS) | the sprint wall hit (TRV6, `player_wall_hit.rs`) triggers on this fence |
| 5.4 | **the knock-down is shorter in ours when the keys are let go and pressed again** | 53 updates against 81 (0.47 s): ours gets up while the stock lies | `hard_*_relpress_t110` | high | the knock-down re-reads the keys during the state; the stock decides at its start |
| 5.5 | **the sprint get-up is 26 updates (0.43 s) longer in ours (141 against 115), the swap case and the loaded run 8 updates longer (37 against 28 or 29), ours has no 140 after a 3-update key tap** | slower getting up after a sprint fall, not faster | `hard_sprint_*`, `ldfall2_run_*`; the stock's 115 or 140 depends on something hidden (a tap in the air makes it 140) | the numbers high, the rule unknown | the TRV7 get-up fit (the scramble tie) and its variable choice |
| 5.6 | **no low sneak next to an obstacle** | the stock crouches into `sneakWalkLow` 0.5 tile from a fence or fridge (update 98 at y 9389.0), plays `turn_walk_sneaklow_180*` there; ours plays the upright `sneakWalk` and `turn_walk_sneak_180*` | `ob_*_sneak_*` (every `ob_*_sneak_*` script that reaches an obstacle differs in the walk node, the `rev` ones also in the turn node) | high | the variable `nearWallCrouching` is in the stock's variable list and not in ours |
| 5.7 | hard turns equally often | not a difference | section 1 | high for the update-exact path; the real-key path is unmeasured | |

The three largest by what is seen: 5.1, 5.2, 5.3. Owner symptom 1 (turns far too often) is **not** reproduced as a difference: it is the stock's own rate (about 1 hard turn a second in ordinary play, 3 a second in A and D spam);
if the owner wants fewer it is a new non-vanilla option (a relaxed 110 degree start threshold of the turn-around, or a longer minimum hold), not a fix.

## 6. Implementer tasks (ready to hand off; gates use the stock files named in section 0)

All gates read `.local/turnaudit/` (stock logs per script: `stock/{A,B,C,D}`; falls `.local/motion/fk*-*/mod_output.jsonl`); copy what a gate needs to `.local/golden/` first. Regenerate the corpus with `gen.py`.

- **LOCO-FALL-TURN-LOCK (5.1; first).** Files: `crates/plugins/simulation/player/src/ecs/systems/player_turning.rs` (and the key-to-gait step `player_gait.rs` if the stock's gait variables also freeze: `fall_keychange` shows `isRunning`/`isSprinting` rows, read them first). While `Locomotion.movement_ignored` is set (not `falling`), neither the facing nor the body angle changes; at the first update without it the facing takes the key direction and the body turns by the normal rule (turn flags then follow). Gate: a new test in `animation/tests/` (model `trip_keys.rs`, `fall_keys.rs`) over the cases of `turning_audit_probe.rs` falls with the stock numbers: stumble `quarter`/`rev`/`diag` T 10 and 40: excess turn 0 / 0; wall fall (`ob_tallwood_sprint_quarter`: facing 90 and body 89 until update 243, 0 / 81 / 66 / 40 degrees at 244 / 250 / 260); hard fall `quarter` T 110: body stops at update 124. Expected matrix effect: none of the 878 goldens changes state in a key change (check: `python3 tools/parity.py run locomotion_matrix`, 0 regressions); the new `ta_` families gain 17 stumble and 6 wall matches.
- **LOCO-SPRINT-LOAD2 (5.2).** Needs a spec line first (PL-G4: the test reads the variable the stock shows as `WalkSpeed`, which is the run variable while the character runs or sprints). Then `crates/plugins/simulation/player/src/ecs/systems/player_gait.rs:70` and `logic/gait.rs`. Gate: a `choose_gait` unit test (walk 0.50, run 0.35: run) and the stock steady speeds at level 2 (run 3.34 to 3.40, sprint key 3.34 to 3.40, A and D spam path 8.6 tiles); `ta_ld2_*` after LOCO-LOAD-HEADER.
- **LOCO-LOAD-HEADER (harness; unblocks every loaded case in the matrix).** `crates/apps/client/src/logic/input_script.rs` and `play/script_run.rs`: head fields `load` (heavy-load level N: axes then pencils until the carried weight reaches 1.02, 1.27, 1.52, 1.77 times the limit, as `replay.lua` `applyLoad`), `traits` (names added to the character, as `trip_keys.rs`), `drop` (a height in levels at an update, as `fall_keys.rs`) and a script event `set_state` is NOT wanted. Gate: `ta_ld1_*`, `ta_ld2_*`, `ta_ld4_*` (stock `.local/turnaudit/stock/C`) in the matrix next to the unloaded ones; today ours is played unloaded and the loaded stock cannot be compared in the client (the probe does it in process).
- **LOCO-KNOCKDOWN-KEYS (5.4).** `crates/plugins/simulation/animation/src/logic/traversal/{enter,leave}.rs`: the knock-down's length (45 with a key at its start, 81 with none) is fixed at entry. Gate: extend `animation/tests/fall_keys.rs` with `hard_run_relpress_t110` and `hard_sprint_relpress_t110` (stock 81, ours 53 today) and keep 45/46 for the rest.
- **LOCO-WALLHIT-METAL (5.3).** Spec first (a spec-writer task: which objects the sprint wall hit needs; the stock hits a tall wooden fence, not a tall metal fence or a fridge; read the five `ob_*` object kinds' tile flags). Then `player_wall_hit.rs`. Gate: `ob_tallmetal_sprint_*` (stock 4 scripts, never down).
- **LOCO-GETUP-VARIANTS (5.5; research first).** A stock capture with the sprint or run held 5, 20, 40, 90 updates before a 1.6 level drop and a tap at several offsets, loaded and not, to find what decides 115, 140, 28, 29 and 37 (QUESTIONS `sim.player.getup.variant.001`); then the fitted tie rule of `root_motion.rs`.
- **LOCO-SNEAKLOW (5.6).** Spec first for the rule of `nearWallCrouching` (0.5 tile from an obstacle in the stock's log: update 98 of `ob_tallwood_sneak_hold`), then the variable in `player_variables.rs`. Gate: `ob_*_sneak_*` (16 scripts; none match at the obstacle today).
- **LOCO-MATRIX-TURNAUDIT.** `scripts.py` has the group `turnaudit` (`ta_` names) and `matrix.py` the family `turnaudit` already; to keep them measured: copy `.local/turnaudit/stock/*` logs (renamed `ta_<name>.jsonl`, the `scenario` field too) to `.local/golden/player_motion/turnaudit-a/`, run `matrix.py` and `--accept` once the owner has seen the first table. Needs LOCO-LOAD-HEADER for the `ta_ld*` rows.
- **LOCO-REALKEYS (section 1's open item).** Our live client with real X key events against the stock's `"input":"keys"` mode on the same `ad_*`/`rnd_*` scripts (births per script, the stock's key latency), behind the client lock: `owner_live.py` and `client_window/run_client.py` as the models.
- **LOCO-FALL-LOADED.** The loaded fall set again with the lying case fixed: a recovery between trials (the character must be up and idle before the next drop: find the call that ends `PlayerOnGroundState`), 12 or more fresh-start repeats of level 2 and 4 to find how often and why the loaded character stays down (QUESTIONS `sim.player.onground.stuck.001`), the level 4 and sprint rows, loaded vault stumbles of the run key, and a loaded sprint into the tall wooden fence.
- **LOCO-SIT-GETUP (not buildable today).** The stock's get-ups from sitting on the ground, a bed and furniture (`getup/fromSitOnGround_*`, `fromOnBed_*`, `fromSitOnFurniture*`) need the sit and lie states and their timed actions in ours; first a stock measurement (`ISSitOnGround` then a key), nothing to compare yet.

## 7. What is not measured

Real key events in our live client (1); zombie and object hits and hit-reaction knock-downs; a fall with an animal or a vehicle; sit and lie get-ups; sprint into walls and fences while loaded; hard falls of 2.5 levels and more with changing keys (the severe landing has no knock-down: QUESTIONS `sim.player.fall.severe.001`);
sneak and sprint-toggle options other than the default; every map but the start field and the five object kinds; aiming while turning (the aim agent's). Stock sessions had 1.6 times more hitches than needed because other agents shared the machine; scripts whose stock never ran clean (118 of 678) are left out and listed by `analyse.py`.

## 8. Fixes and the owner's fence report (implementer, 2026-11-16)

**The report** ("going over a fence while falling is buggy: I can get up quick if I hold a turn key like A or D (I was doing W into the fence and a trip); with W only it takes longer"), measured with `tests/oracle/traversal/stumble_keys.lua` (63 kept stumbles in one stock client start, raw rows `.local/golden/traversal/stumblekeys-a`, table by `tools/parity/turning_audit/stumble_report.py`; ours by the probe `animation/tests/stumble_get_up_keys.rs`). Fences: the low metal (chain link) and the low wooden one, edge north (keys W north-west, W+D north, D north-east) and edge west (W, W+A west, A south-west). Updates counted from the first update in the vault state; stock | ours before the fix | ours after:

| gait, keys | climb | get-up | control back | `isTurning` after control | turned while down, facing / body (degrees) |
|---|---|---|---|---|---|
| run, W alone or D alone | 38 / 36 / 37 | 37 / 37 / 37 | 75 / 73 / 74 | 16 / 0 / 16 | 45 / 44, ours before 45 / 85 |
| run, W+D (along the vault's axis) | 38 / 36 / 37 | 37 | 75 / 73 / 74 | 0 / 0 / 0 | 0 / 0 |
| run, W then A pressed at 5, 30 or 50 (west) | 38 / 36 / 37 | 37 | 75 / 73 / 74 | 32 / 0 / 32 | 45 / 44, ours before 90 / 129 |
| run, W then D pressed at 5, 30 or 50 (north) | 38 / 36 / 37 | 37 | 75 / 73 / 74 | 0 / 0 / 0 | 45 / 44, ours before 0 / 41 or 90 / 113 |
| sprint, W alone or D alone | 120 / 118 / 119 | 37 | 157 / 155 / 156 | 18 / 0 / 18 | 45 / 45, ours before 45 / 87 |
| sprint, W+D | 120 / 118 / 119 | 37 | 157 / 155 / 156 | 0 | 0 / 0 |
| sprint, W then A pressed at 5, 60, 100 or 135 | 120 / 118 / 119 | 37 | 157 / 155 / 156 | 33 to 35 / 0 / 35 | 45 / 45, ours before 90 / 132 |
| sprint, W then D | 120 / 118 / 119 | 37 | 157 / 155 / 156 | 0 | 45 / 45, ours before 0 / 42 or 90 / 125 |

So **the stock's get-up is the same length for every key set and every time a key is pressed** (the two exact numbers of the audit, 37 and 38/120, hold in all 63 trials); what the keys change is what happens **after** control returns: W alone is a 45 degree turn off the vault's axis (16 updates of `isTurning` before the run starts properly), W with A 90 degrees (32), W with D none. That is the owner's "quick with D". Ours before the fix had the right lengths and played the turn **during** the get-up (the body turned to the keys while the character lay and got up: 85 degrees with W alone, 129 with a key pressed in the get-up) and so had no turn after it. **Walk and sneak:** a plain walk and a sneak never vault a fence (0 of 46 and 0 of 20), a walk with the interact key held vaults clean (16 of 16, never a trip); the tall wooden and tall metal fences are not vaulted by a run or sprint. A trip over a fence is a run or a sprint in the stock.

| task | result | gate |
|---|---|---|
| LOCO-FALL-TURN-LOCK | done: `Locomotion.lying_down` (animation plugin: `knockeddown`, `getup`, `falldown`, `onground`) freezes the facing and the body in `player_turning.rs` and the gait variables in `player_gait.rs`; the climb keeps its own facing rule; spec PL-T7, TV28c | `animation/tests/stumble_get_up_keys.rs` (5 tests, run and sprint, both edges, every key set above), the wall fall on the real map equals the stock per update (`ob_tallwood_sprint_quarter`, body frozen at +1.553 until the get-up, then 0.045 an update) |
| LOCO-KNOCKDOWN-KEYS | done by the same freeze: 81 updates for run and sprint (was 53) | `fall_keys.rs` `a_knock_down_does_not_read_the_keys_pressed_inside_it` |
| LOCO-SPRINT-LOAD2 | done: `shown_walk_speed` (`logic/gait.rs`), spec PL-G4a; level 2 runs at 3.34 to 3.40 tile/s (stock; ours 3.3 to 3.45) | `animation/tests/sprint_at_heavy_load.rs`, `ld2_*` scripts: ours 12.63 against 12.70 tiles |
| LOCO-WALLHIT-METAL | done: the blocker kind `TallFence` (the tile flags `WallNTrans`, `WallWTrans`), D091 closed; the stock: tall metal never down (8 of 8), tall wooden down at 62, 62 and 50 updates (6 of 6 cardinal hits), a diagonal run at the wooden fence not down | `collision/tests/tall_fences.rs`, `wh_*` scripts in ours equal the stock for 8 of 9 (the ninth: QUESTIONS `sim.player.wallhit.gridline.001`) |
| LOCO-GETUP-VARIANTS | lead found, not fixed: a flag that the stock sets once (the first knock-down with no key held) and never clears decides 115 or 141 (sprint key) and, it seems, 28/29 or 37 (run key) for every later fall of the session; the 14 falls of the `variants` set show it; QUESTIONS `sim.player.getup.variant.001` | none yet |
| LOCO-MATRIX-TURNAUDIT | nothing to add to the generator: stumble and fall trials need the client script header (`traits`, `drop`, `load`: LOCO-LOAD-HEADER, queued) | the matrix: 914 compared, 747 match, 167 differ before and after, no scenario changed state (neutral build against this tree: 0 changes) |
