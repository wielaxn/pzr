# Doors, windows, barricades and curtains: what they block, their health, and what characters do with them

Ledger ids: sim.doors.edge.001, sim.doors.health.001, sim.doors.lock.001, sim.doors.keys.001, sim.doors.multi.001, sim.doors.damage.001, sim.barricade.health.001, sim.barricade.rules.001, sim.windows.edge.001, sim.windows.health.001, sim.windows.curtain.001, sim.doors.zombie.001 (the old backlog row sim.world.barricade.001 is moved here)
Tier: exact for every rule marked measured (no random draw), statistical for the lock chances (D3) and for nothing else
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/doors-windows.md". Companions: [containers-moveables](containers-moveables.md), [navigation](navigation.md) (routes through doors and windows,
N6), [zombie-behaviour](zombie-behaviour.md) (damage of one thump, B5), [noise-hearing](noise-hearing.md) (door and window sounds), [client-rates](client-rates.md) (the player's window
climb, O2), [skills-traits](skills-traits.md) (barricade strength table K1, welding K3), [vision](vision.md) (line of sight).

Written by a spec writer on Track C, oracle first, research only: the decompiled game and the shipped Lua were not opened, no number comes from either, and no class, method or Lua call
name appears in this file (the exact calls are in the local probe scripts under `tests/oracle/doors_containers/`, which may name them). Doors, windows and barricades were made by script on a
clear outdoor block of the stock server's loaded map (the "arena": 8 to 17 squares on a side, found near the connected bot), read through the Lua API and removed again; the real map's doors
and windows were read where they stand. The client oracle (solo world) was used for what zombies do at a door and a window.

## Behaviour

A door or window sits on one edge of a square (north edge or west edge) and is **open** or **closed**; a window can also be **smashed** (glass broken) and have its glass removed. A door has
a lock flag and a lock-by-key flag; a window has a lock flag and a permanent-lock flag. Any of them can carry a **barricade** (planks, a metal sheet, or metal bars), which has its own health. What
the edge lets through is decided by those states: walking, reaching through (the engine's "can this character step across this edge" question), and sight. Walking is decided the same for every
character; the route a character is *planned* along is a separate matter (D5). Doors, windows and barricades have health and lose it when something hits them (a thump by a zombie reported by its
owner, a weapon, a script).

## Inputs

The object's sprite and its tile data (`spec/data/tile-definitions.md`: door sprites carry an object type and the properties `DoorSound`, `DoubleDoor`, `GarageDoor`, `forceLocked`; window
sprites carry the flags `WindowN` or `WindowW`), its state flags, a barricade and its planks, the character's Carpentry and Metal Welding levels (when a barricade is built), the item used
(plank condition), a key and the door's key number, the sandbox options that act on zombies (`ZombieConfig.Strength`, B5 of the zombie spec).

## Outputs

What the object reports (open, locked, locked by key, health, maximum health, barricaded, whether a barricade is allowed, smashed, glass removed, climb-through), what the edge answers (blocked
either way, reachable either way, line of sight in each direction with doors honoured and ignored), and what the barricade reports (planks, health, maximum, light let through, blocks sight).

## Rules

Evidence tags: `dc_d1`, `dc_d2`, `dc_s3`, `dc_s5`, `dc_cases` are golden runs under `.local/golden/sim/` (provenance entry); `dc_cases` are the 2,152 case lines of
`tests/sim/cases/doors_containers/` (190 barricade, 50 edge, 646 sprite, 1,266 container). The model that reproduces every number below is `tests/oracle/sim/model_doors.py`; checker `tests/oracle/sim/check_doors_containers.py`.

### Doors

- **D1 What a door's edge does.** A closed door blocks walking across its edge **both ways**, and reaching across it both ways; an open door blocks neither. The lock flags play no part: a
  locked door and a door locked by key block exactly as a plain closed one. Line of sight across a closed door is "blocked" in both directions, and "clear" when the test is told to ignore
  doors; across an open door it is clear. The answers are the same for a door on a north edge and on a west edge, and equal in both directions. Measured: 10 states (closed, locked, locked by key,
  open, closed again; north and west edges), 10 of 10 in `dc_d1`, and the case lines `dc.edge.door.*`.
