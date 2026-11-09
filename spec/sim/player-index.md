# The player, whole: index of the specs, what is verified, what is open, and how complete the search was

Ledger: `spec/ledger/player.tsv` (one row per behaviour; ids `sim.player.<area>.<topic>.NNN`; earlier ids are reused where an earlier spec already covers a row)          Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entries of the player pass of 2026-11-07. Owner requirement: the player is the next thing to build, so every part of the player is covered or listed as not covered. Track C output (spec writer; class E read, recorded per spec; no code or structure in the specs).

## How to read the set

The player is not one behaviour but about forty. The specs below split it by what a system of the implementation would own. Each spec numbers its rules with its own prefix and ends with a Coverage ledger. A rule says how it is known: **measured** (oracle run, with its id), **data**, or **source only** (read in the game's code, not reproduced). The order in which the player's update runs is [player-update](player-update.md); an implementation with single-purpose systems follows that order.

| Area | Spec | Rule prefix | Earlier specs the area builds on |
|---|---|---|---|
| Order of one update | [player-update](player-update.md) | numbered steps | [time](../time/frame-time-multiplier.md) |
| Creation, professions, traits, spawn, starting items and state | [player-creation](player-creation.md) | PF, PP, PS, PW, PI, PK, PX, PM, PT, PR | [skills-traits](skills-traits.md), [character-definitions](../data/character-definitions.md), `spec/data/traits-professions.tsv` |
| Input, gaits, speeds, turning, aiming, terrain | [player-locomotion](player-locomotion.md) | PL-* | [movement-combat](movement-combat.md) V1 to V12, [client-rates](client-rates.md) G1 to G9, T1, E1 to E4 |
| Collision, sliding, bumping, pushing | [player-collision](player-collision.md) | PK | movement-combat W1 to W5, client-rates O4 |
| State machine, sitting, sleeping, hit reaction, dragging corpses | [player-states](player-states.md) | PS | [anim-sets](../data/anim-sets.md), [ragdolls](../data/ragdolls.md) |
| Climbing, vaulting, falling, landing, ropes, ladders, bumps | [player-traversal](player-traversal.md) | TF, T* | client-rates O1 to O4, I1, [injury-medicine](injury-medicine.md) sim.injury.fall.001 |
| Vehicles as the player | [player-vehicles](player-vehicles.md) | PV | [vehicles](vehicles.md), [physics](physics.md) |
| The interact key and the action engine | [player-interaction](player-interaction.md) | PI, PJ | [timed-actions data](../data/timed-actions.md), [doors-windows](doors-windows.md) |
| Hands, worn and attached items, drops | [player-inventory](player-inventory.md) | PN | [items-containers](items-containers.md), [clothing](clothing.md) |
| The player's attacks | [player-combat](player-combat.md) | PA | [combat-hit](combat-hit.md), movement-combat C1 to C6, F1 to F3 |
| Statistics, needs, moodles, experience | [player-stats](player-stats.md) | PQ, PQM | [body-skills](body-skills.md), [eating](eating.md), [injury-medicine](injury-medicine.md), [calendar-climate](calendar-climate.md) |
| Sneaking, being spotted, being heard, what the camera reads | [player-stealth](player-stealth.md) | PH | [noise-hearing](noise-hearing.md), [vision](vision.md), `spec/render/vision.md` |
| Multiplayer rules of the player | [player-multiplayer](player-multiplayer.md) | PG | [simulation-ownership](../protocol/simulation-ownership.md), [anti-cheat](../protocol/anti-cheat.md) |
| Death, the body, the next character | [player-death](player-death.md) | PE | [corpses](../save/corpses.md), combat-hit |

## Where each topic of the brief is

| Topic | Where |
|---|---|
| Player creation and start (spawn, profession and trait effects, starting items) | player-creation |
| States idle, walk, run, sprint, sneak, backwards, strafe, turning, aiming | player-locomotion; client-rates G1 to G9, T1 |
| Climbing fences, windows, walls; vaulting; falling and fall damage; stairs and levels | player-traversal; player-locomotion (stairs); client-rates O1 to O3 |
| Sitting, sleeping, lying and crawling, being grabbed, bitten, knocked down, getting up, dying, ragdoll | player-states, player-death; zombie side in client-rates Z, zombie-behaviour |
| Carrying and dragging corpses | player-states; player-inventory PN9 |
| Vehicle enter and exit, seats | player-vehicles; anti-cheat V1 to V3 |
| Movement speed rules and modifiers (weight, injuries, legs and feet, moodles, traits, skills, clothing, terrain, water, snow, obstacles, diagonals) | movement-combat V1 to V12; client-rates G2 to G8, I2; player-locomotion |
| Collision shape and sliding along walls, objects, doors, windows, furniture, vehicles, zombies | player-collision |
| Noise and stealth made by the player; zombies' sight | player-stealth; noise-hearing N1 to N10; client-rates S1 to S8 |
| Position-dependent visibility inputs of camera and cut-away | player-stealth (index table); render/vision, cutaway |
| Interaction (use, open, close, pick up, loot, ranges, timed actions queue, cancel rules) | player-interaction; doors-windows; containers-moveables |
| Combat as the player (melee, shove, stomp, aim, firearms, jam, cooldowns, endurance) | player-combat; combat-hit; movement-combat |
| Stats and needs, moodles, XP, weight limits | player-stats and the specs it cites |
| The player's inventory and transfer rules | player-inventory; items-containers |
| Multiplayer rules, ownership, anti-cheat | player-multiplayer; simulation-ownership; anti-cheat |
| Death and respawn, the dead player | player-death; corpses |

## Status

`spec/ledger/player.tsv` has the rows. Counts are in the roadmap entry of the day. Everything observable that the server oracle can reach was run (creation, death, action engine, stats, inventory, combat geometry, falls, climbing score, vehicle seats); the rest needs the stock client (shared lock) and is listed in each spec's Harness section as written and not run. The 2026-11-07 session ran every server probe it wrote that the memory guard let through; the guard held all runs for long stretches because other jobs used the machine's memory.

## What could not be observed headless (reasons)

- Anything that needs the player to move by its own animation, collide, or be seen by zombies in a real client: the interact key's tap and hold lengths, the melee reach and cone with real swings, the foot injury frequency of stomps, aimed firearms (a native ray query that the server has disabled), the death animation timeline, the sight laws with sneaking at night. Scripts are written: `tests/oracle/player/interact_client.lua`, `combat_client.lua`, `stealth_client.lua`, `locomotion_suite.lua`, `states_client_*.lua`, `creation_client.lua`.
- The player-against-player gate and the safety system (two connected players are needed; the two-bot runner exists but the runs were not made).
- Cosmetic things: sounds, voices, idle fidgets (a random pick among animation names), blood and splat effects, music intensity.

## Open questions

All are in `spec/QUESTIONS.md` under "Player pass (spec writer, 2026-11-07)". The ones that decide implementation: the zombie spot law against the formula (sim.player.spot.001), the native ballistics for aimed firearms (sim.player.combat.004), the sneak-shelter tile table (sim.player.spot.002), the keys' tap and hold in a real client (sim.player.interact.001, .002), the climbing-score sign and the other candidate defects listed in the states pass.

## Completeness argument: the searches that were run

The brief's list was taken as a start. For each area the player's code was found by the searches below, over the decompiled tree (`../pzr-reference/pz/out/zombie/`) and the shipped Lua of the install (`.local/oracle-install/media/lua`), and every public method of the player class in the Lua-visible surface list (`.local/lua-api/surface.txt`, row of the player class, 31,931 lines for the whole list) was checked against the specs by name.

- **Update order and input (player-update, interact, combat input):** read in full the player class's update from the start to the movement application (the functions for the update, the input state, the movement from input, the interact key, the attack triggers); `grep` for the names of key states in the player class: "Stop", "pressed", "Aim", "Sneak", "Sprint", "Run", "Context", "Ext"; list of every call of the action-stack stop functions across the tree (`grep -rn StopAllActionQueue`).
- **Interact key:** `grep -n "doContext\|ContextualAction\|isSafeToClimbOver\|canClimbOverWall\|hopFence"` in the player class; the full text of those functions; the contextual action priority table; shipped Lua: the timed action queue and the base timed action class.
- **Timed actions:** the base action class, the Lua-backed action class, the character's action stack in the character class (`grep characterActions`), the shipped queue.
- **Combat:** the whole combat manager (4,242 lines) listed by function (`grep -n "^   (public|private)"`) and read for the press, attack variables, target lists, hit-list builders, collision-check, critical, endurance, PVP, shove, grapple; the swing state; the aimed-weapon controller (native calls listed); `grep` for hand-to-hand eligibility and heavy items in the inventory item class.
- **Hands, worn, attached, drops:** `grep -n "setPrimaryHandItem\|setWornItem\|dropHandItems\|dropHeavyItems\|isHeavyItem"` across the tree; call sites of `dropHeavyItems` (7 climb functions, 1 player function).
- **Death:** `grep -rn "\.Kill(\|\.die()\|DoDeath"` (all 35 call sites classified into the causes of PE1); the body class constructor and reanimation functions; the post-death Lua screen; the server's create-player request for respawn; `grep` for "respawn", "hardcore", "ironman", "permadeath" in the sandbox and server option tables and the translation file (none other than the listed respawn options).
- **Stats and moodles:** the statistic registry (24 entries), the moodle registry (26 Lua-visible types, 20 with thresholds), `grep -rn "CharacterStat.SANITY\|MORALE\|ANGER\|ZOMBIE_FEVER"` over the code and the Lua (for the consumers), the body-damage update for the fake infection.
- **Stealth and spot:** `grep -n "Sneak\|sneak"` in the zombie, character and player classes; the new and old spot functions, the vision radius, the climate view distance; the footstep function; the remote-player visibility function; the table of hiding tiles (counted, stored outside the repository).
- **Multiplayer:** the safety classes in full; the PVP gate; `grep` for the server options used by the player classes; the delayed disconnect in the server main loop; the create-player request.
- **Other player features searched for and found out of scope or cosmetic:** emotes, fishing, fitness exercise, farming and idle fidget states (state names listed in player-states; the exercise numbers are skills-traits E3); voice sounds and pain sounds (cosmetic); the heavy breathing function (empty in this build); swimming (no code: see player-states); sleep-in-bed rules (player-states PS22).
- **Per-fork searches** (creation, locomotion, collision, states, traversal, vehicles) are in the "Searches run" section at the end of each of those specs.

### What is not covered, and why

Grapple animations and the zombie side of grapples (player-states notes the player side; the zombie side is zombie-behaviour); the full text of every one of the 97 traits' numbers (about 60 are source-only and belong to the mechanic they touch; player-creation lists them); native ballistics; the controller and gamepad paths (cosmetic for parity of state); split-screen details beyond player-creation PW7; the tutorial and challenge modes; the player's chat and radio use; the world map's player marker. Each of these is stated in the Coverage ledger of the spec that borders it.
