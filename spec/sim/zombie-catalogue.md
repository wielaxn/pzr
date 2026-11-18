# Zombies: the rules of the rest of the zombie's life (catalogue, source read, no oracle run yet)

Ledger ids: the `zombie.*` rows of `spec/ledger/zombies.tsv` that name a rule ZC1 to ZC41 here          Tier: statistical unless a row says exact
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/zombie-catalogue.md" (class E read: yes, paths only in `.local/class-e-reads/ledger-thin-areas-2026-11-17.txt`).

This file is a **catalogue**: it lists what a zombie does beyond the rules already measured in [zombie-behaviour](zombie-behaviour.md), [client-rates](client-rates.md),
[zombie-population](zombie-population.md), [noise-hearing](noise-hearing.md) and [sandbox-effects](sandbox-effects.md) (SB-Z). Every rule here was read from the decompiled game
by a spec writer and **has not been confirmed by a stock run**. Every number is marked "source only"; none may be used as a constant in the engine until a run reproduces it (the row
for it names the run that is missing). Where an earlier measurement exists, the rule says so and the measurement wins. Plain words only: no class or method names, no code.

Units: "an update" is one step of the world's clock at the thirty-frames multiplier; the time unit of the timers below is the update at 30 per second (source only, not measured).

## Behaviour

A zombie is idle, wanders, hears or sees something, walks or runs to it, lunges, attacks, eats, climbs, thumps, is hit, falls, lies, gets up, burns or dies. The measured rules say
how fast it moves, when it notices and how long its states last. This catalogue adds what the zombie does to the world and to the people it meets, and what the world and the people
do to it.

## Rules: attack and target

- **ZC1 When an attack can start (source only).** A zombie attacks its target when all of these hold: the target is within 0.72 squares (a crawler or a fake-dead zombie: within 1.3),
  it stands within 0.2 of the zombie's level, no wall or closed door edge lies between them, the target is not in ghost mode and not in a vehicle, and the zombie is not a reanimated body used
  for carrying. The measured contact distance of a chase is 0.68 (0.62 for sprinters; [zombie-behaviour](zombie-behaviour.md) F1), which is the same rule seen from outside; the 0.72 is the source's limit.
- **ZC2 A target lying on the floor is not attacked; it is eaten (source only; the eating itself measured, F8).** A target that is knocked down or lying is dropped as a target and becomes the zombie's body to eat when the attack in progress ends.
  A target that dies under the attack likewise becomes the body to eat.
- **ZC3 A wound lands only from a clear line (source only).** At the moment of the bite the zombie must be within 1 square (crawlers 1.3), the line to the target must not be blocked, and no wall or closed door edge may lie between the two squares.
  The wound itself is [sandbox-effects](sandbox-effects.md) SB-Z14 and [injury-medicine](injury-medicine.md).
- **ZC4 Shoving a zombie away prevents the bite (source only).** A player who is shoving while the zombie is in front of it (and not aiming at the floor) takes no wound from that attack; from the sides the wound still lands in
  about three of four attacks (a roll of 0 to 99 at most 75); from behind it always lands.
- **ZC5 A sprinter's attack slows the target (source only).** While a sprinter's attack is starting or succeeding, the target's slow factor rises by 0.03 per update up to 0.5, its slow timer starts at 30 and is held between 30 and 60 updates.
  Other kinds do not slow the target.
- **ZC6 A wound wakes a sleeping character (source only).** An attack that wounds, or any thump on a vehicle that holds a sleeping passenger, wakes the sleeper.
- **ZC7 A zombie that is hit makes its attacker its target (source only).** A hit zombie sets the character that hit it as its target; in a multiplayer client a zombie that already has another target within about 3.2 squares keeps that one.
  It also resets the time since it last saw flesh to zero, so it does not drop the target for the memory time ([client-rates](client-rates.md) Z6).
- **ZC8 A hit while lunging or attacking staggers the zombie back (source only).** A zombie in the lunge or attack state, within 0.9 squares of a player who hits it with a weapon and does not kill it, is pushed into the stagger-back state with a push force of 0.5
  (the length of the stagger: [zombie-behaviour](zombie-behaviour.md) F3).
