# Character movement speed, endurance use, and basic combat rules

Ledger ids: sim.movement.speedvars.001, sim.movement.speeds.001, sim.movement.endurance.001, sim.combat.config.001, sim.combat.crit.001, sim.combat.melee.001,
sim.combat.firearm.001, sim.combat.death.001          Tier: exact (speed variables, configuration, critical chance), statistical (melee damage, jams)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/movement-combat.md". Cases are run as in [oracle-capabilities](oracle-capabilities.md) and
[scenario-format](scenario-format.md); related: [body-skills](body-skills.md) (moodle levels, strength), [tunable-constants](tunable-constants.md)
(what a mod may change), [anti-cheat](../protocol/anti-cheat.md) and [simulation-ownership](../protocol/simulation-ownership.md) (what the dedicated
server accepts from clients), [corpses](../save/corpses.md) (the dead-body record).

Written by a spec writer who read the decompiled source (class E) to find the rules and then reproduced them with the oracle where the oracle can reach
them. Every rule says how it is known: **measured** (the oracle, with counts), **data** (item scripts or other install data) or **source only** (read
and not reproduced; treat as `unconfirmed` until a client run or a better probe exists). What the dedicated server cannot show is listed in "Needs the
client" and in `spec/QUESTIONS.md`.

## Behaviour

A player character moves by animation: the client plays a walking, running or sprinting clip whose playback speed is one of three numbers (the walk,
run and injury variables below), and the distance covered per second is the clip's own travel per second times that number. The numbers depend on the
character's state and are computed by the character's update. In a server game the client reports its position to the server about every 0.2 to 0.8 s
and the server accepts it if the speed it measures is at most 20 tiles per second; the server never moves a player itself. The same update also
computes, on the server, the numbers it sends to every client every 2 s (packet 170: idle, strafe, walk injury, walk speed, run speed).

A melee swing is decided on the attacker's client (what is in reach, whether the swing hits, whether it is critical) and reported to the server; for
a zombie target the server accepts the damage the client claims if it lies between 0 and 200 and otherwise rolls its own; for a player target the
server decides. The numbers that shape a swing (critical chance, damage modifiers, jam chance) are functions of the attacker's state and the weapon
and are the subject of the rules below.

## Inputs

The character's moodle levels (endurance, heavy load, panic, stress, tired), traits (adrenaline junkie, athletic, overweight, asthmatic, strong, weak,
marksman), skills (Sprinting, Nimble, Strength, Aiming, and the weapon skills), worn shoes and bags, injuries of the body parts, the carried weight,
the weapon item (script data: damage range, critical chance, range, condition, two-handed), the target's kind, sandbox options (`ZombieLore.Toughness`,
`FirearmJamMultiplier`) and the combat configuration (rule C1).

## Rules: movement speed variables (measured)

The scenario player (oracle-capabilities O6) runs the same local update a client runs for its own player; after one update the variables are set. All
values below were read with `getVariableFloat("WalkSpeed"|"RunSpeed"|"WalkInjury")` and `calculateBaseSpeed()`. Cases: `tests/sim/cases/move/`
(**374 cases, 0 differ** from the model `tests/oracle/sim/model_move.py`, checker `check_move.py`; single-precision accumulation is within 3e-5, the
case key `tol`). Placement indoors (outdoors, wet ground and sand change the base speed: V1, source only). A script cannot make the scenario player
run or sprint (its update takes the running flag from the keyboard state and clears it), so the walk variable is read for the walking state and the run
variable is read as it is computed for running; the sprint state uses the same run variable.

