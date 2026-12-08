# Sandbox option effects: what each of the 269 options changes

Ledger ids: sim.sandbox.luatable.001, sim.sandbox.zombies.001 to .005, sim.sandbox.population.001, sim.sandbox.loot.001, sim.sandbox.clock.001, sim.sandbox.shutoff.001, sim.sandbox.xp.001, sim.sandbox.character.001, sim.sandbox.climate.001, sim.sandbox.nature.001, sim.sandbox.farming.001, sim.sandbox.vehicles.001, sim.sandbox.animals.001, sim.sandbox.power.001, sim.sandbox.events.001, sim.sandbox.firearms.001, sim.sandbox.map.001          Tier: per rule (exact, statistical or free)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/sandbox-effects.md". Companions: [sandbox-options](../data/sandbox-options.md) (the option table, value rules, files), [trait-effects](trait-effects.md), [zombie-behaviour](zombie-behaviour.md), [zombie-population](zombie-population.md), [loot-decay](loot-decay.md), [calendar-climate](calendar-climate.md), [erosion](../data/erosion.md), [farming](farming.md), [animals-farming](animals-farming.md), [electricity-generators](electricity-generators.md).

Written by spec writers who read the decompiled game (class E) and the shipped Lua, then reproduced every number the scripted dedicated server could reach (six stock runs of 2026-11-11 plus the earlier specs cited per rule). Track C output of sessions that read class E. Confirmation levels: **M** measured (oracle run or a cited measured spec), **L** shipped Lua or data only (the engine supplies the `SandboxVars` table and the option objects, the shipped Lua runs unmodified), **S** source only (read, not reproduced: extra review). Two writers worked on disjoint groups of options; part B has the zombie, population, loot, clock, shut-off, experience and character groups, part C the climate, nature, farming, vehicle, animal, generator, event, firearm and map groups plus the Lua option table; where both covered an option (13 of them) the unified table lists both rules.

## Coverage of the 269 options (from the unified table at the end)

| Level | Options |
|---|---|
| M: at least one effect measured (oracle run of 2026-11-11 or a cited measured spec); 12 of them are measured in part only | 169 |
| L: shipped Lua or data only | 11 |
| S: source only | 89 |
| of those S, unreached: needing chunk creation, world generation, a fuel pump, water zones or a client | 14 |
| Read by our engine today (by the agents' read-only search of `crates/`; `docs/design/engine-settings.md` lists fewer) | 64 yes, 3 library only |

The rule ids: SB-Q (when an option is read), SB-Z (zombies), SB-P (population), SB-L (loot, houses, starting kit), SB-T (clock and weather as read in the clock group), SB-S (water, electricity, alarms), SB-X (experience), SB-C (character) in part B; SB-O (the Lua option table and recipe knowledge), SB-F (farming), SB-N (nature), SB-V (vehicles), SB-A (animals), SB-G (generators, fire, light), SB-D (decay), SB-E (events), SB-R (firearms), SB-M (map), SB-W (weather and climate) in part C. Weather is covered twice (SB-T and SB-W) with the same measured results; if they differ, the later measured run (part C, `c_sbx2`) decides.

# Part B: zombies, population, loot, clock, shut-offs, experience, character

### Behaviour

Each of the 182 options of the groups below changes one or a few game rules. This part says, per option, which rule it changes, with the number each value gives, who reads it (the game's Java side, the closed
population library, or only the shipped Lua, which then runs unmodified and needs nothing but the `SandboxVars` table and the option object), when the value is read (at every use, or once when a world or a table
is made), and how sure the rule is. Option values and ranges are in [sandbox-options](../data/sandbox-options.tsv); rules already specified with an oracle elsewhere are cited, not repeated.

Confidence marks: **measured** (an oracle run reproduced it; run letters a, b, c below, or the cited spec), **data** (read from a data file), **source only** (class E reading, not reproduced), **Lua** (the shipped
Lua reads the option; the engine gives the value and the Lua does the rest).

### Inputs and evidence

Runs of the stock dedicated server, silenced, debug mode (so private zombie fields can be read by the probes), scratch directories, one protocol bot as the player at the server's spawn point (the world clock at
09:00 on a summer day, world age 2.0 hours, no outdoor population: `ZombieConfig` population multipliers 0). Probes in `tests/oracle/sandbox_effects/` (`b_lib.lua`, `b_probe_a.lua`, `b_probe_b.lua`,
`b_probe_c.lua`), run by `tools/oracle/sim.py --script ... --bot` behind `tools/oracle/resource_guard.py`; goldens `.local/golden/sim/sandbox_b_a`, `sandbox_b_b`, `sandbox_b_c`.

| Run | Golden | Started with | What it measured |
|---|---|---|---|
| a | `sandbox_b_a/20261112T003354Z-e8394e` | stock options, `Zombies` 4 (zombies can be made) | experience multipliers (250 rows), the zombie attack on the body by side and `RearVulnerability` (7,200 calls), the wound infection factor, speed mix (1,020 zombies), crawl under vehicle (1,050), active only (180), cognition and door opening (500), fake dead (120), the day-night and night-length readings, the skeleton share of `TimeSinceApo` (600) |
| b | `sandbox_b_b/20261112T003751Z-600455` | `Alarm` 6, `AlarmDecay` 4, `LockedHouses` 4, `WaterShut` 9, `ElecShut` 7, `ChanceOfAttachedWeapon` 40 | the map's alarmed buildings and their decay days (9,976 buildings), locked doors and windows around the player, the shut-off options on a dedicated server, attached weapons, hold-out for crawl under vehicle (1,250) and cognition (400) |
| c | `sandbox_b_c/20261112T003939Z-efcbf5` | `ChanceOfAttachedWeapon` 100 | locked draws on fresh doors and windows (1,800 each, six values), attached weapons with the loot settings re-read, the climate, fog and day-night cycle options on a fast clock |

What else was happening in each capture: no player moved (the bot stands), no zombie had an owner, the clock ran at the stock 90 minute day except where a fast clock is named; zombies and corpses made by the probes
were removed after each batch (batches that reuse a released zombie keep stale values in fields the creation does not set again: the first cognition batch of run a showed this for option 2 and was repeated in run b
with fresh zombies, which gave -1 for every zombie; only the repeated batch is used).

### Rules

#### When an option is read

- **SB-Q1 Most options are read at every use** (every zombie made, every wound drawn, every experience gain), so a script that sets an option while the server runs changes the next use (measured, runs a to c).
- **SB-Q2 Some values are read once and kept.** (a) The chance that a zombie wears an attached weapon is copied from the option when the attached-weapon table is first made; a later change does nothing: with the
  start value 40 the share of zombies with a weapon was 211 of 500 (42 percent) and after setting 100 it was 73 of 200 (36.5 percent) (run b, measured). (b) The twenty-one loot kind multipliers and the generator
  setting are copied when a world starts and when the loot distributions are read again; a later change does nothing until the re-read ([loot-decay](loot-decay.md) L9; run c repeated it with the re-read call).
  (c) The shut-off days are numbers stored in `WaterShutModifier`, `ElecShutModifier` (SB-S1); the building alarm decay days are stored per building when the map is loaded (SB-S3).
- **SB-Q3 Options no simulation code reads.** `WaterShut` and `ElecShut` (the shipped new-game Lua uses them once, SB-S1), `AlarmDecayModifier`, `NightLength`, `ZombieRespawn`, `ZombieMigrate`: changing them while a world runs does nothing (SB-S1, SB-S3, SB-T5, SB-P5; runs a to c).

#### Zombies (SB-Z)

