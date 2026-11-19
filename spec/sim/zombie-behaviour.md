# Zombie behaviour: what a zombie is, how it is hurt, and what the server can and cannot say about its actions

Ledger ids: sim.zombies.speed.001, sim.zombies.toughness.001, sim.zombies.senses.001, sim.zombies.attack.001, sim.zombies.thump.001, sim.zombies.states.001 (`spec/ledger/backlog.tsv`)          Tier: exact for the per-zombie stats and the server's side of a thump; statistical for the option mixes; the senses and the state machine need a client (QUESTIONS)
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/zombie-behaviour.md". Companions: [zombie-population](zombie-population.md), [navigation](navigation.md), [simulation-ownership](../protocol/simulation-ownership.md) (Z1 to Z7, D1 to D5),
[anti-cheat](../protocol/anti-cheat.md), [oracle-capabilities](oracle-capabilities.md).

## Behaviour

A zombie is made once, when a record of the population library becomes a real zombie (or a script or a command makes one). At that moment the sandbox options `ZombieLore.*` choose its
speed kind, strength, health, memory, sight, hearing and cognition. After that the zombie is simulated by the client of the player who owns it (the server never moves a zombie, Z2); the owner's
client decides what it sees and hears, when it chases, attacks, climbs or gives up, and reports positions, hits and thumps; the server applies the damage to the bitten player and to the doors,
windows and walls the owner reports. The server therefore can answer, with an oracle, *what a zombie is like* (this spec, B1 to B5) and *what one report does to the world* (B5); it cannot answer *when
and why a zombie acts* (B6 to B8, which are the source's account and are marked so; the questions that need a client are in `spec/QUESTIONS.md`, sim.zombie.senses.client.001 and sim.zombie.thump.client.001).

## Inputs

The `ZombieLore` options: Speed (1 Sprinters, 2 Fast Shamblers, 3 Shamblers, 4 Random; stock 4), SprinterPercentage (0), Strength (1 Superhuman, 2 Normal, 3 Weak, 4 Random; stock 2), Toughness (1 Tough, 2 Normal,
3 Fragile, 4 Random; stock 4), Cognition (1 Navigate and use doors, 2 Navigate, 3 Basic navigation, 4 Random; stock 3), DoorOpeningPercentage (0), Memory (1 Long, 2 Normal, 3 Short, 4 None, 5 Random, 6 Random
between Normal and None; stock 2), Sight (1 Eagle, 2 Normal, 3 Poor, 4 Random, 5 Random between Normal and Poor; stock 5), Hearing (same values; stock 5). Labels from the shipped English sandbox text.

## Outputs

Per real zombie, readable from a server script: speed type (1 sprinter, 2 fast shambler, 3 shambler), walk type name, health, and in a debug-mode server (`-Ddebug=true`, the
reflection helpers of the Lua API) its private stats: strength, memory, sight, hearing, cognition.

## Rules

Evidence: debug-mode census runs `D_default`, `D_all1` to `D_all5`, `D_mem6` (7 runs, 63 to 74 zombies each, 477 zombies; `.local/golden/zombies/`), speed runs `B_speed1` to `B_speed4_sp30` (4 runs, 237 zombies) and the stock
runs of the population spec; checker `python3 tests/oracle/sim/check_lore.py` (33 verdicts, 0 failures); the thump probe `THUMP_default`, `THUMP_str1` (72 hits).

- **B1 Speed kind.** `Speed` 1: every zombie is a sprinter (66 of 66); 2: every zombie a fast shambler (75 of 75); 3: every zombie a shambler (70 of 70); 4 (random) with SprinterPercentage 0: fast shambler 439, shambler 448 of 887
  (even split, never a sprinter); 4 with SprinterPercentage 30: 31 sprinters, 18 fast shamblers, 26 shamblers of 75 (41, 24, 35 percent; 30 percent sprinters is 2.1 sigma below the observation, and the split of the rest is not even
  here: 1.9 sigma: **the mixing rule for a non-zero percentage is unconfirmed**, one run only). Walk type names: sprinters "sprint..."; fast shamblers "1" to "5" (about equal shares); shamblers "slow1" to "slow3".
- **B2 Strength is a number 1 to 5 used as the damage of a thump.** Option 1 gives 5, 2 gives 3, 3 gives 1 for every zombie (72, 74, 72 of 72 to 74); option 4 gives 1, 2, 3 or 4 about evenly (22, 13, 14, 19 of 68). (Value 5 only from option 1.) Stock option 2: 3 for all 63.
- **B3 Toughness sets the starting health.** Option 1: 3.5 plus a uniform part up to 0.3 (3.507 to 3.795, 72 zombies); 2: 1.5 plus up to 0.3 (1.504 to 1.795, 74); 3: 0.5 plus up to 0.3 (0.513 to 0.790, 72); 4 (random, the stock): 0.58 to 3.8,
  spread over the whole range (mean 2.05 to 2.5 over 3 runs). **Corrects a first reading of the source** (1.8 for option 2). A zombie dies at health 0; the damage a hit does is in simulation-ownership D1 (0.15 per point of claimed damage for melee, 1:1 for firearms).
- **B4 Memory, sight, hearing, cognition per zombie.** Memory (the number of updates a zombie remembers a target, source only for the unit): option 1 gives 1250, 2 gives 800, 3 gives 500, 4 gives 25 for every zombie; 5 gives 1250, 800, 500 or 25 (20, 13, 14, 18 of 65); 6
  gives 800, 500 or 25 (21, 22, 20 of 63; never 1250). Sight and hearing are separate, independent numbers 1 to 3: options 1, 2, 3 give 1, 2, 3 for all; 4 gives 1, 2 or 3 (23/20/25 and 25/18/25 of 68); 5 gives 2 or 3 (29/36 and 36/29 of 65; the stock). Cognition: option 1 gives 1
  ("navigates and opens doors") for all 72; options 2 and 3 leave it unset (-1) for all 146; option 4 gives 1 for a share equal to `DoorOpeningPercentage` and 0 otherwise (33 of 68 at 50 percent) — **the difference between options 2 and 3 is therefore not in the zombie's stored stat**.
  **Update 2026-11-05 (client oracle, [client-rates](client-rates.md) Z6): the memory values above were not seen in action.** Zombies of the four options made together and given a target by sight dropped it at 998 to 1,006 updates when they were still 15 to 18 tiles from the hidden player and kept it past 1,000 updates (to 1,800, or until they reached the player) when they were nearer than about 11 tiles, **the same for option 4 (25 updates) as for option 1 (1,250)**; so in a solo client the option shows no effect in the conditions tried (player put 15, 22 and 30 tiles away in the open field, shamblers and sprinters). What the option does is open.
- **B5 What one reported thump does to a target, as the server applies it (strength 3, the stock; 1 to 3 zombies thumping the same target).** Measured by calling the object's own hit function once per reported hit, with the zombies set to thump the object:

  | Target (health) | 1 thumper | 2 thumpers | 3 thumpers |
  |---|---|---|---|
  | wooden door (500) | 0 per hit (4 hits: 500 stays) | 3 per hit (500, 497, 494, 491, 488) | 3 per hit (same) |
  | window, glass (50) | 3 per hit (47, 44, 41, 38) | 3 | 3 |
  | player-built wooden wall piece (300) | 0 (4 hits) | 1 point in 4 hits | 1 point in the first 3 hits, then none |

  With `Strength` 1 (damage number 5): window 5 per hit with any number of thumpers; door 0 with one thumper, **9 per hit with two and 11 with three** (the damage number plus 2 per thumper when the option is Superhuman). So: (a) a lone zombie
  does nothing to a door (damage needs at least two thumpers), (b) a window takes the zombie's strength per hit alone, (c) the door damage with Superhuman strength is `5 + 2 x thumpers`, with Normal `3`, (d) the player-built wall's damage is a rare single point and depends on something not controlled here
  (**open**; sim.zombie.thump.client.001). Every thump also makes a noise of radius 20 and volume 20 (source only). How often a zombie thumps (the animation) is client side: unmeasured.
- **B6 Server-side state of a zombie.** Every server zombie in the census reported the idle state (3 of 289 had a state name; the others none) because the server does not run the state machine of a zombie (Z2). The list of the state classes (79 in the build, source count) is not an oracle fact.
- **B7 Senses (source only, unconfirmed, needs a client).** From the source, in words: a zombie sees a target within a vision radius of 20 squares reduced by the larger of the darkness penalty (5 times the missing light) and the rain plus fog penalty (2.5 times rain, 7 times fog),
  never below 10 nor above 20, times 1.75 when its sight is 1 (eagle) and times 0.35 when 3 (poor), divided by a clothing factor of the zombie; halved while it eats. A sound heard has a radius times 3.0 (hearing 1), 1.0 (2) or 0.45 (3), times a clothing and a weather factor; the sound's strength falls off with the
  square of the distance, is multiplied by 1.2 across rooms and by a further 1.4 across inside and outside; a heard sound with a clear line sends the zombie to the spot, without one to a random spot within 2 squares of it (5 in heavy rain; 2 less for hearing 1, 2 more for poor hearing; clamped to 2 to 10). Re-pathing waits up to 120 updates. No separate smell sense exists in the zombie code read.
  **Update 2026-11-05: measured by the client oracle in [noise-hearing](noise-hearing.md) (N3 to N8): the radius multipliers 3.0, 1.0 and 0.45 and the room factors 1.2 and 1.4 are exact (336 + 786 sound values), the reaction timing and who hears are measured; the sight part of this rule is not.**
  **Update 2026-11-05 (client oracle, [client-rates](client-rates.md) S1 to S7): the sight part, measured.** A standing player is noticed at once (a target on the first update, median 0.02 s) by every zombie within 10 tiles whose facing is within 110 degrees of the player (29 of 30 at 70, 90 and 110 degrees, 28 to 30 of 30 straight ahead), by almost none at 120 degrees (0 of 10 at 6 tiles) and by about a quarter at 15 tiles and a few percent at 22; the zombie speed option does not change it. This is a cone about 220 to 240 degrees wide; the sight options and stances are in client-rates S8 (poor sight is sure to 6 tiles and 1 of 20 at 10; eagle sight 65 percent at 15 tiles against 25; sneaking changes nothing; a walking player is noticed from behind, 21 of 40).
  The server's share: a world sound of radius 50 or more that stresses zombies (not made by a zombie) is also handed to the population library, with the radius times 3 (hearing 1), 1 (2 or random) or 0.45 (3), so that record-only zombies far away move toward it (the horde run below tests this).
- **B8 Options with a known name but no measured effect** (client side or in the library): ActiveOnly, SpottedLogic, ThumpNoChasing, ThumpOnConstruction, TriggerHouseAlarm, ZombiesDragDown, ZombiesCrawlersDragDown, ZombiesFenceLunge, ZombiesArmorFactor, ZombiesMaxDefense, ChanceOfAttachedWeapon, ZombiesFallDamage, DisableFakeDead, PlayerSpawnZombieRemoval,
  FenceThumpersRequired, FenceDamageMultiplier, CrawlUnderVehicle, Reanimate, Mortality, Transmission. Each needs one case per value (QUESTIONS).

## Quirks

None registered.

## Ranges and edge cases

Strength 5 is only reached by option 1. A thump on a door by one zombie does nothing; by two, full damage. A window breaks after 17 hits of 3 or 10 hits of 5. Zombies of crawler kind, fake-dead zombies and sprinters in mixed options were not exercised (none in 887 stock zombies; sprinters only with the option).

## Randomness

Statistical: Strength 4, Memory 5 and 6, Sight and Hearing 4 and 5, Cognition 4 and Toughness 4 draw per zombie; all other mappings are exact. Tests: every observed value must be in the allowed set and (for the random options with at least 60 zombies) every allowed value must occur;
shares at 5 sigma (`check_lore.py`).

## Harness

`tests/oracle/zombies/zrun.py census [--debug]` with `PzrZed.lua` and `PzrZedDebug.lua` (the stats); `zrun.py lua --lua-file tests/oracle/zombies/thump.lua` (B5); cases `tests/sim/cases/zombies/lore.jsonl`; checker `tests/oracle/sim/check_lore.py`.

## Fight measurements (2026-11-07, harness author; client and server oracle)

Written by a harness author who did **not** read the decompiled source or the shipped Lua's behaviour (class E: no). Every number is an oracle measurement, taken to fill the gaps of the zombie fight
of the Rust zombie plugin (docs/design/ecs.md section 42, deviation rows D040 to D044). Triage of what the server and what the client can show: [oracle-capabilities](oracle-capabilities.md), "Triage of the zombie
fight measurements". State names are what the game reports for a zombie's current state (oracle output); method names are the Lua-visible API (class D). Time in seconds is the sum of the update's frame time
(thirty-frames multiplier over 30), the client-rates method; the client ran at 60 updates a second.

**Runs.** Client (stock client, solo world, hidden display, silenced, scratch profile, client lock; `tools/oracle/client_motion.py`): `fight_field-20261107T235529Z-8773b2` (script `tests/oracle/motion/fight_field.lua`; **stopped by hand
after its chase part voided itself**: the invulnerable player ended lying after the eleventh trial and every later trial was void, so only its knock-down, stagger and hit-counter parts are used, saved as `.local/motion/fight_field-partial`),
`fight_doors_wounds-20261108T002227Z-d9cf2b` (`fight_doors_wounds.lua`, valid), `fight_chase` (`fight_chase.lua`, F1 and F8), `fight_stagger` (`fight_stagger.lua`, F3 and F7). Server (stock dedicated server in debug mode, one protocol bot,
`tests/oracle/zombies/zrun.py lua --debug`, script `tests/oracle/zombies/thump_strength.lua`): `thump_strength-20261107T234548Z-7d4084`, `thump_strength_opt-20261107T234717Z-2f1020`, `thump_wall-20261108T001232Z-7772a3`.
Reports: `tests/oracle/motion/fight_report.py`; harness `tools/parity/zombie_fight` (compare script: 541 server checks hold).

- **F1 Where a chase lunges, attacks and stops.** One zombie of one speed option stood on one of the eight free arms of the open field at 2.2, 3.0, 4.5 or 6.5 squares from the standing, invulnerable player, facing it and made aware of it (`spotted`); the trial ended 0.5 s after the first attack state began and the
  player's body was restored between trials. 48 trials (3 speed options x 4 distances x 4 repeats), all 48 reached an attack, in the run `fight_chase-20261108T003109Z-6a043b` (the runner marks that run invalid only for the 2,402 rows of its eating part, in which the player lies down on purpose;
  0 Lua errors, no audio stream, script finished). Distances are centre to centre, from the rows of the update in which the state began.
  **The lunge ends in the attack, with no stop gap: the distance at which the lunge stops and the distance at which the first attack starts are the same number.** That distance is **0.62 squares for sprinters** (0.59 to 0.65, n 16, standard deviation 0.018) and **0.68 for fast shamblers
  and shamblers** (0.67 to 0.70, n 26, sd 0.008), the same for every start distance; the attack is therefore not a reach of 2 squares but contact. The **lunge starts** at 3.0 to 3.5 squares from a far start: fast shamblers and shamblers **3.26 to 3.49** at the starts 4.5 and 6.5 (n 16, median 3.43),
  sprinters 3.0 to 3.4 (3.02, 3.00, 2.99 from 6.5, 3.2 to 3.4 from 4.5; they cover 0.06 squares an update, so the state is seen up to one step late); from a start nearer than that the lunge begins as soon as the zombie has a target (1.5 to 2.9 squares in the 24 trials from 2.2 and 3.0). So a chase lunges from about 3.4 squares (3.0 to 3.4 for sprinters) and lunges until it touches; at the lunge speeds of client-rates Z2 that takes 1.8 to 2.1 s for a shambler from 3.45 (110 to 126 updates), 0.5 to 0.7 s for a sprinter. The earlier
  "0.4 to 0.8 s" was measured from starts at 2.5. The engine's placeholder (lunge start 2 squares, reach 2 squares, stop at the target's place) is wrong on all three: start about 3.4, no reach, stop 0.68 (0.62). The first 10 trials of the stopped `fight_field` run agree (0.59 to 0.62 for sprinters, 0.67 to 0.69 for the others).
  Not measured: a target that is not standing still, the distance at which a zombie that has not yet a target starts, and crawlers.
