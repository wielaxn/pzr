# Major parts checklist (owner request, 2026-11-12)

A companion to [the gap list](checklist-to-pz.md), which keeps every fine-grained line and is not changed by this page. Here: the MAJOR parts only, grouped, as a checklist to tick off. Marks as in the gap list: `[x]` done (works and checked against the stock), `[~]` partial, `[ ]` missing, `[-]` not applicable. Each line names the gap-list section (§) it summarises. A major part is ticked `[x]` only when everything it names works. Updated by hand with the gap list; the dated log is `roadmap.md`.

Last updated: 2026-11-12.

## A. Engine core
- [x] A1 Game data readers: scripts, tiles, maps, fonts, translations, anim sets, models (§lua, §world)
- [x] A2 The scheduler and plugin layout, the settings, option tables, the command line (stock words plus `pzr`), the logging facade (`pz-log`, not wired in yet)
- [~] A3 The Lua runtime: patched LuaJIT, the host, the client and server roles, 267 events registered; gameplay classes are placeholders (about 570 of 1,664 engine names) (§lua)
- [ ] A4 Mods: load order, `ModData`, mod options, mod maps and languages (§lua)
- [x] A5 The save format: chunks, items, players, all 31 object classes round trip (§save)
- [ ] A6 The live game saves and loads: the played character, world state, map knowledge (§save)
- [ ] A7 The sandbox and server options read by the systems that use them (SO tasks) (§sandbox)
- [ ] A8 Determinism: same seed, same result at any thread count (§world)
- [ ] A9 The oracle probe sweep: every probe of `tests/oracle` replayed in our engine and diffed against its stock golden, with a baseline gate (`docs/plans/lua-sweeps.md`, SW1 done 2026-11-12: `docs/parity/probe-inventory.md`; SW2 open)
- [ ] A10 The shipped-script sweep: the shipped Lua's own entry points run on both runtimes and diffed (`docs/plans/lua-sweeps.md`, SW3)

## B. Client shell
- [x] B1 Window, boot, main menu, options, credits
- [~] B2 New game flow and loading screen: runs to a black game screen; no character preview model (§ui)
- [~] B3 Background videos: the title video and the new game screen's previews play through the install's own Bink runtime (VID1, 2026-11-12); the map demos and survival guide clips use the same object and are not exercised yet (their screens are U8) (§ui)
- [ ] B4 Interface sounds beyond the menu (U7) (§ui, §audio)
- [ ] B5 In-game windows and the layout file (U8) (§ui)
- [ ] B6 The in-game HUD: clock, moodles, health, speed controls, action bar, tooltips, radial menu (§ui)
- [ ] B7 The inventory and loot windows (§ui, §items)
- [ ] B8 The world map and minimap (§map)
- [ ] B9 Controllers and text input specialities (§ui)

## C. Seeing the world
- [x] C1 Building a map for a seed: map files, basements, erosion, roof floors (§world)
- [x] C2 Cut-away, peek, levels, roof room (§render)
- [~] C3 Lighting: grid, lamps, vision polygon built; wall upper vertices, edge ramp, spill, fires, TV light, character lighting and shadow open (§render)
- [x] C4 Vision: line of sight, cone, seen memory (§render)
- [x] C5 Frame pacing and zoom at high refresh rates (measured at 165 Hz)
- [~] C6 Drawn characters: the 3D body with clothing walks and aims; no poses for climbing, sleeping, dying, hit reactions; held items not drawn (§actors-draw)
- [ ] C7 Zombies, corpses and animals drawn (§actors-draw, §world-items)
- [ ] C8 Items on the ground and on surfaces drawn (§world-items)
- [ ] C9 Weather, sky and day-night drawing (§weather)
- [ ] C10 Procedural WorldGen zones (§world)

## D. The player
- [x] D1 Walk, run, sprint, sneak, turning, start-up curves, collision, separation (§player)
- [~] D2 Animation parity with the stock: turn flags, node entries and times, circle, A/D spam, reversals; the full locomotion matrix is being run (§player)
- [x] D3 The camera: follow, aim pan, zoom (§player)
- [x] D4 Strafe aiming and the aim marker (§player)
- [ ] D5 A character built from the creation screens: profession start items, trait items, starting stats (§player, §traits)
- [ ] D6 Traversal: fences, windows, wall climb, falls, ladders, rope (§player)
- [ ] D7 Sleeping, sitting, resting (§player)
- [ ] D8 Noise and stealth made by the player; footsteps (§player)
- [ ] D9 The 97 traits' effects (§traits)
- [ ] D10 Death and the post-death flow (§player)

## E. Items and storage
- [x] E1 Item rules: weights, capacity, accept rules, food, fluids, condition (§items)
- [ ] E2 Live item and container objects for the Lua (S1) (§items)
- [ ] E3 Equip, wear, transfer, drop, pick up (S1, S2) (§items)
- [ ] E4 The timed action engine half (S2) (§player)
- [ ] E5 Containers on world objects and items on the floor (S3) (§items, §world-items)
- [~] E6 Loot spawning and decay: specified; not filled into the live world (§loot)
- [ ] E7 Randomized stories and zone content (§loot)
- [ ] E8 Weapon wear and tool durability (§fight, §items)