- **V1 Base speed** `B = (0.8 - 0.15 E - 0.15 H [+ adrenaline] - 0.1 T + 0.05 Tb - pain term) * (1 - |1 - F| / 2)`.
  `E` is the endurance moodle level (0 to 4) and `H` the heavy-load level (0 to 4); `T` is the number of the four parts Torso_Upper, Torso_Lower, Head and
  Neck that have an injury (scratch, cut, burn, bite or fracture time above 0, a bullet, a deep-wound flag) and `Tb` the number of those that are
  bandaged (each adds 0.05 whether or not it is injured). The pain term applies to the added pain of the left upper leg only, `(pain - 20) / 100` when the
  pain is above 20 (other parts' added pain does nothing: 5 parts x 6 values, 30 cases). `F` is the shoe-and-bag factor (V3, V4). Adrenaline: V8.
  **Heavy load level** from the carried weight `W` against the carrying limit `L` (6 for a new character, body-skills S1): level 0 for `W <= L`, 1 above,
  2 from `1.25 L`, 3 from `1.5 L`, 4 from `1.75 L` (19 weights from 0 to 30 and four with endurance: 6 and 6.1 give 0 and 1, 7.4 and 7.5 give 1 and 2,
  8.9 and 9 give 2 and 3, 10.4 and 10.5 give 3 and 4; the thresholds on the 0.5 and 0.25 steps are seen exactly because the weights are exact in
  single precision). **Endurance level** from the statistic: 1 at or below 0.75, 2 at or below 0.5, 3 at or below 0.25, 4 at or below 0.1 (18 values; the
  body-skills table gave the thresholds, this fixes "at or below"). Both levels are those of the previous update: the case runs three updates.
  Cases: endurance 36, load 23.
- **V2 Walk and run variables.** `injury` is V6. Walk `W = B * S` when `|injury| <= 0.1` and `W = B` otherwise (an injured leg drops the shoe factor `S`,
  so a character with bare feet and a foot wound walks faster than without the wound: quirk candidate); then `min(1, .)`. Run
  `R = (B - 0.15) * F + Sprinting / 20 - |injury| / 1.5`, then `min(1, .)`. Neither has a lower limit: with endurance level 3 and heavy load level 4 the
  variables read -0.25 and -0.4 (cases `load_endurance`), and a fractured foot gives a negative run variable (-0.017 to -0.165 measured); what the
  client does with a negative playback speed is not known (needs the client). `Sprinting` is the skill level (0 to 10): run goes from 0.5015 to 1.0
  (11 levels x 2 shoe states, 22 cases). Examples (no shoes, healthy, all moodles 0): base 0.74, walk 0.629, run 0.5015; with shoes: 0.8, 0.8, 0.65.
- **V3 Shoes.** The shoe factor starts at 1; with nothing on the Shoes location, or a shoe item of condition 0, it is multiplied by 0.85 (3 cases:
  none, good, ruined). The scenario player starts without shoes, so every earlier base-speed example in this file has the 0.85. Worn clothing other
  than shoes and bags does not change it (the clothing run-speed fields of the item scripts are not used by the update: source only).
- **V4 Bags.** `F = shoe factor + sum over worn bags of (r - 1) * (1 + c / (2 k))`, `r` the bag's `RunSpeedModifier` (item script, data: Alice pack 0.94,
  duffel 0.95, school bag 0.97, big hiking bag 0.95, fanny pack 0.98, satchel 0.99, shotgun bag and money bag 0.95), `c` the weight inside and `k` the
  bag's capacity (28, 18, 15, 22, 1, 12, 18, 18). A bag in either hand counts like a worn one (source only). 48 cases: 8 bags x contents 0, 2 and 6 weight units x
  2 shoe states.
- **V5 Torso, head and neck injuries** lower `B` by 0.1 each (counted in V1); arm and hand injuries do not change the speed variables (they slow the
  swing: C6). 58 cases.
- **V6 Walk injury variable.** For each of the seven lower-body parts in the order Groin, UpperLeg_L, UpperLeg_R, LowerLeg_L, LowerLeg_R, Foot_L,
  Foot_R, the part's slowing value is added alternately to two totals (the odd positions to the first total, the even to the second); the variable is the
  sum of both, **negative when the first total is larger** (so a wound on the right foot reads -x and one on the left foot +x: the two totals are
  mislabelled sides; quirk candidate). A part's slowing value: a bullet gives 1; otherwise, if the part has a scratch time above 2, a cut time above 5, a
  burn, deep-wound, bite or fracture time above 0 or a splint, it is `scratch/a + cut/b + burn/c + deep/d + bite/20`, halved when bandaged, where the
  divisors of the part come from the **measured table** (scratch, cut, burn, deep wound): hands and forearms 85, 95, 45, 60; upper arms 65, 75, 35, 40;
  groin, upper legs and lower legs 45, 55, 15, 20; feet 35, 45, 10, 15; torso, head and neck 0 (they are not in the loop). A deep-wound time between 0
  and 3 is raised to 3 by the first update (probe m4: 0.5, 1 and 2 all read 3). A foot, in addition, starts from 1 when it has a burn above 5, a stitch
  time, a bite, a deep-wound flag, a splint, a fracture or glass (0.7 when stitched, times 0.7 when bandaged) and then adds the time terms. A fracture
  replaces the value by 0.4 (fracture time up to 10), 0.7 (above 10) or 1.0 (above 20), minus 0.2 and minus `min(splint factor / 10, 0.8)` when splinted,
  not below 0. 130 leg cases (7 parts x 16 injury kinds, bandaged and splinted variants, two-part combinations), 0 differ.
- **V7 Added pain falls by 0.005 times the update multiplier at every update** (0.0225 at 4.5: 3 updates took 0.0675; the variables are computed
  before the decrease of the update that sets them, the later read of the base speed sees one more). 30 cases.
- **V8 Adrenaline junkie** with panic moodle level 3 or higher (panic statistic above 65, the level thresholds of body-skills M1 being 6, 30, 65 and 80):
  `B` gains `(P + 1) / 20` before the factor, `P` the panic level: no gain at panic 31 and 50 (level 2), +0.2 at panic 66 and 70 (level 3) and +0.25 at
  panic 85 and 95 (level 4); 20 cases: trait on and off x panic 0 to 95, 0 differ. (Corrected 2026-11-06: the first text of this rule said "above 30" and
  gave panic 31 and 66 as the examples of +0.2 and +0.25; the cases show level 3 begins above 65, QUESTIONS sim.movement.adrenaline.002.) Panic level 4 also
  raises a separate `getMoveSpeed` value (source only). Panic without the trait changes nothing here.