- **F2 Lying time after a knock-down.** 71 zombies knocked down by the script flag (`setKnockedDown`), 23, 24 and 24 of the speed options 1, 2 and 3 (sprinters, fast shamblers, shamblers), each followed through fall, on-ground and get-up states.
  The **on-ground state lasts 0.97 to 3.10 s**: median 2.30, mean 2.12, standard deviation 0.62, quartiles 1.50 and 2.57, deciles 1.23 and 2.83. The values are not smooth: 57 of 71 lie on a grid of 0.267 s starting at 0.967
  (0.97, 1.23, 1.50, 1.77, 2.03, 2.30, 2.57, 2.83, 3.10); counts per 0.25 s bin from 0.75: 2, 9, 4, 5, 3, 8, 17, 9, 9, 5 (a long tail toward short times, a peak at 2.25 to 2.5). The three speed options do not differ (two-sample
  Kolmogorov-Smirnov scaled statistic 0.93, 0.64 and 0.87 against 2.75 at 5 sigma), nor does the state before the knock (idle or walking toward). **Fall** (the state before): 1.17 s in 54 of 71, 1.12 to 1.13 in 6, 1.20 in 2, and 1.38 to 1.52 in 8;
  **get up**: 2.40 s in 55, 2.30 to 2.33 in 16. (client-rates Z4 saw 1.42 and 2.33 in six zombies: the same values, the rare ones.) So the engine's lying time of 2.3 s is the median; the spread to draw from is the 71 values in
  `.local/golden/fight/summary.json` (`lying.all.values`-style list: `lying.<option>.values`). A knock-down set by script; a knock-down by a weapon, a shove or a fall was not run.