## F. World interaction
- [x] F1 Door, window, barricade and curtain state and edits in the world (§objects)
- [ ] F2 Open, close, lock, break in, barricade, climb through (S4a) (§objects)
- [ ] F3 Light switches, containers on objects, moveables (§objects)
- [ ] F4 The object kinds with their own behaviour: stoves, washers, jukebox, battery charger (§objects)
- [ ] F5 The right-click menu and pointer picking (S4b) (§objects, §ui)
- [ ] F6 Fire: spread, burning, extinguishing (§power)
- [ ] F7 Electricity and water: shut-off, generators, plumbing (§power)

## G. Zombies and the fight
- [~] G1 Senses, vision and hearing, population numbers (§zombies)
- [ ] G2 Zombie behaviour: wander, hunt, fake-dead, reanimation, doors and windows (§zombies)
- [ ] G3 The player's melee and firearms against zombies (§fight)
- [ ] G4 Bites, scratches, infection, knockdowns (§fight)
- [ ] G5 Zombie population in the live world: spawn, respawn, migration (§zombies)

## H. The body and survival
- [~] H1 Body rates (hunger, thirst, fatigue) (§body)
- [ ] H2 Health, injuries, wounds, healing, falls (§body)
- [ ] H3 Temperature and the thermoregulator, wetness, clothing warmth (§body)
- [ ] H4 Sleep, nightmares, illness, moodles (§body)
- [ ] H5 Skills and experience in the live game (§body)

## I. Making and growing
- [ ] I1 The crafting executor and recipes, cooking, fixing (§crafting)
- [ ] I2 Building and carpentry (§crafting)
- [ ] I3 Farming (§farming)
- [ ] I4 Foraging, fishing, trapping (§farming)

## J. The environment
- [~] J1 The clock and calendar (§weather)
- [ ] J2 The climate model and weather (§weather)
- [ ] J3 Seasons and their effect on the world (§weather)

## K. Audio
- [x] K1 The sound engine loaded from the install, silent default, the menu sounds (§audio)
- [ ] K2 The audio pass: footsteps, player, zombies, weapons, ambience, music, volumes (§audio)

## L. Multiplayer
- [x] L1 All packet codecs (§net)
- [~] L2 A vanilla client joins the replay stub (§net)
- [ ] L3 Live replication of the world, players and objects (§net)
- [ ] L4 Server logs and persistence (§net, §save)

## M. Late systems (owner: after everything else)
- [ ] M1 Vehicles and physics (§vehicles)
- [ ] M2 Animals and their behaviour (§animals)
- [ ] M3 Radio, television, recorded media (§radio)

## N. Debug and developer tooling
- [x] N1 Position log, frame trace, the motion oracle, the parity runner, the benchmarks
- [ ] N2 The stock's debug mode, its 344 options, editor screens and the `-imgui` layer (§debug)
- [ ] N3 The time travel debugger and its viewer ([extensions](extensions.md))
- [ ] N4 The logging passes L2 to L5 wired into the engine and Lua

## O. Finish (not in the gap list)
- [ ] O1 Replace the 15 `ported` rows and LuaJIT patch 0046 ([pre-release replacement](pre-release-replacement.md))
- [ ] O2 Replace the fitted constants ([fitted constants](../parity/fitted-constants.md))
- [ ] O3 No `.local/` or `spec/` paths in run-time code; `pzr prepare`
- [ ] O4 The drop-in bundle (`xtask bundle`) and the legal notes
- [ ] O5 The version line in the menu (ours beside the vanilla one)
- [ ] O6 Crash reports (needs the issues and chat links)
- [ ] O7 A written answer from TIS before anything is published

## Counts

Rerun after editing: `grep -c '^- \[x\]' docs/plans/milestones.md` (done), `'^- \[~\]'` (partial), `'^- \[ \]'` (missing).

## The ladder: what you can do in the client

1. **Today:** the main menu, options, credits, SOLO to the loading screen; `pzr play` for the Rust world with a walking, aiming character.
2. **S0:** Play puts you in a live world with your character (A6, B2, D5).
3. **S4a:** E opens doors and windows, you climb fences (F2, D6).
4. **S1 and S2** (probes only), then **S3** floor items and containers (E2 to E5).
5. **S4b and the HUD:** right-click menu, inventory window, loot pane, clock, moodles, health (F5, B5 to B7).
6. **The base game loop:** zombies, fight, body, loot and crafting (G, H, E6, I1).
7. **The rest:** weather, farming, saves in the live game, multiplayer, audio pass, then vehicles, animals, radio.

Rungs 2 to 5 are the "weeks" target for playable with some looting and interactivity. Order of work: [to-playable](to-playable.md).