- **V9 Combinations** (4 cases) equal the product of the single rules.
- **V10 Thermoregulator and trees.** The movement modifier of the body's thermoregulator is exactly 1 for the scenario player (read once); wet ground
  (outdoors, `0.25 * wetness`), sand (-0.05) and standing in a tree (a factor on both variables) are source only. In a tutorial the run variable is at
  least 1 (source only).
- **V11 Strafing and aiming.** While the player aims (the aim key or the right mouse button held, any hands; [player-aiming](player-aiming.md) AIM-A) the client also writes a strafe variable
  `max(min(0.9 + Nimble / 10, 1.5) * min(2.5 * v, 1), 0.48) * 0.8` with `v` the walk variable (the run variable when the run key is down); it is the speed scale of the strafe clips and it is not written when the player
  does not aim (it keeps its last value). 0.72 for the scenario player in every aim stretch (walk 0.65 or 0.5 read at the time, run 0.5 to 0.65: both give min(2.5 v, 1) = 1). Measured as a variable in the stock (golden
  `clean-20261105T080005Z-f14431`, 16 aim stretches: `StrafeSpeed` 0.72, `DeltaX`/`DeltaY` the move direction in the body's frame); the Nimble and load terms are source only until the `nimble` and `load` parts of the aiming grid are read
  (player-aiming AIM-S2). **There is no 0.7 aim factor and no Nimble factor on the step: the "movement multiplier" of the player update that holds them is discarded (player-locomotion PL-V7).**
- **V12 Idle variable** (the animation speed while standing) is `0.01 + 0.25 E`: measured 0.01, 0.26, 0.51, 0.76, 1.01 for the five endurance levels.

## Rules: who moves the character and how far per second (observed; needs the client)

- **M1 The server never moves a player.** The scenario player's position did not change over 5 updates with a forward direction set and the moving flag
  set (probe m1): the displacement comes from the client's animation. The server takes the reported position and checks only its measured speed
  against 20 tiles per second ([anti-cheat](../protocol/anti-cheat.md) S1 to S3). Per-update displacement and the 60 Hz client against the server's
  10 Hz updates therefore cannot be measured here.
- **M2 What a stock client did** (capture cap12, one scripted keyboard walk of 156 position packets, WalkSpeed 0.8 shown in packet 170 and 13):
  the packet speed field was 2.18 in all walking packets and 0 when standing; over 5 walking stretches of 4 or more packets the straight-line rate was
  1.04 to 1.30 tiles per second (mean 1.10 over 52 s). The pauses of a keyboard walk are inside these stretches, so this is a lower bound, not the
  walking speed. **Unconfirmed**; the speeds of walk, run, sprint and sneak in tiles per second, and the clip travel they scale, need a client run with a
  straight corridor (`tools/oracle/client_rates.py` and the `pzr_rates` client mod exist; the client lock was held by another agent in this session). **Superseded 2026-11-05 by client-rates G1 to G9 and summarised in M4 below** (walk 2.168, run 4.219, sprint 5.273 tiles per second; the 1.04 to 1.30 of this capture was the walk with pauses, as the text above says).
- **M3 Update rates.** The client sends its player update every 0.4 s standing and 0.2 s walking in the bot; the stock client's median was 0.40 s (min
  0.09, max 0.81, packets-first-set P1.1). The server applies each at once. The rate of the client's own movement update is the frame rate with the
  multiplier of [frame-time-multiplier](../time/frame-time-multiplier.md) M3 (30 times the frame time).

- **M4 Speeds in tiles per second, the numbers the engine needs (added 2026-11-07, spec writer, camera pass; SUPERSEDES the lower bound of M2, which stays above as the record of the first look).**
  The stock client's measured speeds are in [client-rates](client-rates.md) G1 to G9 (real key presses, 60 updates per second, open grass, shoes off or on, all moodles and injuries at neutral, endurance 4 and no load);
  this rule collects them in one place and adds an independent confirmation from the camera traces. Neutral variables: walk 0.8, run 0.65, idle 0.01 (V2, V12).

  | Movement | Tiles per second | Source |
  |---|---|---|
  | Walk (WASD, the four screen directions and the diagonals) | 2.168 (step 0.036133 per update at 60 Hz); direction changes it by at most 1.3 percent (2.154 to 2.196) | client-rates G2, G3 |
  | Run (Shift) | 4.219 after the start-up curve of about 50 updates (overshoot to 4.92 at update 50) | G2, G4 |
  | Sprint (Alt) | 5.273 after about 40 updates | G2, G4 |
  | Sneak (C toggles), walk keys | 1.641 | G7 |
  | Sneak, run key (the sprint key plays the same run) | 2.989 | G7 |
  | Aiming (aim key or right mouse button, bare hands), moving toward the facing or directly away from it ("backwards") | 0.994 (0.92 to 0.99 within 25 degrees of it); the run key changes nothing; **not** the walk speed | G5, player-aiming AIM-S6 |
  | Aiming, 45 or 135 degrees off the facing | 0.938 | player-aiming AIM-S6 |
  | Aiming, moving across the facing ("strafing", left or right) | 0.746 | G5, player-aiming AIM-S6 |
  | Bushes (walking) | about 0.76 (35 percent of the walk) | G8 |
  | Stairs, from a standing start: walk / run / sprint down / sneak | 1.50 / 2.86 / 4.62 / 0.93 | client-rates O3 |

  The speed is the same at 30, 60 and 144 updates per second; one update moves the player by `speed * frame multiplier / 30` (G1). The camera suite (`tests/oracle/camera/check_speeds.py`, legs `f_*` of
  `follow.lua`, steady medians): walk north 2.169, run north 4.236, sprint north 5.263 tiles per second (client-rates G2: 2.168, 4.219, 5.273; all within 0.4 percent; medians of 14, 10 and 10 samples of 10 updates, run `camsuite3`), walk east 2.164 (the bush stretch slows the east legs of run and sprint, G8). **The two sneak legs did not reproduce G7**: 1.813 and 3.334 against 1.641 and 2.989 (10.5 percent high; the suite did not log the sneaking flag or the variables: QUESTIONS render.camera.sneak.001), so the sneak rows above stay G7's until that is settled. The engine's stand-in of 1.6 squares per second (D048) is replaced by the walk row and the gait rows of this table; the client's player must also move
  by the start-up curves of G4 (a held key does not reach its speed at once). Backwards and strafing exist only while aiming (without the aim key or the right mouse button the character turns toward the walking direction and moves at the walk or run line: [player-aiming](player-aiming.md) AIM-F1).
  Source: oracle; no class E reading was needed for this rule.