- **D1b A barricade on a door.** A door with a barricade blocks walking and reaching as a closed door does, and an **open door with 4 planks still blocks both ways** (it reports itself open and barricaded; open doors with fewer planks, a sheet or bars were not tried). It changes sight only from **3 planks or a metal sheet on**: then the answer is "blocked" in both directions, with doors honoured or ignored,
  and also for an open door; 1 or 2 planks and bars leave the closed door's answer ("blocked" with doors honoured, "clear" ignoring them). The same on north and west edges. Measured:
  22 of 22 door states of `dc_cases` (11 states x 2 edges).
- **D2 Health of a door is a property of its sprite.** A door made from a sprite has health equal to its maximum health: **500** for ordinary, shack, log, garage, sliding-glass and metal doors,
  **100** for gate sprites (sound names `FarmGate`, `MetalGate`, `MetalPoleGate`, `MetalPoleGateDouble`, `MetalPoleGateSmall`, `WoodGate`, `WoodGateSmall`; the log gate `WoodLogGate` has 500), and
  **2000** for the 8 sprites with the property `forceLocked` (prison and heavy metal doors). A sprite's door is a **garage door** exactly when its tile data has `GarageDoor` (84 sprites). A
  **barricade is allowed** on a door exactly when the sprite has neither `GarageDoor` nor `DoubleDoor` (258 of 454 sprites allow one; 112 double-door and 84 garage-door sprites do not).
  Measured on all 454 door sprites of the install (`dc_s3`: health and garage flag 454 of 454; cases `dc.doorsprite.*`: health, maximum, garage flag, barricade allowed and force-locked, 454 of 454).
- **D3 A fresh door is locked at random.** When a door is made by a script its lock flags are drawn: it is **locked** with probability about **0.69** (1,594 of 2,300 doors: 0.693, five-sigma bracket
  0.645 to 0.741) and locked by key with probability about **0.23** (528 of 2,300: 0.230, bracket 0.186 to 0.273); locked by key always implies locked (never seen otherwise in 454 sprites and 2,300 doors).
  Ten different sprites (ordinary, garage, gate, church, bathroom, 200 draws each) gave the same proportions; the draw is made before the door is put on a square and does not change when it is. A
  script that needs a known state sets it. The doors that the **map** holds (39 doors in the loaded 141 by 141 squares) were 21 locked (0.54) and 14 locked by key (0.36): within two sigma of the draw
  (n is small), none open at 34 of 39, none barricaded, none with a curtain; 27 have health 500, 12 have health 100 (gates). Whether the world draws its locks the same way is not settled (D8).
- **D4 Opening and closing by a character.** A character toggles an unlocked door open or closed. A **locked door** (locked, or locked by key) is **refused** (it stays closed and locked) unless the
  character carries a key whose number equals the door's key number, loose in the inventory or inside a key ring in the inventory; then the toggle clears both lock flags and opens the door in one
  step. A key of another number, a ring holding only another key, and no key all fail (18 of 18 tries in `dc_s5` over both lock kinds; a key made no difference at 0, 1 and about 6 squares from the door; the next
  toggle closes the door and it stays unlocked). The sound of a door opening is not part of this (noise-hearing: none seen for a locked door). **Not settled:** whether a character standing *inside*
  a building opens a door locked by key without the key. The script-made character cannot be moved between the two sides of a building door (its current square does not follow its coordinates), so
  all 44 tries on 11 map doors (both lock kinds, both sides as far as the script could place the character) failed to open: that proves only that no key means no opening (sim.doors.keys.002).
