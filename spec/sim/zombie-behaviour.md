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