## Rules: endurance (source only; the scenario player cannot move)

The scenario player's endurance did not change over updates (body-skills B6; again at 12 values from 0 to 1 after three updates, probe m2): neither
the cost nor the recovery of the source was reached, and the reason was not found (the source adds the recovery when the moving flag is off). The
rules below were read in the source and are **unconfirmed** until a moving player can be driven (QUESTIONS sim.movement.endurance.001: the bot's own
server player is such a subject):

- **E1 Running and sprinting cost** `runningEnduranceReduce` (or `sprintingEnduranceReduce` for a sprint or a dragged corpse; both table keys of
  `ZomboidGlobals`, copied once at start-up, tunable-constants T2) `* d * 0.5 * a * m * h * s` per update, with `d = 1.4` (overweight 2.9, athletic
  0.8) times 2.3 times two body factors (pacing and hyperthermia, 1 for a normal body), `a` 0.7 (asthmatic 1.0), `m` the update multiplier, `h` 1 at
  heavy-load level 0 and 1.5, 1.9, 2.3, 2.8 for levels 1 to 4, `s` 1.5 while sneaking.
- **E2 Walking with a heavy load** (level 3 or more) costs `runningEnduranceReduce * d' * 0.5 * a * s * m * h' / 2` with `d' = 3.0` times the base
  (1.4, 2.9, 0.8) and `h'` 1.5, 1.9, 2.3, 2.8 for levels 2 to 4 (level 3 and 4 only are reachable: the branch needs level above 2).
- **E3 Recovery standing still** (moving flag off, heavy load level 0 or 1): `+ imobileEnduranceIncrease * R * rec * (1 - 0.85 fatigue) * m` per update, `R`
  the sandbox endurance-regeneration multiplier, `rec` a recovery factor of the character; sitting or in a vehicle: the sitting multiplier times
  `(1 - 0.8 fatigue)`. Walking slowly (not running) adds a quarter of the standing rate times `(1 - fatigue)` while the endurance level is below 2 and the
  load level is 0 or 1; at endurance level 2 or more walking costs `runningEnduranceReduce / 7` per update (times the sneak factor).
- **E4 A melee swing costs endurance** after the hit, in the server's copy of the attacker too: `(weight * 0.28 * wA * wB * wC * 0.3 + twoHandPenalty) * 0.04`
  times `min(damage dealt / max damage, 1)` (1 when the damage is 0, 0.2 for a close kill), doubled for a floor shove; here `wA`, `wB` and `wC` are
  the weapon's and the character's fatigue modifiers and the weapon's endurance modifier. The constants are the combat configuration keys
  `ENDURANCE_LOSS_*` (C1); the weights, modifiers and the per-update multiplier are not yet reproduced.

## Rules: combat configuration (measured)

- **C1 Sixty named numbers are readable and writable by Lua** through `getCombatConfig():get(key)` and `:set(key, value)` with the keys of
  `CombatConfigKey` (the member names are the interface). Each has a default, a minimum and a maximum, and a `set` outside the range is clamped to it.
  The table (60 rows, category, default, minimum, maximum) is `spec/data/combat-config.tsv`; the cases `combat.config.*` (60) read the default, set 1e6 and
  read the maximum, set -1e6 and read the minimum, then restore the default. **Compatibility duty:** the rules below read these values at the moment
  they run (no start-up copy was found), so a mod that sets a key changes every later swing; the engine must keep the configuration object and read it
  live (not measured as a timing; source only: each use calls the getter). Families: general damage multipliers (weapon base 0.3 + 0.1 per
  weapon level, received damage 0.4 for players and 1.5 for others, head hit 3.0, leg hit 0.05, critical from behind 30, default 5), firearm hit
  chance terms (point-blank distance 3.5, optimal range bonus 15, minimum chance 5, maximum 100, start maximum 95, moving 5, running 15, sprinting 25,
  panic, stress, tired, endurance, drunk, wind, rain, fog, low light, marksman 20, arm pain 0.1, recoil), melee (global melee damage reduction 0.15,
  one-handed two-handed weapon 0.5, the endurance-loss constants of E4), ballistics (controller distance 2.75). The values are the defaults of the
  table; see the file for each.