- **D5 The route planned for a character does not depend on a door's state.** In a sealed room of 4 by 3 squares with one door in the west wall (door closed, open, locked, barricaded with 1 or
  4 planks on its own side, 4 planks on the far side, metal sheet) the path finder gave a **player** the straight route of length 4.000 across the door's square in both directions in **14 of
  14** requests, each after three updates. So the planner treats every door as passable, and a barricade, a lock or a closed state costs nothing. For a **window** the same planner gives a
  player **no route in all 14 requests** (closed, open, smashed, glass removed, locked, 4 planks, open with a plank): a player never plans a route through a window, whatever its state.
  The zombie's routes (through a door at no extra cost, a closed window a little longer, N6 of navigation) are not re-measured: the sim server cannot make a zombie (D5b).
- **D5b Zombies cannot be made by script on the sim server** (the call that adds zombies in an outfit returned an empty list in every form tried, 5 forms in 3 runs; the earlier navigation runs
  made them with a different runner). Everything about zombies and doors is therefore read from the client oracle (Z rules) or from the earlier specs.

- **D6 Double and garage doors are leaves, each a door.** A double door is two door sprites on neighbouring squares (tile property `DoubleDoor` 1 to 8; 112 sprites), a garage door three
  (`GarageDoor` 1 to 6; 84 sprites). Toggling the first leaf **opens that leaf only**: its sprite changes to the open one (a closed leaf's open sprite is its own tile number plus 4 for the double
  doors measured, plus 8 for the garage door: 104 to 108, 0 to 8) and the others stay as they were; locking one leaf leaves the other unlocked. A toggle of the second leaf made at once afterwards
  **did nothing** (2 of 2: one double door and one garage door, all in the same server update as the first toggle; the cause is not known). Opening all the leaves together is therefore the shipped
  Lua's job (not read), and it has to wait: sim.doors.multi.002. Barricades are not allowed on any of these leaves (D2).
- **D7 Hitting a door, a window, a barricade.** The direct damage call **does nothing** to a door (6 calls of 100: health stays 500); it works on a window (W4) and on a barricade (below).
  A **weapon hit on a door** (these runs: the probe's character at Strength 0; the general rule is the Strength factor of [weapon-melee](weapon-melee.md) WM12a: the first damage is `floor(2 x door damage x S)` with S 0.5 at Strength 0 and 1.0 at Strength 5, the 1-in-10 extra `floor(6 x door damage x S)`, which is the 1 and 4 times below at Strength 0) takes the weapon's door damage from the door's health, or **four times** that with a probability of about **0.09** (85 of 950 hits, five-sigma bracket 0.04 to 0.14; every one
  of the 950 hits was exactly once or four times the number, none anything else): door damage Axe 35, Pick axe 35, Sledgehammer 40, Hand axe 20, Hammer 9, Crowbar 8, Baseball bat 5, Plank 5, Pistol 5,
  Kitchen knife 1 (item data, read from the item). A door is removed from its square by the hit that takes its health to 0 or below (9 axe hits, 13 sledgehammer hits, 57 crowbar hits on
  average; 12 doors per weapon, 8 weapons in `dc_d8`, the first hits in `dc_s5`). A **weapon hit on a window smashes it at once** whatever the weapon (3 of 3 weapons, 18 hits: 50 lost, smashed).
  A **weapon hit on a barricade** takes **five times the weapon's door damage** from one plank (the last one; no random factor in 8 sequences): a plank at 0 or less is removed, the barricade's health is
  the whole-number average of the planks left, and the barricade goes with its last plank (axe: 956, 912, 868, 825, 781 then a plank is gone: 1,000 with 3; sledgehammer: 950, 900, 850, 800 then
  1,000 with 3). **The door behind is untouched** (health 500) while any barricade is on it. A direct damage of 100 on a barricade takes 100 from the last plank (975, 950, ... of 4 planks).
  Measured: 950 + 3 + 8 + 1 readings of `dc_d8`; 6 + 4 readings of `dc_s5`.