- **F3 Stagger.** A hit by the game's own hit call (`Hit(weapon, attacker, 1.0, false, 1.0, false)`) on a client zombie made useless and unable to walk (health 100), the attacker with the Strength level of the row, the zombie's state read at every update. The stagger-back state
  that follows lasts a **whole number of updates, the same for every hit of a set** (3 hits each, 6 for the first rows; the three or six hits of a set agree to one update); the lengths seen are **0.683 s (41 updates), 0.717 (43), 0.850 (51), 0.883 (53) and 1.017 (61)**. It is **not fixed at 0.68 s and not a function of the stagger-time modifier alone**:

  | Weapon (push-back) | Strength level (hitting modifier) | Stagger-time modifier read | Stagger length, s |
  |---|---|---|---|
  | baseball bat (0.5) | 0 (0.75) | 0.375 | 0.683 (0.673 once) |
  | baseball bat | 2 (0.85) | 0.425 | 0.850 |
  | baseball bat | 4, 5, 6, 8, 10 (0.95 to 1.25) | 0.475, 0.5, 0.525, 0.575, 0.625 | 1.017 |
  | crowbar (0.5), sledgehammer (1) at Strength 0, 5, 10 | 0.75 to 1.25 | 0.5, 0.75 to 1.25 | 1.017 |
  | axe (0.3) | 0, 5, 10 (0.75, 1.0, 1.25) | 0.225, 0.3, 0.375 | 0.683, 0.717, **0.883** |
  | hand axe, plank, machete (0.3) | 5 | 0.3 | 0.717 |
  | kitchen knife (small blade, modifier 0) | 5 | 0 | 0.683 |

  The same modifier gave two lengths: the bat at Strength 0 and the axe at Strength 10 both read 0.375, and staggered 0.683 and 0.883 s. A hit from behind staggers as long as one from the front (bat, Strength 0 and 5). The **shortest stagger is 0.683 s, the longest 1.017**;
  the extra over 0.683 comes in steps of 0.167 s (10 updates), grows with the attacker's Strength and the weapon's push-back, and is capped at 0.333 s. A rule that fits all 18 sets was not found (a straight line of length on modifier leaves 0.2 s of error); the engine can use the table above, interpolating on
  the hitting modifier for each weapon, with the cap, until a rule is found. A golf club item made no hit and no stagger (the hit returned 0, 3 of 3). Run `fight_stagger-20261108T003848Z-85d912` (valid) and the first rows of `fight_field`.