## Rules: collision of squares (measured, static world)

Counts from one scan of 21,526 edges between neighbouring squares on level 0 around the bot (91 by 91 squares; probe m5, run
`.local/golden/sim/m6/20261105T044057Z-274bea`); an edge is a pair of side-neighbouring squares and a direction. The queries are methods of the square.

- **W1 An edge blocks walking exactly when it carries a wall piece, a window or a closed door.** Of 21,526 edges, 1,104 were blocked, and every blocked edge
  had at least one of: a wall on the edge (1,004), a window (58), a closed door (44; 2 of them also have a wall piece). All 20,422 unblocked edges had none of the
  three. An open door is not blocking (4 edges). The reachability query is the exact inverse of the blocked query (all 21,526).
- **W2 A solid object does not block through the edge query.** 145 unblocked edges lead into a square with a solid object (a tree, furniture): the edge rule
  does not refuse them. The "is the square free" test is false for the target of all 163 edges whose target square has a solid object (145 unblocked, 18 blocked)
  and for 365 more unblocked edges whose target has no solid object but is not free (something else stands there); the character's collision uses that test separately.
  The two tests must both exist.
- **W3 Climbable edges.** Every window edge is hoppable (58 of 58: the character can climb through the window frame, open or not blocked by a barricade
  being a separate matter, source only); 610 of the 1,004 wall edges are hoppable (low walls and fences: climb over), 394 are not; closed doors alone are not
  hoppable (42 of 42 edges with no wall piece). Climbing mechanics (time, fail chance, animation) and what blocks a climb are client-side (QUESTIONS sim.movement.collision.001).
- **W5 Per-edge check (2026-11-06; probe `tests/oracle/combat_wave/probes/m7_edges_list.lua`, run combatw_b2: 1,936 edges of two 22 x 22 squares areas, east and south neighbours, checker `tests/oracle/sim/check_edges.py`, 0 differ).** Blocked is exactly `wall or window or closed door`, and it is symmetric (the back query gives the same); an open door
  edge is not blocked (3 edges); reachability is the exact inverse of blocked; every window edge (23) is hoppable and a closed door alone is not (15 closed doors; those with a wall piece are listed as walls); 68 of 194 wall edges are hoppable. A square is **not free exactly when it is solid or holds an object with the tile property
  `BlocksPlacement`** (all 156 of those squares also have `IsMoveAble`: furniture, counters, sinks, cookers, tables, shelves, seating; 24 solid squares; 1,756 free); this is the "not free but no solid object" group of W2, answering QUESTIONS sim.movement.collision.002.
- **W4 Not covered:** other characters and vehicles as obstacles, pushable furniture, stairs (none in the scanned area), levels above 0, sloped surfaces,
  and how a moving character slides along an edge. The server has no collision for a player's own walk (the client decides, the server checks only the
  20 tiles per second speed limit).

## Rules: melee (partly measured)