- **D8 Doors and windows of the map.** The doors that the world makes when it loads chunks have their lock flags from the saved map, not necessarily from the draw of D3; the 39 map doors read
  here are shut (34), unbarricaded, uncurtained, with health by sprite (27 at 500, 12 at 100). See the numbers in D3.

### Barricades (on doors and windows alike)

A barricade is an object on the door's or window's square (or, when asked for the other side, on the neighbouring square across the edge); it is made empty and filled with planks, a metal
sheet or metal bars. A barricade with nothing on it exists as an object (health 0, maximum 5,000, light 1.0).

- **B1 Planks.** Up to **4 planks** can be added; the fifth is ignored (planks stay 4, `can add a plank` turns false at 4). Each plank adds a health of `condition x 100 x s`, where `condition` is
  the plank item's condition (a new plank 10, so 1,000) and `s` is the builder's Carpentry multiplier from the table of [skills-traits](skills-traits.md) K1 (levels 0 to 10: 1, 1, 1.1,
  1.14, 1.18, 1.22, 1.26, 1.3, 1.34, 1.4, 1.5; the fractional part of the product is dropped). The **barricade's health is the average of its planks' healths**, dropped to a whole number:
  conditions 1, 5, 10, 10 give 100, 300, 533, 650 after each plank (`(100 + 500 + 1000) / 3 = 533.3`); conditions 10, 1, 10, 1 give 1,000, 550, 700, 550. Its **maximum health is 1,000** whatever the
  level, so a level 10 builder's single plank reads 1,500 of 1,000 (health above the maximum is kept). Light let through is `1 - 0.15 x planks` (0.85, 0.7, 0.55, 0.40 for 1 to 4 planks)
  and the barricade **blocks sight from 3 planks on**. Measured: 35 + 20 probe readings (`dc_d2`) and 99 cases (`dc.bar.plank.*`: 11 levels x 9 plank sequences), 0 differ.
- **B2 Metal sheet and metal bars.** A metal sheet adds health `5000 x s'`, bars `5000 x s'` too, where `s'` is the same table indexed by the **Metal Welding level when that is 2 or more, and the
  Carpentry level otherwise** (K3 of skills-traits; measured 14 of 14 combinations in `dc_d2`, 72 cases `dc.bar.metal.*` and `dc.bar.bars.*`). The sheet's maximum health is **5,000** (so a level 10
  welder's sheet reads 7,500 of 5,000), the bars' maximum is **3,000** (so new bars read 5,000 of 3,000, health above the maximum again). A metal sheet lets **no light** through (0) and blocks
  sight; bars let all light through (1.0) and do not block sight.
- **B3 Mixing.** A barricade holds one kind. After planks, a metal sheet or bars are ignored (no error); after a metal sheet, planks and bars are ignored; after bars, planks are ignored but a
  **metal sheet is accepted** (the barricade then reports both a sheet and bars, health `5000 x s'`, maximum 5,000). Measured: 6 of 6 orders in `dc_d2` and 9 cases `dc.bar.mix.*` (the two kinds in all orders, and the same kind twice).
- **B4 Removing.** Removing a plank removes one and the health becomes the average of the rest (planks of equal condition: unchanged); removing the last plank removes the barricade from the
  square (the door or window reports no barricade; the barricade object read afterwards is empty again). Measured: 1 case in `dc_d2` and 10 cases `dc.bar.remove.*`.
- **B5 Where it sits.** Asked for the same side, a barricade is on the door's own square; asked for the opposite side, on the square across the edge (door on the north edge of (3,3): barricade
  on (3,3) or on (3,2)). A barricade on a door is not changed by the lock flags. (Which of the two squares a door or window looks at for its own barricade, and whether a barricade on the far side counts, was not read: the edge cases put the barricade on the same side.)
- **B6 Barricades on edges.** A barricade (any content, even none) on a **window** makes the window block walking and climbing even when the window is open (D1/W1); a barricade on a **door** is D1b.

### Windows