- **F4 What one reported thump does to an object, by strength, number of thumpers and option (server; supersedes B5's table and its rule c).** The object's own hit function was called six times with the lead zombie (24 times for the wall)
  while 1, 2 or 3 zombies were set to thump it; each zombie's strength was read back (debug mode). 541 series, every one exact (compare script, section F4):

  | Object (health) | Damage per thump |
  |---|---|
  | window (50) | the zombie's strength 1 to 5, whatever the number of thumpers or the option |
  | door (500) and gate (100; sprite of the fence door set) | **0 with one thumper; the strength (1, 2, 3, 4, 5) with two or three thumpers**; with the Strength option at 1 (Superhuman) **strength + 2 per thumper** (5 + 2 x 2 = 9, 5 + 2 x 3 = 11; and 1 + 2 x 2 = 5, 1 + 2 x 3 = 7 for a strength-1 zombie, so the option is read at the time of the thump) |
  | metal sheet on a door | the strength, one thumper enough, any number; the door behind loses nothing |
  | four planks on a door or window | the strength from the last plank per thump (the barricade's health, the average of its planks, falls by strength / 4: 1000 to 995 in six thumps of strength 3), one thumper enough; the door or window behind loses nothing |
  | thumpable wall piece (300) | **an eighth of a point per thumper per thump whatever the strength**: one thumper loses 1 on the 8th, 16th, 24th thump; two on every 4th; three on the 3rd, 6th, 8th, 11th, 14th, 16th, ... (health shows the whole number below the running total) |

  The gate and the door behave alike (health 100 and 500). So the engine's rule (3 at strength 3, 5 + 2 per thumper at 5, nothing for other strengths, walls and barricades not thumped) is right at 3 and 5 and wrong for strengths 1, 2 and 4 and for walls
  and barricades. This also answers the "rare single point" of B5: it is the eighth.
- **F5 Thump rate on doors and windows by kind (client; one zombie each, one trial each: small samples).** A one-square cell with very tough walls, the player inside, one zombie made aware of the player 4.5 squares away; the door is shut when the zombie is 2.4 squares
  from it (the closed window is there from the start); a thump is the world sound of radius 20 and volume 20 at the object's square, made by the zombie, with the update number (as N10). Intervals between consecutive thumps in seconds (all are multiples of 0.267 s: 4, 5 or 10 steps):

  | Kind | Door (500, lone zombie) | Window (50) |
  |---|---|---|
  | sprinter | 18 thumps in 25 s, intervals 1.067, 1.333, 1.333 repeating (mean 1.24); first thump 1.95 s after the shutting | 9 thumps, every 2.667; first 1.82 s after the zombie arrived; window 50 to 23 (3 each) |
  | fast shambler | 17 thumps, 1.067, 1.333, 1.333 (mean 1.24); first 2.18 s | the zombie came **through** the window to the player's side (17 sounds from inside the cell, the window kept 50): no rate |
  | shambler | 7 thumps, every 2.667; first 3.58 s | 8 thumps, every 2.667; first 4.63 s; 50 to 26 (3 each) |
  | crawler | **no thump**: the zombie stood at the door in the attack state for 14 s, the door kept 500 | **no thump**: attack state for 20 s, the window kept 50 |

  The door of the lone zombie never lost health (B5 a: it needs two thumpers); the window lost 3 per thump at strength 3 (the stock). Open: two or more zombies on one object (N10 had 2.67 s for each of two or three thumpers on a locked door), the rates of the other
  walk types, and why a door is thumped faster than a window by the quick kinds. Only the thump interval is stated, not its cause.
- **F6 The wound a zombie attack leaves (client; 10 trials of a shambler or fast shambler at 2.5 squares, the player not invulnerable and naked, a body part snapshot on every change).** Each trial ran 12 s or until six changes; 34 changes, **33 landed wounds**,
  each on one part, with the zombie in the attack state at **0.48 to 0.53 squares** from the player (median 0.498); successive landings **163 to 164 updates apart (2.72 s)** in 22 of 23 gaps (one gap of 570 after the zombie staggered). Kinds of the
  new wounds: **scratch 15 (0.45), laceration 13 (0.39), bite 5 (0.15)** of 33; no deep wound. This differs from W6's mix (bite 0.386, laceration 0.424, scratch 0.190; chi-square 16.7, 2 degrees of freedom): the direct body call and the real attack do not draw alike
  (spec/QUESTIONS.md sim.zombie.attack.mix.001). Readback at the moment of the wound:

  | Kind | Bleeding | Bleeding time | Wound time | Infected |
  |---|---|---|---|---|
  | scratch (14 on a clean part) | no | 0 | scratch time 7.4 to 14.6 | wound not infected (0 of 14) |
  | laceration (13) | yes | 2.26 to 17.65 (median 4.8; it depends on the part: 2.3 to 3.1 on hands and forearms, 5.8 to 6.2 on upper arms and torso, 10.7 on the lower torso, 17.65 on the neck) | cut time 12.5 to 19.2 | wound not infected (0 of 13) |
  | bite (5; 3 on a clean part) | yes | 1.75 (hand), 4.21 (forearm), 6.98 (upper torso) on a clean part | bite time 61.2 to 75.4 | **the wound is flagged infected in 5 of 5** |

  Whether the character as a whole was infected cannot be attributed to single wounds here: the body's infection flag stayed set across the trials' resets (the restore of health did not always clear it: trials 5, 7 and 10 show an infected body at their first wound, a scratch or laceration, while trials 1, 4, 6, 8 and 9 do not),
  so only the part's own flag is a clean readout. **A second wound on a part that already has one adds its flag and keeps the earlier one** (three cases: a laceration then a bite on an upper arm and on a hand, the part then showing bitten and cut with bleeding time 6.18 to 11.85
  and 2.26 to 4.37; a laceration then a scratch on the upper torso, bleeding time 6.24 to 6.23 unchanged). The same kind twice on one part did not occur in the 33 landings. The health of the part, its pain and the later fall of the times are in the run's events
  (`wound_change` and `wound_later` lines), not summarised.
- **F7 The count of recent hits.** Three zombies were hit 1, 3 and 5 times with a bat (15 updates apart) and their counter (`getHitTime`) read once a second for 60 s (first run) and every 10 s for 150 s (second run). Two kinds of zombie: made useless and unable to walk next to the
  player, and left to their own minds (poor sight and hearing, so they stayed idle) 17 squares away. **The count did not fall in either kind: 1, 3 and 5 at the first read and at the last (60 s and 150 s)**, in 77 reads of each kind. So in 150 seconds of play the count of recent hits does
  not decay at all; the engine's "never falls" (D043) is right for that time. What resets it, or whether it falls over longer times, is not known (QUESTIONS sim.zombie.hit.counter.001).
- **F8 Eating.** Three sprinters 2.5 squares from the standing player (it went down after 268 updates, 4.5 s) attacked it until it lay down, then ate the lying body for the 40 s the trial was watched: **all three stayed in the eat state
  without a break for 2,397 updates (40 s)**, not in stretches of 1.5 s (client-rates Z3 saw runs of 1.4 to 1.6 s). **The creep is a single shuffle in the first 0.75 s of eating**: 45 updates with a step of about 0.0055 squares (0.33 squares a second), 0.24 and 0.25 squares in all, **straight
  toward the body** (the cosine between the move and the line to the body is 1.000 and 0.9995, and the move is along the zombie's facing), ending 0.21 and 0.33 squares from the body's centre; the third zombie, which began 0.49 squares from the body, did not move at all. After that no zombie moved for 39 s.
  So Z2's "eating speed 0.4 squares a second" is the speed of that shuffle, not a continuing creep; the engine's creep can be a one-time approach of at most 0.25 squares toward the body, to no nearer than about 0.2. (n 3 zombies; one trial; the body was the downed player's.) **A dead zombie's body did not draw an
  idle zombie**: two trials with a zombie killed on the spot and a second one 1.8 squares away (poor sight and hearing options so that the player 17 squares away was not noticed), 25 s each, no zombie reached the eat state (the dead body was not even found on its square by the square's body getter in either trial); what makes an idle zombie go to a body is open (QUESTIONS).

## Window run of ours with several active zombies (2026-11-17, harness author; ours only, no stock client; `python3 tools/parity/client_window/window_checks.py crowd`, run `.local/ui/ours_today/crowd`, release build of 22:06, `-debug -nosound`, 1280 by 720, zoom 1)

The testbed's `place DX DY health=3 speed=... active` (attacks by default) with 5, then 20, then 50 zombies on spiral places 3 to 7 squares round the character, who stood in a block of 17 by 17 squares of open grass; speeds shambler, fast, sprinter in turn; each count for 22 seconds after a `clear`, 50 inert zombies at the same places for 10 seconds, a phase with none for 10 seconds. The frame time is the wall-clock gap of the host's `OnPostUIDraw` (one per frame drawn); the updates are `OnTickEvenPaused` (one per update). The zombies' places and the character's are read from the cell's zombie list and the player (`zombies` of the driver), not from the pictures.

| Zombies | Frame gap mean ms (p50 / p95 / max), frames a second | Updates a second | Zombies within 0.6 squares of another, pairs (at 2, 5, 9, 14, 20 s) | Nearest pair (squares) | The character's move from its start (squares, same times) |
|---|---|---|---|---|---|
| 0 | 16.73 (17 / 17 / 20), 59.8 | 60.1 | | | |
| 5 | 16.74 (17 / 17 / 22), 59.8 | 60.1 | 0, 0, 0, 0, 0 | 0.60 | 0, 0, 0, 0, 0 |
| 20 | 16.82 (17 / 18 / 22), 59.5 | 60.0 | 9, 24, 36, 37, 37 | 0.32 | 0.09, 0.58, 1.66, 2.27, 3.00 |
| 50 | 19.57 (19 / 22 / 28), 51.1 | 60.0 | 44, 117, 117, 114, 145 | 0.21 | 0.73, 3.31, 6.27, 9.92, 11.35 |
| 50 inert | 19.30 (19 / 21 / 60), 51.9 | 60.0 | 0 | 1.29 | 0 |

- **Frame time.** Up to 20 active zombies the frame is the 60 a second of the display (16.7 ms, no frame over 33 ms). With 50 the frame is 19.6 ms (51 a second, 95th percentile 22 ms, longest 28 ms): 2.8 ms (17 percent) more, **the same 19.3 ms with the 50 inert, so the cost is drawing the bodies, not moving and sensing them**. The simulation keeps 60 updates a second in every phase (the updates run in catches, so their gaps follow the frame's). The client's own timing file (`--timing`) has only totals for the menu game (no per-pass lines, no `--frame-trace` file), so the per-count numbers come from the host's events: `report.json` of the run: 8,845 frames presented, 8,292 pictures composed in 13.6 s.
- **Separation: the bodies do not stack, they overlap.** No two of the 20 came nearer than 0.32 squares and no two of the 50 nearer than 0.21 (11 pairs under 0.3 at the end); 5 never touched. The bodies in the pile overlap in the picture: the zombie standing behind another shows its head over the shoulder, and the 50 stand in a ring of about 2.5 squares across the character. So some zombie-to-zombie push exists (nothing is at 0), its distance is not the stock's (not measured; `zombie.crowd.separate.001`).
- **The crowd carries the character.** The zombies are solid and pushable like the player and, in contact on every side, push the character: 20 zombies moved it 3.0 squares in 20 seconds, 50 moved it 11.4 squares (the debug HUD of the pictures shows the place moving: 10666 to 10661 east, 9964 to 9961 south by 9 seconds), the pile moving with it; 5 zombies (four at the attack range 0.68, one at 0.63) did not move it at all. Whether the stock's crowd pushes the player at all (the player side is `sim.player.collide.zombieblock.001`) is not measured here.
- **The attack poses** (looked at, `crowd_n5_attack_poses.png`, `crowd_n5_t05.png` to `t14`): a zombie in contact stands upright with both arms reaching forward and up to the character's chest and face, head bent to it; the five round a character overlap each other at 0.6 squares and are drawn in order of depth (the one on the far side behind the character's shoulder, the near ones over its legs). The character does not react (no damage path yet, `zombie.attack.player.damage.001`). Outfit, hair and skin differ between the zombies, the clothes (`Generic01`) do not.
- **Draw order against furniture** (first run of the mode, in the kitchen of the counter scene, `.local/ui/ours_today/first_pass/crowd_kitchen/`, `crowd_kitchen_draw_order.png`): the zombie that came in at the back door is drawn behind the glass of the door and behind the frame; the one that reached the character's side stands over the floor in front of the beige counter and the coffee maker, its legs over the counter's front, as a body standing south of the counter should be: the order is right in the cases looked at.
- **Zombies are drawn on squares the character cannot see** (same run, `crowd_n50_t14.png`, `crowd_n5_t09.png`): bodies stand upright and fully coloured on the black of the unseen squares round the house (outside the walls to the south and east, at the right edge) and one stands in the lit window of the far wall. The stock draws a creature only on a square the player can see, as far as the project knows (`spec/render/vision-smooth.md`; not shown by a stock picture here). A defect of ours or a difference to confirm: QUESTIONS `zombie.render.unseen.001`. **Built 2026-11-18 from the source-only rule of `render/cutout-audit.md` CO-M1 to CO-M3** (the game lists a zombie to the window only when its square is can-see, or could-see within 3.5 squares; at once, no fade: D1557); pictures `.local/ui/ours_today/unseen_after/` (a ring of 20 zombies round the kitchen: none drawn on the black or on the remembered lit grass, the one in the kitchen drawn; on open ground the zombies inside the cone drawn and those behind not). The rule is not confirmed by a stock picture.
- **Not measured:** the stock's crowd (separation distance, the push on the player, the pile's shape; stock client run needed), zombies reaching a character behind a wall or a closed window (the first run's zombies could not enter the house and stood in the doorway, one at the door's glass), the zoom 0.5 picture at 50 (`crowd_zoom50_last_count.png`, taken: the ring of 50 round the character, faces visible), more than 50.

