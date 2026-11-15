# Major parts checklist (owner request, 2026-11-12)

A companion to [the gap list](checklist-to-pz.md), which keeps every fine-grained line and is not changed by this page. Here: the MAJOR parts only, grouped, as a checklist to tick off. Marks as in the gap list: `[x]` done (works and checked against the stock), `[~]` partial, `[ ]` missing, `[-]` not applicable. Each line names the gap-list section (§) it summarises. A major part is ticked `[x]` only when everything it names works. Updated by hand with the gap list; the dated log is `roadmap.md`. **Standing rule (2026-11-14):** a task that finishes updates the lines of this page and of the gap list that it changes, in the same change, with the date (`docs/plans/agent-queue.md` "Standing gates for every task"). A line says only what a log entry, a registry row or a ledger status supports; a count nobody re-measured says "not re-measured since DATE".

Last updated: 2026-11-15 (the window states S4a.3 are counted; covers the log to 2026-11-14 otherwise; the interact key and door toggle S4a.1 and S4a.2 and the allocator default MEM9c were still being built when this was written and are not counted; the loot item state LS-2 was added 2026-11-15).

## A. Engine core
- [x] A1 Game data readers: scripts, tiles, maps, fonts, translations, anim sets, models (§lua, §world)
- [x] A2 The scheduler and plugin layout, the settings, option tables, the command line (stock words plus `pzr`), the logging facade (`pz-log`, built as a crate 2026-11-12, not wired into the engine yet: N4)
- [~] A3 The Lua runtime: patched LuaJIT, the host, the client and server roles, 267 events registered; 196 hand-written class files registered (171 on 2026-11-11); built by area since 2026-11-12: the start path (map, zones, sandbox, spawn regions, climate), the item and container classes (creation, containers, finders, hands, worn and attached lists, the creation functions of 344 items), the timed action classes, world objects with containers, the floor and dead bodies, the global object systems, the clothing defense and the interface widgets `createPlayerData(0)` needs; the other classes (vehicles, animals, radio, map, most of the world) are placeholders; the count of engine names answered (about 570 of 1,664 on 2026-11-11) is not re-measured since then (§lua)
- [ ] A4 Mods: load order, `ModData`, mod options, mod maps and languages (§lua)
- [x] A5 The save format: chunks, items, players, all 31 object classes round trip (§save)
- [ ] A6 The live game saves and loads: the played character, world state, map knowledge; the first save, autosave and Continue are S0.7 and S0.8, not built (§save)
- [~] A7 The sandbox and server options read by the systems that use them (SO tasks): the start population options, the clock and the loot options (kind multipliers, rolls, world age: 13 variants checked, LS-1) are read; the rest of the SO tasks are not built (§sandbox)
- [ ] A8 Determinism: same seed, same result at any thread count (§world)
- [ ] A9 The oracle probe sweep: every probe of `tests/oracle` replayed in our engine and diffed against its stock golden, with a baseline gate (`docs/plans/lua-sweeps.md`, SW1 done 2026-11-12: `docs/parity/probe-inventory.md`; SW2 open)
- [ ] A10 The shipped-script sweep: the shipped Lua's own entry points run on both runtimes and diffed (`docs/plans/lua-sweeps.md`, SW3)
- [~] A11 Lua classes under a version (VER-API, 2026-11-14): the class files sit under the pinned build's folder (42.22.0) and a version profile (rename, hide, move, replace, shim) is data over them; the window of a mod picks the profile. Built and tested; no profile ships, no loader hook-up, no signature crawl of a second build (§lua, [extensions](extensions.md))
- [~] A12 Memory and speed budgets (MEM1 to MEM9d, 2026-11-15; [memory](../performance/memory.md), [allocators](../performance/allocators.md)): the release client holds **484 MB at the menu, about 1.0 GB when the world has settled (1,025 MB) and standing still (1,035 MB, flat)** as of 2026-11-14 (launch peak 981 to 1,017 MB before, 496 MB after; the world start was killed at over 2.6 GB before). Done: the memory probe with caps and a watchdog (`tools/perf/mem_probe.py`), audio banks mapped in place (MEM3: 311 MB less), the tile packs no longer held whole (MEM2), compact item scripts and shared catalogs (MEM4), one Lua collection after a boot (MEM5), a dropped Lua host is closed (MEM6: about 550 MB a world leaked before), the allocator comparison and default (MEM9 to MEM9d: the client runs on jemalloc with no decay and a purge of its free pages when a world is dropped, when it starts and after the first picture; `still` about as many minor page faults as glibc, 80 to 130 MB under glibc's resident size, exit to the menu settles in about 2 s). Owner targets (the queue, "MEM1" decisions): under 1 GB in nearly every scenario, system and video memory counted apart, 100 MB at the menu as a stretch, 1,000 zombies on a decent computer at 60 fps average within 3 GB, modded sets within 1.5x (target) and 3x (ceiling). Not met or not measured: `still` (1,035 MB) is at the 1 GB budget line and not under it, the menu is over the 100 MB stretch, video memory of the world, walking, running and sprinting growth, a second world through the real client, the 1,000-zombie scene (zombies are not drawn), modded sets, the walking page faults (3 times glibc's, MEM9d), the Lua class table and the sprite maps (MEM4b), a lower collector pause (MEM5b, owner decision) (not in the gap list)