- **W1 What a window's edge does.** A closed window blocks walking and reaching across its edge both ways; **open**, **smashed** and **glass removed** windows block neither, and the character
  can climb through exactly those (the climb-through question answers yes). Line of sight across a window is "clear through a window" in every state, closed included (glass does not stop sight).
  A window edge is always hoppable (the edge test says a character can climb it, whatever the state). The lock flags (locked, permanently locked) change nothing about the edge. **A barricade
  of any content, even an empty one, makes the window blocked and not climbable** (an open window with one plank: blocked, no climbing, sight clear); sight is stopped by 3 or 4 planks and by a
  metal sheet ("blocked"), not by 1 or 2 planks (still "clear through a window"). Same on the north and the west edge, symmetric in both directions. Measured: 30 states in `dc_s3` (30 of 30), 28
  cases `dc.edge.window.*`.
- **W2 Health.** Every window sprite (192 sprites tried) is made with health **50**, not invincible; barricade allowed on every one of them. Windows have no maximum health reading of their own
  in the API; a thump of the zombie's strength takes 3 per thump (Z1) and 17 thumps break one (zombie-behaviour B5).
- **W3 Fresh windows are locked at random.** A window made by a script and put on a square is **locked** with probability near 0.69 (277 of 400 windows; five-sigma bracket 0.58 to 0.81) and is **never
  permanently locked** (0 of 400). A window that is only constructed, before it is put on a square, reads permanently locked with probability near 0.69 and locked with 0.68 independently (192 sprite
  draws: both 89, only permanent 43, only locked 41, neither 19); adding it to a square clears the permanent flag. The 67 windows of the loaded map: 44 locked, 43 permanently locked, none open, smashed,
  glass-removed or barricaded, health 50 for all, 37 with a curtain. So the world's windows keep the permanent lock that a script-made one loses.
- **W4 Smashing.** Smashing a window sets it smashed (with the flag for glass removal clear) and it then behaves as open for walking and climbing (W1), keeps its health, and is announced as noise
  10 radius, 20 volume (noise-hearing, measured). Removing the glass afterwards sets the glass-removed flag; nothing else changes. Whether the window is locked after smashing follows the
  random draw of W3, not the smash.

- **W5 Sheets and curtains.** Putting a sheet on a window makes a curtain object on the window's inner square (sprites of the `fixtures_windows_curtains_01` sheet: 20 for a west window,
  22 for a north window). The curtain starts **open**. Open, it changes nothing: walking is blocked or not as the window decides, sight is "clear through a window". **Closed, it stops sight both
  ways ("blocked") and changes nothing about walking**, whether the window is shut or open (4 of 4 window states in `dc_s5`); toggling it again opens it and sight is clear again. The map
  holds 37 curtains, all open. How long it takes to hang a sheet, the sheet item and zombies' reactions to a closed curtain are not engine rules (open: sim.windows.curtains.001).

### Zombies at doors and windows (stock client, solo world, `zdoor2` and `zdoor3`)

A one-square cell with three walls of very high health and the variant on its west side; the player (invulnerable) stands in it; one zombie starts 4.5 squares west on the opening's row and is
sent toward the cell. One run per variant (the first client run, in which the zombie never targeted the player, is set aside). Rows every 20 client updates (the client ran at 60 updates per game
second; times below are in updates).