- **C2 Damage roll against a zombie, as the server rolls it.** A hit report against a zombie carries a damage claimed by the attacker's client; the server accepts it between 0
  and 200 and rolls its own otherwise (simulation-ownership D1, D2), and the zombie's health falls by 0.15 times the relayed damage. This rule measures the server's roll
  with claims of 250. The relayed number is `U(min, max) * weapon damage modifier * strength modifier * 2 * (0.3 + 0.1 * weapon level) * 1.5 * distance factor`, then the moodle, panic, stress and
  worn-item terms below, measured by its parts:
  1. **Weapon range** `min` and `max` are the weapon script's MinDamage and MaxDamage (data: bat 0.8 to 1.1, axe 0.8 to 2.0, crowbar 0.6 to 1.15, kitchen
     knife 0.3 to 0.7, machete 2.0 to 3.0, sledgehammer 2.0 to 3.0). Measured mean relayed damage, divided by the distance factor (item 4), at attacker
     skills 0 and Strength 5 and no worn items on the zombie: bat 0.947 (n 150), axe 1.608 (30), machete 2.511 (30), sledgehammer both hands 2.531 (30),
     kitchen knife 0.476 (19 of 30 swings were relayed; the other 11 were rejected by the attack-rate check, see C5). The
     source's chain (uniform in the range, times 2 for the first hit of a swing, times 0.3 + 0.1 per weapon level, times 1.5 for a non-player target) predicts
     0.855, 1.26, 2.25, 2.25 and 0.45; the measured means are 1.11, 1.28, 1.12, 1.12 and 1.06 times those, and the spread is wider than the chain gives
     (standard deviation 0.31 for the bat against 0.16 predicted): **explained 2026-11-06** ([combat-hit](combat-hit.md) H1 and "The damage a hit report carries": the relayed number is
     exactly `D x (2 x distance / reach) x (0.3 + 0.1 x weapon level) x 1.5 x F`, with `F` 1 when the zombie faces the attacker and 1.5 otherwise, so the constant 1.5 of this chain was a mean that hid a two-valued factor; 1,417 relayed hits, ratio 1.0000, spread 0).
  2. **Weapon skill.** With all weapon skills at level L the mean for the bat is 0.947, 1.737, 3.264 and 4.391 at L 0, 3, 7, 10 (30 swings each): ratios 1.83,
     3.45, 4.64 against the source's `(0.3 + 0.1 * weapon level) * weapon damage modifier` with weapon level = skill - 1 for one skill (0.3, 0.5, 0.9, 1.2) and damage mod
     1.1 for levels 3 to 6, 1.2 from 7 (1.83, 3.6, 4.8). The weapon skill used is the one of the weapon's category (axe, blunt, long blade, small blade,
     small blunt, spear); `getWeaponLevel()` reads skill - 1 for every melee category but the axe, which reads the skill itself ([combat-hit](combat-hit.md) W1: 408 weapons, 0 differ; answers QUESTIONS sim.combat.melee.003), 0 at skill 0.
  3. **Strength** multiplies by 0.75 at 0, 0.8, 0.85, 0.9, 0.95, 1.0, 1.05, 1.1, 1.15, 1.2, 1.25 at 1 to 10 (source). Measured bat means 0.675, 0.853, 0.947,
     1.079, 1.165 at Strength 1, 3, 5, 8, 10: ratios to 5 are 0.71, 0.90, 1, 1.14, 1.23 (expected 0.8, 0.9, 1, 1.15, 1.25).
  4. **Distance factor** `2 * distance / reach` (reach is the weapon's MaxRange: bat 1.25, axe 1.2, machete 1.23, knife 0.9, sledgehammer 1.35), replaced by 1
     when it is below 0.3. The relayed bat means were 1.54, 2.94, 5.09 and 5.62 for zombies placed 1, 2, 3 and 4 tiles away (the real distances, measured for each zombie, varied by
     about half a tile); divided by the factor the four means are 0.947, 0.923, 1.064 and 0.853, flat within the noise (standard error 0.06 each), so the factor is right. The
     server's weapon-range check lets a report through up to 5 tiles beyond the reach ([anti-cheat](../protocol/anti-cheat.md) H2): a real client's hits come from inside the reach,
     where the factor is at most about 2.
  5. **Attacker moodles.** Endurance level 1, 2, 3, 4 multiplies by 0.5, 0.2, 0.1, 0.05 (measured bat means 0.473, 0.219, 0.091, 0.047 against 0.947: ratios
     0.50, 0.23, 0.10, 0.05; the endurance stat was set to 0.7, 0.4, 0.2, 0.05 before each swing); the Tired level multiplies likewise (source only); panic
     and stress levels above 1 subtract 0.1 per level before the multipliers (measured bat means 0.834 at panic level 2 and 0.864 at stress level 2: lower by 0.11 and 0.08
     in absolute terms, which fits a subtraction of 0.2 times the later factors); arm pain above 10 divides (source only).
  6. **Zombie's worn items** reduce the damage by a defense percentage per body part (`damage * |1 - defense / 100|`, the defense is clothing defense times the
     sandbox factor, at most `ZombieLore` max defense). The zombies spawned by the oracle wore nothing (worn count 0 in all batches), so this rule is
     source only.
  7. **A head hit multiplies by 3** and a leg hit by 0.05 (combat configuration, C1) when the report says head or leg; the oracle's reports did not.
  8. **Two-handed weapon in one hand** halves the damage (configuration key 0.5) and lowers the critical chance (C3).
  Sample total: 22 batches of 30 swings, 649 relayed damages (11 rejected) (`.local/golden/ownership/20261105T043415Z-2397a4`, phase `meleerange` of `tests/oracle/ownership/combat_run.py`,
  debug server so that no check kicks; an earlier run `20261105T042713Z-273574`, phase `meleedmg`, is not used for rules because its attacker accumulated load and
  fatigue between batches).
- **C2b Zombie health.** A zombie made by the server's spawn call starts at health 1.0 and loses 0.15 per point of relayed damage (D1); a zombie made in a
  script with the object constructor has a random health (2.03 read once; unconfirmed). Death at health 0 or below (source: also from the hit count for
  a stagger). Knockdown and stagger are decided by the zombie's owner client (Z2) and are not observable on the server.