## B. Client shell
- [x] B1 Window, boot, main menu, options, credits
- [~] B2 New game flow and loading screen: (2026-11-15: the character creation screens work control by control and draw the 3D preview of the character in the avatar panel and the character window; names are drawn from the stock's lists and reach the key ring and the identity card, CREATE-PREVIEW) Play builds the real world behind the loading screen (S0.2, 169 chunks at 1280 by 720), makes the character the creation screens describe (S0.3) and runs the live lit world in the menu's own window with the clock, the climate and the Lua events (S0.4, S0.5; one world per game); no character preview model (2026-11-15: of the creation screen's controls the gender and hair boxes work, the voice and beard lists, random names, the clothing panel and the turn buttons do not: QUESTIONS `ui.create.controls.001`, queue task CREATE-PREVIEW); the first save, Continue and Load are not built (S0.7, S0.8) (§ui)
- [~] B3 Background videos: the title video and the new game screen's previews play through the install's own Bink runtime (VID1, 2026-11-12); the map demos and survival guide clips use the same object and are not exercised yet (their screens are U8) (§ui)
- [ ] B4 Interface sounds beyond the menu (U7) (§ui, §audio)
- [ ] B5 In-game windows and the layout file (U8) (§ui)
- [ ] B6 The in-game HUD: clock, moodles, health, speed controls, action bar, tooltips, radial menu; the shipped page builder `createPlayerData(0)` now runs with no Lua error (2026-11-14) with inert widgets; none of it is drawn (§ui)
- [~] B7 The inventory and loot windows: the shipped loot page builds and lists in the live game, 5 of 5 stock loot lists equal (container type, parent sprite, order, Ground last; 2026-11-14), and the shipped transfer, drop and grab actions run under it; the inventory page and loot window draw their rows with icons, a pointer drag moves a loot item into the inventory, a hover shows a first-cut tooltip and the hotbar draws an item (2026-11-15, `inventory_ui`); the tooltip rows per item kind, the layout helpers and the fluid mask are open (§ui, §items)
- [ ] B8 The world map and minimap (§map)
- [ ] B9 Controllers and text input specialities (§ui)

## C. Seeing the world
- [x] C1 Building a map for a seed: map files, basements, erosion, roof floors (§world)
- [x] C2 Cut-away, peek, levels, roof room (§render) (2026-11-14: checked on a trailer cabin against the stock, run `cabin-1`, same picture, RMSE 1.7 to 3.2 percent; 2026-11-15: garages against the stock, runs `gar-1` and `gar-2`: the cut flags of detached garages 1 to 4 squares away equal in 10 of 11 scenes and the dark pictures equal, a seen garage door drawn as the stock's ghost (D574); the open-door look-in and the garage door's light are open, QUESTIONS `render.cutaway.garage.001`)
- [~] C3 Lighting: grid, lamps, vision polygon built; wall upper vertices, edge ramp, spill, fires, TV light, character lighting and shadow open (§render)
- [x] C4 Vision: line of sight, cone, seen memory (§render) (2026-11-15: the cone's behaviour over time is measured and ours differs: the stock's cone turns with the look at 9.4 degrees an update and its flags refresh every 66.7 ms from a view 100 to 120 ms old, ours turns at once; queue VIS-SMOOTH: rows VS1 to VS5 specified 2026-11-15 (`spec/render/vision-smooth.md`); step 2b built 2026-11-15 (implementer): the flag timer (D600 active), the look, the flag log `--flag-log` (D610), gates G1 to G6 and G8 pass on our flag logs; the window reads the renewal's view but its picture (G9) is not measured, and step 4, the object fades, is open)
- [x] C5 Frame pacing and zoom at high refresh rates (measured at 165 Hz)
- [~] C6 Drawn characters: (2026-11-15: the played body is dressed again when its worn list changes: a jacket put on or trousers taken off through the inventory page show on the body in the real window, `tools/parity/client_window/wear_drawn.py`; WEAR-LIVE; 2026-11-15, WEAR-STOCKPIC: a jacket, trousers, two shirts and a cap against the stock's picture of the same description agree within one to two pixels in place and shape (body RMSE 3.8 to 5.0 percent, SSIM 0.945 to 0.966; stock spread 3.6); differences queued: no ground shadow, a one pixel fringe, one pixel higher, skin lighting, hair colour by Lua; `tools/parity/wear_stockpic`) the 3D body with clothing walks, aims, vaults low fences, falls, lands and gets up, and is drawn at its real height on stairs and in a fall (TRV1, TRV2, TRV5, TRV6, 2026-11-14); no poses for window, wall, ladder or rope climbing, sleeping, dying, hit reactions; held items not drawn (§actors-draw)
- [ ] C7 Zombies, corpses and animals drawn (§actors-draw, §world-items)
- [~] C8 Items on the ground and on surfaces drawn (§world-items): drawn from their models since S3.6, 2026-11-15; items with no model of their own, the fade under a surface and the order against furniture are open
- [~] C9 Weather, sky and day-night drawing: the live game's sky and day light read the climate manager's light channels (S0.4b, 2026-11-12); rain, snow, fog, clouds and the weather effects are not drawn; **specified 2026-11-15** (`spec/render/weather-draw.md`: particle layers, row fog, indoors mask, snow tiles, puddles; tasks W5 to W9) (§weather)
- [ ] C10 Procedural WorldGen zones (§world)

## D. The player
- [x] D1 Walk, run, sprint, sneak, turning, start-up curves, collision, separation, the entry rules for furniture and fence squares (OB-IMPL-1, 2026-11-12) (§player)
- [~] D2 Animation parity with the stock: turn flags, node entries and times, circle, A/D spam, reversals; the full locomotion matrix is run per update against the stock (846 scenarios, 536 match after the vault of TRV2 on 2026-11-14; the rest are listed in `docs/parity/matrix-small-backlog.md` and the queue); the drawn pose has a bone log of the played game (`--bone-log`, D358, 2026-11-12) and a cosmetic fix, off in faithful, that holds the aim pose through taps of A and D (`fix-aim-arms-through-taps`, Q339, 2026-11-14; its model-position gate is not met as worded) (§player)
- [x] D3 The camera: follow, aim pan, zoom; it follows the character's height on stairs and in a fall (2026-11-14) (§player)
- [x] D4 Strafe aiming and the aim marker (§player)
- [x] D5 A character built from the creation screens: profession start items (the shipped `SpawnItems` runs unmodified), trait items, starting stats, skills, weight, recipes, look (S0.3, 2026-11-12; the four stock starts' rows and the 131 creation rows equal; the recipe rule of a level is fitted, D302, no hold-out) (§player, §traits)
- [~] D6 Traversal: built 2026-11-12 to 2026-11-14: the 14 traversal states and 41 variables (TRV1), the fence vault from a run or sprint (TRV2: gait scenarios vault in the same 35 as the stock), stairs (step times 0.75, height along the piece), falls, landing, knock-down and get-up (TRV5, TRV6, in the stock's update counts), the sprint into a wall; not built: the interact key, window, frame, low wall and tall wall climbs (TRV3), ladders and ropes (TRV4), wall climb, the tall fence's success path, vehicle entry (§player)
- [ ] D7 Sleeping, sitting, resting (§player)
- [ ] D8 Noise and stealth made by the player; footsteps (§player)
- [ ] D9 The 97 traits' effects (§traits; the XP multiplier of the skill traits is built, see H5)
- [ ] D10 Death and the post-death flow (§player)

## E. Items and storage
- [x] E1 Item rules: weights, capacity, accept rules (2026-11-15: the shipped accept functions run in the live game: a key ring takes the 17 types of the stock; `AddItem` does not ask), food, fluids, condition (§items)
- [~] E2 Live item and container objects for the Lua (S1): item creation by the script (15 kinds, ids, fluids, the 58 creation functions on 344 items), the container object with its operations, the 119 finder names, the character's hands, worn and attached lists (S1.0 to S1.4, 2026-11-12); the S1 probe set (251 observations) is at 1 difference; S1.5 and S1.6 are not closed in the queue; the surface list of 427 members was at 155 implemented at S1.3 and is not re-measured since 2026-11-12 (§items)
- [~] E3 Equip, wear, transfer, drop, pick up (S1, S2, S3): (2026-11-15, WEAR-LIVE: wearing and taking off work in the played game from a double click and from the page's item menu, with replacing and exclusive locations; the menu of 437 of 479 sampled clothing items opens; `getCoveredParts` and the character window's Protection and Health tabs are open) the shipped actions run over the engine in the probe host and in the live game: the 46 transfer constructor rows, `xfer.*` (11), `equip.*`, `wear.*`, `takeoff.*`, `drop`, `grab` equal the stock's; five items dropped and one picked up in a live game keep their order and weights (2026-11-14); clothing defense equals the stock's (234 of 234 cases); not built: holes and patches, the queue's end-to-end and animation-event parts (S2.4, S2.5, S2.7), the menu and pointer that start them (§items)
- [~] E4 The timed action engine half (S2): the action stack and clock, the character's glue and variables, the names the action classes call (S2.1 to S2.3), eating, drinking, pills, reading and the XP multiplier (S2.6; eat, drink and the XP cases equal, 2,000 and more cases); `check_s1.py --probe s2_actions` is at 4 differences, all the stock's pain noise; not built: the sit wait, weapon model hiding, speed reset, S2.4, S2.5, S2.7 (§player)
- [~] E5 Containers on world objects and items on the floor (S3): the containers a sprite makes (1,266 of 1,266 sprites equal), the world item object and its placement, the dead body's container, the squares round the player in the live game (S3.1 to S3.4, 2026-11-14); not built: removal after hours (S3.5), saved floor items of a loaded chunk, the radio object and the corpse body (§items, §world-items)
- [~] E6 Loot spawning and decay: LS-1 built 2026-11-14: the rolls, the first fill at first sight, the first open (second container, corpses), bags and the options (first fills of the stock's 294 room and container pairs: 294 of 294 agree at 1,000 fills); LS-2 built 2026-11-15: the item state of LT10 to LT19 (worn tools, part-used drainables, rotten, cooked and burnt foods, torn and wet clothing, firearm rounds and spares; 946 and 9,021 statistics at 5 sigma against the stock); not built: fill at chunk load, respawn, outfit lists of zombie bodies and attached weapons, stories, world fill (§loot)
- [ ] E7 Randomized stories and zone content (§loot)
- [ ] E8 Weapon wear and tool durability (§fight, §items)

## F. World interaction
- [x] F1 Door, window, barricade and curtain state and edits in the world (§objects)
- [~] F2 Open, close, lock, break in, barricade, climb through (S4a): the E key opens and shuts doors (S4a.1, S4a.2) and opens and shuts windows with the open-window and close-window animation (S4a.3, 2026-11-15: end states equal the stock's, the timeline inside the stock's spread); curtains, force open, barricades, climbing through and the right-click entries are not built (§objects)
- [~] F3 Light switches, containers on objects, moveables: containers on objects are built (S3.1, see E5); light switches and moveables are not (§objects)
- [ ] F4 The object kinds with their own behaviour: stoves, washers, jukebox, battery charger (§objects)
- [ ] F5 The right-click menu and pointer picking (S4b) (§objects, §ui)
- [ ] F6 Fire: spread, burning, extinguishing (§power)
- [ ] F7 Electricity and water: shut-off, generators, plumbing (§power)

## G. Zombies and the fight
- [~] G1 Senses, vision and hearing, population numbers (§zombies)
- [ ] G2 Zombie behaviour: wander, hunt, fake-dead, reanimation, doors and windows (§zombies)
- [ ] G3 The player's melee and firearms against zombies (§fight)
- [ ] G4 Bites, scratches, infection, knockdowns (§fight)
- [~] G5 Zombie population in the live world: the session makes the start population from the sandbox options (`Zombies`, `Distribution`, `ZombieConfig`, `ZombieLore`) with the zombie-free start (S0.6, 2026-11-12); the slice's new-game default is no zombies (`Zombies` 6, D350); the stock's count (4) gives the stock's population; zombies are not drawn, respawn and migration are not built (§zombies)

## H. The body and survival
- [~] H1 Body rates (hunger, thirst, fatigue): the rates are built; eating and drinking now change the played body (bite share, nutrition counters, poison and food sickness, alcohol, S2.6, 2026-11-14: eat and drink cases equal the stock's, the wild-food draws tested apart) (§body)
- [ ] H2 Health, injuries, wounds, healing, falls (§body)
- [ ] H3 Temperature and the thermoregulator, wetness, clothing warmth (§body)
- [ ] H4 Sleep, nightmares, illness, moodles (§body)
- [~] H5 Skills and experience in the live game: the character starts with its skills, levels and boosts (S0.3); the XP multiplier and the level rules (X7, L2, L3: 140 of 140 and 324 XP cases equal) are built and reach Lua (S2.6); the XP from actions is not (§body)

## I. Making and growing
- [ ] I1 The crafting executor and recipes, cooking, fixing (§crafting)
- [ ] I2 Building and carpentry (§crafting)
- [ ] I3 Farming (§farming)
- [ ] I4 Foraging, fishing, trapping (§farming)

## J. The environment
- [~] J1 The clock and calendar: the live game runs the clock with pause and speeds 1 to 4 and fires `EveryOneMinute` and `EveryTenMinutes` (S0.4, within 2 percent of the stock's rate); the calendar-dependent effects are not built (§weather)
- [~] J2 The climate model and weather: the climate manager is built (S0.5: natural channels equal the 2,059 stock samples, seasons, moon, the 16 getters, `OnClimateTick` each game minute) and lights the live sky; weather periods, fog, snow, wet ground, thunder and their effects are not built; **specified whole 2026-11-15** (`spec/time/weather.md`: the stock's 1,058 periods in six worlds reproduced exactly, fog days, view distance, global light colour, snow and wet-ground rules; tasks W1 to W4 in the queue) (§weather)
- [ ] J3 Seasons and their effect on the world (§weather)

## K. Audio
- [x] K1 The sound engine loaded from the install, silent default, the menu sounds; the bank files are mapped in place, 311 MB less memory with the call trace equal (MEM3, 2026-11-14) (§audio)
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
- [x] N1 Position log, bone log (`--bone-log`, 2026-11-12), frame trace, the motion oracle, the parity runner, the benchmarks, the memory probe (`tools/perf/mem_probe.py`, 2026-11-14) and the allocator comparison (`tools/perf/allocator_compare.py`)
- [ ] N2 The stock's debug mode, its 344 options, editor screens and the `-imgui` layer (§debug)
- [ ] N3 The time travel debugger and its viewer ([extensions](extensions.md))
- [ ] N4 The logging passes L2 to L5 wired into the engine and Lua
- [~] N5 The stub audit ([stub-audit](../parity/stub-audit.md), 2026-11-15): every neutral stand-in of the registries (209 rows: A 6, B 80, C 123), the placeholder names of the live game (92), the ledger rows with no task (107) and the failing `render_scene` rows (46) are listed with a severity and a task or "none yet"; the queue has a line for each A and B topic with no task; to be re-run after each batch of tasks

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

On 2026-11-15 (recount by the stub audit, N5 added): 17 done, 28 partial, 49 missing (2026-11-14: 17, 25, 51; the lines moved by the 2026-11-15 tasks are named in their status paragraphs). On 2026-11-14: 17 done, 25 partial, 51 missing (2026-11-12: 16, 11, 64; the 2026-11-14 pass also added A11 and A12).

## The ladder: what you can do in the client

1. **Today (2026-11-14):** the main menu, options, credits, SOLO through the creation screens to the loading screen, then Play: a lit live world with the character you made, a clock with pause and speeds, the climate, no zombies by default; you walk, run, aim, vault low fences at a run or sprint, take stairs and fall; the shipped eat, drink, pill and read actions and the transfer, drop and grab actions run on your inventory; a container's loot window lists the right containers and the loot rolls fill them (a script can look; the windows and the HUD are not drawn); `pzr play` for the Rust-only world.
2. **S0:** Play puts you in a live world with your character (A6, B2, D5): done through S0.6; the first save, Continue and Load (S0.7, S0.8) are not.
3. **S4a:** E opens doors and windows, you climb through windows and over tall fences (F2, D6): the fence vault, the interact key, the door toggle and the window open and close are built (2026-11-15); climbing through windows (TRV3), curtains, force open and the rest of S4a are not.
4. **S1 and S2** (probes and the live game), then **S3** floor items and containers (E2 to E5): the engine half is built, the pointer, menu and drawn windows are not.
5. **S4b and the HUD:** right-click menu, inventory window, loot pane, clock, moodles, health (F5, B5 to B7).
6. **The base game loop:** zombies, fight, body, loot and crafting (G, H, E6, I1).
7. **The rest:** weather, farming, saves in the live game, multiplayer, audio pass, then vehicles, animals, radio.

Rungs 2 to 5 are the "weeks" target for playable with some looting and interactivity. Order of work: [to-playable](to-playable.md).