- **ZC41 A zombie that cannot bite makes no bite wound (source only; the wound mix is SB-Z14).** A zombie wearing a mask, a full helmet or a full-head suit that is not tagged as allowing eating, or flagged as having no teeth, cannot bite; its attack then wounds by scratch or laceration only.
- **ZC9 Drag-down needs several attackers (source only, SB-Z14).** No grab-and-hold exists in this build: the "grapple" states are for carrying a body. A player is killed by the crowd (the attack becomes a death by dragging) when the attackers reach 2, 3 or 6 by the strength option.

## Rules: being hit, falling, becoming a crawler

- **ZC10 Where a zombie is hit (source only).** A hit lands on the upper or the lower torso (equal chance) except that 1 in 7 hits land on the head, and a critical hit lands on the head one time in three. Which part is hit decides the helmet loss (ZC12) and the loot on the body.
- **ZC11 Knock-down by a hit (source only).** A hit knocks the zombie down when it is critical, when the zombie is already on the floor, or when the zombie is flagged to be always knocked down (the debug flag). Otherwise it staggers (F3).
- **ZC12 Worn items with a chance to fall (source only; suspected inverted, QUESTIONS zombie.helmet.001).** A hit makes a worn item whose script has a "chance to fall" drop off when a draw of 0 to 99 is **above** that chance
  (the chance is raised by 40 when the head was hit). Read literally, a higher "chance to fall" makes the item fall less often; no run has checked which way round it is.
- **ZC13 A landed weapon hit makes a standing zombie a crawler one time in 30 (source only).** Not for a shove, not when the zombie dies on the hit or is killed at close range. A hit to the floor (stomp) makes a crawler one time in 15, one in 7 when the zombie's legs were the part hit.
  The zombie becomes a crawler after it has fallen and lain down, once it is no longer under a foot or a vehicle (it then gets up as a crawler without walking legs).
- **ZC14 A vehicle's hit staggers, knocks down and cripples by speed (source only).** Per hit the vehicle speed `v` (km/h) gives: stagger sure above 2 (an unbalanced zombie: above 0.1), a chance below it rising with `v`; a knock-down possible above 5 with a chance rising to sure at 25
  (an unbalanced zombie: from 0.1 up to 15), and, for a knocked-down zombie, a crawler possible above 2 (6.75 when already lying) with a chance rising to sure at 20.5. The damage of the hit is [vehicles](vehicles.md) H1 (measured). The zombie then makes its driver its target.
- **ZC15 A zombie that falls takes fall damage (source only, SB-Z12).** Scaled by `ZombiesFallDamage`; at 0 none. A hard fall can leave a crawler that cannot walk.
- **ZC16 A zombie trips while sprinting (source only).** A sprinter with a target trips (a bump state) with a chance of 1 in 750 per update (frame-rate adjusted), only on its owner's machine.

## Rules: lying, fake dead, eating

- **ZC17 A fake-dead zombie ambushes (source only; the option part is measured, SB-Z9).** A fake-dead zombie lies still and invisible to other zombies; when its target comes within 1.3 squares (and the zombie is not under a vehicle) it
  gets up with an attack animation, bites once with a short cone (1.5 squares, 0.9 dot) and **adds three times the usual panic** to a character without the Desensitized trait, then stays a crawler. A fake-dead zombie hit by a vehicle while lying stops being fake dead.
- **ZC18 A body can rise again as a fake-dead zombie (source only, SB-Z9).** With the fake-dead option "world and combat zombies" a zombie's body, at each rot stage, stands up fake dead with probability 1 in 100 (one in five of them as a crawler).
- **ZC19 An idle zombie searches for a body to eat (source only; eating measured, F8).** A zombie with no target, not a crawler, looks for a body at long intervals (the timer is 10,000 units, so the first look comes after that time and the same time between looks). It looks within 10 squares in each direction for a **human** body that is not a skeleton, not a zombie's and not an animal's, with fewer than three zombies eating it
  and a clear line to it; it picks one at random, walks to a point half a square from it when farther than one square, and eats. At most three zombies share one body. This matches F8 (a dead zombie 1.8 squares from an idle zombie was not eaten).