- **Z1 A zombie that can see the player through a closed window thumps the window.** It walks (4.5 squares in about 60 updates), changes to a lunge within about 2 squares, reaches the sill
  (0.46 square short of the window's centre line), and starts to thump about 200 updates after its start; the window loses **3 health** at each thump, at about 230, 390 and 530 updates in the run
  (**one thump every 150 to 170 updates**, the 2.67 seconds of the noise spec): 50, 47, 44, 41; every thump is a sound (3 of 3 in the run). 17 thumps break a window of 50 (zombie-behaviour B5).
- **Z2 A zombie that only follows a noise stops at a closed door and does nothing to it.** Four variants, each watched for 1,200 updates after the zombie was sent (twice the time it needs to
  reach the door): door closed, door locked, door with 4 planks, door with a metal sheet. In all four the zombie walks to 0.2 to 0.5 square from the door, goes idle, and neither opens the door nor
  thumps it (door health 500 and barricade health unchanged); sending it again (a noise at the cell and a new route request, up to 20 times) changed nothing. So a **door is not worked on without sight of
  the target** (4 of 4; Z4 shuts the door after the zombie has seen the player).
- **Z3 An open door lets the zombie in.** With the door open the same zombie walks through, lunges and attacks the player inside the cell (cycles of attack, stagger, route finding and lunge of about 200
  updates; the player is invulnerable).

- **Z4 A door shut after the zombie has seen the player (one run each).** The door starts open; when the zombie is about 2.4 squares away it is shut (and locked, or barricaded with 4 planks or a metal sheet).
  Shut and unlocked: the zombie reaches the door, goes to the thump state and **thumps the door for the rest of the run (900 updates) without taking health from it: the door stays at 500**; a thump sound
  every **64 to 80 updates** (12 thumps in 830 updates, 20 radius, 20 volume each). Shut with 4 planks: it thumps the barricade, one sound every **160 updates**, and the barricade loses **1 health per thump**
  (1,000 to 995 in 6 thumps); the door behind stays at 500. So a **lone zombie harms a plank barricade by 1 a thump and a door by nothing** (zombie-behaviour B5: a door needs two thumpers to be hurt). Shut and locked, or with a metal sheet: the zombie **did not thump the door**; it walked 2 squares along the cell's wall to its north-west corner and thumped the wall piece there (2 of 2;
  the cause, whether the route planner or the lock changes the choice, is not known: sim.doors.zombie.client.001).
- **Z5 Windows.** A zombie meeting an **open** window walks to it and **climbs through** it (the climb state began about 360 updates after the start, 0.2 square short of the window; the player's climb is
  client-rates O2). With **4 planks** on a closed window the zombie reaches it and goes idle, as at a closed door without sight (1,800 updates, no thump, barricade at 1,000, window at 50: 1 of 1). A
  closed window with no barricade is Z1: 11 thumps in 1,800 updates took it from 50 to 17 (3 each, one sound every 147 updates on average).


## World wave additions (2026-11-05, spec writer and harness author, Track C, oracle only; runs `ww1`, `ww3`; probes `wd1_doors.lua`, `wd2_doors.lua`)