- **C3 Critical chance of a melee swing** (`calculateCritChance(target)`, an integer percent; **measured, 70 cases, 0 differ**: `model_combat.py` `crit_reads`).
  `c = script chance`; if the weapon is two-handed and not held in both hands `c -= c / 3`; with the charge below 2 (a fresh swing) `c -= c / 5`;
  `c += 3 * skill` where skill is the level of the weapon's category (axe, long blade, spear, small blade, small blunt, otherwise blunt); then `c -= 5 * endurance level
  + 5 * heavy-load level + 1.3 * panic level`; a zombie target with `ZombieLore.Toughness` 1 gives -6 and 3 gives +6 (2 and 4 give 0); the result is clamped to 10 through 90
  and truncated to an integer. A weapon marked always-knockdown (sledgehammer) gives 100. Script chances (data): bat 40, axe 20, crowbar 20, machete 20, kitchen
  knife 25, sledgehammer 20 (but always knockdown). Examples: bat at skill 0 reads 21, at 10 reads 51; axe at skill 0 reads 10 (clamped), at 10 reads 40.
  Source only on top of this: being behind a zombie that has no target adds 30 (5 otherwise); a thrown or shoved swing uses 35 minus 5 per endurance and load level
  minus 1.3 per panic level plus 2 per Strength level; the roll itself (`random 0..99 below c`) is the client's; a critical hit multiplies the damage by the larger of 2
  and the weapon's critical multiplier.
- **C4 Melee hit chance.** A melee swing has no hit roll: if the zombie is in the swing's reach and angle the hit is on (source: the chance of a
  non-ranged weapon is the maximum of the configuration, 100); only the reach and cone test, done on the client, decide. Not measurable on the server.
- **C5 Swing rate as the server sees it.** The server rejects a melee report that arrives less than about 400 ms after the previous one ("attack rate is too high", limit
  2 per check; source: 400 ms for melee, 150 ms for a single shot and 15 ms for automatic fire, counting the hits a weapon can land per swing). Measured: 660 melee reports sent
  0.4 s apart by the bot (the sleep plus the send, so the arrival spacing jitters around the limit): 649 were accepted and 11 rejected. The rejections are 10 "attack rate is too high"
  and 1 "cooldown" log lines (counters up to 10/2 on the debug server, which does not kick); 21 batches had 30 of 30 accepted and the knife batch 19 of 30, so all
  11 fell in one batch where the arrival spacing happened to dip under the limit. This fits a limit at the source's 400 ms but is **not a threshold measurement** (the
  spacing at arrival was not logged); anti-cheat H4's earlier runs (0.1 to 1.0 s apart, one hit per report) did not find it. The swing duration is `combat speed` (calculateCombatSpeed, exposed): `0.8 * base speed` of the weapon, times
  0.77 for a two-handed weapon not in both hands, times the chop-tree speed for an axe, minus 0.07 per endurance and per heavy-load level, plus 0.03 per weapon
  level and 0.02 per Fitness level, times a random 1.1 to 1.2, times clothing and arm-injury factors, clamped to 0.8 through 1.6 (source only, never read).
- **C6 Weapon condition loss and arm injury** (condition lowers with a chance of one in a script number, `ConditionLowerChanceOneIn` bat 20, axe 35, crowbar
  70, kitchen knife 2, machete 25, sledgehammer 40; sharpness and head condition for bladed weapons) were not measured: the check is on the client's swing.
  Arm injuries slow the swing through the arm-injury speed modifier (not measured).

## Rules: firearms

- **F1 Jam chance** (`checkJam(player, racking)` of a firearm, **measured, 49 cases x 4,000 draws = 196,000 draws, 0 differ at 5 sigma**): with `j` = the weapon's
  JamGunChance (data: pistol 1, shotgun 2, hunting rifle 1, assault rifle 1, revolver 0) times the sandbox `FirearmJamMultiplier`, `k` = maximum condition,
  `n` = current condition: `chance = (j + limp + (k - n) / (8 * n / k)) / 100`, `limp` = 0.5 when not racking and the weapon does not eject by hand and
  (Aiming below 3 and Strength below 5, or Aiming below 5 and Strength below 3), else 0; a draw below `chance` jams the weapon. A weapon with `j` 0 never jams. At
  full condition and no limp: 1 percent (pistol), 2 percent (shotgun); at condition 1 of 10: 12.25 percent (pistol, racking, measured 11.9 percent). Multiplier
  1 to 5 at condition 6: 1.83, 2.83, 3.83, 4.83, 5.83 percent, measured 1.50, 2.65, 3.43, 4.52, 5.27 (within 1.6 sigma).
- **F2 Hit chance of a ranged attack** (source only; a bot cannot show it for zombies, which are rolled on the attacker's client; against a player the server rolls
  it: QUESTIONS sim.combat.hit.001). Start `h = min(weapon hit chance, 95) + aimingPerkModifier * Aiming`. Then, for ranged weapons, `h += max(sightless, sights)` where the sightless
  term is `(3.5 - d)/3.5 * 40` below 3.5 tiles (twice that against a prone target) and `(3.5 - d) * (15 + (3.5 - d) * -0.7)` beyond, minus an aim-delay penalty that grows with
  the distance; the sights term is a bell curve `15 * exp(-(d - mid)^2 / (2 * ((max - min)/7))^2)` inside the sight range, and falls by `(d - max) * (4 + (d - max) * 0.3)` outside; moving of
  the target subtracts 5 (walk), 15 (run) or 25 (sprint); Marksman adds 20; penalties for the shooter's panic, stress, tiredness, endurance and drunk levels
  (4 and 0.5 per metre, 4 and 0.5, 2.5, 2.5, 4 and 0.5), arm pain 0.1 per point, weather (wind, rain, fog, low light below 0.75) and the time moved
  (`time spent moving * (1 - (Aiming + Nimble)/40)`, scaled by distance) are subtracted; the sum is truncated and clamped to 5 through 100. All the named numbers are in the
  combat configuration (spec/data/combat-config.tsv). The ammunition use (one round per shot, the server spends it: anti-cheat H3, 6 rounds became 5) and the noise radius
  of a shot (weapon `SoundRadius`, sandbox `FirearmNoiseMultiplier`) were not measured.
- **F1b Which guns lose the clumsy term (2026-11-06, [combat-hit](combat-hit.md)).** The 0.5 percent does not apply to a firearm whose script has `ManuallyRemoveSpentRounds = true` (the revolvers), nor when racking; 7 cases of 25,000 draws, 0 differ at 5 sigma.
- **F3b Ranged critical chance (2026-11-06, [combat-hit](combat-hit.md) "Ranged critical chance")**: the full formula by distance, Aiming, Marksman and panic (382 cases, 0 differ) replaces the linear point-blank reading below.
- **F3 Live configuration** (2 cases): setting the configuration key `POINT_BLANK_TO_HIT_MAXIMUM_BONUS` from 40 to 10 or 0 lowers a pistol's critical chance at once
  and restoring it restores the value: the rules read the configuration object each time.

## Rules: death and the corpse (not measured)

A character is dead when its health reaches 0; a zombie also dies by hit count and by fire. The body record is in [corpses](../save/corpses.md) (K1 to K9). What the
death starts (the death events, the transfer of the inventory to the body, the corpse square, the zombie that a bitten player becomes, the disconnect of a dead player on the
server) was not measured in this pass: QUESTIONS sim.combat.death.001.

## Needs the client

1. Tiles per second for each gait and the clip travel scale (QUESTIONS sim.movement.tiles.001); turn rate; the effect of a negative speed variable; the 60 Hz client against
   the 10 Hz server (the per-frame displacement).
2. Melee reach and cone, hit roll, knockdown, stagger, the swing duration and the attack events; firearm shots at zombies; the climbing and falling animations and their damage
   (the fall thresholds read in the source are 0.35 height to start falling, 0.5 no damage, 1.5 hard, 2.5 severe, 3.5 lethal, damage multipliers 115 and 55: **unconfirmed**).
3. Endurance cost while moving (the bot-driven alternative is in QUESTIONS sim.movement.endurance.001).

## Ranges and edge cases

Speed variables are not clamped below (negative values read); the walk variable and run variable are clamped to 1 above. A repeated update gives the same variables (the
only drift is the pain decay of V7). The critical chance cases use a fresh `IsoZombie` object that is not in the world (its square is nil); the chance reads the
zombie's position only for ranged weapons.

## Randomness

C2 and F1 are statistical; C3, V1 to V12, W1 to W4 and C1 are exact. The Java random generators cannot be pinned (oracle-capabilities O2); the jam rule is a distribution
with 4,000 draws per case, the melee roll was measured as batches of 30 with the server's own roll.

## Lua-visible API

`IsoPlayer:calculateBaseSpeed/getVariableFloat/getRunSpeedModifier/getMaxWeight/getMoodles/calculateCritChance/getWeaponLevel/setPrimaryHandItem/setSecondaryHandItem/setPerkLevelDebug/updateSpeedModifiers/setWornItem/getBodyDamage`,
`BodyDamage:getBodyPart`, `BodyPart:setScratchTime/setCutTime/setBurnTime/setDeepWoundTime/setBiteTime/setFractureTime/setStitchTime/setAdditionalPain/setSplint/setSplintFactor/setDeepWounded/setHaveGlass/setHaveBullet/setBandaged/getScratchSpeedModifier`,
`HandWeapon:getCriticalChance/isTwoHandWeapon/isAlwaysKnockdown/checkJam/getJamGunChance/setJammed/getConditionMax/setCondition`, `getCombatConfig()`, `CombatConfig:get/set`,
`CombatConfigKey.*`, `IsoZombie.new`, `IsoGridSquare:isBlockedTo/isWindowTo/isDoorTo/isDoorBlockedTo/isHoppableTo/isWallTo/canReachTo/isFree/isSolid`, `CharacterTrait.ADRENALINE_JUNKIE`, `Perks.*`.

## Cases and harness

`tests/sim/cases/move/` (374 cases, generator `tests/sim/gen_move.py`, run `tests/oracle/sim/run_move.sh`, checker `check_move.py` with `model_move.py`) and
`tests/sim/cases/combat/` (config 60, crit 70, jam 49; generator `tests/sim/gen_combat.py`, run `run_combat.sh`, checker `check_combat.py` with `model_combat.py`): **553
sim cases**. Probes `tests/oracle/sim/probes/m1` to `m6` (movement API, sweep, load and bags, deep-wound time, edges, zombie object). Network phase `meleerange` and `meleedmg`:
`tests/oracle/ownership/combat_run.py` (660 swings in the rule run). Goldens `.local/golden/sim/move_*`, `combat_*`, `.local/golden/ownership/20261105T043415Z-2397a4`. Harness definition
`tests/sim/harness/sim_move_combat.toml`.