- **ZC20 Eating takes 1,800 to 3,600 units, then the zombie is idle again (source only).** While it eats it faces the body, forgets nothing (its "time since seen flesh" is held at 0), sees at half range, throws blood and giblets now and then (1 update in 450 for a splat, one in six of those a larger giblet; one in four adds blood to the zombie).
  A zombie eats kneeling in two of three cases. Measured in [zombie-behaviour](zombie-behaviour.md) F8: eating lasted the whole 40 seconds watched, so the 1,800 to 3,600 units may be reset while a body is left.

## Rules: moving about

- **ZC21 An idle zombie wanders (source only; half of idle zombies moved within 20 s, noise-hearing N7).** Every 400 to 1,000 units (1.5 times longer when it is not raining) it picks a square within 4 to the west or north and 3 to the east or south of its own, and walks there if the square is free.
  Zombies in a building (indoor zombies) and useless zombies (debug) do not wander.
- **ZC22 A zombie that can crawl under vehicles gets down to do it (source only; the share is measured, SB-Z7).** Zombies with the flag, when their route goes under a car, lower themselves into a crawl, wait 60 to 150 units, crawl under, and stand again when they can stand at the new place.
- **ZC23 A zombie walks over a farming plant and destroys it (source only).** A zombie standing on a square with a farming plant destroys it with a chance of 1 in 100 per update at the normal clock rate (the chance scales with the game speed).
- **ZC24 A moving zombie can put out a campfire (source only).** A zombie on a square with a lit campfire puts it out with a chance of 1 in 10,000 per update at the normal rate.
- **ZC25 A zombie damages a sheet rope on its square (source only).** One update in 30 it takes 5 to 14 points from the sheet rope's health when its square has one.
- **ZC26 A zombie group forms and drifts (source only, SB-Z21)** (rally options; not before the player has survived two hours in single player).

## Rules: sight beyond what is measured