- **D-T1 A script's door toggle fails about one call in four, and double and garage leaves are independent (sim.doors.multi.002).** 56 toggles of a freshly placed single door by a made character, at 1, 2, 4 and 6 squares, with 0 or 2 updates of rest, and on the north and south leaf of a double door: 41 opened the door (73 percent;
  two blocks of five gave 5 of 5 and 0 of 5 with nothing else differing, so the failures cluster in time). Toggling the same door twice with 0, 1, 3 or 10 updates between gave a first toggle that did nothing 7 times in 20 and a second toggle that always closed an open door. Toggling one leaf of a double door (sprites 104 and 105) changed only that leaf's
  state and sprite (104 to 108 for the north leaf, 105 to 109 for the south leaf: 41 of 41 successful toggles), never the partner's; the three leaves of a garage door opened and closed one by one the same way. So the earlier "the second leaf did nothing after the first leaf's toggle" was one of these random failures
  of the toggle call, not a pairing or rate rule. Whether a real player's open of one leaf of a double door moves its partner is the client's (shipped Lua's) behaviour and was not reachable (sim.doors.zombie.client.001 and the player path).
- **D-P1 Zombie routes past doors and windows (sim.doors.zombie.path.001) are answered by navigation N12** (door in any state, window closed, locked, smashed or barricaded, open window, window frame: free for a zombie; for a player doors are free, a window is a last resort, an open window costs 20) measured with
  the path finder on made zombies and 22 real openings. A made zombie can be had on the server by running with the sandbox option Zombies at 3 or lower (at 6 the spawn call returns an empty list); the server does not move or damage it (D-Z1 below).
- **D-Z1 What the server does not do with zombies.** A zombie made by script keeps its place, its health 1.0 and its state for hundreds of updates whatever is done to it by the world (fire, 360 updates: fire.md FI13); the thumping of doors and windows, the opening of doors and the breaking of barricades by zombies is therefore only reachable with the client
  (sim.doors.zombie.client.001 stays open, with the client lock).

## Agreement (2026-11-05)

`python3 tests/oracle/sim/check_doors_containers.py` runs the models (`model_doors.py`, `model_containers.py`, written from the rules above) against the golden runs: **7,404 comparisons agree, 0 differ** (of which 2,152
are the check that every case line was answered once). Doors and windows part, by rule: B1 planks 154 (99 cases, 35 + 20 probe readings), B2 86, B3 9, B4 10, D1 32 (22 cases + 10 probe states), D2 1,362 (454 sprites, three
properties each), D3 6, D4 62 (18 key tries, 44 map-door tries), D6 4, D7 969 (950 door hits, 8 barricade sequences, 3 window weapons, 8 direct-damage readings), W1 58, W2 384, W3 2, W4 4, W5 4. Statistical rules (D3, W3, D7's
four-times chance) are tested as five-sigma brackets around the measured proportion, which only says that the measured number is what is stated, not that it is the game's constant.

## Answered and open at a glance

| Area | Answered (rule ids) | Open (QUESTIONS ids) |
|---|---|---|
| Doors | edges, health, locks at random, keys, leaves, weapon hits, player routes (D1 to D8) | sim.doors.keys.002, sim.doors.multi.002, sim.doors.sync.001, sim.doors.zombie.path.001 |
| Barricades | health, kinds, mixing, removal, hits (B1 to B6, D7) | (none) |
| Windows | edges, health, locks, smashing, curtains (W1 to W5) | sim.windows.curtains.001 |
| Zombies | a window seen through is thumped; a door never seen through is left alone; a door shut late is thumped (a barricade 1 a thump, the door 0); an open window is climbed (Z1 to Z5) | sim.doors.zombie.client.001 |

## Quirks

- Barricade health above the barricade's maximum: a level 10 plank reads 1,500 of 1,000, a metal sheet 7,500 of 5,000, and new bars 5,000 of 3,000 even for a level 0 builder (B1, B2): Q157 (candidate).
- The direct damage call does nothing to a door while it breaks windows and barricades (D7); it is not a gameplay path (no registry row).

## Ranges and edge cases

Health may be above the maximum (B1, B2). A barricade with no content blocks a window and a door (it exists until the last plank is removed). The fifth plank is ignored. Levels outside 0 to 10
were not tried. Doors and windows on upper floors, on stairs, in vehicles (vehicle doors are in [vehicles](vehicles.md)) and with fences and gates (a gate is a door sprite with health 100, D2) were
read only through the sprite survey. The arena was outdoors on grass; a door in a room (indoor lighting, sound muffling) was not tried. Save and load of door states is the save spec's matter.

## Randomness

D3 and W3: Bernoulli draws at construction, proportions as above, one draw per object, measured over 2,300 doors and 400 windows. D7: the four-times chance of a weapon hit on a door. No other rule here is random.

## Lua-visible API

Names are in the probe scripts of `tests/oracle/doors_containers/probes/` (class D lists); not repeated here.

## Harness

`tests/oracle/doors_containers/run.sh RUNNAME PORT probes/lib.lua probes/<probe>.lua...` (probes, one server session behind the resource guard), `run_cases.sh dc_cases` (case lines
`tests/sim/cases/doors_containers/all.jsonl`, generator `tests/sim/gen_doors_containers.py`), client script `tests/oracle/doors_containers/client/zdoor.lua` (through
`tools/oracle/client_motion.py`), checker `python3 tests/oracle/sim/check_doors_containers.py`, model `tests/oracle/sim/model_doors.py`.