- **SB-Z1 Speed kind (`ZombieLore.Speed`, `SprinterPercentage`), statistical, measured (run a; derived from the source's logic, not fitted).** Option 1: every zombie is a sprinter (kind 1); 2: every zombie a fast shambler
  (kind 2); 3: every zombie a shambler (kind 3). Option 4: a zombie is a sprinter with probability `SprinterPercentage / 100`; otherwise a fast shambler or a shambler with equal probability. Measured at option 4:
  percentage 0: 103 fast, 97 shamblers of 200 (no sprinter); 30: 82 sprinters (27 percent), 96, 122 of 300; 60: 173 sprinters (58 percent), 68, 59 of 300; 100: 100 of 100 sprinters. Options 1, 2, 3: 40 of 40 each.
  The earlier single run of [zombie-behaviour](zombie-behaviour.md) B1 (31 of 75 at 30 percent) was a 2-sigma draw; the rule is exact in the probability. Walk type names follow the kind: sprinters "sprint1" to "sprint5",
  fast shamblers "1" to "5", shamblers "slow1" to "slow3" (all runs). While a zombie is inactive (SB-Z8) it is made a shambler whatever the option. For kinds 1 and 2, two zombies in three are given the slow walking
  pattern (speed factor 0.55 plus up to 0.15, animation variant 1) and one in three the fast pattern (0.85 plus up to 0.15, variant 2) when the option is not 3; kind 3 and crawlers use 0.55 and 0.3 plus up to 0.15
  (source only; the walking speeds seen are in [client-rates](client-rates.md) Z1). A zombie of kind 1 (or any active zombie when the option is 1) moves at a fixed walk-toward step of 0.08 per update (source only).
- **SB-Z2 Strength (`ZombieLore.Strength`), measured stat and thump, source for the rest.** The zombie's strength number is 5, 3, 1 for options 1, 2, 3 and a uniform draw of 1 to 4 for option 4 ([zombie-behaviour](zombie-behaviour.md) B2).
  The option is also read at the moment of a thump (F4: strength plus 2 per thumper at option 1) and by the attack on a player: the number of attackers needed to drag a player down is 2 (option 1), 3 (options 2 and 4) or 6
  (option 3), and the chance that a player defends against a frontal attack is lowered by 7 points at option 1 and raised by 7 at option 3 (source only, SB-Z14).
- **SB-Z3 Toughness**: a zombie's starting health by option, measured ([zombie-behaviour](zombie-behaviour.md) B3: option 1 3.5 plus up to 0.3, 2 1.5 plus up to 0.3, 3 0.5 plus up to 0.3, 4 random 0.58 to 3.8). The source's value for option 2 (1.8)
  does not match the oracle (1.5); the measured number is the rule.
- **SB-Z4 Cognition and door opening (`ZombieLore.Cognition`, `DoorOpeningPercentage`), measured.** The zombie's door ability is 1 (opens doors) for option 1; unset (-1) for options 2 and 3; for option 4 it is 1 with
  probability `DoorOpeningPercentage / 100`, else 0. Run a: option 1: 100 of 100; option 4 at 20: 24 of 100, at 100: 100 of 100. Run b (fresh zombies): options 2 and 3: 100 of 100 unset each; option 1: 100 of 100; option 4 at 50: 51 of 100. A zombie with ability 1 opens a closed, unlocked door or window it meets (the three door and window kinds check it); a zombie without it thumps (source only). The difference between
  options 2 and 3 is not in the stored value (see [zombie-behaviour](zombie-behaviour.md) B4; it may be in the path finding, open).
- **SB-Z5 Memory (`ZombieLore.Memory`)**: the stored number is 1250, 800, 500, 25 for options 1 to 4, random over those four for 5 and over 800, 500, 25 for 6 ([zombie-behaviour](zombie-behaviour.md) B4, measured). A target is dropped when the
  zombie has not seen it for more updates than this number (source only; the update counter grows by the raw multiplier). **The client oracle did not see the option act** ([client-rates](client-rates.md) Z6): the numbers
  above are stored but the drop-out at 1,000 updates was the same for all; open question sb.zombie.memory.001. An inactive zombie (SB-Z8) has a one-fifth of a second memory in the source's helper, which no code calls.
- **SB-Z6 Senses (`Sight`, `Hearing`, `SpottedLogic`).** Sight and hearing are stored as independent numbers 1 to 3 per zombie (option 4 uniform over 1, 2, 3; option 5 uniform over 2, 3; [zombie-behaviour](zombie-behaviour.md) B4, measured). Their effects:
  vision radius times 1.75 (sight 1) or 0.35 (sight 3), the chance of noticing a target times 2.5 (sight 1) or 0.45 (sight 3) and times 0.25 for an inactive zombie (source only, the radius part measured in
  [client-rates](client-rates.md) S8); heard sounds: radius times 3.0, 1.0, 0.45 (measured, [noise-hearing](noise-hearing.md)), the random spot a zombie goes to is within 2 squares (5 in rain above 0.5), 2 less for hearing 1, 2 more for
  hearing 3, clamped to 2 to 10 (source only). `SpottedLogic` (stock true) chooses between two formulas for the noticing chance; the second (old) formula is not specified (open question sb.zombie.spotted.001).
- **SB-Z7 Crawl under a vehicle (`ZombieLore.CrawlUnderVehicle`), statistical, measured (runs a, b).** A zombie can crawl under a vehicle with probability 0 (option 1 "crawlers only"), 5, 10, 25, 50, 75, 100 percent for options
  1 to 7, drawn once when it is made. Run a: 0 of 150; 13, 23, 39, 78, 119, 150 of 150; run b (250 each): option 2: 15 and 13; option 3: 26 and 24; option 4: 52 (pooled with a: 6.3, 11.2 and 22.8 percent against 5, 10 and 25;
  all within 2.2 sigma).
- **SB-Z8 Active only (`ZombieLore.ActiveOnly`), measured at one hour of the day (run a, 09:00).** Option 1 "both": zombies are always active. Option 2 "night": zombies are inactive in the day and active at night. Option 3
  "day": the reverse. Day and night are the game clock's (SB-T2). An inactive zombie is made a shambler (kind 3, run a: 60 of 60 at 09:00 with option 2),
  does not run, notices a target with a quarter of the chance (SB-Z6), and the three thresholds of its attack on a player rise by 20 points (SB-Z14: it wounds less often and less severely). Zombies change state when the phase changes (an active zombie becomes inactive
  and gets a shambler walk; an inactive one gets its stats again). Measured: option 1 and 3 at 09:00: inactive 0 of 60 each; option 2: 60 of 60 and kind 3 for all 60.
- **SB-Z9 Fake dead (`ZombieLore.DisableFakeDead`), measured for made zombies (run a).** Option 1 "world zombies" and 2 "world and combat zombies": a zombie made fake dead stays so (40 of 40 each); option 3 "never": none is
  (0 of 40). Option 2 also lets the body of a killed zombie stand up again as a fake-dead zombie: at each rot step of a zombie's body, with probability 1 in 100, and one in five of those as a crawler (source only).
- **SB-Z10 Attached weapons (`ZombieLore.ChanceOfAttachedWeapon`, with `RemoveZombieLoot`), statistical, measured (runs b, c).** When a zombie is dressed (its outfit has no weapon list of its own) it gets one attached melee
  item with probability `chance / 100`, the chance read once (SB-Q2): 211 of 500 at 40 (run b); 150 of 150 at 100 (run c; the kinds: butter knife, forks, kitchen and paring knives, scissors, screwdriver, letter opener,
  tin opener, meat cleaver, hand axe, stake). With `RemoveZombieLoot` true, a weapon whose loot multiplier is 0 (its kind multiplier is 0 after the loot settings were re-read, or it is in `LootItemRemovalList`) is not
  attached and **is not replaced**: with the melee weapon multiplier 0 and `RemoveZombieLoot` true, 123 of 150 zombies still had a weapon (the scissors and letter opener, which are of the weapon kind, were never
  attached; 27 had none); with `RemoveZombieLoot` false all 150 had one. The default chance 6 gives a weapon to 6 percent of zombies (formula only; the default start was not run).
- **SB-Z11 (quirk Q326, hoppable fence line) Thumping options (`ThumpNoChasing`, `ThumpOnConstruction`, `FenceThumpersRequired`, `FenceDamageMultiplier`), source only.** `ThumpNoChasing` false (stock): a zombie with no target that is not following a sound does
  not thump what blocks its path; true: it thumps. `ThumpOnConstruction` false: zombies do not thump player-built wall and door pieces (they behave as if no thumpable were there) and compost bins; true (stock): they do. Fences
  that can be bent: enabled when `FenceThumpersRequired` is at least 1 (stock 25; 0 or -1 off); zombies standing within the fence's length and one square either side count; a fence is damaged only while that
  count reaches the requirement, divided by (bend stage + 1) and at least 1 once it is already bent; each damaging thump is multiplied by `FenceDamageMultiplier` (stock 1, 0.01 to 100). The line that lowers a hoppable fence's health in the source draws a whole number in [0, 1), which is always 0, so that path never lowers it
  (unconfirmed; candidate quirk). Source only, needs the client (sim.zombie.thump.client.001).
- **SB-Z12 Fence lunge and fall damage (`ZombiesFenceLunge`, `ZombiesFallDamage`), source only.** Fence lunge on (stock): a zombie whose target is a character on the same level, outside a vehicle and nearer than 3.9
  squares lunges over the fence with probability 2 in 3 each time the check is made; off: never. Fall damage: a zombie that falls takes `(ease-out curve of 1.05 x fraction + fraction x U(-0.25, 0.25)) x ZombiesFallDamage`, the fraction being the impact speed over the zombie's lethal fall speed;
  at 0 it takes none; a hard fall leaves it a crawler that cannot walk with probability equal to the damage.
- **SB-Z13 Zombie armour (`ZombiesArmorFactor`, `ZombiesMaxDefense`), source only.** When a character is hit, the defence of the hit part is `(scratch defence x 0.5 + bite defence) x ZombiesArmorFactor` (stock 2),
  cut at `min(ZombiesMaxDefense, 100)` (stock 85), and the damage is multiplied by `|1 - defence / 100|` ([clothing](clothing.md) says these options do not change the clothing readings: they act here). 
- **SB-Z14 The zombie's attack on a player: wound chances, `RearVulnerability`, drag-down, measured (run a, 7,200 calls on one character; derived from the source and checked on nine settings).** On a landed attack
  the body is wounded or not by a roll against `A = 15 + weapon skill modifier - 10 x (attackers - 1)` (weapon skill modifier -5 at level 0, then -2, 0, 1, 2, 3, 4, 5, 5, 6, 7 for levels 1 to 10; attackers = zombies
  around the target, at least 1), then a laceration roll against `B = 65 - 15 x (attackers - 1)` and a bite roll against `C = 85 - 30 x (attackers - 1)` (percentages; a roll of 0 to 99 above the threshold gives the
  stronger wound; a bite needs a zombie that can bite). Side adjustments: attacker **behind** the target: A -15, B -35, C -25 (and C, B each -15 more with more than 2 attackers); attacker to **left or right**: A -30, B -27, C -7;
  an inactive zombie: +20 on all three (SB-Z8; all are easier to avoid). `RearVulnerability` 3 "high" (stock) keeps those adjustments; 2 "medium" gives back A +7, B +23, C +17 for behind and A +15, B +15, C +4 for the sides;
  1 "low" gives back everything: the rear and side attacks are as dangerous as frontal ones and no more. With A at or below 0 every landed attack wounds. Measured by 800 calls each on the upper torso of one character
  with no weapon level, zombie 2 squares away, attackers 1:

  | Side | `RearVulnerability` | No wound | Scratch | Cut | Bite | Model: no wound, scratch, cut, bite (A, B, C) |
  |---|---|---|---|---|---|---|
  | front | 3 | 116 | 375 | 200 | 109 | 88, 404, 208, 100 (10, 65, 85) |
  | front | 2 | 81 | 412 | 215 | 92 | same |
  | front | 1 | 92 | 393 | 226 | 89 | same |
  | behind | 3 | 0 | 167 | 335 | 298 | 0, 151, 337, 312 (-5, 30, 60) |
  | behind | 2 | 23 | 342 | 266 | 169 | 24, 327, 278, 171 (2, 53, 77) |
  | behind | 1 | 97 | 388 | 225 | 90 | 88, 404, 208, 100 (10, 65, 85) |
  | side | 3 | 0 | 233 | 407 | 160 | 0, 247, 386, 168 (-20, 38, 78) |
  | side | 2 | 0 | 378 | 289 | 133 | 0, 359, 305, 136 (-5, 53, 82) |
  | side | 1 | 80 | 411 | 202 | 107 | 88, 404, 208, 100 (10, 65, 85) |

  Chi-square per row (3 degrees of freedom): 12.2, 1.5, 3.2, 2.3, 1.3, 3.9, 2.3, 2.0, 1.6; the first row's "no wound" is 116 against 88 (+3.2 sigma; the three front rows pooled give 289 of 2,400 = 12.0 percent against 11.0). Crawlers: a crawler's attack lands half the time and only on the lower body (measured, [player-danger](player-danger.md) P1.6: wounds 0.449 front and 0.486 behind of 6,000 calls, the groin 0.012 and the upper leg to foot parts about 0.16 each). The
  earlier "always wounds, 38.6 percent bites" of [injury-medicine](injury-medicine.md) W6 was a character facing away from the zombie (behind, option 3). A player is **dragged down** (the attack becomes a death by
  dragging: no wound roll) when the number of attackers (whether crawlers count with `ZombiesCrawlersDragDown`, stock false, is not settled: [player-danger](player-danger.md) DG10) reaches the needed number of SB-Z2 (2, 3 or 6), the target is not in god mode and not sitting on
  the ground, and `ZombiesDragDown` is true (stock) (measured: [zombie-crowd](zombie-crowd.md), [player-danger](player-danger.md) DG10, P3). The side is the attacker's position against the target's facing (front, left, right, behind; client oracle only).
- **SB-Z15 Infection (`Transmission`, `Mortality`, `Reanimate`).** Measured and specified elsewhere: `Transmission` in [injury-medicine](injury-medicine.md) I6; `Mortality` I1 (option 1: the infection kills at once
  (source: 110 damage); 2: 0 to 30 s; 3: 30 to 60 s; 4: 3 to 12 h; 5: 2 to 3 days; 6: 1 to 2 weeks; 7: never; trait factors: see I1); `Reanimate` [player-death](player-death.md) PE7 (the body stands up
  after 0 to 30 s (2), 0 to 1 minute (3), 0 to 12 h (4), 2 to 3 days (5), 1 to 2 weeks (6) of game time; option 1 at once).
- **SB-Z16 House alarms and zombies (`ZombieLore.TriggerHouseAlarm`), source only.** True (stock): a zombie that opens a door or breaks a window of an alarmed building triggers the alarm like a player. False: it does not.
- **SB-Z17 Zombie-free spawn (`ZombieLore.PlayerSpawnZombieRemoval`), source only.** For a short time after a new character appears, zombies may not be placed in: option 1 the building of the spawn and the
  squares within 15 of its bounding box; 2 the building; 3 the room; 4 nowhere. See [player-creation](player-creation.md) (QUESTIONS sim.player.creation.spawn.zombiefree.001).
- **SB-Z18 Multi-hit (`MultiHitZombies`), source only** ([player-combat](player-combat.md) PA13): false (stock): a melee swing hits one target; true: up to the weapon's maximum hit count. Ranged weapons always keep theirs.
- **SB-Z19 Vehicles and zombies (`SirenEffectsZombies`, `ZombieAttractionMultiplier`).** `ZombieAttractionMultiplier` (0 to 100, stock 1): the loudness of an engine (the radius of the world sound a running engine makes) is the vehicle script's value times the option, kept as a whole number: at the vehicle's creation by
  the shipped vehicle Lua (the Lua reads `SandboxVars.ZombieAttractionMultiplier`) and again, as script value x option / 2, when the vehicle's part statistics are recomputed; part C measured four cars per cell at options 0, 1 and 2.5 (0; 40 to 48; 80 to 120, the model values times 2.5). `SirenEffectsZombies` (stock true), source only: while a vehicle's siren
  sounds, a repeating world sound of radius 100 and volume 60 is made from it; false: none.
- **SB-Z20 Zombie health impact (`ZombieHealthImpact`), source only.** True: living zombies on the squares within 12 of a place count like corpses for the corpse sickness (SB-C9); false (stock): only bodies count.
- **SB-Z21 Rally groups (`ZombieConfig.RallyGroupSize`, `RallyGroupSizeVariance`, `RallyTravelDistance`, `RallyGroupSeparation`, `RallyGroupRadius`), source only, client side (needs the owner's client, and the client option for group sounds).**
  A zombie joins a group when it is idle, has no target, is not in a building, not sitting, not fake dead, not in a forest zone and the group size is above 1. The nearest group within `RallyTravelDistance` squares on the same level with fewer members
  than `RallyGroupSize x factor` is joined (factor = 1 plus or minus a random 0 to `RallyGroupSizeVariance - 1` percent drawn per group, at least 0.01; a group's ideal size is at least 1); otherwise a new group starts with the zombie as leader. Members farther than `RallyTravelDistance` from the
  leader leave. An idle leader looks every 5 game minutes at the other groups' leaders within `RallyGroupSeparation` squares and walks away from them (to the opposite side, up to 10 squares); an idle member farther than
  `RallyGroupRadius` from the leader walks to a random square within the radius of the leader. Not before the player has survived two hours in single player. Group checks happen once a second.

#### Population (SB-P)

- **SB-P1 `Zombies` (1 insane, 2 very high, 3 high, 4 normal, 5 low, 6 none).** Outdoor population: option 6 is "no zombies" and no other level changes the outdoor count (measured, [zombie-population](zombie-population.md) P3). Java side, source only:
  (a) **indoor zombies of a room**, decided when the room is first seen: the room is filled with probability `1 / R`, `R` = 7, 3, 4, 6, 7, 15 for options 1, 2, 3, 4, 5 (the loot density term lowers it by `density / 2 - 2` above 4 and 2 more for a room above 100 squares; at least 2); a filled room gets
  `1 + (density / 2 - 2)`, minus 4 below 30 squares, plus 2 above 85, minus 2 in a building of fewer than 7 rooms, plus 3, 2, 1, 0, -2 for options 1, 2, 3, 4, 5, kept in 0 to 7, then a whole number uniform in {base, base + 1}; a building of more than 100 rooms
  gives a room of 20 squares or more `min(rooms - 95, 20)` plus 10, 7, 5, 0, -10 (less 6, 10 or 13 for rooms under 30, 50, 70 squares) plus a uniform 0 to 9 (indoor share measured at about 8 percent of all zombies, P6);
  (b) a randomly furnished building without an explicit count gets a count uniform in [2, upper) with upper = room area / 2 plus 4, 3, 2, 0, -4 for options 1, 2, 3, 4, 5, at most 8 and at least 3;
  (c) the decorations a new chunk gets from the world generator (corpses and blood) scale with the chunk's intensity, multiplied by 4, 3, 2, 1, 0.35, 0 for options 1 to 6 (and replaced by 128 of 255 when `Distribution` is 2).
- **SB-P2 `Distribution` (1 urban focused, 2 uniform) and `ZombieVoronoiNoise`.** Measured ([zombie-population](zombie-population.md) P1, P4, P5, [map-files](../data/map-files.md) Z1 to Z3): option 2 gives every chunk the intensity 128/255
  (0.17 zombies per chunk everywhere); `ZombieVoronoiNoise` off changes which chunks have non-zero stored intensity (206 instead of 115 in the oracle's town) and not the per-chunk rule.
- **SB-P3 The population multipliers** (`PopulationMultiplier`, `PopulationStartMultiplier`, `PopulationPeakMultiplier`, `PopulationPeakDay`): measured in [zombie-population](zombie-population.md) P5, P19; the formula that joins the three multipliers stays open (QUESTIONS sim.pop.totals.001).
- **SB-P4 Respawn and redistribution** (`RespawnHours`, `RespawnUnseenHours`, `RespawnMultiplier`, `RedistributeHours`): measured in [zombie-population](zombie-population.md) P16 to P18 (the schedule is open: sim.pop.respawn.rate.001).
- **SB-P5 `ZombieRespawn` and `ZombieMigrate` have no reader.** The configuration the game hands the population library (the multipliers, peak day, the three respawn values, redistribution, follow-sound distance and the chunk
  limits) does not contain them, and no Java code reads them; the stock `ZombieRespawn` enum (high, normal, low, none; stock 4) and the `ZombieMigrate` flag (stock true) change nothing the engine has to do
  (source only; P11 saw no effect from `ZombieRespawn` 1 together with respawn hours).
- **SB-P6 Culling (`ZombieConfig.ZombiesCountBeforeDelete`, stock 300, 0 off), source only, server.** For each connected player, when the zombies the server sends to that connection number more than the limit, up to the excess may be
  removed: each such zombie is removed with probability 1 in 10 per update (adjusted for the frame rate) when it has no target, is outdoors (not in a room, no roof), is not a reanimated player, and is farther from every player than
  (relevant range - 2) x 10 squares. Removal is counted as a cull.
- **SB-P7 `FollowSoundDistance` (stock 100, 10 to 1000), source only.** Handed to the population library as its follow-sound distance (the distance within which record-only zombies move toward world sounds; unmeasured).

#### Loot, houses and the starting kit (SB-L)

- **SB-L1 Loot kind multipliers (21 options: `FoodLootNew`, `LiteratureLootNew`, `SkillBookLoot`, `RecipeResourceLoot`, `MedicalLootNew`, `SurvivalGearsLootNew`, `CannedFoodLootNew`, `WeaponLootNew`, `RangedWeaponLootNew`,
  `AmmoLootNew`, `MechanicsLootNew`, `OtherLootNew`, `ClothingLootNew`, `ContainerLootNew`, `KeyLootNew`, `MediaLootNew`, `MementoLootNew`, `CookwareLootNew`, `MaterialLootNew`, `FarmingLootNew`, `ToolLootNew`), measured.** An item's
  kind (generator, memento, medical, mechanics, material, farming, tool, cookware, survival gear, canned food, food, ammunition, weapon, ranged weapon, key, container, skill book, recipe resource, literature, clothing,
  media, otherwise "other") picks one multiplier that multiplies the chance of every entry of that kind in every container fill ([loot-decay](loot-decay.md) L5, L9, measured). A multiplier of 0 removes the kind (the same
  value also removes it from zombie attachments with `RemoveZombieLoot`, SB-Z10, and from stories with `RemoveStoryLoot`, SB-L4). The values are copied when a world starts and when the distributions are read again (SB-Q2).
  `KeyLootNew` also sets the chance (percent) that a vehicle is made with a key in it at 25 times the option, and that a zombie carries a building key at 50 times the option, at most 90 (source only).
- **SB-L2 `RollsMultiplier`** (stock 1, 0.1 to 100): the number of rolls of a list is `int(rolls x multiplier)`, at least 1 ([loot-decay](loot-decay.md) L10, measured at 0.5, 1.5, 2, 3).
- **SB-L3 The six factor options (`InsaneLootFactor` 0.05, `ExtremeLootFactor` 0.2, `RareLootFactor` 0.6, `NormalLootFactor` 1, `CommonLootFactor` 2, `AbundantLootFactor` 3)** are the generator multiplier chosen by `GeneratorSpawning`
  2 to 7 (1 none): [loot-decay](loot-decay.md) L9, measured. They are in no screen and are written to the server file.
- **SB-L4 Removal lists.** `LootItemRemovalList` is a comma list (white space removed) of item full types or short names; a listed item has the loot multiplier 0 everywhere the multiplier is used (the item picker, zombie
  attachments with `RemoveZombieLoot`, stories with `RemoveStoryLoot`) and the shipped foraging Lua skips it (parse measured, [sandbox-options](../data/sandbox-options.md) D7). `RemoveStoryLoot` true: the shipped Lua leaves
  out of a story's clutter table every item whose loot multiplier is 0 (Lua). `RemoveZombieLoot`: SB-Z10 (measured).
- **SB-L5 `ZombiePopLootEffect`** (0 to 20, stock 0): [loot-decay](loot-decay.md) L12, measured.
- **SB-L6 Loot respawn** (`HoursForLootRespawn` 0 = off, `SeenHoursPreventLootRespawn`, `MaxItemsForLootRespawn`, `ConstructionPreventsLootRespawn`): measured by the loot pass of 2026-11-12, [loot-spawning](loot-spawning.md) LT20 (trigger when the number of whole H-hour periods of the world age goes up;
  corrects the "7 + k x H" of persistence PS7.1) and LT21 (a container is refilled when it is explored, looted, holds strictly fewer than `MaxItemsForLootRespawn` items (stock 5; 0 never), and the zone, construction, seen-hours and safehouse tests hold; the zone, construction and safehouse tests are source only there).
  Source only here: the new items get age 0, the container is marked not looted when its count changed, and the change is sent to the clients near it.
- **SB-L7 World item removal** (`WorldItemRemovalList`, `HoursForWorldItemRemoval`, `ItemRemovalListBlacklistToggle`): source only, specified in [sync-items](../protocol/sync-items.md).
- **SB-L8 Looted and diminished loot** (`MaximumLooted`, `DaysUntilMaximumLooted`, `RuralLooted`, `MaximumDiminishedLoot`, `DaysUntilMaximumDiminishedLoot`): the numbers are measured in [loot-decay](loot-decay.md) L13 (`max(1, floor(MaximumLooted x days / the days until the maximum))`, capped).
  The looted percentage is the chance that a trashed or looted story is chosen for a building ("Trashed Building" uses it as its chance; the looted, trashed and shop stories test that it is at least 1). Source only, not reachable: on a square that
  lies in no loot region both numbers are multiplied by `RuralLooted` **cut to a whole number** (0, 1 or 2: the stock 0.5 gives 0, so the looted percentage becomes the minimum 1 and the diminished percentage 0); a square of the "rich" zombie kind
  multiplies the looted percentage by 1.5. The oracle found every probed square in some region (L13), so no effect of `RuralLooted` was seen.
- **SB-L9 `MaximumLootedBuildingRooms`** (stock 50, 0 to 200): the looted, trashed and looted-shop stories are only placed in a building with at most that many rooms ([loot-stories](loot-stories.md), measured on 28 buildings).
- **SB-L10 (quirk Q321) Locked houses (`LockedHouses`, 1 never, 2 extremely rare, 3 rare, 4 sometimes, 5 often, 6 very often), statistical, measured (runs b, c).** The lock is drawn when a door or a window object is made (when the map's chunk is generated; not changed
  later by the option). **Doors**: option 1: not locked; 2, 3, 4, 5, 6: locked with probability 5, 10, 50, 60, 70 percent; one locked door in three is also locked by key (a key opens it). Fresh doors, 300 each (run c): 0; 12, 29, 142, 184, 209 locked
  (4.0, 9.7, 47.3, 61.3, 69.7 percent); keyed 0, 4, 7, 49, 69, 73. **Windows are one step shifted** (quirk, candidate for the registry): option 1 gives 5 percent (14 of 300), 2: 10 (30), 3: 50 (152), 4: 60 (168; 56 percent), 5 and 6: 70 (211, 213).
  Of the 300 windows at option 6: 71 percent. In the loaded map at option 4 (run b): 54 of 92 doors (59 percent) and 45 of 76 windows (59 percent) were locked (a few doors are always locked by their tile; the counts are small).
  A door tile flagged "forced locked" is always locked and keyed.
- **SB-L11 Survivor houses (`SurvivorHouseChance`, 1 never, 2 extremely rare, 3 rare (stock), 4 sometimes, 5 often, 6 very often, 7 always tries): [loot-stories](loot-stories.md) (steps and LT44; measured on the stock server).** The same reading of the source: option 1 stops all dressing; options 2 to 6 draw a whole number 0 to 99 and a story is tried when it is at most
  5, 10, 15, 20, 30 (6, 11, 16, 21, 31 percent); option 7 always; the plain house keeps its table and oven clutter only when the option is not 1.
- **SB-L12 `StarterKit` (stock false), Lua.** When true, a new character (single player and server, not on the client) is given a school bag worn on the back with a baseball bat (condition 7) and a hammer (condition 5) in it, and a water bottle and a bag of crisps in the main inventory,
  by the shipped new-game Lua; the engine only has to give the option's value and run the Lua.

#### Clock and weather (SB-T)

- **SB-T1 Start date, start time, day length (`DayLength`, `StartYear`, `StartMonth`, `StartDay`, `StartTime`)**: measured, [calendar-climate](calendar-climate.md) K1 to K7 and [sandbox-options](../data/sandbox-options.md) D1, D4.
- **SB-T2 (quirk Q325) Day-night cycle (`DayNightCycle`, 1 normal, 2 endless day, 3 endless night).** The clock's "is day" is true when the cycle is 2 or the time is between the season's dawn and dusk; "is night" is true when the cycle is 3 or it is not day. So at 09:00 with the cycle 3 both
  were true (measured, run a: day true, night true; with 1 and 2: day true, night false). For the season's own values (dawn, dusk, daylight hours) the source sets dawn 0, dusk 0 and daylight 0 hours for endless night and dawn 0, dusk 0 and
  daylight 24 hours for endless day, when the season is recalculated at the next day change; the cycle also drives `ZombieLore.ActiveOnly` (SB-Z8). Run c reads the season after a midnight (see the table at the end of this section).
- **SB-T3 Climate and fog cycles (`ClimateCycle`, 1 natural, 2 no weather, 3 endless rain, 4 endless storm, 5 endless snow, 6 endless blizzard; `FogCycle`, 1 normal, 2 no fog, 3 endless fog), measured (run c), the forms from the source.**
  Option 1: weather is generated as [calendar-climate](calendar-climate.md) C2 to C6. 2: precipitation and wind are forced to 0 and snow is off. 3 and 5 ("calm"): precipitation is redrawn at every hour change, uniform over 0.1 to 0.5, wind uniform over 0 to 0.3, and
  interpolated over the hour; 4 and 6 ("heavy"): precipitation uniform over 0.5 to 1.0 and wind over 0.3 to 1.0; for 5 and 6 the precipitation is snow, the ground is forced to snow and the temperature is redrawn each hour uniform over -20 to 0 degrees. Fog: 2 forces 0; 3 forces fog to 0.5 at the start and redraws it each hour uniform over 0.1 to 1;
  `ClimateCycle` 6 with `FogCycle` other than 2 acts as fog 4 (endless fog). Run c readings are in the table below.

  Run c readings on a fast clock (one game day a minute, 61 samples over about 12 game hours; lowest to highest, with the mean in brackets):

  | Setting | Precipitation | Wind | Temperature | Fog | Snowing samples |
  |---|---|---|---|---|---|
  | `ClimateCycle` 1 (natural, summer day) | 0 | 0.23 to 0.27 | 14.5 to 21.4 | 0 | 0 |
  | 2 no weather | 0 | 0 | 12.7 to 19.7 (not overridden) | 0 | 0 |
  | 3 endless rain | 0.117 to 0.491 (0.31) | 0.014 to 0.252 (0.14) | 17.2 to 25.0 | 0 | 0 |
  | 4 endless storm | 0.549 to 0.943 (0.76) | 0.336 to 0.972 (0.68) | 17.4 to 23.4 | 0 | 0 |
  | 5 endless snow | 0.132 to 0.454 (0.28) | 0.010 to 0.253 (0.11) | -19.4 to -1.6 (-9.1) | 0 | 60 of 61 |
  | 6 endless blizzard | 0.554 to 0.917 (0.72) | 0.409 to 0.962 (0.71) | -18.7 to -2.6 (-9.8) | 0.29 to 0.94 (0.52) | 61 of 61 |
  | 6 with `FogCycle` 2 | 0.541 to 0.967 | 0.419 to 0.944 | -18.5 to -2.9 | 0 | 61 of 61 |
  | `FogCycle` 2 (`ClimateCycle` 1) | 0 | 0.04 to 0.07 | 25.7 to 31.3 | 0 | 0 |
  | `FogCycle` 3 | 0 | 0.02 to 0.04 | 21.1 to 28.5 | 0.243 to 0.922 (0.58) | 0 |

  All ranges lie inside the drawn intervals; the extremes of the intervals themselves (0.1 and 0.5, 0.5 and 1.0, 0.3, -20) were not reached in 12 samples of an hourly draw, so the interval ends are source only. Part C measured the same
  cycles independently (`c_sbx2`: no weather, endless rain, storm, snow, blizzard and fog; the same ranges). For the day-night cycle after a midnight (run c): option 2: dawn 0, dusk 0, daylight 24 hours, day true, night false at 10:46; option 3: dawn 0, dusk 0, daylight 0, day false, night true and daylight strength 0 at 16:45;
  option 1: see the run folder (the normal values, dawn about 7.0, dusk about 21.6 in early summer).

- **SB-T4 `NightDarkness` (1 pitch black, 2 dark, 3 normal, 4 bright):** the lowest ambient light a moonless night keeps is 0, 0.07, 0.15, 0.25 plus 0.075 x moon x night factor (client lighting, [lighting-sky](../render/lighting-sky.md) LS1, measured); the shipped season script multiplies the weather's ambient minimum
  by 0.3, 0.7, 1, 1.3 for options 1 to 4 (Lua).
- **SB-T5 `NightLength` has no effect**: no code reads it; the dawn, dusk and daylight values did not change between 1, 3 and 5 (run a; [lighting](../render/lighting.md): the day curve is unchanged).
- **SB-T6 Time since the apocalypse (`TimeSinceApo`, value v is v - 1 months, 1 to 13).** (a) The erosion head start is `(v - 1) x 30` days ([erosion](../data/erosion.md)); (b) the radio's script days are `int((v - 1) x 30.5)` plus the nights survived, and the scripts
  are simulated up to that day at world start (source only); (c) a corpse made by the world generator is a skeleton with probability `1 / (15 - v)` (measured, run a, 200 each: v 1: 17 (8.5 percent; 1/14 = 7.1), v 7: 27 (13.5; 1/8 = 12.5), v 13: 103 (51.5; 1/2));
  (d) a new chunk gets a corpse spot with chance `1 / min(20, 5 + v)` and a blood spot with `1 / (2 x min(20, 5 + v))` (source only).

#### Water, electricity and alarms (SB-S)

- **SB-S1 `WaterShut` and `ElecShut` (nine choices) are not a rule of the running world; the shipped new-game Lua turns them into days.** On the new-game screen the Lua draws `WaterShutModifier` from `WaterShut` and `ElecShutModifier` from `ElecShut` when the modifier still has its
  default 14 (the option screen's "apply" draws always); the draw ranges (days, uniform, whole numbers) are 2: 0 to 29 (water) or 14 to 29 (electricity); 3: to 59; 4: to 179; 5: to 359; 6: to 1799; 7: 60 to 179; 8: 180 to 359; 9: never (a very large number); 1: -1 (instant:
  the shut-off has already happened) ([sandbox-options](../data/sandbox-options.md) D5, measured bounds; the draw is not seeded by the world). **A dedicated server never draws**: it keeps the modifiers of its server file (default 14); measured in run b: started with `WaterShut` 9 and `ElecShut` 7 the
  modifiers stayed 14 and 14 (and 14 for `AlarmDecayModifier`) (answers QUESTIONS sim.power.draw.001). So the engine must read only the modifiers, draw them in the new-game path as the Lua does (or run that Lua), and may treat the choices as data.
- **SB-S2 `WaterShutModifier`, `ElecShutModifier` (days; -1 to a very large number, stock 14):** the grid works while the world age in days is at most the electricity modifier ([electricity-generators](electricity-generators.md) E1, measured; the existing rule), water
  works while the world age is under the water modifier ([fluids-water](fluids-water.md), source), and -1 means it is off from the start. The elapsed-day food and fridge rules read the electricity modifier ([items-containers](items-containers.md) F4).
- **SB-S3 Alarm decay (`AlarmDecay`, 1 to 6, stock 2; `AlarmDecayModifier` is not read), measured (run b).** When the map is loaded each alarmed building draws its own decay in whole days: 2: 0 to 29, 3: 0 to 59, 4: 0 to 179, 5: 0 to 359, 6: 0 to 1799, 1: 0 (uniform; 1,584
  draws at option 4: minimum 0, maximum 179, mean 89.5, 30-day bins 251, 289, 261, 256, 255, 272). The alarm sounds when it is set off only if the building's grid still has power at that day: world age in days is at most the electricity modifier plus the decay; the alarm then repeats
  its sound at the building's centre and the sound is sent to clients; the alarm is spent either way. `AlarmDecayModifier` (stock 14) is not read by anything (its value stayed 14 in runs a and b).
- **SB-S4 House alarm frequency (`Alarm`, 1 never, 2 extremely rare, 3 rare, 4 sometimes (stock), 5 often, 6 very often), measured (run b), statistical.** When the map is loaded, each building with more than two rooms is alarmed with probability `1 / N`, `N` = 9 if the electric grid exists at that time
  (world age in days at most the electricity modifier; normally) else 11, then +5, +3, 0, -3, -5 for options 2, 3, 4, 5, 6; option 1: no alarm. Measured at option 6 (N = 4, 25 percent): 1,584 of 6,203 buildings with more than two rooms (25.5 percent); none of the 3,773 smaller buildings. At the stock option N = 9: 11.1 percent (formula only).

#### Experience (SB-X)

- **SB-X1 The experience multipliers (`MultiplierConfig.Global`, `GlobalToggle` and 35 skill options), measured (run a, exact: all 250 rows linear).** Experience that is added with the boost flag (the normal gain from actions; the five-argument add-experience call of the Lua API section with the boost flag true) is multiplied
  after the profession, trait and boost rules ([body-skills](body-skills.md) X2) by the global multiplier when `GlobalToggle` is true (stock), and by the skill's own option when it is false; the other skills' options and the global one are then ignored (run a: each of 8 skills with its own option at 9 and the toggle true gave
  0, 0.5, 2, 7 times the base for the global values 0, 0.5, 2, 7 and 1 for 1). A gain without the boost flag is not multiplied (100 stayed 100 with the global at 3). The result is limited to 0 and the level-10 total. Base gains of 100 by a character with no boost map: 25 for 32 skills, 100 for Fitness, Strength and Sprinting (the 0.25 reduction does
  not apply to them): at skill options 0, 0.5, 1, 3, 10 the gain was 0, 12.5, 25, 75, 250 (and 0, 50, 100, 300, 1000). The 35 skills with an option: Fitness, Strength, Sprinting, Lightfoot, Nimble, Sneak, Axe, Blunt, SmallBlunt, LongBlade, SmallBlade, Spear, Maintenance, Woodwork, Cooking, Farming, Doctor, Electricity, MetalWelding, Mechanics, Tailoring,
  Aiming, Reloading, Fishing, Trapping, PlantScavenging, FlintKnapping, Masonry, Pottery, Carving, Husbandry, Tracking, Blacksmith, Butchering, Glassmaking (LongBlade included: measured, 100 gave 25, 75 at 3). The seven category skills (Combat, Firearm, Crafting, Survivalist, PhysicalCategory, Agility, FarmingCategory) have no option and gain nothing from that call (delta 0 in every row).
  The shipped farming Lua also reads `MultiplierConfig.Farming` (Lua).
- **SB-X2 Media and dismantle cut-offs (`LevelForMediaXPCutoff` 3, `LevelForDismantleXPCutoff` 0), Lua.** A character gets experience from radio and television programmes only while its level in the programme's skill is below the cut-off (a level at or above gets none), and from dismantling
  furniture only while its level in the scrap's skill is below the cut-off (0: never; Electricity always gets it).
- **SB-X3 `MinutesPerPage` (stock 2, 0 to 60), Lua.** Reading time per page in game minutes (a negative value, which the option does not allow, would be 2); the shipped reading action divides it by the reader's speed factors.
- **SB-X4 `LiteratureCooldown` (stock 45 days), source only.** A book, magazine or recipe is "read" for this many days after it was read: it counts as read while the nights survived are fewer than the day it was read plus the cooldown (the day count is the nights survived).

#### Character (SB-C)

- **SB-C1 Creation points (`CharacterFreePoints`, -100 to 100, stock 0; `NegativeTraitsPenalty`, 1 none, 2 one point per 3 negative traits, 3 per 2, 4 one per negative trait after the first), Lua.** The points to spend on the creation screen are the base points plus the cost of
  the chosen items plus `CharacterFreePoints` minus the negative-trait offset, `floor(n / 3)`, `floor(n / 2)` or `n - 1` for options 2, 3, 4 with `n` the number of chosen traits of negative cost (0 for option 1). Nothing for the engine but the values ([player-creation](player-creation.md)).
- **SB-C2 `ConstructionBonusPoints` (1 very low to 5 very high, stock 3), Lua.** The bonus health of something the player builds is multiplied by 0.5, 0.7, 1, 1.3, 1.5 for options 1 to 5; total health = the script's base health + bonus x factor + (highest relevant skill level x the script's health per level).
- **SB-C3 Statistics and endurance (`StatsDecrease`, `EndRegen`).** `StatsDecrease` 1 to 5 multiplies hunger, thirst, fatigue and the related statistics by 2.0, 1.6, 1.0, 0.8, 0.65: measured ([body-skills](body-skills.md) B1 to B3, [sandbox-options](../data/sandbox-options.md) D3). `EndRegen` 1 to 5 multiplies the endurance a character gains while **asleep** by
  1.8, 1.3, 1.0, 0.7, 0.4 (source only; no awake rule reads it).
- **SB-C4 `Nutrition` (stock true), source only.** When false the nutrition model does not update: weight, calories, carbohydrates, lipids and proteins stay as they were (a new character: 80 kg, 800 calories), no weight change and no effects of weight; when true they change with time and eating.
- **SB-C5 Injury options (`InjurySeverity`, `BoneFracture`, `WoundInfectionFactor`).** `InjurySeverity` 1 to 3 scales healing times by 0.5, 1, 1.5 and wound pain by 0.7, 1, 1.3: measured ([injury-medicine](injury-medicine.md) W4). `BoneFracture` false: no fracture is made by a fall (the draw then falls through to a deep wound or
  stiffness), by a vehicle hit or by other damage (stock true; source only). `WoundInfectionFactor` (0 to 10, stock 1), **measured (run a, exact)**: the character's general wound infection level is the sum of the wound infection levels of its infected wounds, times 10, times the option, at most 100, and 0 when the option is 0
  (two wounds with 0.5 and 0.8: 13 at 1, 0 at 0, 6.5 at 0.5, 65 at 5, 100 (capped from 130) at 10, 1.3 at 0.1). The level has one effect on the player: when the Sick moodle is at its highest level and the level is above the zombie infection, health falls like the severe-moodle loss; it does not feed any other statistic (source only;
  explains "no effect found" of [injury-medicine](injury-medicine.md) D15 for the stock states).
- **SB-C6 Muscle strain and discomfort (`MuscleStrainFactor` stock 0.7, `DiscomfortFactor` stock 0.8), source only.** Every stiffness added to a muscle by attacking, shooting, climbing, leg strain and strain actions is multiplied by `MuscleStrainFactor`; at 0 none is added. Worn items' discomfort modifier is multiplied by `DiscomfortFactor`
  (0: no discomfort from clothing and bags).
- **SB-C7 Clothes (`AllClothesUnlocked`, `NoBlackClothes`, `ClothingDegradation`).** `AllClothesUnlocked` (stock false): the creation screen offers every clothing item and uses a different spacing (Lua). `NoBlackClothes` true: the lowest brightness of a random outfit colour is 0.2, false: 0.1 (up to 0.9; [clothing-outfits](../data/clothing-outfits.md) O10, measured).
  `ClothingDegradation` (1 disabled, 2 slow, 3 normal, 4 fast), source only: the blood and dirt added to worn clothes by an event is 0 at option 1, a uniform 0.001 to 0.01 at 2, 0.05 to 0.1 at 3, 0.01 to 0.05 at 4; the dirtiness a worn item gains per update is 0.00025 at 2, 0.025 at 4 and 0.0025 otherwise;
  a made zombie is dirtied, bloodied and given holes by `((option - 1) / 2)^2` (0 at option 1: none; 0.25 slow; 1 normal; 2.25 fast) times its draws and the world age in months (at most 24 counted).
- **SB-C8 Blood (`BloodLevel`, 1 none, 2 low, 3 normal, 4 high, 5 ultra gore; `BloodSplatLifespanDays`, stock 0), source only, decoration.** The number of floor splats from a hit is the weapon's splat number times 0 (option 1: none, also no giblets or splatter sound), 0.5, 1, 2, 5 (a zombie's own death splats scale alike). Splats older than `BloodSplatLifespanDays` days (when above 0) are removed when their object or chunk is updated or loaded (0: never).
- **SB-C9 Corpses (`HoursForCorpseRemoval` stock 216 hours, -1 never; `DecayingCorpseHealthImpact`, 1 none, 2 low, 3 normal, 4 high, 5 insane).** Body removal and rot stages, source only ([sync-items](../protocol/sync-items.md), stored fields in [corpses](../save/corpses.md)): a rot stage lasts hours / 3 (hours / 4 for animals), a zombie body is removed when its age reaches the hours (a skeleton one stage later); 0 or less: never removed.
  Corpse sickness: with `n` bodies counted near the character, `n` above 5, the food-sickness rate per update is `FoodSicknessDecrease x k x min(n - 5, 20)` with `k` = 0.01 (low), 0.07 (normal), 0.11 (high), 1 (insane) and 0 for none ([player-stats](player-stats.md) PQ6; the cap 25 - 5 = 20 is the flies' sound limit); the
  moodle and the flies' sound only exist when the option is not 1 (source only).
- **SB-C10 `EasyClimbing` (stock false), source only** ([player-traversal](player-traversal.md) TF11): true: a climb over a wall or fence never struggles (always succeeds), a rope climb never falls, and the path finder may route players over tall fences.
- **SB-C11 Literature screens (`MetaKnowledge`, `SeeNotLearntRecipe`), Lua and source.** `MetaKnowledge` 1 shows all recipes of a book including the unknown, 2 shows unknown ones as "???", 3 hides them (Lua). `SeeNotLearntRecipe` true (stock): the recipe lists treat a recipe that needs learning as known (every
  "is this recipe known" question that does not ask to ignore the option answers yes), so the lists of an item's recipes and the "show recipes" menu entry show them; false: only recipes the character has learned or that need no learning. The actual crafting check uses the character's learned recipes, not the option (source only).


# Part C: climate, nature, farming, vehicles, animals, generators, events, firearms, map

### Scope and method

Part C covers 100 of the 269 options (the table of [sandbox-options](../data/sandbox-options.md)): climate and weather, nature, farming, vehicles, animals, generators and fire, food decay (listed only), events, firearms, map and basements, plus 13 options that were in neither part's list (`DayNightCycle`, `ClimateCycle`, `FogCycle`, `NightDarkness`, `NightLength`, `LockedHouses`, `SurvivorHouseChance`, `ZombieAttractionMultiplier`, `MultiHitZombies`, `RearVulnerability`, `SirenEffectsZombies`, `MetaKnowledge`, `SeeNotLearntRecipe`). For every option: what it changes (every enum value), which side reads it (Java engine system, or the shipped Lua, which then runs unmodified and needs only the value in the right place), and whether the oracle reproduced it. **Confirmation levels:** *measured* (the stock dedicated server, runs `c_sbx1` and `c_sbx2`, or an earlier spec's measurement cited), *data* (read from shipped data or tables), *source only* (read in the decompiled source or the shipped Lua, not reproduced). Every constant is *derived* from a mechanism (a table the game uses); nothing here is fitted, so no hold-out run applies; formulas checked on all measured rows are noted per rule.

### SB-O The Lua table and the option objects (cross-cutting; read this first)

Two copies of the option values exist in a running game: the **option objects** (`getSandboxOptions():getOptionByName(name):getValue()`) and the Lua global table **`SandboxVars`** (named tables nested: `SandboxVars.Map.AllowMiniMap`). The Java side reads the objects; much of the shipped Lua reads `SandboxVars` directly and some of it reads the objects.

- **SB-O1 (measured, run `c_sbx1` V0; exact).** Setting an option on its object (`setValue`) does **not** change `SandboxVars`; `getSandboxOptions():toLua()` copies every object into the table, after which the table holds the new value (six options set to 1: the table kept 3, 3, 3, 3, 4, 1 until `toLua`, then read 1 each). Consequence: a scripted change of an option that the shipped Lua reads from the table has no effect until `toLua()` (or the load path that does it) runs. The game does this at load, at join and when an admin applies changed options; an engine must do the same copy at the same moments and keep the two in step.
- **SB-O2 (measured; consequence for earlier specs).** The earlier water measurement of `PlantResilience` (spec/sim/farming.md F9, "no visible effect") set only the object, so the shipped Lua still read 3. With the table synced the option has a large effect (SB-F4). Options read through `SandboxVars` by the shipped Lua (list in the unified table, column reader = "Lua table") are the ones affected; options read through `getOptionByName` or by Java are not.
- **SB-O3 (data).** Which side reads which option is in the unified table; an option whose reader is "Java" needs an engine system, an option whose reader is "Lua table" or "Lua object" needs only the table or object with the right value and the shipped Lua runs unmodified.

### SB-F Farming (all options in this group are read by the shipped Lua; nothing to implement but the values)

The farming system, the crop table and every rule below run in the shipped Lua (`SFarmingSystem`, `SPlantGlobalObject`, `farming_vegetableconf`, `ISFarmingMenu`). Source: shipped Lua read as behaviour (class E read), confirmations by `c_sbx1`.

- **SB-F1 `FarmingSpeedNew` (double 0.1 to 100, default 1; measured in spec/sim/farming.md F2, exact to 2 percent).** Every stage length is divided by the value (a nominal stage of N hours takes N / value hours, then a uniform whole-number offset of -12 to +12 hours is added and the result is at least 1). Read from the option object. The old enum `Farming` (1 to 5) is **not read**: the code that used it is commented out in the shipped Lua (measured: stage length independent of `Farming`, farming.md F2). So `Farming` has no effect (source: dead code; measured negative).
- **SB-F2 (quirk Q322) `FarmingAmountNew` (double 0.1 to 10, default 1; measured negative, run `c_sbx1` F1; exact).** The harvest count function applies the factor to a variable it never returns, so **the option has no effect on the number of vegetables**. Measured by calling the shipped function for a carrot plant (min 3, max 6, authorized 10 to 15) at plant health 30, 60, 100 with the option at 0.1, 1, 2 and 10, 400 draws each: means 2.46, 2.43, 2.45, 2.41 (health 30), 5.53, 5.49, 5.43, 5.51 (60) and 9.52, 9.48, 9.42, 9.48 (100), no trend. The product `floor(count x option)` is left in a global Lua variable (0, 3, 6, 20 after a count of 3 at 0.1, 1, 2, 10): a side effect that nothing reads. Quirk: registry row proposed (Q-row F-amount). Harvest counts by health (farming.md F5) hold at every setting.
- **SB-F3 `PlantAbundance` (enum 1 to 5, default 3; source only, dead).** Its only use is in commented-out code: no effect on the harvest. `FarmingAmountNew` and `PlantAbundance` are both dead for the count.
- **SB-F4 `PlantResilience` (enum 1 to 5 very high to very low, default 3; measured, run `c_sbx1` F2; exact; read from the Lua table).**
  1. The hours between two water drops of every plant (a drop is 1 point, 2 with weeds, plus one more per 10 points of flies): 12, 8, 5, 3, 2 for options 1 to 5 (the counter counts hour changes seen by the ten-minute clock). Measured water of 12 plants (carrots, tomato, kale) after 24 hours from 100: 98, 97, 95, 92, 88 for options 1 to 5 (every plant equal), i.e. 2, 3, 5, 8, 12 drops in 24 hours as 24/12, 24/8, 24/5 (4.8, the counter carries over), 24/3, 24/2.
  2. The disease check each drop (mildew, aphids, slugs, flies start) draws a uniform whole number from 0 up to `roll - 1` (roll 200, doubled for a bonus-yield plant, halved for weeds, halved again for a cursed plant) and succeeds when it is at most `chance`, with `chance` = the water missing below the plant's need (0 if watered) minus 8, 4, 0, -4, -8 for options 1, 2, 3, 4, 5 (negative corrected to 0). Source only (no disease appeared in 24 hours at any option).
- **SB-F5 `PlantGrowingSeasons` (boolean, default true; measured in farming.md F3, F8; exact/statistical).** Off: no sowing in a bad month curses the plant, no bonus yield, no month checks. On: the month tables of the crop decide (farming.md F3, F8), plus: a plant outdoors in a bad month that is not hardy gets cursed at each health tick and loses `3 x badMultiplier` health; in winter outdoors every plant that is not cold-hardy gets cursed; a house plant outdoors in winter loses `1.5 x badMultiplier`; fertiliser has no effect in winter. Rules after the first are source only. Read from the option object, so a scripted change works at once (measured: the sowing health changed with it).
- **SB-F6 `KillInsideCrops` (boolean, default true; measured, run `c_sbx1` F3; statistical).** On: every plant that stands on an inside square that is not a greenhouse room, and is not a house plant crop, loses `1 x badMultiplier` health at each health tick (every second hour) in addition to the ordinary change. Off: no such loss. Measured on six indoor plants over 12 hours of unchanged state (carrots, tomato, kale at water 100, month July, seasons off): mean health 50 to 44.4 with the option on and 50 to 51.9 with it off; the gap of 7.5 points in 12 hours is above the 6 points (6 ticks x 1) of the loss alone and is not further isolated (what else was happening: the weather branch "sunny or not" was not forced; kale differs by crop). Plants indoors without the loss still gain only the reduced indoor amount (farming.md F11).
- **SB-F7 `PlaceDirtAboveground` (boolean, default false; source only).** The tile test of the farming menu allows plowing on an upper floor only when the option is true (ground floor: always). A menu rule, runs in the shipped Lua; nothing for the engine.
- **SB-F8 `CompostTime` (enum 1 to 8, default 2; measured, SB-F9).** The hours of rotting before a food in a composter becomes compost: 168, 336, 504, 672, 1008, 1344, 1680, 2016 for 1 to 8 (1, 2, 3, 4, 6, 8, 10, 12 weeks). A rotten or composting-flagged food in a composter gains the elapsed game hours as compost time (only while the composter holds less than 100); at the threshold it is removed and the composter's compost rises by twice the food's hunger value (or ten times its weight when it has none), capped at 100. Read by an engine system (the composter object's update). 
- **Reader summary:** `Farming`, `PlantAbundance`: nobody (dead code); `FarmingSpeedNew`, `FarmingAmountNew`, `PlantGrowingSeasons`, `KillInsideCrops`, `PlaceDirtAboveground`: option object read by Lua; `PlantResilience`: Lua table; `CompostTime`: Java (composter update).

### SB-N Nature and foraging

- **SB-N1 `NatureAbundance` (enum 1 to 5 very poor to very abundant, default 3; data, source only).** The foraging system multiplies the refill of each foraging zone by `1 + b/100` with `b` = -75, -50, 0, 50, 100 for 1 to 5, i.e. x0.25, 0.5, 1, 1.5, 2 (a zone definition can name another abundance option, none of the shipped ones does in the data read: the default key is this option). Shipped Lua reading the Lua table (`forageSystem`); nothing to implement but the table.
- **SB-N2 `FishAbundance` (enum 1 to 5, default 2; source only; statistical).** The number of fish at a position of the fishing grid is `floor(noise x 40 x option / 5)` where `noise` is a per-position value in 0.5 to 1.0 drawn from the world seed (the school map), then the fishing zone rules apply (a zone can override). So the school size scales linearly with the option: 0.2, 0.4, 0.6, 0.8, 1.0 of the base for 1 to 5. Java (the fish-school manager). Not reachable by the scripted server (needs water squares and zones): unreached.
- **SB-N3 `ClayLakeChance`, `ClayRiverChance` (double 0 to 1, default 0.05; source only).** World generation feature table: for ground tiles with the four blend-sand names near lakes (rivers) a tile is replaced by clay with the given probability, in the generated biomes only. The value is read by name from the option objects at generation time. Unreached (map generation).
- **SB-N4 `MaximumRatIndex` (integer 0 to 50, default 25), `DaysUntilMaximumRatIndex` (0 to 365, default 90) (measured, run `c_sbx1` N1; exact).** The rat index `I` that every vermin rule uses: 0 when the maximum is 0 or below; the maximum when the days option is 0 or below; else `days = max(1, floor(world age in days))`, `days = min(days, daysOption)`, `I = max(1, floor(maximum x days / daysOption))` (integer arithmetic). Measured for maximum in {0, 1, 10, 25, 50}, days option in {0, 1, 90, 365}, world ages 0, 12, 24, 36, 240, 1,080, 2,160, 5,000, 12,000 hours: 180 of 180 equal the rule (for example 25 and 90: 1, 1, 1, 1, 2, 12, 25, 25, 25; 50 and 365: 1, 1, 1, 1, 1, 6, 12, 28, 50). The world age in days counts from the world's start.
  Uses of `I` (source only; statistical): (1) at chunk creation and when a chunk is loaded, on a square that can hold vermin (not water, not a vehicle square, not an upper-floor outdoor square, floor solid; not in a town zone for a roadside square, basements always) a rat group spawns with probability `I / R` where `R` = 400, halved on poor-street squares and in trailer parks, doubled in rich zones, halved below ground (garbage squares only for the after-load pass); the group size is a uniform draw from 1 up to `min(7, max(1, I / 10 x 2 on poor streets))`; (2) outdoor raccoons: probability `I / 600` per outdoor square with trash; (3) the "Rat Infested House" building story has chance `I / 10` (the story is dropped altogether when the maximum is 0); (4) a rat-room story fills squares with probability scaled by `I` capped at 90. Reader: Java.
- **SB-N5 `MaggotSpawn` (enum 1 in and around, 2 in only, 3 never; default 1; source only; statistical).** When a corpse's decay stage advances (up to 3 times in its life), outside winter: with probability 1/5 per step (1/3 in summer) a maggot item appears in the corpse's own container (poison power 5 if the body was a zombie); and, unless the option is 2, with probability 1/10 per step (1/6 in summer) a maggot is dropped on the corpse's square at a random place. With option 3 nothing happens. Java (corpse update). Corpse stage timing belongs to the corpse-removal options (part B).
- **SB-N6 `EnablePoisoning` (enum 1 true, 2 false, 3 only bleach poisoning disabled; default 1; source only).** The evolved-recipe menu (cooking) of the shipped Lua refuses poisoned ingredients as "disabled" when the option is 2, or when it is 3 and the added item is bleach. Reads the Lua table. Nothing for the engine except the value.
- **SB-N7 `EnableTaintedWaterText` (boolean, default true; source only).** On: the fluid container's tooltip and name show "tainted" and merge listing by fluid; off: the label is dropped and tainted water is listed under the plain water name. The tainted flag and the poison are unchanged. Java (fluid container text) and shipped Lua menus. Cosmetic.

### SB-V Vehicles

Shipped Lua (`server/Vehicles/Vehicles.lua`, run at vehicle creation) reads the table for `VehicleEasyUse`, `LockedCar`, `ChanceHasGas`, `InitialGas`, `ZombieAttractionMultiplier`, `CarGasConsumption`; the rest is Java. Vehicles in the measurements were made by the scripted `addVehicleDebug("Base.CarNormal", ...)` (the stock picks one of several models; tank capacity 34 to 59), 60 per cell, the Lua table synced (SB-O1). Run `c_sbx1` V1 to V4.

- **SB-V1 `EnableVehicles` (boolean, default true), `CarSpawnRate` (enum 1 none to 5 high, default 3 low), `TrafficJam` (boolean, default true) (source only; statistical).** A chunk gets vehicles when the spawn rate is not 1 and vehicles are enabled: for each vehicle zone it overlaps the zone rule runs. In a parking-style zone, per stall, with `s` the vehicle type's spawn chance (percent from the vehicle zone data): option 2: `ceil(s / 10)`, option 3: `ceil(s / 1.5)`, option 4: `s`, option 5: reading unresolved (the decompiled arm reads as the constant 2, which cannot be right for "high"; open question sim.sandbox.carspawn.001); forced zones use 100; a vehicle is made when a uniform draw 0 to 99 is at most the chance. Traffic-jam zones (named jam zones and polylines) fill only when `TrafficJam` is true ("R" jam zones fire with probability 10 percent). Java (chunk generation). Unreached: needs chunk creation.
- **SB-V2 `CarAlarm` (enum 1 never to 6 very often, default 3; source only).** Per spawned vehicle that is not a burnt or smashed model, alarmed with probability `a/100` with `a` = never (no alarm), 3, 8, 15, 25, 50 for options 1 to 6 (note: option 3 = 8 and default 4 = 15; the stock default option 3 is therefore 8 percent). An unlocked non-"good" car has its alarm removed by the door code (SB-V4). Java (chunk generation) plus Lua. Unreached.
- **SB-V3 (quirk Q323) `InitialGas` (enum 1 very low to 6 full, default 2) and `ChanceHasGas` (enum 1 low, 2 normal, 3 high, default 2) (measured, run `c_sbx1` V1; statistical).** At creation, for a car that is not a "good car" (SB-V6): the tank is filled at all with probability `p` = 20, 45, 95 percent (+1: the draw 0 to 99 is at most `p`) for `ChanceHasGas` 1, 2, 3; otherwise 0. When filled, with `C` the tank capacity: normal (options 3 and **6**): amount = uniform whole number from `m` to `M - 1` with `m` uniform in [3, C/3), `M` uniform in [C/3, C/2); very low (1): `m` = 1, `M` uniform in [2, C/5); low (2): `m` = 1, `M` uniform in [4, C/4); high (4): `m` uniform in [5, C/2), `M` uniform in [C/2, C); very high (5): `m` uniform in [8, C/2), `M` = C. **Option 6 ("Full") has no branch: it behaves exactly like 3** (measured: mean 14.0 against 14.8 for option 3, tank never full). Quirk: registry row proposed. Measured fill (60 cars each, tank 34 to 59): chance 3 empty 3, 2, 0, 6, 0, 1 of 60 for gas options 1 to 6; at gas option 3: chance 1 gave 41 of 60 empty, chance 2 gave 25 of 60 (the formula gives 79, 54 and 4 percent: 41 is 68 percent, 25 is 42 percent, 3 is 5 percent, each within about 2 sd; n small); means of the non-empty tanks 4.6, 5.8, 14.8, 25.5, 27.0, 14.0 (options 1 to 6). A "good car" (SB-V6) gets a tank filled to a uniform draw between 2/3 of capacity and capacity (the high values 24 to 43 seen in the cells of options 1 and 2).
  With `VehicleEasyUse` (SB-V5) the tank is set to full in every car.
- **SB-V4 `LockedCar` (enum 1 never to 6 very often, default 4; measured, run `c_sbx1` V2; statistical).** Per car, the chance `c` that the front-left door is locked (the other doors copy it; each door has 5 percent "lock broken" independently): `c` = -1 (never), 15, 30, 50, 65, 80 percent for options 1 to 6, drawn as "0 to 99 is at most c" (so +1 percent); a "good car" has all doors locked unless the option is 1; a car that is found open also has its alarm removed. Measured front-left locked of 60: 0, 9, 22, 34, 33, 50 for options 1 to 6 (15, 37, 57, 55, 83 percent; formula 0, 16, 31, 51, 66, 81; option 5 is 2 sd low), the number of good cars among them 6, 3, 7, 2, 7, 4. The trunk door has its own draw with the same chances.
- **SB-V5 `VehicleEasyUse` (boolean, default false; measured, run `c_sbx1` V2; exact for the listed effects).** On: all doors unlocked and not broken, the battery full, the tank full, the engine at quality 100 and condition without a draw; the engine starts without a key (the start check accepts it), the key is put in the glove box (`trySpawnKey`: the key is added to the glove box on creation), and the cold-start failure of the engine is skipped; the context-menu name shows the key icon. Measured on 6 cars: doors unlocked 6 of 6, engine quality 100 in all 6, tank 33/37 to 51/59 (not exactly the nominal capacity: the amount read is the part's content, capped by the usable capacity; not isolated); with the option off, quality 95 to 100, tank 0 to 5, 2 of 6 front-left locked.
- **SB-V6 `RecentlySurvivorVehicles` (enum 1 none to 4 high, default 2; measured, run `c_sbx1` V3; statistical).** At creation a vehicle becomes a "good car" with probability 0, 10, 30, 50 percent (the draw 0 to 99 is below the number) for options 1 to 4. A good car has a battery charge uniform in 0.8 to 1, a tank filled to between 2/3 and all, locked doors (unless `LockedCar` is 1) and no random door unlock chance. Measured of 60: 0, 3, 14, 32 for options 1 to 4 (formula 0, 6, 18, 30).
- **SB-V7 `CarGeneralCondition` (enum 1 very low to 5 very high, default 3; measured, run `c_sbx1` V3; statistical).** Applied to each part's starting condition `x` (after the model's own random condition and chance of spawning damaged), then limited to 0 to 100: very low: `x - U(0.3x, U(0.3x, 0.9x))`; low: `x - U(0.1x, 0.3x)`; normal: unchanged; high: `x + U(0.2x, 0.4x)`; very high: `x + U(0.5x, 0.9x)` (`U(a,b)` = uniform real). Measured on non-good cars (the sum over all parts of the missing condition, 32 to 40 cars per cell): 1,888, 860, 159, 25, 0 for options 1 to 5; engine condition mean 51.4, 78.5, 97.8, 99.7, 100.
- **SB-V8 (quirk Q324) `CarDamageOnImpact` (enum 1 very low to 5 very high, default 3; measured, run `c_sbx1` V4; statistical).** A crash of strength `d` first divides: modifier `m` = 1.9, 1.6, 1.3, 1.1, 0.9 for options 1 to 5; **front** impact: damage `int(|d| / m)` to the front parts; **rear** impact: `int(|d| / m / m)`, i.e. the modifier is applied twice (quirk, registry row proposed). Then the occupants are hurt by SB-V9. Measured (a crash of 40 on 8 fresh cars per cell, sum of lost part condition): front 99.8, 122.4, 141.9, 153.3, 196.5; rear 63.5, 93.9, 158.8, 226.6, 352.3 for options 1 to 5. Damage per point is not constant (parts differ), so the rear/front difference is the measured fact, the double division is the source reading.
- **SB-V9 `PlayerDamageFromCrash` (boolean, default true; source, partly in spec/sim/player-vehicles.md PV10).** Off: occupants take no crash damage (god-mode occupants never do). `DamageToPlayerFromHitByACar` (enum 1 none to 5, default 1): see injury-medicine W8 and player-vehicles PV11 (measured damage); the source gives a damage multiplier 0, 0.5, 1, 2, 5 for 1 to 5 applied to the hit damage `(v - 2)^2 / 32.4`, which differs from the "effective speed x1, 1.5, 2, 3" fit of W8 for options 2 to 5; open question sim.sandbox.carhit.001 (needs a re-measure of the part count and the damage per part at the five options).
- **SB-V10 `ZombieAttractionMultiplier` (double 0 to 100, default 1; measured, run `c_sbx1` V3; exact).** The engine loudness of a car (the radius of the noise an engine makes, from the vehicle script) is multiplied by the option (stored as a whole number, cut): at creation by the shipped Lua (`engine loudness x option`), and when parts are recomputed by the engine (`script loudness x option / 2` as a float). Measured 4 cars per cell: option 0: 0 0 0 0; 1: 40 48 41 48; 2.5: 100 100 120 80 (the model values 32, 40, 48 x 2.5 = 80, 100, 120). Reader: Lua table (creation), Java (part recomputation).
- **SB-V11 `SirenEffectsZombies` (boolean, default true) and `SirenShutoffHours` (double 0 to 168, default 0; source only).** A siren that is sounding (a police vehicle's siren, switched on) makes a world sound at the vehicle's square every 1/6 s of update (radius 100, volume 60) when the first option is true. The siren switches itself off when the hours since it started exceed `SirenShutoffHours` (0 or less: never; the start time is clamped to the world age, so a clock set back counts from the set-back age). Java.
- **SB-V12 `CarGasConsumption` (double 0 to 100, default 1; source only).** The fuel the engine burns per update in the shipped Lua is `speed / gasMultiplier x option`: a plain factor on the consumption (0: free fuel). Reader: Lua table.
- **SB-V13 `FuelStationGasInfinite`, `FuelStationGasMin`, `FuelStationGasMax`, `FuelStationGasEmptyChance` (boolean; double 0 to 1, default 0 and 0.8; integer 0 to 100, default 20; source only; see run results).** A fuel pump tile has a nominal maximum `N` (tile property). The first time the pump's amount is asked, if the infinite option is true the answer is 1,000 and nothing is stored. Otherwise, if the pump has no stored amount and its square has power (a generator reaches it with exterior generators allowed, or the grid is on), the amount is drawn: a uniform real between `N x min` and `N x max` (if `min` > `max`, `min` takes the value of `max`), cut to a whole number; it is 0 when the square is flagged no-gas or with chance `empty` percent; then it is stored. Without power the amount stays unset and the answer is -1 (not an error: the first read after the power returns draws). When the result is 0, with 1/2 chance a sign is placed on an adjacent free square (brand sign by the zone's type). Java (world object).
- **Gaps:** `CarSpawnRate` high value; `TrafficJam`, `CarAlarm`, `EnableVehicles`: chunk creation not scriptable; `VehicleStoryChance` is in SB-E.

### SB-A Animals (all `Animal*` options; Java except the two path/track generators noted)

Measured on the stock server with a cow, an ewe, a sow and a hen made by script, the options set on the objects (the Java reads the objects): run `c_sbx1` A1 to A3. The six "speed" options share one value set: 1 ultra fast, 2 very fast, 3 fast, 4 normal (default), 5 slow, 6 very slow.

- **SB-A1 `AnimalAgeModifier` (enum 1 to 6; measured; exact).** Days of age gained per day survived: **90, 10, 5, 1, 1, 1** for 1 to 6 (options 5 and 6 are not slower than normal). Read from the animal's age-growth rate (measured by calling it: 90, 10, 5, 1, 1, 1); used when the animal ages in the loaded world (the animal's age jumps to `days survived + (rate - 1)`) and when the animal was away (hours / 24 x rate).
- **SB-A2 `AnimalPregnancyTime` (enum 1 to 6; measured; exact).** The pregnancy length of the animal's definition (cow 280, sow 120 days in the data) is multiplied by 0.01, 0.2, 0.7, 1, 2, 3 for 1 to 6, cut to a whole number, minimum 8. Measured: cow 8, 56, 196, 280, 560, 840; sow 8, 24, 84, 120, 240, 360. The wait before the next pregnancy (cow 70, sow 7 in the data) is multiplied by the same factors and cut with no minimum: cow 0, 14, 49, 70, 140, 210; sow 0, 1, 4, 7, 14, 21.
- **SB-A3 `AnimalMilkIncModifier` and `AnimalWoolIncModifier` (enum 1 to 6; measured for wool; exact).** The growth per update of milk (wool) is multiplied by 30, 5, 2.5, 1, 0.7, 0.2 for 1 to 6 (then by the gene value, a stress factor 40 / stress above 40, and 0.2 for the "poor milk/wool" disorder). Measured wool growth of one ewe: 0.0228, 0.00381, 0.00190, 0.00076, 0.00053, 0.00015 (ratios 30, 5, 2.5, 1, 0.7, 0.2 to the normal value). Milk read 0 for the adult cow made (a cow that cannot give milk yet): milk uses the same table (source only).
- **SB-A4 `AnimalStatsModifier` and `AnimalMetaStatsModifier` (enum 1 to 6; source only).** The hunger and thirst increase per update of an animal is multiplied by 4, 2, 1.5, 1, 0.7, 0.2 for 1 to 6; for the "meta" option the same factors apply to animals simulated while their area is unloaded (hunger and thirst steps taken by the away-update). Both apply (a meta animal gets both). A server option can also divide the increase at very high game speed.
- **SB-A5 `AnimalEggHatch` (enum 1 to 6; measured; exact).** The hatch time of a fertilised egg item is multiplied at the moment it is set by 0.1, 0.5, 0.7, 1, 2.5, 10 for 1 to 6 and cut: measured 10, 100, 1000 become 1, 10, 100 / 5, 50, 500 / 7, 70, 700 / 10, 100, 1000 / 25, 250, 2500 / 100, 1000, 10000.
- **SB-A6 `AnimalMatingSeason` (boolean, default true; measured; exact).** On: an animal whose definition has a mating period is in season only in it: the ewe of the run was in season in months 9, 10, 11, 12 and 1 and not in 2 to 8; a hen (no period) in every month. Off: every animal is always in season (all 12 months true for the ewe). The same option also stops clutch sizes being drawn outside the laying period for egg layers (source).
- **SB-A7 `AnimalMetaPredator` (boolean, default false; source only; statistical).** On: for an animal that lives in a hutch (it has enter and exit hours) and is away from view, each simulated hour inside the hutch time kills it with probability 1/90 (1/45 for a baby, 1/150 for a male) per hour; a killed hutch animal leaves blood splatters (20) and dirt in the hutch. Off: never.
- **SB-A8 `AnimalSoundAttractZombies` (boolean, default true; source only).** On: when an animal starts a vocal sound whose definition has an idle sound radius and volume, a world sound of that radius and volume is made at its square (zombies hear it); off: only the sound plays.
- **SB-A9 `AnimalTrackChance` (enum 1 never to 6 very often, default 4; source only; statistical).** Tracks: for each animal zone a number of tracks is drawn at creation when the option is above 1: uniform whole number from 0 to 1, 2 to 3, 2 to 6, 4 to 9, 6 to 11 for options 2 to 6 (read: [0,2), [2,4), [2,7), [4,10), [6,12) exclusive upper). And when a creature leaves a track of an action, the chance is `1 / (c x k)` with `c` the definition's chance for the action and `k` = 500, 300, 150, 50, 15 for options 2 to 6; option 1: no tracks.
- **SB-A10 `AnimalPathChance` (enum 1 never to 6, default 4; source only; statistical).** When a map cell's animal zones are created (once per cell, with a seeded generator), each configured path group (a rabbit path group of 3 tries and a deer group of 1 try in the shipped Lua data) is made with probability 0.01, 0.05, 0.1, 0.2, 0.65 for options 2 to 6; option 1: none.
- **SB-A11 `AnimalRanchChance` (enum 1 never to 7 always, default 5; source only; statistical).** When a ranch zone is seen for the first time, it becomes a ranch with probability (percent) none, 7, 6, 20, 55, 85, 120 (always) for options 1 to 7. (Option 2 gives more than option 3: the read tables are 7 then 6; a quirk, registry row proposed; the decompile shows a fall-through, not verified by the oracle.) A forced ranch uses 100.
- **SB-A12 `AnimalGrassRegrowTime` (integer 1 to 9999 hours, default 240; source only).** A grazed grass zone is restored to full grass when its last grazing is at least that many hours old (checked when the chunk loads).
- **Measured side facts:** the animals' own definitions and genes are data (spec/save/animals.md, animals-farming.md); all numbers above are factors on them.

### SB-G Generators, fire, light

- **SB-G1 `GeneratorFuelConsumption`, `GeneratorTileRange`, `GeneratorVerticalPowerRange` (measured; spec/sim/electricity-generators.md E7, E9, E10, E17; exact).** Already specified and measured: the circle `dx^2 + dy^2 <= range^2` (boundary included) and the levels within the vertical range, both read **when a generator is made**, not afterwards; the use per hour = option x (0.02 + the powered objects' consumptions), burnt once per game hour. Our engine does not read these three options yet.
- **SB-G2 `AllowExteriorGenerator` (boolean, default true; measured, run `c_sbx1` G1; exact for the generator's own square).** True: a generator powers outdoor squares and outdoor objects in its circle. False: an outdoor square (a square without a roof) is **never** reported powered, whether a generator reaches it or not (the generator's own outdoor square: powered with true, not powered with false; switched off and on between each of the three reads: true, false, true). Also: a fuel pump's power test (SB-V13) uses it, and the context menu of the shipped Lua hides outdoor generator actions. Measured on one generator on an open square; a roofed neighbour square two tiles away read powered in both settings, as expected for a square without the outdoor flag.
- **SB-G3 `GeneratorSpawning` (enum 1 none to 7 abundant, default 4; spec/sim/loot-decay.md L9).** The kind multiplier of generators in the loot tables: 1 none, 2 to 7 the six loot factor options. Item placement; part B owns loot.
- **SB-G4 `LightBulbLifespan` (double 0 to 1000, default 2; spec/render/lighting-switches.md).** A lit lamp with a bulb fails when a random whole number from 0 to `1,000 x option - 1` is below `floor(burn minutes / 10,000)`; spec'd and source only there (not re-measured here).
- **SB-G5 `FireSpread` (boolean, default true; measured, spec/sim/fire.md FI11).** Off: no fire lights a neighbour. Also (source only): with it on a burning character sets its own square alight with probability 6/3000 per update (a fire of strength 80), and a body that died on fire starts a fire (strength 100, life 500) on its square; with it off neither happens.
- **SB-G6 `MaximumFireFuelHours` (integer 1 to 168, default 8; measured, run `c_sbx1` G0; exact).** The most fuel, in minutes, a barbecue, campfire or fireplace can hold: `60 x option` (measured 60, 480, 1,440, 10,080 for 1, 8, 24, 168). Read by the shipped Lua through the option object; the engine must provide the object.

### SB-D Food decay (specified elsewhere; listed for completeness)

- **SB-D1 `FoodRotSpeed` (enum 1 very fast to 5 very slow, default 3).** Rot speed factor 1.7, 1.4, 1.0, 0.7, 0.4 (items-containers F3, measured; our engine reads it: `aging.rs`).
- **SB-D2 `FridgeFactor` (enum 1 very low to 6 no decay, default 3).** 0.4, 0.3, 0.2, 0.1, 0.03, 0 (items-containers F4, loot-decay D2, measured; our engine reads it).
- **SB-D3 `DaysForRottenFoodRemoval` (integer, -1 to 2^31-1, default -1).** A food whose age reached its rotten age plus N days is removed at the next update that sees it; -1 never (loot-decay D4, measured). Not read by our engine.
- **SB-D4 `HoursForWorldItemRemoval` etc.** are part B's.

### SB-E Events

- **SB-E1 `Helicopter` (enum 1 never, 2 once, 3 sometimes, 4 often; default 2; source only; statistical).** At world start, unless the option is 1: the first helicopter day is a uniform whole number of nights survived from 6 to 9, its time window starts at an hour from 9 to 18 and lasts 1 to 4 hours. While the night count equals that day and the time of day is inside the window and no helicopter is active, each update has probability `1 / (800 x inverse multiplier)` (rounded) to start one (it picks a random target); the window start then moves by half an hour. After the day has passed, option 3 schedules the next day `nights survived + U[10, 15]`, option 4 `+ U[6, 9]` (new window hour from 9 to 18, length 1 to 4); option 2 schedules nothing more (once). Java. Open question sim.pop.events.001 stays about measuring it.
- **SB-E2 `MetaEvent` (enum 1 never, 2 sometimes, 3 often; default 2; source only; statistical).** Each new day: a gunfire event is planned with probability 1/3 (2: sometimes) or 1/2 (3: often), never at 1; its time is 7 + U[0, 18) hours (one event); the ambient-sound flag is set. Each update while the flag is set, an ambient sound is added with probability 1/9,000 (sometimes) or 1/6,000 (often) per update adjusted for frame rate; after one fires the flag is kept with probability 1/3 at option 3 and cleared otherwise. Java.
- **SB-E3 `SleepingEvent` (enum 1 never, 2 sometimes, 3 often; default 1; source only; statistical).** When a player has slept 4 or more hours with zombies in the cell and the option is not 1 (and the zone has no construction): a wake-up event is rolled with probability 20 percent (45 percent at 3). Then zombie intruders: if the player is in a building the chance adds up from the powered fridges and freezers (3 each), switched-on stoves (5) and other lit appliances in the building (more terms; source), x1.5 at option 3, capped at 70 percent, halved when the sleep was not at night (hours 0 to 4 or after 18 counts as night); the player is woken after a random time from sleeping time minus 4 up to minus 2. Java.
- **SB-E4 `AnnotatedMapChance` (enum 1 never to 6 very often, default 4; source only).** Of the chance (60 percent unless the item script says otherwise) that a map item found reveals a stash: option 2 adds 15, 3 adds 10, 4 adds nothing, 5 subtracts 10, 6 subtracts 20 percentage points; the check then succeeds when a draw 0 to 100 is at most `100 - chance` (so a larger chance value means rarer); option 1: never. Java (stash system). Note that the table makes "very often" (6) subtract from the chance, which with the draw as written makes stashes more likely.
- **SB-E5 `SurvivorHouseChance` (enum 1 never to 7 always tries, default 3; source only; statistical).** When a building is loaded for the first time, a randomized house story is tried with probability `p` percent (draw 0 to 100 at most `p`): 1 never; 2: 5; 3: 10; 4: 15; 5: 20; 6: 30; 7: always. With option 1 the ordinary decoration extras (food in ovens, tables, kids' room items) are also skipped.
- **SB-E6 `VehicleStoryChance` (enum 1 never to 7 always, default 3), `ZoneStoryChance` (same labels, default 3) (source only; statistical).** A road-story vehicle scene on an empty chunk with no water square: a roll uniform on 0 to `L - 1` succeeds when at most 25, `L` = 2,000, 1,000, 600, 350, 100, 0 for options 2 to 7 (probability about 1.3, 2.6, 4.3, 7.4, 26 percent; option 7: always); option 1 never. A zone story per zone the first time it is seen: probability percent 2, 6, 12, 20, 40, 100 for options 2 to 7; option 1 never; an "always do" story applies first. Java.
- **SB-E7 `LockedHouses` (enum 1 never to 6 very often, default 6; source only; statistical).** Door lock chance at creation: 1 none (never rolled), 2: 5, 3: 10, 4: 50, 5: 60, 6: 70 percent, a locked door is "locked by key" with probability 1/3; an open door is never locked. **Windows read a shifted table: option 1 gives 5 percent, 2: 10, 3: 50, 4: 60, 5 and 6: 70** (so windows are never fully "never" and option 5 is as locked as 6; quirk, registry row proposed). Java (door and window).

### SB-R Firearms and combat options

- **SB-R1 `FirearmJamMultiplier` (double 0 to 10, default 1; measured, spec/sim/movement-combat.md F1; exact distribution).** Jam chance factor; our engine reads it (`jam.rs`).
- **SB-R2 `FirearmUseDamageChance` (enum 1 disabled, 2 zombies only, 3 all, default 2; source only).** When a shot's hit roll fails: option 1: no hit at all; option 2: against a zombie the shot still delivers a hit with "damage ignored" (the target reacts, takes no damage, no skill experience is awarded); against any other target nothing; option 3: all targets get the ignored-damage hit.
- **SB-R3 `FirearmMoodleMultiplier` and `FirearmWeatherMultiplier` (double 0 to 10, default 1; source only).** The to-hit penalties from the moods (panic, stress, tired, endurance, drunk) and from the weather (wind, rain, fog; outdoors only) are multiplied by the options before they are added to the penalty sum. The weather multiplier does not apply to the low-light term.
- **SB-R4 `FirearmHeadGearEffect` (boolean, default true; source only).** On: the penalty sum gains `max chance - max chance / vision modifier of worn items` (worn headgear that narrows the view lowers the hit chance); off: no such term.
- **SB-R5 `FirearmNoiseMultiplier` (double 0.2 to 2, default 1; source only).** The shipped reload action's racking noise radius is `weapon sound radius x option`; the shot noise itself does not read the option in the Java read here (a debug panel only). Reader: Lua object.
- **SB-R6 `AttackBlockMovements` (boolean, default true; spec/sim/player-aiming.md AIM-M4).** On: an attack swing slows movement; also read when a player drags a corpse. Our engine does not read it.
- **SB-R7 `MultiHitZombies` (boolean, default false; spec/sim/player-combat.md PA13).** Off: a non-ranged weapon hits one target only. Our engine does not read it (the combat spec marks it source only).
- **SB-R8 `RearVulnerability` (enum 1 low, 2 medium, 3 high, default 3; source only).** For a zombie attack on a player from behind, the base chances lose 15, 25, 35 (hit, bite, laceration); option 1 gives all three back (rear = front), option 2 gives back 7, 17, 23 (a hit 8 below the front, bite 8, laceration 12 below); from the side the losses are 30, 7, 27 and option 1 returns them all, option 2 returns 15, 4, 15; with more than 2 attackers a rear attack loses a further 15 on bite and laceration. Java (body damage).

### SB-M Map options and basements

- **SB-M1 `Map.AllowWorldMap` (boolean, default true), `Map.AllowMiniMap` (default false), `Map.MapNeedsLight` (default true) (source only; shipped Lua reads the Lua table `SandboxVars.Map`).** The world map is available when allowed (and never in the tutorial); the minimap needs both options; "needs light" makes the map unreadable in the dark (the world map screen and the minimap each call the same rule). Nothing for the engine but a nested `Map` table in `SandboxVars` (a missing `Map` table means "not allowed").
- **SB-M2 `Map.MapAllKnown` (boolean, default false; source only; Java).** On: the world-map "visited" texture is created fully known, and when the visited file is loaded or a world is entered every cell inside the map bounds is marked known; off: unknown until visited.
- **SB-M3 `Basement.SpawnFrequency` (enum 1 never to 7 always, default 4).** Shown but unused in this build (spec/data/map-extras.md B10, quirk Q058).

### SB-W Weather and climate

Spec/sim/calendar-climate.md C2 to C6 and spec/data/erosion.md R40 to R53 hold the formulas; this section says what each option changes. Run `c_sbx2` (climate part, probe `tests/oracle/sandbox_effects/c_probe_climate.lua`): the world clock was stepped in ten-minute updates with the climate updated at every step, one world (offsets A, B, C, D = 7950, 13882, -1537, -15725), the world age 3,000 to 3,900 hours (July start, so late autumn to winter at the end), one option changed at a time, the others at their defaults. What else was happening: options were set on the option objects (the Java reads them there); the weather state carried over from one option's block to the next; the dates drift through the blocks (a confound for every frequency).

- **SB-W1 `Rain` (enum 1 very dry to 5 very rainy, default 3; measured, exact for the period; statistical for the frequency).** (a) The air-mass noise period `P` of calendar-climate C2: **300, 240, 166, 145, 120 hours for 1 to 5.** Measured: with the world's offset A, the climate's air-mass reading equals `noise(A, age / P)` to 3e-8 at every hourly sample (729, 858, 771, 674, 631 samples; the other four periods miss by 0.8 to 1.7) for each of the five options, all five periods. This sets how fast humidity, wind and the temperature's air-mass term change, and where the fronts (rain periods) start. (b) Source only: the duration of a weather period's rain phase is multiplied by 0.5, 0.75, 1, 1.25, 1.5 for 1 to 5. (c) Measured, one world each, confounded by date: the share of hours with precipitation above 0 was 4.1, 12.0, 12.5, 54.0, 43.1 percent (6, 16, 17, 24, 25 spells, mean length 5.0, 6.4, 5.6, 15.2, 10.9 hours; mean intensity when wet 0.11, 0.29, 0.11, 0.27, 0.16). The direction (more and longer rain at higher options) is seen; the numbers are one sample per option and need many worlds. The old per-day "rain" script of the shipped Lua is not loaded (its hooks are commented out): the option's other uses in it have no effect.
- **SB-W2 `Temperature` (enum 1 very cold to 5 very hot, default 3; measured: erosion R40; negative at run time).** Read once, when the world's season calendar is made: the winter/summer temperature pair (coldest, hottest) is (-10, 15), (-5, 20), (0, 25), (7, 29), (15, 33) for 1 to 5 (erosion R40 to R44, 166,190 dates equal). Changing the option afterwards does **not** change the day's mean temperature: the five consecutive days read 2.21, 2.07, 1.94, 1.81, 1.68 (the same slope of about -0.13 a day at every option; the old climate script's +-8 and +-15 offsets are in the unloaded legacy script). Our engine: the erosion calendar library takes the pair as a parameter and nothing feeds it from the options.
- **SB-W3 `ClimateCycle` (enum 1 normal, 2 no weather, 3 endless rain, 4 endless storm, 5 endless snow, 6 endless blizzard; default 1; measured, 8 hourly samples per value; exact for ranges).** 1: natural weather (the generator runs). 2: precipitation and wind forced to 0 (measured 0 and 0 for 9 hours). 3: precipitation redrawn at every hour change, uniform in 0.1 to 0.5, wind 0 to 0.3, as rain (measured 0.15 to 0.48 rain at air temperatures of -1 to -5.5 degrees: no snow; wind 0.02 to 0.29). 4: precipitation 0.5 to 1.0, wind 0.3 to 1.0, rain (measured 0.63 to 0.89, wind 0.33 to 0.87). 5: as 3 but snow, the temperature forced to a uniform draw in -20 to 0 each hour (measured snow 0.18 to 0.48, temperature -1.4 to -18.3, wind 0.02 to 0.30). 6: as 4 but snow and fog forced (fog target 4, which ranges up to 0.9; measured snow 0.42 to 0.92, wind 0.44 to 0.94, fog 0.11 to 0.85) unless the fog cycle is 2. Between redraws the value is interpolated across the hour. Returning to 1 resumes natural weather. Java (climate manager); our engine does not read it.
- **SB-W4 `FogCycle` (enum 1 normal, 2 no fog, 3 endless fog; default 1; measured).** 2: fog 0 (32 of 32 hourly samples). 3: fog redrawn each hour in 0.1 to 1.0 (measured 0.13 to 0.92, mean 0.54 over 31 hours). 1: natural fog (calendar-climate C4.8). Java; the cap of SB-W8 applies afterwards in the client.
- **SB-W5 `DayNightCycle` (enum 1 normal, 2 endless day, 3 endless night; default 1; measured at 4 times of day x 3 values; exact).** 2: night strength 0 at every hour (0.00 at 03:00 and 22:00 against 1.00 normally) and daylight strength the daytime formula (0.985, 0.980, 0.986, 0.990), and the "is it day" test is always true. 3: night strength 1 and daylight 0 at every hour; the "is it night" test is always true. Quirk (registry row proposed): with 3 the "is it day" test still answers true between dawn and dusk (so both tests are true at 08:00 and 13:00); dawn and dusk readings of the day's season object were unchanged in the same session (7.90 and 17.29 at all three values). Source (not reproduced): at the next daily recompute with 2 or 3 the day's dawn and dusk become 0 and the daylight 24 (2) or 0 (3) hours. Java (game time, climate values, erosion season); our engine does not read it.
- **SB-W6 `NightLength` (enum 1 to 5, default 3; measured negative, exact).** Nothing reads it: 5 values x 3 times of day gave identical night strength, daylight and dawn/dusk (night 1 at 03:00 and 22:00, 0 at 13:00 for every value). A dead option (the tooltip promises a longer or shorter night).
- **SB-W7 `NightDarkness` (enum 1 pitch black, 2 dark, 3 normal, 4 bright; default 3; source only; render).** The ambient light floor at night: 0, 0.07, 0.15, 0.25 for 1 to 4, plus 0.075 x moon fullness x night strength; indoors the floor is multiplied by `0.925 - 0.075 x darkness`; the result mixes as `floor + (1 - floor) x ambient`. Client render. Our engine reads it (light plugin).
- **SB-W8 `MaxFogIntensity` (enum 1 normal, 2 moderate, 3 low, 4 none) and `MaxRainFxIntensity` (1 normal, 2 moderate, 3 low) and `EnableSnowOnGround` (boolean, default true; source only; client).** The weather effects layer caps the **displayed** fog at none, 0.75, 0.5, 0 for 1 to 4 and scales the displayed rain by 1, 0.75, 0.5 (then `0.05 + 0.95 x` when above 0); the climate's own values (fog, precipitation: what the server and the game rules read) are unchanged (measured: the stored options read 1, 1, true on the server). `EnableSnowOnGround` false sets the snow-cover target of the map to 0, so the ground never whitens (snowfall intensity and the cold are unchanged). All three are client effects; nothing for the simulation.
- **SB-W9 What the unchanged-by-option facts mean for the engine.** The server's natural climate follows `Rain` through P and the weather multiplier only; it does not read `NightLength`; it reads `ClimateCycle`, `FogCycle` and `DayNightCycle` every update (they can change at run time, an admin can switch the weather).
- **SB-W10 `ErosionSpeed` and `ErosionDays` (specified: spec/data/erosion.md R52, R53; measured).** The time unit of the erosion clock is 28, 72, 144, 288, 720 for speed 1 to 5 (a whole growth 19.44, 50, 100, 200, 500 days; default 4); `ErosionDays` above 0 overrides the speed (clock = counter / 144 / days x 100, start replaced by 0 at the first step), below 0 stops the clock. Our erosion library implements both as parameters; no system feeds them from the options.

### SB-O4 Recipe knowledge options (leftover pair)

`MetaKnowledge` (enum 1 to 3, default 3) and `SeeNotLearntRecipe` (boolean, default true) change what the recipe and literature screens (shipped Lua, option objects) and the item tooltips (Java) list: a recipe that must be learned is listed for a character that does not know it only when `SeeNotLearntRecipe` is true (and, for the literature screen, the meta knowledge is not 3 "none"); media entries are hidden when the meta knowledge is 3 and the character has not listened to all. Source only; UI.


## Run results of part C

| Run | Script | Result |
|---|---|---|
| `c_sbx1` (id `20261112T003521Z-eb5d8e`, VALID, 134 s, bot at 10911,10037, default options except those under test; all options on the objects and the table synced by `toLua`) | `tests/oracle/world_wave/probes/wlib.lua` + `tests/oracle/sandbox_effects/c_probe_a.lua` (`--data alib.lua=tests/oracle/animals/probes/alib.lua`) | V0 table sync (SB-O1), F1 yield, N1 rat index (180 rows), G0 fire fuel, A1 to A3 animals, F2 water by resilience (12 plants x 5 options), F3 inside plants, G1 exterior generator, V1 to V4 vehicles (about 1,100 cars spawned by script, one at a time, removed after reading). Compost and pump sections found no composter or pump near the bot (nothing measured there in this run). |
| `c_sbx2` (id `20261112T003900Z-4aa5ed`, VALID, 37 s, same bot position) | `wlib.lua` + `c_probe_b.lua` + `c_probe_climate.lua` | C1 compost on a composter made by script (8 options x 3 clock jumps), climate sweeps SB-W1 to SB-W6, the pump section found no sprite with a fuel amount among six name prefixes (unreached). |

Read the rows with `python3 tests/oracle/sandbox_effects/c_show.py c_sbx1 [kind...]`. Goldens are under `.local/golden/sim/` (not committed).

- **SB-F9 Compost run (c_sbx2 C1; measured; exact within 12 hours).** A rotten apple (hunger 0.15) in a composter made by script (tile `camping_01_19`): the food's compost time followed the clock exactly (144, 156, 180 hours after jumps of 144 and 12 and 24 hours), the apple stayed in the container at 12 hours before the option's hours and was removed at 12 hours after, for each of the eight options (168, 336, ..., 2,016 hours), and the composter's compost rose by 0.3 = 2 x hunger. Reader: the composter object's update (Java): our engine has no composter system.

# The unified table

Confirmation: M measured, L Lua or data only, S source only. "Ours reads it": the agents' read-only search of `crates/` and `docs/design/engine-settings.md` of 2026-11-11 (no build was run).

| Option | Rule | Reader | Confirmation | Ours reads it |
|---|---|---|---|---|
| `Zombies` | SB-P1 | population library (native), room fill and chunk decoration (Java) | M outdoors (P3); S indoors and decoration | yes (outdoor switch) |
| `Distribution` | SB-P2 | population library (native), chunk intensity (Java) | M (P4) | yes |
| `ZombieVoronoiNoise` | SB-P2 | world generation (Java) | M (zombie-population, map-files) | yes |
| `ZombieRespawn` | SB-P5 | no reader found | S (no reader); P11 saw no effect | no |
| `ZombieMigrate` | SB-P5 | no reader found | S (no reader) | no |
| `DayLength` | SB-T1 | game clock (Java) | M (calendar-climate K1) | yes |
| `StartYear` | SB-T1 | game clock (Java) | M (calendar-climate K1) | yes |
| `StartMonth` | SB-T1 | game clock (Java) | M (calendar-climate K1) | yes |
| `StartDay` | SB-T1 | game clock (Java) | M (calendar-climate K1) | yes |
| `StartTime` | SB-T1 | game clock (Java) | M (calendar-climate K1) | yes |
| `DayNightCycle` | SB-T2 ; SB-W5 | game clock, season (Java) / Java | M a, c / measured (c_sbx2 D: 3 of 3 values) | no |
| `ClimateCycle` | SB-T3 ; SB-W3 | climate manager (Java) / Java | M c / measured (c_sbx2 C: 5 of 5 values) | no |
| `FogCycle` | SB-T3 ; SB-W4 | climate manager (Java) / Java | M c / measured (c_sbx2 F: 2 of 2 values) | no / no (stored only) |
| `WaterShut` | SB-S1 | new-game screens (shipped Lua) | M a, b | modes drawn in the world plugin, not fed |
| `ElecShut` | SB-S1 | new-game screens (shipped Lua) | M a, b | modes drawn in the world plugin, not fed |
| `AlarmDecay` | SB-S3 | map load (Java) | M b | mode drawn in the world plugin, not fed |
| `WaterShutModifier` | SB-S2 | water supply (Java and shipped Lua) | M (electricity E1 shape; fluids) | no |
| `ElecShutModifier` | SB-S2 | grid power, fridges, light switches (Java) | M (electricity E1) | yes (food ageing) |
| `AlarmDecayModifier` | SB-S3 | no reader found | M a, b (value stays 14) | no |
| `FoodLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `LiteratureLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `SkillBookLoot` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `RecipeResourceLoot` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `MedicalLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `SurvivalGearsLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `CannedFoodLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `WeaponLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `RangedWeaponLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `AmmoLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `MechanicsLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `OtherLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `ClothingLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `ContainerLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `KeyLootNew` | SB-L1 | item picker (Java); key spawn at zombies and vehicles (Java) | M (loot L9) | no |
| `MediaLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `MementoLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `CookwareLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `MaterialLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `FarmingLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `ToolLootNew` | SB-L1 | item picker (Java) | M (loot L9); c for the re-read | no |
| `RollsMultiplier` | SB-L2 | item picker (Java) | M (loot L10) | no |
| `LootItemRemovalList` | SB-L4 | item picker (Java); foraging (shipped Lua) | M list parse (options D7); S use | no |
| `RemoveStoryLoot` | SB-L4 | story table builder (shipped Lua) | L | no |
| `RemoveZombieLoot` | SB-L4 | zombie dressing (Java) | M c | no |
| `ZombiePopLootEffect` | SB-L5 | item picker (Java) | M (loot L12) | no |
| `InsaneLootFactor` | SB-L3 | item picker, generator class (Java) | M (loot L9) | no |
| `ExtremeLootFactor` | SB-L3 | item picker, generator class (Java) | M (loot L9) | no |
| `RareLootFactor` | SB-L3 | item picker, generator class (Java) | M (loot L9) | no |
| `NormalLootFactor` | SB-L3 | item picker, generator class (Java) | M (loot L9) | no |
| `CommonLootFactor` | SB-L3 | item picker, generator class (Java) | M (loot L9) | no |
| `AbundantLootFactor` | SB-L3 | item picker, generator class (Java) | M (loot L9) | no |
| `Temperature` | SB-W2 | Java (world creation) | measured (erosion.md R40; run-time negative c_sbx2) | library only (erosion calendar), not fed from options |
| `Rain` | SB-W1 | Java | measured (air-mass period 5 of 5); frequency statistical, one world | no |
| `ErosionSpeed` | SB-W10 | Java | measured (erosion.md R52, R53) | library only (erosion clock), not fed from options |
| `ErosionDays` | SB-W10 | Java | measured (erosion.md R52, R53) | library only (erosion clock), not fed from options |
| `Farming` | SB-F1/F3 | nobody (dead code) | source only; Farming measured negative in farming.md F2 | no |
| `CompostTime` | SB-F8 | Java | measured (c_sbx2 C1: 8 of 8 within 12 h) | table only (data-options derived hours); no system |
| `StatsDecrease` | SB-C3 | player statistics (Java) | M (body-skills B1 to B3) | yes |
| `NatureAbundance` | SB-N1 | Lua table | data (shipped Lua table) | no |
| `Alarm` | SB-S4 | map load (Java) | M b | no |
| `LockedHouses` | SB-L10 ; SB-E7 | door and window making (Java) / Java | M b, c / source only | no |
| `StarterKit` | SB-L12 | new-character items (shipped Lua) | L | no |
| `Nutrition` | SB-C4 | nutrition update (Java) | S | no |
| `FoodRotSpeed` | SB-D1/D2 | Java | specified elsewhere, measured (items-containers F3, F4) | yes (items aging) |
| `FridgeFactor` | SB-D1/D2 | Java | specified elsewhere, measured (items-containers F3, F4) | yes (items aging) |
| `SeenHoursPreventLootRespawn` | SB-L6 | loot respawn (Java, server) | M (LT21: 1000 stops it) | no |
| `HoursForLootRespawn` | SB-L6 | loot respawn (Java, server) | M (loot-spawning LT20) | no |
| `MaxItemsForLootRespawn` | SB-L6 | loot respawn (Java, server) | M (loot-spawning LT21) | no |
| `ConstructionPreventsLootRespawn` | SB-L6 | loot respawn (Java, server) | M no effect seen (LT21); S | no |
| `WorldItemRemovalList` | SB-L7 | chunk load item removal (Java) | S (sync-items) | no |
| `HoursForWorldItemRemoval` | SB-L7 | chunk load item removal (Java) | S (sync-items) | no |
| `ItemRemovalListBlacklistToggle` | SB-L7 | chunk load item removal (Java) | S (sync-items) | no |
| `TimeSinceApo` | SB-T6 | erosion start, radio, chunk decoration (Java) | M a (skeleton share); erosion spec | yes (erosion clock) |
| `PlantResilience` | SB-F4 | Lua table | measured (c_sbx1 F2: water after 24 h for 5 values) | no |
| `PlantAbundance` | SB-F1/F3 | nobody (dead code) | source only; Farming measured negative in farming.md F2 | no |
| `EndRegen` | SB-C3 | sleeping endurance (Java) | S | no |
| `Helicopter` | SB-E1 | Java | source only | no |
| `MetaEvent` | SB-E2 | Java | source only | no |
| `SleepingEvent` | SB-E3 | Java | source only | no |
| `GeneratorFuelConsumption` | SB-G1 | Java | specified elsewhere, measured (electricity-generators E7, E9, E17) | no |
| `GeneratorSpawning` | SB-G3 | Java | specified elsewhere (loot-decay L9) | no |
| `AnnotatedMapChance` | SB-E4 | Java | source only | no |
| `CharacterFreePoints` | SB-C1 | character creation (shipped Lua) | L | no |
| `ConstructionBonusPoints` | SB-C2 | building scripts (shipped Lua) | L | no |
| `NightDarkness` | SB-T4 ; SB-W7 | client lighting (Java) and shipped Lua season script / Java (render) | M (render lighting-sky LS1) / source only | yes (light plugin) / yes (light plugin, NightDarkness) |
| `NightLength` | SB-T5 ; SB-W6 | no reader found / nobody | M a (no effect); lighting spec / measured negative (c_sbx2 D, 5 values) | no |
| `BoneFracture` | SB-C5 | falls, vehicle hits (Java) | S | no |
| `InjurySeverity` | SB-C5 | wound draws (Java) | M (injury W4) | partly |
| `HoursForCorpseRemoval` | SB-C9 | dead bodies (Java) | M (save corpses; sync-items) | no |
| `DecayingCorpseHealthImpact` | SB-C9 | corpse sickness (Java) | S (player-stats PQ6) | no |
| `ZombieHealthImpact` | SB-Z20 | corpse count (Java) | S | no |
| `BloodLevel` | SB-C8 | blood splats (Java) | S | no |
| `ClothingDegradation` | SB-C7 | zombie dressing, blood and dirt (Java) | S | no |
| `FireSpread` | SB-G5 | Java | specified elsewhere, measured (fire.md FI11) | no |
| `DaysForRottenFoodRemoval` | SB-D3 | Java | specified elsewhere, measured (loot-decay D4) | no |
| `AllowExteriorGenerator` | SB-G2 | Java + Lua table | measured (c_sbx1 G1) | no |
| `MaxFogIntensity` | SB-W8 | Java (client weather effects) | source only (client render) | no |
| `MaxRainFxIntensity` | SB-W8 | Java (client weather effects) | source only (client render) | no |
| `EnableSnowOnGround` | SB-W8 | Java (client weather effects) | source only (client render) | no |
| `AttackBlockMovements` | SB-R6 | Java | specified elsewhere (player-aiming AIM-M4), source only | no |
| `SurvivorHouseChance` | SB-L11 ; SB-E5 | building story picker (Java) / Java | M (loot-stories) / source only | no |
| `VehicleStoryChance` | SB-E6 | Java | source only | no |
| `ZoneStoryChance` | SB-E6 | Java | source only | no |
| `AllClothesUnlocked` | SB-C7 | character creation (shipped Lua) | L | no |
| `EnableTaintedWaterText` | SB-N7 | Java + Lua object | source only | no |
| `EnableVehicles` | SB-V1 | Java | source only (unreached: chunk creation) | CarSpawnRate: upgrade table only; no |
| `CarSpawnRate` | SB-V1 | Java | source only (unreached: chunk creation) | CarSpawnRate: upgrade table only; no |
| `ZombieAttractionMultiplier` | SB-Z19 ; SB-V10 | shipped Lua (vehicle engines) and Java (part stats) / Lua table + Java | M (part C c_sbx1 V3), L / measured (c_sbx1 V3: 3 values x 4 cars) | no |
| `VehicleEasyUse` | SB-V5 | Lua table + Java | measured (c_sbx1 V2) | no |
| `InitialGas` | SB-V3 | Lua table | measured (c_sbx1 V1: 8 cells x 60 cars) | no |
| `FuelStationGasInfinite` | SB-V13 | Java | source only (unreached: no pump could be made) | no |
| `FuelStationGasMin` | SB-V13 | Java | source only (unreached: no pump could be made) | no |
| `FuelStationGasMax` | SB-V13 | Java | source only (unreached: no pump could be made) | no |
| `FuelStationGasEmptyChance` | SB-V13 | Java | source only (unreached: no pump could be made) | no |
| `LockedCar` | SB-V4 | Lua table | measured (c_sbx1 V2: 6 x 60) | no |
| `CarGasConsumption` | SB-V12 | Lua table | source only (shipped Lua) | no |
| `CarGeneralCondition` | SB-V7 | Java | measured (c_sbx1 V3: 5 cells) | no |
| `CarDamageOnImpact` | SB-V8 | Java | measured (c_sbx1 V4: 10 cells x 8) | no |
| `DamageToPlayerFromHitByACar` | SB-V9 | Java | partly measured (injury-medicine W8, player-vehicles PV10, PV11) | no |
| `TrafficJam` | SB-V1 | Java | source only (unreached: chunk creation) | CarSpawnRate: upgrade table only; no |
| `CarAlarm` | SB-V2 | Java | source only (unreached) | no |
| `PlayerDamageFromCrash` | SB-V9 | Java | partly measured (injury-medicine W8, player-vehicles PV10, PV11) | no |
| `SirenShutoffHours` | SB-V11 | Java | source only | no |
| `ChanceHasGas` | SB-V3 | Lua table | measured (c_sbx1 V1: 8 cells x 60 cars) | no |
| `RecentlySurvivorVehicles` | SB-V6 | Java | measured (c_sbx1 V3: 4 x 60) | no |
| `MultiHitZombies` | SB-Z18 ; SB-R7 | melee attack (Java) / Java | S / specified elsewhere (player-combat PA13), source only | no |
| `RearVulnerability` | SB-Z14 ; SB-R8 | wound draw on a player (Java) / Java | M a / source only | no |
| `SirenEffectsZombies` | SB-Z19 ; SB-V11 | vehicle sounds (Java) / Java | S / source only | no |
| `AnimalStatsModifier` | SB-A4 | Java | source only | no |
| `AnimalMetaStatsModifier` | SB-A4 | Java | source only | no |
| `AnimalPregnancyTime` | SB-A2 | Java | measured (6 of 6, two animals) | no |
| `AnimalAgeModifier` | SB-A1 | Java | measured (6 of 6) | no |
| `AnimalMilkIncModifier` | SB-A3 | Java | wool measured; milk same table, source only | no |
| `AnimalWoolIncModifier` | SB-A3 | Java | measured (6 of 6) | no |
| `AnimalRanchChance` | SB-A11 | Java | source only (unreached) | no |
| `AnimalGrassRegrowTime` | SB-A12 | Java | source only | no |
| `AnimalMetaPredator` | SB-A7 | Java | source only | no |
| `AnimalMatingSeason` | SB-A6 | Java | measured (2 values x 12 months) | no |
| `AnimalEggHatch` | SB-A5 | Java | measured (6 of 6) | no |
| `AnimalSoundAttractZombies` | SB-A8 | Java | source only | no |
| `AnimalTrackChance` | SB-A9 | Java | source only (unreached) | no |
| `AnimalPathChance` | SB-A10 | Java | source only (unreached) | no |
| `MaximumRatIndex` | SB-N4 | Java | measured (180 of 180 index values) | no |
| `DaysUntilMaximumRatIndex` | SB-N4 | Java | measured (180 of 180 index values) | no |
| `MetaKnowledge` | SB-C11 ; SB-O4 | literature screen (shipped Lua) / Java + Lua object | L / source only | no |
| `SeeNotLearntRecipe` | SB-C11 ; SB-O4 | recipe lists (Java and shipped Lua) / Java + Lua object | S, L / source only | no |
| `MaximumLootedBuildingRooms` | SB-L9 | looted and trashed building stories (Java) | M (loot-stories) | no |
| `EnablePoisoning` | SB-N6 | Lua table | source only (shipped Lua) | no |
| `MaggotSpawn` | SB-N5 | Java | source only | no |
| `LightBulbLifespan` | SB-G4 | Java | specified elsewhere, source only (lighting-switches) | no |
| `FishAbundance` | SB-N2 | Java | source only (unreached: needs water zones) | no |
| `LevelForMediaXPCutoff` | SB-X2 | radio and TV skill XP (shipped Lua) | L | no |
| `LevelForDismantleXPCutoff` | SB-X2 | dismantling XP (shipped Lua) | L | no |
| `BloodSplatLifespanDays` | SB-C8 | chunk and object update (Java) | S | no |
| `LiteratureCooldown` | SB-X4 | read-literature list (Java) | S | no |
| `NegativeTraitsPenalty` | SB-C1 | character creation (shipped Lua) | L | no |
| `MinutesPerPage` | SB-X3 | reading action (shipped Lua) | L | no |
| `KillInsideCrops` | SB-F6 | Lua object | measured (c_sbx1 F3, statistical) | no |
| `PlantGrowingSeasons` | SB-F5 | Lua object | measured (farming.md F3, F8) | no |
| `PlaceDirtAboveground` | SB-F7 | Lua object | source only (menu rule) | no |
| `FarmingSpeedNew` | SB-F1 | Lua object | measured (farming.md F2) | no |
| `FarmingAmountNew` | SB-F2 | Lua object | measured negative (c_sbx1 F1: 12 cells x 400 draws) | no |
| `MaximumLooted` | SB-L8 | looted-building stories (Java) | M readers (loot L13) | no |
| `DaysUntilMaximumLooted` | SB-L8 | looted-building stories (Java) | M readers (loot L13) | no |
| `RuralLooted` | SB-L8 | looted chance and diminished loot (Java) | M no effect reachable (loot L13) | no |
| `MaximumDiminishedLoot` | SB-L8 | item picker (Java) | M (loot L13) | no |
| `DaysUntilMaximumDiminishedLoot` | SB-L8 | item picker (Java) | M (loot L13) | no |
| `MuscleStrainFactor` | SB-C6 | timed actions (Java) | S | no |
| `DiscomfortFactor` | SB-C6 | worn items (Java) | S; item data | no |
| `WoundInfectionFactor` | SB-C5 | body damage (Java) | M a | no |
| `NoBlackClothes` | SB-C7 | outfit colours (Java) | M (clothing-outfits O10) | yes |
| `EasyClimbing` | SB-C10 | climbing (Java) | S (player-traversal TF11) | no |
| `MaximumFireFuelHours` | SB-G6 | Lua object | measured (c_sbx1 G0: 4 values) | no |
| `FirearmUseDamageChance` | SB-R2 | Java | source only | no |
| `FirearmNoiseMultiplier` | SB-R5 | Lua object | source only | no |
| `FirearmJamMultiplier` | SB-R1 | Java | specified elsewhere, measured (movement-combat F1) | yes (combat jam) |
| `FirearmMoodleMultiplier` | SB-R3 | Java | source only | no |
| `FirearmWeatherMultiplier` | SB-R3 | Java | source only | no |
| `FirearmHeadGearEffect` | SB-R4 | Java | source only | no |
| `ClayLakeChance` | SB-N3 | Java (world generation reads the object by name) | source only (unreached) | no |
| `ClayRiverChance` | SB-N3 | Java (world generation reads the object by name) | source only (unreached) | no |
| `GeneratorTileRange` | SB-G1 | Java | specified elsewhere, measured (electricity-generators E7, E9, E17) | no |
| `GeneratorVerticalPowerRange` | SB-G1 | Java | specified elsewhere, measured (electricity-generators E7, E9, E17) | no |
| `Basement.SpawnFrequency` | SB-M3 | nobody | specified elsewhere (map-extras B10, Q058) | no |
| `Map.AllowMiniMap` | SB-M1 | Lua table | source only (shipped Lua) | no |
| `Map.AllowWorldMap` | SB-M1 | Lua table | source only (shipped Lua) | no |
| `Map.MapAllKnown` | SB-M2 | Java | source only | no |
| `Map.MapNeedsLight` | SB-M1 | Lua table | source only (shipped Lua) | no |
| `ZombieLore.Speed` | SB-Z1 | zombie creation (Java) | M a; B1 | yes |
| `ZombieLore.SprinterPercentage` | SB-Z1 | zombie creation (Java) | M a | yes |
| `ZombieLore.Strength` | SB-Z2 | zombie creation, thump, attack on a player (Java) | M stat and thump (B2, F4); S for drag-down and defence | stat only |
| `ZombieLore.Toughness` | SB-Z3 | zombie creation (Java) | M (B3) | yes |
| `ZombieLore.Transmission` | SB-Z15 | wound draw on a player (Java) | M (injury I6) | no |
| `ZombieLore.Mortality` | SB-Z15 | infection (Java) | M (injury I1) | no |
| `ZombieLore.Reanimate` | SB-Z15 | dead body (Java) | M (death PE7) | no |
| `ZombieLore.Cognition` | SB-Z4 | zombie creation, doors and windows (Java) | M a, b | no |
| `ZombieLore.DoorOpeningPercentage` | SB-Z4 | zombie creation (Java) | M a, b | no |
| `ZombieLore.CrawlUnderVehicle` | SB-Z7 | zombie creation (Java) | M a, b | no |
| `ZombieLore.Memory` | SB-Z5 | zombie creation and target loss (Java) | M stat (B4); effect open | no |
| `ZombieLore.Sight` | SB-Z6 | zombie senses (Java, owner client) | M (B4, client-rates S8) | stat only |
| `ZombieLore.Hearing` | SB-Z6 | zombie senses, world sound (Java) | M (noise-hearing N3 to N8) | stat only |
| `ZombieLore.SpottedLogic` | SB-Z6 | zombie senses (Java, owner client) | S | no |
| `ZombieLore.ThumpNoChasing` | SB-Z11 | zombie obstacle logic (Java, owner client) | S | no |
| `ZombieLore.ThumpOnConstruction` | SB-Z11 | zombie obstacle logic (Java, owner client) | S | no |
| `ZombieLore.ActiveOnly` | SB-Z8 | zombie creation and update (Java) | M a | no |
| `ZombieLore.TriggerHouseAlarm` | SB-Z16 | window and door (Java) | S | no |
| `ZombieLore.ZombiesDragDown` | SB-Z14 | wound draw on a player (Java) | S | no |
| `ZombieLore.ZombiesCrawlersDragDown` | SB-Z14 | wound draw on a player (Java) | S | no |
| `ZombieLore.ZombiesFenceLunge` | SB-Z12 | zombie update (Java, owner client) | S | no |
| `ZombieLore.ZombiesArmorFactor` | SB-Z13 | damage to a character (Java) | S | no |
| `ZombieLore.ZombiesMaxDefense` | SB-Z13 | damage to a character (Java) | S | no |
| `ZombieLore.ChanceOfAttachedWeapon` | SB-Z10 | zombie dressing (Java) | M b, c | no |
| `ZombieLore.ZombiesFallDamage` | SB-Z12 | zombie fall (Java) | S | no |
| `ZombieLore.DisableFakeDead` | SB-Z9 | zombie and dead body (Java) | M a (world zombies); S for bodies | no |
| `ZombieLore.PlayerSpawnZombieRemoval` | SB-Z17 | population manager around a new player (Java) | S | no |
| `ZombieLore.FenceThumpersRequired` | SB-Z11 | bent fences (Java) | S | no |
| `ZombieLore.FenceDamageMultiplier` | SB-Z11 | bent fences (Java) | S | no |
| `ZombieConfig.PopulationMultiplier` | SB-P3 | population library (native) | M (P5, P19) | yes |
| `ZombieConfig.PopulationStartMultiplier` | SB-P3 | population library (native) | M (P5, P19) | yes |
| `ZombieConfig.PopulationPeakMultiplier` | SB-P3 | population library (native) | M (P19) | yes |
| `ZombieConfig.PopulationPeakDay` | SB-P3 | population library (native) | M (P19) | yes |
| `ZombieConfig.RespawnHours` | SB-P4 | population library (native) | M (P18) | yes |
| `ZombieConfig.RespawnUnseenHours` | SB-P4 | population library (native) | M (P18) | yes |
| `ZombieConfig.RespawnMultiplier` | SB-P4 | population library (native) | M (P18) | yes |
| `ZombieConfig.RedistributeHours` | SB-P4 | population library (native) | M (P16); target pattern open | yes |
| `ZombieConfig.FollowSoundDistance` | SB-P7 | population library (native) | S | no |
| `ZombieConfig.RallyGroupSize` | SB-Z21 | zombie groups (Java, owner client) | S | no |
| `ZombieConfig.RallyGroupSizeVariance` | SB-Z21 | zombie groups (Java, owner client) | S | no |
| `ZombieConfig.RallyTravelDistance` | SB-Z21 | zombie groups (Java, owner client) | S | no |
| `ZombieConfig.RallyGroupSeparation` | SB-Z21 | zombie groups (Java, owner client) | S | no |
| `ZombieConfig.RallyGroupRadius` | SB-Z21 | zombie groups (Java, owner client) | S | no |
| `ZombieConfig.ZombiesCountBeforeDelete` | SB-P6 | server culling (Java) | S | no |
| `MultiplierConfig.Global` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.GlobalToggle` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Fitness` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Strength` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Sprinting` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Lightfoot` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Nimble` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Sneak` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Axe` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Blunt` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.SmallBlunt` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.LongBlade` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.SmallBlade` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Spear` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Maintenance` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Woodwork` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Cooking` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Farming` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Doctor` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Electricity` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.MetalWelding` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Mechanics` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Tailoring` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Aiming` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Reloading` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Fishing` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Trapping` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.PlantScavenging` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.FlintKnapping` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Masonry` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Pottery` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Carving` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Husbandry` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Tracking` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Blacksmith` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Butchering` | SB-X1 | experience gain (Java) | M a | yes |
| `MultiplierConfig.Glassmaking` | SB-X1 | experience gain (Java) | M a | yes |

# Differences from our implementation

## Part B

1. **The wound of a zombie attack is wrong for every attack that is not from behind.** `plugins/simulation/actors/src/logic/combat/zombie_wound.rs` uses the shares of the direct body call of [injury-medicine](injury-medicine.md) W6 (bite 0.386, laceration 0.424, scratch 0.190) and "an attack on a part always makes a wound". SB-Z14 shows that
   those shares are the case of an attacker behind a character with no weapon level; a frontal attack with the stock options gives no wound 11 percent, scratch 50.5, laceration 26, bite 12.5; a side attack 0, 31, 48, 21; and the options `RearVulnerability`, the number of attackers, the weapon skill level and an inactive zombie move the thresholds. The engine reads none of `RearVulnerability`,
   `ZombiesDragDown`, `ZombiesCrawlersDragDown`.
2. **Zombie options the engine does not read** (all of the other 23 `ZombieLore` options and 6 of the 15 `ZombieConfig`): `Cognition`, `DoorOpeningPercentage`, `CrawlUnderVehicle`, `Memory`, `ActiveOnly`, `DisableFakeDead`, `ChanceOfAttachedWeapon` (with `RemoveZombieLoot`), `ZombiesFenceLunge`, `ZombiesFallDamage`, `ZombiesArmorFactor`,
   `ZombiesMaxDefense`, `Transmission`, `Mortality`, `Reanimate`, `TriggerHouseAlarm`, `PlayerSpawnZombieRemoval`, `ThumpNoChasing`, `ThumpOnConstruction`, `SpottedLogic`, the two fence options, `FollowSoundDistance`, the five rally options, `ZombiesCountBeforeDelete`, `MultiHitZombies`, `SirenEffectsZombies`, `ZombieAttractionMultiplier`, `ZombieHealthImpact`.
   Those it reads match: speed kind and sprinter share (the same split as SB-Z1: tested in `stats.rs`), strength, toughness, sight, hearing, and the population options (SB-P).
3. **The shut-off draw.** `plugins/simulation/world/src/logic/shutoff.rs` draws the shut-off days from the world seed. The game draws them in the shipped new-game Lua, unseeded, only when the modifier still has its default 14 (SB-S1), and a dedicated server never draws. The engine must read `WaterShutModifier`,
   `ElecShutModifier` (the existing note in engine-settings says nothing reads the days yet) and treat `WaterShut`, `ElecShut` as data for the Lua; alarm decay is drawn per alarmed building at map load (SB-S3), not through a modifier option (`AlarmDecayModifier` is never read).
4. **No loot option is read** (`RollsMultiplier`, the 21 kind multipliers, the factors, `ZombiePopLootEffect`, the looted and diminished options): loot is another part of the engine's work; SB-L1 and SB-Q2 state the read time (at world start and on re-read) for the multipliers.
5. **House options** (`LockedHouses`, `Alarm`, `AlarmDecay`, `SurvivorHouseChance`, `MaximumLootedBuildingRooms`): nothing reads them; map load must draw alarms (SB-S4, 1/N with the grid test) and doors and windows must draw locks when the objects are made (SB-L10, with the shifted window table).
6. **Climate and day-night cycle options** (`ClimateCycle`, `FogCycle`, `DayNightCycle`) are not read; `NightLength` has no reader in the game either (nothing to implement). `NightDarkness` is read by the light plugin and agrees with SB-T4.
7. **Experience multipliers** are read for all skills (`SimOptions::experience`); check the three facts of run a that the body-skills spec did not state: no multiplier without the boost flag, the seven category skills never gain, the per-skill options are ignored while the toggle is on.
8. **Character options** (`CharacterFreePoints`, `NegativeTraitsPenalty`, `ConstructionBonusPoints`, `StarterKit`, `MinutesPerPage`, the two cut-offs, `MetaKnowledge`, `AllClothesUnlocked`) are all shipped Lua: nothing to implement but the values in `SandboxVars` and the option objects. The engine reads `StatsDecrease` (body-skills B1 to B3) and not `EndRegen`, `Nutrition`,
   `BoneFracture`, `MuscleStrainFactor`, `DiscomfortFactor` (the use rules read it in an example only), `WoundInfectionFactor`, `ClothingDegradation`, `BloodLevel`, `HoursForCorpseRemoval`, `DecayingCorpseHealthImpact`, `EasyClimbing`.

## Part C

1. Our engine reads none of the options of SB-W, SB-N, SB-V, SB-A, SB-E, SB-M and the Java-side farming options (`CompostTime` has a derived-hours table but no system uses it). It reads in this part: `FoodRotSpeed`, `FridgeFactor` (items aging), `FirearmJamMultiplier` (combat jam), `NightDarkness` (light plugin). Libraries exist for the erosion clock and calendar (`ErosionSpeed`, `ErosionDays`, `Temperature`) but nothing feeds them from the options.
2. The Lua `SandboxVars` table must exist as a separate table that `toLua` fills (SB-O1); an implementation that makes `SandboxVars` and the objects one store would behave differently for a script that sets only the object (observable by the stock server).
3. Quirks to copy or fix behind a switch (registry rows Q321 to Q326 written): FarmingAmountNew has no effect (SB-F2); InitialGas "Full" equals "Normal" (SB-V3); rear crash damage divides by the modifier twice (SB-V8); the window lock table is shifted by one (SB-E7); AnimalRanchChance option 2 above option 3 (SB-A11); with endless night the "is it day" test is still true by day (SB-W5); NightLength and Farming and PlantAbundance do nothing (SB-W6, SB-F1, SB-F3); the fuel pump amount is -1 until it has power (SB-V13); Basement.SpawnFrequency does nothing (existing Q058).

# Ranges, randomness, API and harness (part B; part C's are in its rules)

Experience: a multiplier of 0 gives no experience; 1000 (the stock maximum) is applied before the level-10 limit. Wound thresholds: any of A, B, C below 0 means certainty of the stronger outcome; above 99, certainty of the weaker; thresholds are in whole percent and a roll is 0 to 99. Crawl under vehicle: option 7 is certain, option 1 only
crawlers (a zombie that is not a crawler never crawls under). Locked doors: an open door is not exempt from the draw (the draw is made at creation, before any opening); `LockedHouses` 1 gives no locked door. Alarm: only buildings with at least three rooms. Climate: `ClimateCycle` 1 and `FogCycle` 1 hand the weather to the generator (calendar-climate C2 to C6).

## Randomness

Statistical: SB-Z1, Z4, Z7, Z10, Z14, SB-L10, SB-S3, SB-S4, SB-T3 (hourly draws), SB-T6 (c). Tests: draw n, compare the share with the stated probability at 4 sigma; for the wound table the chi-square of the four outcomes with 3 degrees of freedom below 16.3 (p 0.001) per row. Exact: SB-X1 (linear in the multiplier), SB-C5 (the infection formula), SB-Z8, SB-Z9.

## Lua-visible API

`getSandboxOptions():getOptionByName(name):setValue(v)` and `getValue()`, `SandboxVars.<Name>` and `SandboxVars.<Table>.<Name>`, `getSandboxOptions():randomWaterShut(m)`, `randomElectricityShut(m)`, `randomAlarmDecay(m)`, `getGameTime():isDay()`, `isNight()`, `setMinutesPerDay`,
`getXp():AddXP(perk, amount, flag, flag, flag)`, `getBodyDamage():AddRandomDamageFromZombie(zombie, reaction, part)` and `getGeneralWoundInfectionLevel()`, `addZombiesInOutfit(...)`, `IsoZombie:getSpeedType()`, `isFakeDead()`, `IsoGridSquare:addCorpse()`, `IsoDeadBody:isSkeleton()`,
`getClimateManager():getPrecipitationIntensity()`, `getWindIntensity()`, `getTemperature()`, `getFogIntensity()`, `isSnowing()`, `getSeason():getDawn()`, `getDusk()`, `getDaylight()`, `IsoDoor.new`, `IsoWindow.new`, `ItemPicker.InitSandboxLootSettings()`.

## Harness

`tests/oracle/sandbox_effects/b_lib.lua` (helpers), `b_probe_a.lua` (run a), `b_probe_b.lua` (run b, started with non-default options), `b_probe_c.lua` (run c). Run: `JAVA_TOOL_OPTIONS=-Ddebug=true python3 tools/oracle/resource_guard.py run --role sandbox-b -- python3 tools/oracle/sim.py --script b_lib.lua --script b_probe_X.lua --script b_zz_end.lua --id sandbox_b_X --bot --fast-stop --port P --sandbox Zombies=4 [more --sandbox Name=Value]`.
Checker: `tests/oracle/sandbox_effects/b_check.py` (reads the three goldens and tests every rule above; see its header).

Part C probes: `tests/oracle/sandbox_effects/c_probe_a.lua`, `c_probe_b.lua`, `c_probe_climate.lua`, viewer `c_show.py`; runs `c_sbx1` and `c_sbx2`.

# Open questions

## Part B

- **sb.zombie.memory.001**: what does `ZombieLore.Memory` do in play? The stored numbers are measured (1250, 800, 500, 25) and the source drops a target after that many updates unseen, but the client oracle saw the target kept past 1,000 updates at option 4 (client-rates Z6). Needs a client trial with the zombie out of sight and the counter read.
- **sb.zombie.cognition.001**: options 2 (navigate) and 3 (basic navigation) give the same stored value (unset); where do they differ (path finding)? Needs path trials with a closed door between zombie and player.
- **sb.zombie.spotted.001**: the second noticing formula (`SpottedLogic` false); needs a client trial and the old formula.
- **sb.zombie.client.001**: client-only options with no server observable: `ThumpNoChasing`, `ThumpOnConstruction`, the fence options, `ZombiesFenceLunge`, `TriggerHouseAlarm`, `PlayerSpawnZombieRemoval`, the rally options, `ZombiesDragDown` (several attackers), `ZombiesFallDamage`.
- **sb.windows.locked.001**: the window lock table is shifted by one step from the door table (option 1 "never" still locks 5 percent of windows; options 5 and 6 are alike). Keep or fix behind one switch (registry row proposed: area world, original: windows read one step behind doors).
- **sb.fence.hoppable.001**: the hoppable-fence damage line draws a whole number in [0, 1) and so never lowers health (unconfirmed, source only).
- **sb.pop.indoor.001**: the indoor room fill by `Zombies` (SB-P1) is source only; the room and building counts per option need a census per option (the existing census counts 1 to 12 indoor zombies per run and cannot show it).
- **sb.xp.categories.001**: do the seven category skills ever gain experience (a script call gave 0 in every row)?

Blocked and not run: the rules marked source only that need an owner client (SB-Z5, Z6, Z11, Z12, Z17, Z21), several attackers (the drag-down), the zone and construction tests of loot respawn (a tagged zone and a built object), `StarterKit` and the other shipped-Lua options (the Lua runs on the character screens, which are not global on the server), `HoursForWorldItemRemoval` (needs days of clock), `ZombiesCountBeforeDelete` (needs a client connection with over 300 zombies sent).

## Part C

- sim.sandbox.carspawn.001: the `CarSpawnRate` option 5 ("high") chance rule is ambiguous in the read; needs a chunk-creation run at 3 values over a vehicle zone (not scriptable on the server).
- sim.sandbox.carhit.001: `DamageToPlayerFromHitByACar` source multiplier (0, 0.5, 1, 2, 5) against the W8 fit (effective speed x1, 1.5, 2, 3).
- sim.sandbox.pump.001: fuel pump fill options unreached (no pump tile found by name, none near the bot).
- sim.sandbox.rain.001: wet-hour share and spell lengths by `Rain` need many worlds (one world per option here).
- sim.sandbox.worldgen.001: options read only at world generation or chunk creation (`ClayLakeChance`, `ClayRiverChance`, `FishAbundance`, `EnableVehicles`, `CarSpawnRate` high, `TrafficJam`, `CarAlarm`, `AnimalTrackChance`, `AnimalPathChance`, `AnimalRanchChance`, `VehicleStoryChance`, `ZoneStoryChance`): need worlds created per value.