- **ZC27 Vision radius (source only; measured within 10 squares, client-rates Z7).** The radius is 20 minus the larger of the darkness penalty (5 times one minus the light level of the target's square; for a non-player target the weaker of the day light and the ambient)
  and the weather penalty (2.5 times rain plus 7 times fog), kept between 10 and 20; times 1.75 for sight option 1 and 0.35 for option 3; divided by the vision modifier of what the zombie wears; halved while it eats. The floor of 10 is why every zombie within 10 squares noticed the standing player by day and night in the measurements.
- **ZC28 A zombie keeps a "bonus spotting" time (source only).** After it has noticed a target it keeps noticing it as if in sight for 720 units after a full notice and 120 after a weak one, as long as the target is alive.
- **ZC29 A zombie has no sense of smell (source only).** Nothing in the zombie's rules reads blood, corpses or food as an attractor; only sight, sound (noise-hearing) and a few set triggers (ZC30, ZC31) draw it.

## Rules: vehicles, doors and fences

- **ZC30 A zombie thumps a sounding siren (source only).** A zombie with no target next to a vehicle whose siren sounds, within 0.7 squares of a usable part, makes the vehicle its thump target. The siren's world sound is [vehicles](vehicles.md) / SB-Z19.
- **ZC31 A zombie can set off a car alarm (source only).** A zombie near an alarmed vehicle that was never entered sets the alarm off with 1 chance in 10,000 per update.
- **ZC32 A zombie attacks a character in a vehicle (source only).** It walks to the best attack square beside the vehicle (re-routing every 6.25 units when it cannot get there) and thumps: each thump damages a hittable window of the passenger's door or of the part next to it by the zombie's strength and adds blood to it; with no window it lowers the part's condition by the strength; every thump is a world sound of radius 20 and volume 20 and shakes the vehicle. A passenger is bitten only when the door is open or the window is broken (exposed).
  A character who dies inside is eaten; the zombie keeps eating up to 3,600 units after the death.
- **ZC33 What a zombie thumps and climbs (source only; thump damage measured, F4, thump pace F5).** Only a zombie that is walking, running, path finding or lunging and not crawling thumps; it faces the thing within 0.8 and pushes at it: a closed window, a door, a barricade, a player-built wall or door;
  low (hoppable) fences, hoppable doors and window frames or open and broken windows are climbed instead, tall fences are not. With `ThumpNoChasing` off a zombie thumps only when it has a target or follows a sound.
- **ZC34 A zombie that opens a door sets off the house alarm (source only, SB-Z16).**

## Rules: loot on the body

- **ZC35 Keys on zombies (source only).** A zombie's outfit decides whether it can hold a key: the outfits Inmate, Backpacker, Stripper, Naked, Bathrobe, Bedroom, Hobbo, HockeyPyscho, HospitalPatient, Swimmer, and Evacuee and Bandit outside the bandit rule, never carry one; a skeleton zombie never does. A vehicle's key may be given to a zombie near it (see [vehicles](vehicles.md) rules VK1 to VK3 in the vehicle catalogue).
- **ZC36 What a zombie dies with is rolled at its death (source only; [loot-spawning](loot-spawning.md), sim.loot.zombie.001):** the items it wears, the attached weapon, the items scripted to appear at death and the outfit's pocket list.
- **ZC37 The body rots by world age (source only, SB-C9; the stage at creation is [animation](../ledger/anim.tsv) anim.materials.rot.001).** A rot stage lasts a third of `HoursForCorpseRemoval` (stock 216 hours, so 72); the body of a zombie is removed when its age reaches the setting (a skeleton one stage later); 0 or less keeps it for ever.
  In the first step into each new stage outside winter a body of a zombie may produce maggots: in its container with chance 1 in 5 (1 in 3 in summer) and on its square with half that chance, unless the maggot option says none; each maggot is poisonous (power 5).

## Rules: sound

- **ZC38 Voice (source only; audio is a dedicated pass).** Each zombie draws a voice A, B or C once (sprinters only A or B); the attack sound is repeated no more often than every 5 seconds per zombie; a fake-dead zombie makes no voice; zombies farther than 70 squares from the listener make no voice.
- **ZC39 A remote zombie's footsteps are played only when a player is within 15 squares (source only, audio pass); the zombie's footstep makes no world sound of its own in the rules read.**
- **ZC40 A zombie's death, hit and burn sounds** are played, not world sounds (source only, audio pass).

## Quirks

ZC12 is a candidate quirk (inverted chance). ZC23, ZC24, ZC25 and ZC31 are one in many per update; whether the game-speed scaling holds on a stock run is open. None is in `docs/parity/fixes.md` yet.

## Ranges and edge cases

Every distance and chance above is source only. The earlier measurements override: contact at 0.68 (F1), no change of the hit counter in 150 s (F7), no thump from crawlers (F5), eaters stay eating (F8).

## Randomness

Every "chance", "draw" and "one in n" above is a distribution of the stock build; the implementer draws from the zombie's own random stream and a stock check compares counts, never an order.

## Lua-visible API

`IsoZombie:isCrawling()`, `isFakeDead()`, `setFakeDead(bool)`, `setCrawler(bool)`, `setCanWalk(bool)`, `isCanCrawlUnderVehicle()`, `getEatBodyTarget()`, `setEatBodyTarget(obj, bool)`, `getTarget()`, `setTarget(obj)`, `isUseless()`, `setUseless(bool)`,
`getHitTime()`, `setKnockedDown(bool)`, `knockDown(bool)`, `getSpeedType()`, `setThumpTarget(obj)`, `addItemToSpawnAtDeath(item)`, `isSkeleton()`, `cantBite()`, `getHitHeadWhileOnFloor()` (names only; see the Lua surface list).

## Oracle runs (stock client, 2026-11-17)

Runs made by the harness author with the stock client in its own solo world (`tools/oracle/client_motion.py`, silenced, scratch profile, client lock, resource guard; script
`tests/oracle/motion/zc_run1.lua`, report `zc_run1_report.py`; raw files in `.local/motion/zc_run1-20261117T223429Z-164554/`, report `.local/zc/run1_report.txt`). One zombie per trial, the player invulnerable
(wounds are still read back: a vulnerable player left every later zombie of the session without a path to it, an effect of the setup, not a rule), noon, sight and hearing normal, step multiplier 0.5 (60 updates a second) in every trial.
Counts are trials; "attacked" means the zombie entered its attack state.

### ZC-RUN-1: the first attack (ZC1 to ZC5)

| Condition | Trials | Attacked | Bitten | Reading |
|---|---|---|---|---|
| open field, shambler, from 3 squares | 8 | 8 | 8 | attack starts at 0.683 squares (0.674 to 0.690) |
| open field, sprinter | 8 | 8 | 8 | 0.631 (0.589 to 0.651) |
| open field, crawler | 8 | 8 | 5 | **1.001 (0.956 to 1.149)**, not 1.3 |
| cell, west edge open, from 4.5 squares (control) | 4 + 4 sprinter | 8 | 8 | 0.682 / 0.606 |
| cell, very tough wall on the west edge, zombie walks up | 4 + 4 sprinter | 0 | 0 | the zombie stops 1.03 squares from the player and idles; it never thumps this wall |
| cell, closed door, zombie walks up | 4 + 4 sprinter | 0 | 0 | the zombie thumps the door (8 of 8) from 0.7 squares |
| zombie placed 0.55 squares from the player, edge open | 16 | 16 | 16 | attacks at once (0.475 to 0.698) |
| the same with the wall between | 16 | **0** | 0 | in 8 of the 16 the zombie stood inside 0.72 squares (nearest 0.41) at some update and still did not attack; it idles or asks for a path |
| the same with a closed door between | 16 | **0** | 0 | 11 of 16 inside 0.72 (nearest 0.41); every zombie thumps the door |
| player held knocked down on the floor, zombie from 3 squares (shambler 8, sprinter 8) | 16 | **0** | 0 | the zombie walks up (nearest 0.61), idles and wanders; it never attacks and does not eat a living player |
| ghost mode | not measured | | | the Lua call to set it left the player's own flag false (8 of 8 trials read it back), so the 8 trials are ordinary attacks (8 attacked, 7 bitten) |
| level difference (ZC1), a player in a vehicle (ZC1) | not measured | | | no second floor and no driven player in this run |

So ZC1 is confirmed for the wall and the closed door (the edge, not the distance, stops the attack), the crawler's reach is about 1.0 and not 1.3, and a held-down player is not attacked.
The held-down player stands up for one update about every 65 updates (the hold sets the state each update); no attack came in those updates either.

**The slow factor of ZC5 (`zc_run1`, aux events, all trials).** A sprinter's attack raises the target's slow factor by 0.022 an update (at the 0.5 step), from 0.03 at the first update to the cap **0.5**, in 22 updates;
its slow timer starts at 30.8 and grows by 0.78 an update to the cap 60 (8 of 8 sprinter trials). Shamblers (8 of 8) and crawlers (8 of 8) never change it. The cap values match the source reading; the step is 0.022, which is 0.044 per update at the thirty-frames unit of the catalogue, not 0.03.

**The bite update.** A wound lands **33 updates after the attack starts** (121 of 144 wounds; the others come from later attacks of the same episode). This is what the shove reading below is aligned to.

**Shove (ZC4), run 1 (`zc_run1`, shove key held for 3 updates every 40, 8 trials a side).** Attacks that reached the bite update, by the zombie's side at that update and the player's state then:

| Side | Player in a shove at the bite update | Attacks | Bites |
|---|---|---|---|
| front | yes | 1 | 0 |
| front | any | 36 | 35 of the 36 front attacks ended before the bite update (the shove staggers the zombie first); the one that reached it did not bite |
| side | yes | 13 | 3 |
| side | no | 63 | 55 |
| behind | yes | 2 | 2 |
| behind | no | 36 | 32 |

Front: no front wound was recorded in 8 of 8 trials (0 wounds), and 35 of 36 front attacks never reached the bite update. Sides and behind with the player not shoving: 87 of 99 attacks bite (the rest end in a stagger). The shoving-at-the-bite counts are too small (13 and 2) to say "three in four from the side";
the 3 of 13 is against it. 
**Shove timed to the bite (ZC-RUN-1b, `zc_run1b.lua`, run `.local/motion/zc_run1b-20261118T005423Z-e03c59/`, valid; the shove key pressed 8, 18 or 28 updates after the attack starts, 4 trials per side and time = 48 trials).**
First attack of each trial, by the zombie's side at the bite update and the player's state then (the shove lasts about 18 updates, so a press at 8 mostly ends before update 33):

| Side | Shoving at the bite update: attacks, bites | Not shoving: attacks, bites |
|---|---|---|
| front | 3, **0** (and 9 of the 12 front attacks never reached the bite update) | 0, 0 |
| left | 8, 5 | 4, 4 |
| right | 6, 3 | 2, 2 |
| behind | 6, **6** | 6, 6 |

So a shove in front prevents the bite (0 of 3 that reached it, 35 of 36 and 9 of 12 aborted before it in the two runs), a bite from behind always lands (12 of 12 here, 34 of 38 in run 1 with the same reading), and a bite from the side lands in 8 of 14 shoving attacks here (0.57, 95 percent 0.33 to 0.79) and in 3 of 13 in run 1 (0.23): pooled 11 of 27 (0.41, 0.25 to 0.59).
"About three in four" (ZC4) is inside the first interval and outside the pooled one; the sides stay unresolved with these counts, which is why the shove row of the ledger is `partial`.

### ZC-RUN-2: crawler and knock-down shares (ZC13, ZC14)

Scripts `tests/oracle/motion/zc_run2a.lua` (weapon hits) and `zc_run2.lua` (vehicle hits), run in one session by `zc_suite.lua` (client run `.local/motion/zc_suite-20261117T232637Z-e8638a/`; reports `zc_run2_report.py`, output in `.local/zc/`).

**ZC13, weapon hits (the game's own hit call with a baseball bat, 600 standing zombies, made useless, one hit each).** Real swings were tried first and are **not measured**: the aim key plus the left button start a swing in the stock client (the swing event fires and the attack ends) but none of 25 zombies placed exactly on the aim line, 0.8 to 1.5 squares away, was hit,
so the swing path (reach, cone, hit chance, endurance, wear) stays open (QUESTIONS `zombie.swing.001`).

| What | Count of 600 | Share (95 percent interval) |
|---|---|---|
| staggers | 600 | 1.00 |
| knocked down or on the floor | 0 | 0.00 (0 to 0.006) |
| flagged to become a crawler | **20** | **0.033 (0.022 to 0.051)**; one in thirty is 0.033 |
| dead on the hit | 0 | 0.00 |
| part hit: torso lower, torso upper, head | 278, 251, 71 | head 0.118 (one in seven is 0.143); the head hits had 3 of the 20 flags, the lower torso 7 of 278, the upper torso 10 of 251 |

The crawler flag is set by the hit and agrees with "one in 30" (ZC13). The flagged zombies were **not** crawling 300 updates later (0 of 20; a zombie made useless in the script stays upright and idle), so the transition to crawling (after the fall) is not shown here. A hit to the floor (the stomp, one in 15 or one in 7) was not made: no knocked-down zombie was stomped.
Nobody was knocked down: a plain bat hit never knocks down (the critical hit and the always-knock-down flag of ZC11 were not tried).

**ZC14, the vehicle's hit (the game's own hit-by-vehicle call with a stated speed, 450 zombies; this is not a collision: the call is what the collision makes, the car stands still).** Per speed, invulnerable zombies (50) and zombies with their own health (25); every zombie staggered at every speed (450 of 450, including 3 km/h).

| Speed km/h | Knocked down | Crawler flag | Dead (own health, invulnerable) | Mean damage |
|---|---|---|---|---|
| 3 | 0 of 75 | 0 of 75 | 0, 0 | 0.03 |
| 6 | 26 of 75 (0.28 and 0.38) | 1 of 75 | 0, 0 | 0.49 |
| 10 | 75 of 75 | 12 of 75 (0.20, 0.14) | 0.52, 0.46 (36 of 75) | 1.65 |
| 15 | 75 of 75 | 38 of 75 (0.48, 0.52) | 1.0, 1.0 | 2.15 |
| 20 | 75 of 75 | 71 of 75 (0.96, 0.94) | 1.0, 1.0 | 2.29 |
| 25 | 75 of 75 | 75 of 75 | 1.0, 1.0 | 2.39 |

Against the source reading: a stagger at every speed above the lowest tried (3, not 2 only); the knock-down is **sure from 10 km/h** (the source said a chance rising to sure at 25); 6 km/h knocks down about a third; the crawler flag rises 0.01, 0.16, 0.51, 0.95, 1.00 over 6, 10, 15, 20, 25 (the source said sure at 20.5: 0.95 at 20 fits).
The damage column is the measured law of [vehicles](vehicles.md) H1. The zombies at 10 km/h and above die of it, so "crawler" there is the flag of a dead zombie; what a survivor does is read at 6 and 10 only. Making a zombie invulnerable through the spawn call does not protect it against the vehicle (the same deaths).
The zombie did not make a driver its target in this setup (nobody drove).

**Driven hits (a real car, the engine started by the script, W held on the hidden display, speed held by pressing and releasing the key).** Not obtained: in 9 passes at 5 targets of 5 to 25 km/h the car (the debug spawn's yaw is a few degrees off, so it drifts sideways) never touched a row of five zombies 22 squares ahead,
the engine failed to start in 4 of the 9, and from the sixth pass no lane of free squares was found (leftovers of earlier passes). The cross-check of the direct call by real collisions is unmeasured; it needs steering (A and D), a wider row, or removal of the left-over cars between passes (queue ZC-RUN-2c).

### ZC-RUN-3: fake dead, bodies, idle wander, sight (ZC17, ZC19, ZC20, ZC21, ZC27)

Scripts `zc_run3.lua` (run in `zc_suite`), `zc_run3b.lua` (run in `zc_suite2`), report `zc_run3_report.py`; `zc_run1b.lua` was run alone (the player of `zc_suite2` was dead by then). **Validity:** in `zc_suite` the invulnerable flag did not keep the player alive (it reads false on every row; zombies bit it dead during the sight batches), so the run's own check marks it invalid:
the parts before the sight batches (fake dead, eating, wander) had a living player in every row and are kept; the sight batches after the first four are void (a dead player is not noticed). The sight part was re-run (ZC-RUN-3b below) and the shove timing run alone (ZC-RUN-1b above).

**ZC17, the fake-dead ambush: not reproduced.** A zombie made fake dead by the spawn call lies where it settles (it first slides up to 16 squares). The player was put 2.6, 1.8, 1.5, 1.35, 1.2, 1.0 and 0.7 squares from it and stood still for 300 updates, 6 trials each: **0 of 42 woke**.
With the Desensitized trait (set through the trait list, reads back true): 0 of 6 at 1.0. With the player walking at it from 7 squares (W held, 6 trials): 0 of 6 woke; the player walked past it. A zombie that is aware of the player (target set, the player in view) and is **then** made fake dead by the script
(4 trials at each of 3.0, 2.0, 1.2 squares): at 3.0 and 2.0 none attacked in 400 updates (0 of 8); at 1.2 two of 4 got up and attacked (after 302 updates, at 0.82 squares) and one stayed a crawler. The player's panic jumped by 14 in every aware trial at once (the sight of the zombie: it also happened at 3.0 and 2.0, with no ambush), by 23 to 33 in the two ambushes,
and by 21 when an ordinary zombie attacked (6 of 6 attacks, first attack after a median of 102 updates). So the "three times the usual panic" is **not confirmed** (33 against 21 is a factor 1.6; the sight panic of 14 is part of both); the 1.3 square trigger is not contradicted (woke only at 1.2) but no lying zombie woke by itself, so the
rule as the catalogue states it needs a fake-dead zombie of the world's own making (QUESTIONS `zombie.fakedead.ambush.001`).

**ZC19 and ZC20, a human body beside an idle zombie: not reproduced.** A fresh human body (the game's random dead-body call; it reads as not a zombie's) and an idle zombie (poor sight and hearing, the player 22 squares away) with the body 1.5, 4, 7, 9.5, 10.5 and 12 squares from it,
3 trials each over 900 updates: **0 of 18 ate**; three more at 2 squares watched for 5200 updates (87 s): 0 of 3; five zombies around one body for 900 updates: at most 0 eating (3 trials). The control with a dead zombie's body was not obtained (the body was not found; the earlier F8 measurement stands).
One earlier exploration in an interactive session of the same client (`.local/motion/zc_repl-20261117T214221Z-39b0c9`, not a harness run) saw two idle zombies start eating a human body 1.2 to 1.5 squares away after 159 and 192 updates, eat for 3,616 updates (60 s) and get up, and in the first try of the same setup no zombie ate in 150 s:
the onset looks like a timer that is not tied to the zombie's own spawn, so a trial of 900 updates may simply be shorter than the first look (the catalogue's 10,000 units would be 333 s at the 0.5 step). The eating time of one zombie in that session, 3,616 updates, is inside the catalogue's 1,800 to 3,600 units only if a unit is an update at a step of about 0.5.

**ZC21, idle wander: not observed.** Eight idle zombies (no target, no body, poor sight and hearing, 17 squares from the player), 11,995 updates (200 s) in dry weather and as long in rain: **one** walk of 0.59 squares in dry weather (8 zombies, 200 s), none in rain (8 zombies, 200 s); apart from that they stood still (a jitter of 0.1 square).
The catalogue's "every 400 to 1,000 units a free square within 4 squares" is not seen; the earlier half-in-20-seconds figure (noise-hearing N7) was a measurement near a heard sound. An idle zombie of this setup does not wander on its own. (A zombie placed by the spawn call may differ from one the world made at chunk load.)

**ZC27, sight by option and weather (ZC-RUN-3b, `zc_run3b.lua`, 4 batches per cell, one zombie per distance, all facing a player standing at noon, the noticing read as "has a target" within 90 updates).**
The first suite's sight batches were void (the player died in them; the very first batch of each option is the only valid one and agrees with what follows). Valid run (`zc_suite2`, player restored before and after each batch): the zombies were made at once after the player was put there ("arrive"):

| Option | Weather | Noticed at (4 of 4 batches each) | Not noticed at (0 of 4) |
|---|---|---|---|
| 1 | clear, rain 1.0, fog 1.0, rain and fog | 12 and 16 squares | 20, 24, 28, 32 |
| 3 | clear, rain, fog, rain and fog | 3, 4, 5, 6, 7 and 8 squares | 10 and 12 |

The cut-off is the same in every weather (so the rain and fog terms of ZC27 are **not seen**: the radius is the same with rain 1.0 and fog 1.0 as in clear air), it lies between 16 and 20 squares at option 1 and between 8 and 10 at option 3 (a ratio of about two, where ZC27 says 1.75 to 0.35 times a base of 10 to 20: 17.5 to 35 and 3.5 to 7).
The time to notice is 1 to 10 updates. With the player standing still for 300 updates before the zombies were made ("still", 600 updates watched), the two batches per option with a living player noticed everyone inside the same cut-off; the next batch killed the player (the zombies walked up in the long watch) and the run's remaining still batches had a dead player, which the run's check flags as invalid (`zc_suite2` is marked invalid for that reason; its arrive batches had a living player in every row).
Option 2 and darkness were not measured here (option 2 was only in the void suite). So `zombie.sense.radius.001` moves to partial with a measured cut-off for options 1 and 3 in clear noon light and no effect of rain or fog.

## Harness

None yet. Candidate runs, in order of value: ZC1/ZC2/ZC3 (the first attack at set distances, with a wall, a closed door and a prone target), ZC4/ZC5 (a shoving player, a sprinter's slow factor read by a script), ZC13/ZC14 (hits counted over 300 zombies), ZC17 (fake-dead ambush distance and panic), ZC19/ZC20 (a fresh body beside an idle zombie), ZC21 (idle wander statistics), ZC27 (rain and fog at sight option 1 and 3).
All need the stock client (the owner client runs the zombie); each is queued in `docs/plans/agent-queue.md` under "Zombie catalogue runs".
