# Stub audit: the neutral stand-ins (task STUB-AUDIT, 2026-11-15)

Owner concern (2026-11-15): "i just dont want to find it later". This page lists every place where the engine answers with a neutral value, draws nothing or
is not built, so that none of them is found by surprise. Read-only audit (auditor, class E not read): nothing in `crates/` or `tools/` was edited; sources are
the registries ([deviations](deviations.md), [fixes](fixes.md)), the ledger (`spec/ledger/*.tsv`), the queue, the roadmap, the last `render_scene` log, and one
live run of the shipped game on our client (section 2). Re-run it after each batch of tasks (queue line "STUB-AUDIT-RERUN").

Severity: **A** blocks the demo path (spawn, walk, open doors, windows and containers, take, drop, wear and eat items, zombies chase and bite, health HUD,
die); **B** visible to a player; **C** invisible or by design. "Retired by" names the queue task that closes the row; "none yet" means no queue task exists
(a queue line was added for every A or B item with "none yet", see "STUB-AUDIT result" at the end of [agent-queue](../plans/agent-queue.md)).

## Summary

| What | Count |
|---|---|
| Registry rows listed in section 1 (`dev`, `opt`, `ext` rows of deviations.md that are stand-ins) | 209: A 6, B 80, C 123 |
| Active rows of deviations.md left out (optimizations with equal output, window and renderer structure, planned extensions, harness hooks) | 97 of 306 active rows |
| Placeholder names the live game called in a new game and about 5 minutes of play (section 2) | 92 names, 17,410 calls; 6 names called every frame or every few frames (`UIManager.getClock`, `UIManager.getMoodleUI`, two `UIWorldMapV3` getters on the spawn screen, `IsoPlayer.isGrappling` while E is held, `getOnlinePlayers`) |
| Ledger rows at `specified` or `partial` with no queue task mentioning the row, its id family or its spec file (section 3) | 107 of 609 (plus 58 `implemented` rows with no task, 165 in all) |
| Failing rows of `render_scene` (section 4) | 46 (56 failed checks) |
| `Needs owner review` items still open (section 5) | 24 lines (23 from queue paragraphs, 1 from this audit) |

The A rows are one chain: the live game has no zombies that act, no body that is hurt, no death and an empty health panel (D273, D295, D305, D308, D462,
with D350). All of it waits for the owner's go for major gameplay (queue, "Waiting for the owner: major gameplay", 2026-11-05) and, for the panel, for the
UI pause of 2026-11-12. The slice before the HUD (S0 to S4) is otherwise built or queued.

## 1. Rows of the registries that are stand-ins

Method: all 306 active `dev`, `opt` and `ext` rows of deviations.md were read; a row is listed when its behaviour is a neutral answer, an empty list, nothing
drawn, a fixed value, or a rule not built. The 97 left out are `opt` rows (equal output), window, camera and renderer structure rows, harness hooks and planned
extensions (D023 to D033 and similar). The task column was found by reading the queue and milestones; a row that is only mentioned in a "Deviations:" list of a
status paragraph has no retiring task. The registries do not give a retiring task per row, so this column is new information.

### A: blocks the demo path (6)

| Row | Kind | Player-visible effect | Retired by | Sev |
|---|---|---|---|---|
| D273 | dev | Zombies in a live game do not think, move, hear, see or fight; no path is planned; the zombie Lua events do not fire. With `--set option.sandbox.Zombies=4` the live census found 71 zombies in the cell that stand still (new game, any time). | none yet (to-playable phase 3, item 10; queue 'Waiting for the owner: major gameplay', 2026-11-05) | A |
| D350 | dev | A new game starts with no zombies (count 6) whenever the screens leave the default 4, including a player's own 4 on the sandbox page. The owner (2026-11-12) said this is temporary. | delete with D273's task; none yet | A |
| D295 | dev | The health of the character and the overall body health read 100 whatever happens: a bite, a fall or a fire cannot lower it. | none yet (milestone H2) | A |
| D305 | dev | Pain, sanity, morale, body temperature, zombie fever, zombie infection, poison, food sickness, fitness, nicotine withdrawal and discomfort never move: no wound hurts, no bite infects, no cold or heat shows. | none yet (milestones H2 to H4) | A |
| D308 | dev | The character never sleeps and never dies (`isAsleep`, `isDead` answer false): no death screen, no bed. | none yet (milestone H4; ledger `sim.player.death.order.001` specified, no task) | A |
| D462 | dev | The health panel of the HUD is an empty element: no body picture, no damage text, no wound list (the shipped Lua builds it, the engine answers nothing). | HUD step U8 (paused by the owner 2026-11-12, no task line for the panel); none yet | A |

### B: visible to a player (80)

| Row | Kind | Player-visible effect | Retired by | Sev |
|---|---|---|---|---|
| D040 | dev | In a fight a stagger always lasts 0.68 s and a lunge starts only from a straight walk (the stock varies 0.68 to 1.02 s by Strength and weapon). Reachable only once zombies run in a live game. | with D273; none yet | B |
| D041 | dev | A zombie wound bleeds only on the parts seen wounded in the oracle (hands, forearms, upper arms, torso, neck); a bite on a leg does not bleed. | with D273; none yet | B |
| D042 | dev | Thumps on gates give a gate 500 health (stock 100); a wall piece never breaks. | with D273; none yet | B |
| D043 | dev | A zombie's count of recent hits never falls and a dead zombie stays as an entity with no body item. | with D273; none yet | B |
| D044 | dev | A zombie's thumps on a window count in its own state, not in the window's health. | with D273; none yet | B |
| D022 | dev | Population: no rally groups, helicopter or meta events, crawlers, fake-dead zombies; one measured outfit mix for every zone (a farm and a city street get the same clothes). | LS-4 for bodies only; none yet | B |
| D115 | dev | The aiming reticle arcs are always at their widest (64 px; the stock shows 36 to 57 px for a pistol, shotgun, rifle): no hit-chance spread. | none yet (combat; milestone G3) | B |
| D523 | dev | Rounds in a gun or magazine, the loaded flag and wetness of clothing are stored values: nothing fires, reloads, empties or dries. | none yet (milestone E8, G3) | B |
| D416 | dev | A pill uses one dose and does nothing: no pain relief, no sleep, no mood or infection effect. | none yet (spec needed: the S2 probe measured only the dose) | B |
| D419 | dev | Eating a tinned or bottled food leaves nothing behind: the empty can, jar or bottle (the script's replace-on-use item) is not made. | none yet | B |
| D306 | dev | Body weight and calories change only by eating and drinking: waiting and exercise do not burn or gain them; no weight trait is given or taken. | none yet (body-skills B8) | B |
| D294 | dev | Exercise (`getFitness()`) remembers nothing: no stiffness, no regularity, no fitness gain from exercising. | none yet | B |
| D355 | dev | A body part's pain holds only pain from added injuries, not pain of the wounds themselves. | with D295; none yet | B |
| D543 | dev | No food is ever frozen or tainted: a fridge or freezer does not preserve or change the state. | none yet (fridges: milestone F4) | B |
| D540 | dev | Every item's heat reads 1 (neither warm nor cold): no hot meal, no cooling. | none yet | B |
| D403 | dev | An item is never 'used up by a crafting recipe': crafting does not run. | none yet (crafting after everything, owner order) | B |
| D296 | dev | A recipe shows its internal name (`getRecipeDisplayName` answers its argument): crafting lists untranslated names. | none yet (crafting) | B |
| D257 | dev | `RainManager.isRaining` is always false. | none yet (weather: research missing too, to-playable item 6) | B |
| D263 | dev | No weather-period start or stop event ever fires (stock: about 40 stops and 9 starts at start). | none yet (weather) | B |
| D280 | dev | No fog: the fog channel stays 0 (the stock has fog about 1 day in 5, once 0.96 at the start). | none yet (weather) | B |
| D281 | dev | No snow on the ground: `getSnowStrength` reads 0. | none yet (weather) | B |
| D284 | dev | The global light intensity, desaturation, view distance and two colour channels keep zero (rules not specified); the stock's solo start reads 0.70 to 0.72 at 09:00. | research: the rule is source-only; none yet | B |
| D320 | dev | The sky's colour, alpha, desaturation and moon follow a clear-day table by hour, not the weather and season (owner kept it 2026-11-12). | with D284; none yet | B |
| D153 | dev | The climate numbers the sky light reads are a clear day on the start date for windows that have no climate manager. | with D320; none yet | B |
| D264 | dev | The first save of a new game writes no world file beyond `latestSave.ini`: a game cannot be continued after exit. | S0.7 (queued) | B |
| D151 | dev | The squares the player has seen are not saved: a loaded world starts with no seen memory. | S0.7/S0.8 (queued); none yet for the seen byte | B |
| D460 | dev | Farming plants, campfires, traps, rain barrels, feeding troughs live in memory for a run only: not saved, not sent. | none yet (farming, milestone I3) | B |
| D431 | dev | A generator item makes a plain world item object: no fuel, power or switch. | none yet (electricity, milestone F7) | B |
| D561 | dev | Opening a window never triggers the house alarm check. | none yet (loot-stories alarm rule) | B |
| D404 | dev | `AddSpecialObject` does nothing: a door, window or curtain a script builds does not appear. | S4a.4 (queued, partly) | B |
| D514 | dev | The E key finds doors and windows only: no curtains, seats, hutches, butcher hooks, animals, hops, ladders, ropes, gate climbs. | S4a.4 to S4a.7, TRV3, TRV4 (queued) | B |
| D563 | dev | A window's `canClimbThrough` ignores the safety of the square beyond and the character's side. | TRV3 (queued) | B |
| D568 | dev | A struggle through a window spends no endurance and the clips' root motion does not move the player. | TRV3 (queued) | B |
| D560 | dev | A window barricaded on the far side refuses the character on the near side too. | S4a.4 (queued) | B |
| D515 | dev | A door toggle takes no building key number and cannot be blocked by a vehicle; the leaf geometry of double and garage doors is inferred from tile numbers. | S4a.2b/ S4a.4 (queued) | B |
| D516 | dev | Door toggles make no sound, show no warning text over the player and no shake. | audio pass (queued, 'Audio' section; S4a.2b) | B |
| D401 | dev | An item's activate and deactivate calls are silent. | audio pass (queued) | B |
| D410 | dev | A fluid container has no drink sound of its own. | audio pass (queued) | B |
| D412 | dev | The character is never asked about key presses; `faceThisObject` turns the body only toward a window, so a walk to a clicked object that needs facing does nothing. | S4b.1, S4b.7 (queued) | B |
| D484 | dev | `screenToIsoX/Y` assume a camera with no pan at zoom 1: picking by pointer is wrong after a pan or zoom. | S4b.1 (queued) | B |
| D432 | dev | A click picks the first container of an object: the freezer half of a fridge cannot be picked. | S4b.1 (queued) | B |
| D463 | dev | Whether the pointer is over the inventory window is not answered: a click can reach the world through a window. | HUD step (paused); none yet | B |
| D550 | dev | An item's tooltip shows only its name and weight (no condition, calories, uses, days old, and so on). | QUESTIONS `ui.inventory.tooltip.001`; none yet | B |
| D486 | dev | The vehicle gauge, the round progress bar and the radial menu answer but draw nothing. | HUD step U8 (paused); none yet | B |
| D275 | dev | The speed control sets the speed but draws no buttons and has no step-forward. | HUD step U8 (paused) | B |
| D545 | dev | No highlight or outline of an object under the pointer, no placement drag. | S4b (queued), placement tools none yet | B |
| D181 | dev | The outline shader is not drawn: items and objects that the Lua outlines show plain. | none yet | B |
| D542 | dev | No recipe is a favourite, no item marked unwanted, media never heard or seen. | none yet | B |
| D541 | dev | Item tints read fully opaque; an item icon with a fluid has no fill mask. | none yet | B |
| D546 | dev | No weight-gain or weight-loss indicator; the tutorial world does not exist. | none yet | B |
| D435 | dev | A dead body made by a script is a bare place with an empty container: no clothes, picture or death time. | M13 corpse atlas (queued) + body items LS-4 | B |
| D442 | dev | A corpse item put on a floor lies as a plain world item, not a dead body. | with D435 | B |
| D496 | dev | A zombie body's container is filled from the generic list only: not the outfit's list, no pocket loot, no attached weapon. | LS-4 (queued) | B |
| D497 | dev | A fill does not replace recorded media by a random recording and keeps every building key and key ring. | LS-5/LS-6 (queued, building keys)  | B |
| D300 | dev | The key ring a new character gets is empty (the 40 percent chance of a house key is not played). | building ids: S0.x follow-up none yet | B |
| D299 | dev | A new game does not mark the start room explored on the map and draws no poisonous berry or mushroom kinds. | none yet (map knowledge + foraging) | B |
| D425 | dev | The poisonous berry and mushroom kinds of a world differ from the stock's for the same seed. | none yet (foraging not specified) | B |
| D438 | dev | No container is locked to a character (padlocks and keys on built containers). | none yet (building rules) | B |
| D480 | dev | Clothing defense ignores holes and patches. | none yet (clothing D5 to D7) | B |
| D307 | dev | A piece of clothing has no decal: a printed T-shirt or a patch draws plain. | M5/M8 (queued, texture composer)  | B |
| D114 | dev | The hands of the played character hold nothing and items worn on the belt or back are not drawn (held and attached items, M8); the row also says the look is fixed until character creation exists, which S0.3 (the character the screens describe) may have outdated: row to be re-read. | M8 held and worn items (queued); WEAR-LIVE in progress | B |
| D184 | dev | The main menu has a black background where the stock shows its room picture or video. | VID1 (queued) | B |
| D160 | dev | The world map screen's interface objects are empty shells: the map pane of the spawn screen and the in-game map show nothing. | World map tasks (queue 'World map and minimap') | B |
| D191 | dev | The vision polygon leaves out the tree-square shadow and the edge-of-loaded-area walls. | none yet | B |
| D201 | dev | No game controller is connected to the interface: pads do nothing in the menus and the game. | none yet (joypad; ledger ui.joypad.*) | B |
| D209 | dev | `setResolution` and `setWindowed` change what the Lua sees and options.ini but a request only: confirm the window follows. | window plugin: check; none yet | B |
| D207 | dev | The saved server list is not read: the multiplayer menu starts empty. | multiplayer tasks (queued) | B |
| D250 | dev | Mods: no mod folder is read, a mod cannot shadow a file; active-mod lists know only the install. | none yet (research item PM-22; lua.mods.* rows specified) | B |
| D252 | dev | A mod's videos are not found. | with D250 | B |
| D487 | dev | Hair and beard styles a mod adds are not listed. | with D250 | B |
| D034 | dev | A multiplayer client is answered from recorded stock-server content only: no chunk streams, no object states. | multiplayer tasks (queue 'Replication') | B |
| D010 | dev | Replication marks are dropped (no replication layer). | multiplayer tasks | B |
| D093 | dev | A connected client collides with its own map copy, not the server's squares (a door the server opened is not seen). | multiplayer tasks | B |
| D120 | dev | Every API name of a later step answers the neutral value of its type: the census below counts 92 names the live game calls. | per-name tasks in section 2 | B |
| D262 | dev | `OnInitRecordedMedia` and `OnLoadRadioScripts` pass nil: the shipped radio and media listeners fail with a logged error. | none yet (radio and TV not researched) | B |
| D436 | dev | No vehicle exists (no vehicle container, part or seat). | after everything (owner order) | B |
| D411 | dev | A character never sits, drags a corpse, drives, reads in too little light or has to turn (questions answer false). | S4a.7 (sit); the rest none yet | B |
| D351 | dev | The population's loaded area is the chunk window; 24 chunks beyond the start no outdoor zombie appears. | with D273; none yet | B |
| D019 | dev | A save leaves a chunk as it was when its saved object count differs from the world's list: a changed square (a built or removed object) may not be written. | S0.7 (queued); object classes none yet | B |
| D572 | dev | A floor item with several models shows the first; clothing and glasses on the floor are not drawn. | M13 atlas (queued) | B |

### C: invisible or by design (123)

| Row | Kind | Player-visible effect | Retired by | Sev |
|---|---|---|---|---|
| D094 | dev | Fallback: a plain capsule is drawn where the 3D body cannot load. | M6 (done)  | C |
| D090 | dev | A faint roof pixel counts two depth levels farther: a one-pixel difference at roof edges. | documented depth tie; none needed | C |
| D189 | dev | A picture with lighting off draws unseen squares at full strength. | documented | C |
| D483 | dev | Animal zones cannot be made. | none yet (animals after everything) | C |
| D407 | dev | No container is a vehicle seat. | with D436 | C |
| D413 | dev | An item holds no blood and no animal feed type. | none yet | C |
| D414 | dev | A script-made character has no name of its own. | none yet | C |
| D439 | dev | `isEmptyOrUnwanted` counts only empty containers (the loot list of an unwanted-item filter is not applied). | none yet | C |
| D440 | dev | Containers are not processed (cooking and the like). | none yet (crafting) | C |
| D544 | dev | A player has read no map, knows no poisonous food, never attacks while the pane runs. | none yet | C |
| D547 | dev | `timSort` follows a comparing convention not measured against the stock. | documented | C |
| D548 | dev | Distance from a square to an object: flat distance from the square's middle. | QUESTIONS `ui.inventory.disttoproper.001` | C |
| D549 | dev | Room for a character and two weights is room for their sum. | QUESTIONS `ui.inventory.hasroomfor.001` | C |
| D426 | dev | `UseAndSync` on a non-drainable takes 1/100 of a food's hunger or removes a one-use item. | documented | C |
| D520 | dev | The state of spawned loot follows fitted shares, not the stock's mechanism. | documented (fitted) | C |
| D521 | dev | A drainable that spawns full except in a laundry is part used like any drainable. | documented | C |
| D522 | dev | Loose rounds a firearm brings are tagged ammunition of the gun's type; magazines and boxes made with no room test. | documented | C |
| D490 | dev | The zombie loot density of a chunk is 0: `ZombiePopLootEffect` adds nothing. | default option 0; none yet | C |
| D493 | dev | `OnFillContainer` names the room `none` for a container in no room. | documented | C |
| D494 | dev | A host with no item scripts fills nothing (tests only). | documented | C |
| D495 | dev | `ItemPicker.getLootModifier` answers 0 for a name that is no item. | documented | C |
| D405 | dev | The Lua's squares answer 'no stairs, level floor'; a drop never refuses for a staircase. | TRV6 follow-up; none yet | C |
| D286 | dev | A drop from the hands always puts the item on the floor (no solid-floor test, no sound). | audio pass | C |
| D287 | dev | The attached list keeps attach order and lets one item hang at two places. | documented | C |
| D288 | dev | An item leaving the worn list stays only if the rest fits the capacity; the boundary is not measured. | documented | C |
| D289 | dev | A generator and a corpse are never 'heavy' items held in the hands. | with D431/D435 | C |
| D290 | dev | Paperwork and a few item creators set models but not the item's texture. | documented | C |
| D301 | dev | `getKnownRecipes()` and `getKnownTraits()` answer fresh lists: adding to them teaches nothing. | documented | C |
| D302 | dev | Recipes learned at a skill level follow a fitted rule. | documented (fitted) | C |
| D303 | dev | `nameAfterDescriptor` is fitted to one case. | documented | C |
| D304 | dev | Key ring constants are matched by spelling. | documented | C |
| D310 | dev | After Play the description's worn list is empty (the clothes are the character's). | documented | C |
| D311 | dev | A player's `setZ` takes the nearest whole level. | documented | C |
| D353 | dev | `isTimedActionInstant()` is false for everyone (no role capabilities, no cheat switch). | none yet | C |
| D354 | dev | `isExistYet` and `isRemoveItemAllowed` answer true for every container. | documented | C |
| D356 | dev | A finished action's `getTable()` is nil. | documented (memory) | C |
| D400 | dev | The custom menu option of an item reads none. | none yet | C |
| D417 | dev | A reading's stress change is sized by assumption. | documented | C |
| D418 | dev | Rat poison and correction fluid foods do no extra effect. | QUESTIONS `sim.crafting.oncreate.001` | C |
| D409 | dev | A fluid container's properties are a snapshot table. | documented | C |
| D433 | dev | A host with no map answers every square as open ground (tests only). | documented | C |
| D434 | dev | `requestServerItemsForContainer` does nothing (single player). | correct for solo | C |
| D441 | dev | Diagonal neighbour reach: blocked when any of four corner edges is blocked. | documented | C |
| D437 | dev | `getName(player)` equals `getName()`. | documented | C |
| D402 | dev | Network notices of item and square changes do nothing (single player). | multiplayer tasks | C |
| D450 | dev | A run at a low fence is not turned into a vault when a solid object stands beyond. | documented | C |
| D451 | dev | The vault stumble chance has no pain moodle term. | with D305 | C |
| D470 | dev | A character on level 0 over a square with no floor stands there. | documented | C |
| D471 | dev | Leaving the falling state clears the knocked-down flag. | documented | C |
| D472 | dev | Feet within 0.05 level of a floor stand on it. | documented | C |
| D091 | dev | A tall fence on an edge reads as a wall (sprint fall at a tall fence does not happen). | state machine slice | C |
| D098 | dev | A `lua` condition of an action transition never passes. | documented | C |
| D099 | dev | Alternate clips and random advance use an assumed form. | documented | C |
| D564 | dev | The panic of a hammered interact key is a counter of the open-window state. | documented | C |
| D567 | dev | Only a movement key ends the open/close-window states (no cancel key binding). | documented | C |
| D513 | dev | The interact decision is refused only while movement is blocked (text box focus, sitting, vehicles, grapples not looked at). | with D514 | C |
| D517 | dev | A character counts as doing a cancellable action while its queue is not empty. | documented | C |
| D510 | dev | A door has one lock state: `setLocked(false)` on a key-locked door unlocks it. | documented | C |
| D562 | dev | `IsoWindow:isInvincible()` answers false. | documented | C |
| D565 | dev | `getIndoorSquare()` rule assumed. | documented | C |
| D566 | dev | `has(flag)` and `canStand()` are approximations. | documented | C |
| D118 | dev | Lua debug-channel calls write nothing to the console log. | Logging pass L1 to L5 (queued) | C |
| D119 | dev | Multiplayer chat text colour is a fixed white. | documented | C |
| D121 | dev | A client with no cache folder has an empty one. | documented | C |
| D122 | dev | No options file: terms accepted at once. | documented | C |
| D123 | dev | One shared character description for all. | documented | C |
| D161 | dev | `Calendar.getTime()` is a number of milliseconds, not a date object. | documented | C |
| D162 | dev | Dates are written in UTC. | documented | C |
| D163 | dev | Three platform queries answer as the oracle's Linux desktop. | documented | C |
| D182 | dev | No second tooltip render after the roots. | documented | C |
| D187 | dev | Frame multipliers follow the last interface frame in menus. | documented | C |
| D188 | dev | `getCurrentCodeFont` answers the Medium code font. | documented | C |
| D200 | dev | Key names are those of the US layout. | documented | C |
| D202 | dev | No saved controller binding sets: `getLoadedBindingSets` empty. | QUESTIONS `ui.input.bindingset.001` | C |
| D203 | dev | The pointer is hidden but not confined in captured mode. | window plugin | C |
| D204 | dev | A text box frame is one flat rectangle, not nine pieces. | documented | C |
| D206 | dev | The video modes list is the oracle's 16 plus the window's. | documented | C |
| D208 | dev | No microphone is listed. | documented | C |
| D216 | dev | Credits come from a local file; empty without it. | documented | C |
| D244 | dev | Loading screen text offsets are measured at 1280x720 and kept at other sizes. | documented | C |
| D246 | dev | The title lightning flash is a fitted ramp. | documented | C |
| D248 | dev | The loading prompt pulses once a second (rate not specified). | documented | C |
| D251 | dev | A video not drawn for over a second resumes where it stopped. | documented | C |
| D253 | dev | `getVideo` answers nil with video effects off. | documented | C |
| D254 | dev | `checkVehiclesZones` and `registerNavZones` leave zones as they are. | documented | C |
| D255 | dev | The seed text is twelve random lowercase letters and digits. | QUESTIONS `sim.start.seed.format.001` | C |
| D260 | dev | New clothing tint is drawn as if `NoBlackClothes` were on. | documented | C |
| D265 | dev | A loading job unfinished after 10 s is waited for. | documented | C |
| D266 | dev | `ItemContainer.new` takes a character as parent only. | documented | C |
| D267 | dev | `AddItems(item, count)` makes `count` new items. | documented | C |
| D268 | dev | Creation functions draw over the build's own tables only. | documented | C |
| D269 | dev | An item the engine makes on the main thread gets no creation function. | documented | C |
| D272 | dev | A window frame runs the interface first, then the game's updates. | documented | C |
| D282 | dev | Season values of a day are fitted curves. | documented (fitted) | C |
| D283 | dev | The moon phase uses the mean lunar cycle. | documented | C |
| D309 | dev | The world rests in the Lua host between updates. | structure | C |
| D352 | dev | The zombie-free start lasts 10 s of game updates, not wall time. | documented | C |
| D021 | dev | Some zombie routes differ from the stock (equal-length choices, long routes, stairs link kinds, erosion trees do not block): 53 of 8,384 measured routes. | none yet | C |
| D230 | dev | Three FMOD start-up calls (advanced settings, a bypassed unit, three reverb slots) are not sent. | QUESTIONS audio.ui.boot.001 | C |
| D026 | ext | The enhanced 3D view is a placeholder that says it is not built. | extension, not scheduled | C |
| D170 | ext | Test switches for look. | n/a | C |
| D512 | dev | The shift key that turns door results into curtain results is the run key. | documented | C |
| D511 | dev | The interact key's timer adds the fixed update interval. | documented | C |
| D570 | dev | Each distinct floor item gets its own picture, not an atlas sheet. | documented | C |
| D571 | dev | Floor item size, lie and light are fitted. | documented (fitted) | C |
| D573 | dev | A floor item does not fade with the surface under it. | documented | C |
| D574 | dev | A seen garage door on a cut square is drawn whole at alpha 0.4. | closed by GARAGE | C |
| D580 | dev | A missing or failing accept function refuses nothing. | documented | C |
| D500 | dev | Character depth on stairs and in a fall is by fraction of a level. | documented | C |
| D154 | dev | Light at the edge of what was seen and wall vertex colours follow fitted models. | documented (fitted) | C |
| D155 | dev | Floor tile light is spread over two triangles. | documented | C |
| D210 | dev | Lit rooms of a new world are drawn from the seed. | documented | C |
| D211 | dev | A lit room's light outside is an octagon fall-off over 7 squares. | documented (fitted) | C |
| D215 | dev | A square with no floor counts as seen when the square below does. | documented | C |
| D053 | dev | A sprite larger than the GPU's largest atlas is left out of the picture (none in the install). | documented | C |
| D054 | dev | A window picture larger than the GPU's texture limit is shown at a smaller zoom. | documented | C |
| D112 | dev | Eight stock key names SDL has no scancode for (CIRCUMFLEX, AT, COLON, UNDERLINE, KANJI, AX, UNLABELED, FUNCTION) cannot be bound. | documented | C |
| D482 | dev | `RadialMenu:getSliceIndexFromJoypad` answers -1: no controller stick. | with D201 | C |
| D485 | dev | `getCheatTypes()` is empty: no cheat can be on. | documented | C |
| D491 | dev | A map object's first container is filled when a script first lists the square's objects, not when the chunk loads. | LS-1 open item (fill at chunk load) | C |
| D461 | dev | A global object system with no saved objects reports world version 251; adjacency rule assumed. | documented | C |
| D481 | dev | `BodyPartType.getDisplayName` answers the health-panel key of the part. | documented | C |
| D017 | dev | A path handoff has one producer. | documented | C |

### fixes.md rows that are stand-ins

| Row | What is not built | Retired by | Sev |
|---|---|---|---|
| Q217 to Q239 (22 rows, `introduced (planned)`) | The stock's cut-away quirks (late flags, slow alpha steps, pop-in at 2 squares, 510-zombie model cap, floor items not fading, vehicle drawn only when its centre was seen) are not built; ours draws the settled picture | none yet (owner policy 2026-11-08: the faithful profile replicates them) | B |
| Q008, Q046 (`fix-planned`) | A `require` cycle between two mods crashes the game; a mod sandbox option with two dots saves invalid Lua | none yet (crash guards) | C |
| Q021 to Q025, Q078 to Q080, Q088, Q157, Q159, Q181 (`candidate`) | Seen, not decided | owner | C |

## 2. Placeholders the live game reports

### How it was measured

The live window client has no missing-name log: the log (`NotYetLog`, `crates/plugins/runtime/lua_classes/src/logic/stubs.rs`) exists only inside the Lua host,
and only the headless live tests of `crates/apps/client/tests/` read it, each filtered to its own names. So a throw-away driver outside the repository (a
scratch crate that links the `pz-client` library, copies the start sequence of `inventory_ui.rs` and prints `not_yet.calls()` after each phase) was built
against the shared target and run twice, headless, silenced (`-nosound`), under a 6 GB scope, then deleted: run 1 with the slice's default (no zombies),
run 2 with `option.sandbox.Zombies=4`. Phases, in game frames at 60 a second: menu boot, creation screens (230), loading screen (2,100), standing 60 s, walking
30 s (four directions), 15 s of timed actions (equip a hammer, transfer nails into a bag, eat an apple, take pills, wear a shirt, read a book), the E key on the door of the
house at 10722, 10275 (two holds), the kitchen containers through the loot window, 30 s with zombies (run 2), and the inventory and loot windows open for 10 s.
Callback errors in both runs: 0. Not exercised: the right-click menu, the map screen, the health panel, sleeping, weapons, crafting.
The tool gap itself is queue task NOT-YET-LOG (a `pzr` report option that writes the log at the end of any run).

### Result: 92 names, 17,410 calls, by class

| Class | Names | Calls | When | Called often by the shipped UI or sim | What the player loses | Retired by |
|---|---|---|---|---|---|---|
| `Item` (`getObsolete`, `getActualWeight`, `getIcon`, `setCanBeForaged`, `addForageFocusCategory`) | 5 | 9,089 | once at the world's load (`OnLoadedMapZones`): a loop over 1,678 items | no (load only) | the foraging set-up reads every item and sets nothing: no item is foragable, no forage category icons | none yet (foraging not specified) |
| `UIManager.getClock`, `UIManager.getMoodleUI` | 2 | 8,055 | **every frame** (`OnPreUIDraw`, 1 call a frame) and every 6th frame (`OnKeyKeepPressed`) in game | **yes** | no clock and no moodle icons in the HUD | HUD step U8 (paused); none yet |
| `MapSymbolDefinitions.addTexture` | 1 | 91 | once at the menu | no | map symbols have no pictures | world map tasks (queued) |
| `UIWorldMapV3` (`getDataCount`, `getImagesCount`, `addImagePyramid`, `clearData`, `clearImages`, `setBoolean`) | 6 | 51 | on the creation and spawn screens, about every 10th frame (`getDataCount`, `getImagesCount` 21 calls in 230 frames) | yes, while the spawn screen is up | the spawn-region map shows nothing | world map tasks (queued, M7 in the owner's wording) |
| `RandomizedWorldBase.get*Clutter` | 49 | 50 | once on the creation screens | no | the randomized-world clutter lists read empty (not used until stories exist) | LS-5 (queued) |
| `BodyPartType.ToString` | 1 | 17 | at the character's creation | no | body part names empty in the health panel | HUD step (paused) |
| global `getAllHairStyles`, `getAllBeardStyles`, `getAllVoiceStyles`, `getServerAddressFromArgs`, `deleteAllGameModeSaves`, `getPuddlesManager`, `getZomboidRadio`, `getOnlinePlayers`, `getSearchMode` | 9 | 13 | menu enter, loading, and `getOnlinePlayers` every few seconds | `getOnlinePlayers` is polled | no puddles, no radio, no search mode (foraging view), no style lists from these globals | none yet (weather, radio, foraging) |
| `ObservationFactory` (`addObservation`, `setMutualExclusive`) | 2 | 12 | once at boot (`OnGameBoot`) | no | the observation registry that the shipped Lua fills reads nothing | none yet (C) |
| `ClothingItem.getBaseTextures`, `ClothingItem.hasModel` | 2 | 12 | on the appearance screen | no | unmeasured (the creation preview may lack a base texture) | M5 (queued) |
| `IsoPlayer` (`getPlayers`, `getCell`, `setSeeDesignationZone`, `getSafety`, `triggerMusicIntensityEvent`, `getOverlaySprite`, `isLocal`, `isGrappling`) | 8 | 33 | at creation, and `isGrappling` 24 calls while the E key is held | `isGrappling` while the interact key is held | no PVP safety toggle value, no music intensity events, no grapple state | none yet (combat), audio pass (music) |
| `Core.isChallenge` | 1 | 3 | creation screens | no | challenge mode never reads on | none yet (C) |
| `ModData.getOrCreate` | 1 | 2 | at the load (`OnInitGlobalModData`) | no | returns nothing: a mod or shipped script that keeps global data in it gets nil | none yet (ready, small) |
| `UI3DModel` (`setCharacter`, `setOutfitName`) | 2 | 2 | creation | no | the 3D character preview in the info window is empty | M13 (queued) |
| `Hook.Attack.Add` | 1 | 1 | boot | no | an attack hook registers nothing | combat (none yet) |
| `MusicIntensityConfig.initEvents`, `MusicThreatConfig.initStatuses` | 2 | 2 | boot | no | the music state set-up is empty | audio pass (queued) |
| `SurvivalGuideEntry.getAll` | 1 | 1 | game start | no | the survival guide has no entries | none yet (B, small) |

Run 2 (zombies at 4): 71 zombies in the cell, no further name called, no zombie event name reached (D273 holds: the zombies exist and do nothing).
The census is the stock's start path (`.local/ui/u6-missing-names.json`) only in part: that list is a census of the stock, ours is the calls of our game. The
older helper `tests/oracle/ui/s0_names.py --still-missing` cannot be used for this: its list of implemented names (`.local/lua-api/implemented.txt`) holds only
the names of hand-written classes, so it counts 382 of 740 names as missing, among them `IsoPlayer.getX`. (The run of the probe `s0_names_probe` of this audit
refreshed that file.)

## 3. Ledger rows at `partial`, `specified` or `implemented` with no queue task

Method: for each of the 609 rows at `specified` (556) or `partial` (53), and the 229 at `implemented`, a row has a task when the queue or to-playable names its id,
its id family (first three segments) or its spec file. 502 of 609 `specified`/`partial` rows pass, 107 do not; the 58 `implemented` rows without a task have an
implementation by the ledger's own word. The test is generous: a row whose spec file is named by some task is counted as tasked even when its own rule is not in
the task. Rows of `specified` whose area is built (the `sim.movement.*` rows, `sim.pathfinding.paths`, many `render.*` rows) are stale status, not missing code.

| Area file | specified | partial | implemented (no task) |
|---|---|---|---|
| anim.tsv | 8 | 0 | 0 |
| audio.tsv | 0 | 0 | 2 |
| backlog.tsv | 1 | 0 | 1 |
| cutout.tsv | 14 | 1 | 4 |
| data.tsv | 2 | 0 | 4 |
| gameplay.tsv | 22 | 5 | 7 |
| lua.tsv | 3 | 0 | 5 |
| multiplayer.tsv | 14 | 0 | 0 |
| player.tsv | 5 | 0 | 0 |
| protocol.tsv | 18 | 0 | 15 |
| render.tsv | 6 | 0 | 18 |
| save.tsv | 1 | 0 | 0 |
| treefade.tsv | 2 | 0 | 0 |
| ui.tsv | 5 | 0 | 2 |
| **total** | **101** | **6** | **58** |

### The top 25 by player impact (none has a queue task)

| # | Row | Behaviour | Sev |
|---|---|---|---|
| 1 | sim.player.death.order.001 | The death sequence: killer stored, `OnCharacterDeath`, hands dropped, `OnPlayerDeath`, corpse | A |
| 2 | sim.player.stats.audit.001 | Which rule moves each of the 24 statistics | A |
| 3 | sim.zombies.states.002 (partial) | A chase: idle, walk toward, lunge from 3.4 squares, attack 1.32 s a cycle, stagger | A |
| 4 | sim.zombies.speed.002 (partial) | Zombie speeds by type (sprinters 3.63, shamblers 0.43 to 0.64 tiles/s) | A |
| 5 | sim.zombies.senses.002 (partial) | A walking player noticed at once within 10 tiles inside 110 degrees | A |
| 6 | sim.noise.footsteps.001 | The player's footstep radius 7, 11, 14, 4 | A |
| 7 | sim.zombies.hearing.002 (partial) | Reaction delays of a zombie that hears (0 to 0.8 s, turn 2.1 to 3.75 s) | B |
| 8 | sim.zombies.thump.002 (partial) | A zombie's thump damages windows and doors | B |
| 9 | sim.noise.makers.001 | Shouts, shots, smashed windows and thumps as noise | B |
| 10 | sim.player.stats.moodles.001 | The 26 moodles and their thresholds | B |
| 11 | render.objects.door.open.001 | At world start the stock opens interior doors of non-spawn houses at random; ours opens none (no rule found by a keyword search of `crates/`; not checked in the live game) | B |
| 12 | render.overlays.container.001 | A container with items shows the many or few picture | B |
| 13 | render.lighting.darkness.001 | The smoothed night darkness of the vision cone | B |
| 14 | render.vision.levels.air.001 | Could-see across levels in open air | B |
| 15 | sim.population.outfits.001 | Each zone type spawns its own outfit mix (D022) | B |
| 16 | sim.power.grid.effects.001, sim.power.appliances.001, sim.world.power.001 | Grid off date, generators, appliance drain | B |
| 17 | sim.fluids.rain.mix.001, sim.fluids.items.001 | Rain fills containers; 133 fluid items | B |
| 18 | render.cutout.walls.peek.001, render.cutout.fade.step.001, render.cutout.fade.pop.001, render.cutout.walls.timing.001, render.cutout.walls.sight.001 | Cut-away looking in, fade speeds, pop-in, timing, 20 extra cut squares (the Q217 to Q239 family) | B |
| 19 | sim.pathfinding.costs.001, .stairs.001, .window.001, .follow.001, .ties.001, .thumpcorner.001 | Zombie route costs, stairs, window detours, route ties | B |
| 20 | anim.hitreact.select.001 | Which hit reaction plays | B |
| 21 | ui.tex.icon.001 | Item icon lookup (clothing palette, containers, keys) | B |
| 22 | ui.scale.world.001, ui.scale.split.001 | At 1920x1080 the world zoom of player 0 is 0.666667 (720/1080); split screen | B (all players above 720p: check first, it may already hold) |
| 23 | lua.boot.missing-callback.001, lua.api.hooks.001 | A data-script callback that resolves to nothing: one log line, no error | C (B for mods) |
| 24 | render.sampling.zoomfilter.001, render.treefade.objects.001 | Zoom filters, which objects fade as trees | C |
| 25 | save.version.001 | The build writes version 251 everywhere and refuses newer files | C |

Also at `specified` with no task: 14 `multiplayer.tsv` rows and 18 `protocol.tsv` rows (the MP queue sections exist, the rows are not named in them), `anim.formats.fbx.001`
(unit conversion not determined) and the `anim.api.*` rows (the 3D preview widget API, M13).

## 4. The failing rows of `tools/parity.py run render_scene`

Source: `.local/parity-runner/new/logs/render_scene.log`, run of 2026-11-15 02:10 local, 253 shots compared, 674 s. 46 rows fail (56 failed checks, some rows fail two or three). The
count the garage diagnosis gave (46) matches.

| Group | Rows | Cause the repo gives |
|---|---|---|
| `lamp_glow_under_roof_px` 1 (limit 0) | 24 rows: r_zoom z200 and z250 (empty, wall), r_cam zoom200, zoom250, zoom200_pos2575, r_gate_iso_z2 (17 shots) | roadmap 2026-11-11 (lighting rounds 2 and 3): "a seen lamp's glow reaches a roof's faint edge pixel; named, not fixed". No queue task, so: none yet (one pixel in a shot) |
| other rows (below) | 22 rows | see the table |

| Row | Failed checks |
|---|---|
| rend-g1/r_zoom__z175_wall | stray_score 222.4 (limit 221.4) |
| rend-g3/r_indoor_fullvis | ssim 0.907 (limit 0.908) |
| fresh-cam/r_cam__zoom175 | stray_score 200.7 (limit 199.7) |
| fresh-light-dark/r_light_dark | rmse_percent 1.721 (limit 1.5); ssim 0.9773 (limit 0.985); stray_score 17.36 (limit 7.6) |
| fresh-light-e/r_light_E | rmse_percent 1.869 (limit 1.5); ssim 0.9763 (limit 0.985); stray_score 28.21 (limit 6.6); partly_covered_px 569 (limit 550) |
| fresh-light-n/r_light_N | rmse_percent 2.082 (limit 1.5); ssim 0.9694 (limit 0.985); changed_percent 3.409 (limit 3.0); stray_score 22.79 (limit 13.1); partly_covered_px 571 (limit 568) |
| fresh-light-w/r_light_W | rmse_percent 1.879 (limit 1.5); ssim 0.9746 (limit 0.985); stray_score 15.19 (limit 8.7); partly_covered_px 571 (limit 561) |
| lt2-night/r_light_dusk | rmse_percent 1.721 (limit 1.5); ssim 0.9773 (limit 0.985); stray_score 17.36 (limit 0) |
| lt2-night/r_light_dusk2 | rmse_percent 1.71 (limit 1.5); ssim 0.9773 (limit 0.985); stray_score 17.36 (limit 7.6) |
| lt2-night/r_light_night | rmse_percent 1.721 (limit 1.5); ssim 0.9773 (limit 0.985); stray_score 19.53 (limit 1.1) |
| lt2-night/r_light_night2 | rmse_percent 1.702 (limit 1.5); ssim 0.9773 (limit 0.985); stray_score 21.7 (limit 7.6) |
| lt2-indoor/r_indoor | rmse_percent 4.695 (limit 1.5); ssim 0.9642 (limit 0.985); changed_percent 4.988 (limit 3.0); stray_score 77.04 (limit 14.2); partly_covered_px 7 (limit 6) |
| lt2-co-night/r_co_night_a1 | stray_score 19.53 (limit 7.6) |
| int-g1/r_int_office | partly_covered_px 14 (limit 6) |
| foliage-spawn-1/r_spawn_foliage | stray_score 29.3 (limit 22.8) |
| foliage-spawn-far/r_spawn_foliage_far | stray_score 328.8 (limit 280.0) |
| co-g1/r_co_fade_bed__far | rmse_percent 2.515 (limit 2.41); ssim 0.9797 (limit 0.98); changed_percent 2.974 (limit 2.94) |
| gates-2/r_gate_map_10624_9390 | changed_percent 46.05 (limit 46.02) |
| gates-2/r_gate_map_10717_9569 | rmse_percent 5.683 (limit 5.66); changed_percent 39.27 (limit 39.2); stray_score 13.02 (limit 9.8) |
| gates-2/r_gate_map_10738_9556 | ssim 0.9797 (limit 0.982) |
| clock90:ero-e5/r_ero_b | stray_score 17.36 (limit 16.3) |
| furniture_order/r_spawn_foliage | 146 pixels worse than with the switch off (limit 60): [(16, [550, 140, 555, 150]), (14, [279, 426, 285, 435]), (8, [730, 562, 733, 567])] |

Causes the repo gives for the second table: the `r_light_*`, `lt2-night` and `lt2-indoor` rows are the lit scenes whose limits were set at the stock's noise (rmse 1.5,
ssim 0.985, changed 3.0) in the lighting round of 2026-11-11 and fail on purpose, "no limit loosened" (roadmap, lighting round 2; what remains is the fitted light
model D154, D211, D212). The other rows (`stray_score`, the `gates-2` map rows, `r_zoom z175_wall`, `r_cam zoom175`, foliage, `r_ero_b` clock90, `r_indoor_fullvis`,
`int-g1/r_int_office`, `co-g1/r_co_fade_bed__far`) exceed limits that were set at measured values by small margins (for example stray_score 222.4 against 221.4, 200.7
against 199.7, changed 46.05 against 46.02): **cause unknown** (a later render change moved them; nothing in the repo says which; not diagnosed). `furniture_order/r_spawn_foliage`
(146 pixels worse with the switch on, limit 60): **cause unknown**. Per-row diagnosis needs a render and was not run. Queue line RENDER-SCENE-BASELINE asks for it.

## 5. `Needs owner review` items still open

Every "Needs owner review" paragraph of the queue was read; an item is closed when an owner decision paragraph answers it (2026-11-12 and 2026-11-14 decision
lists, MEM1 answers). Closed and not listed: the zombie default as a temporary rule, the idle-blend variant, the seed per launch, FS1-EXACT, D320, the furniture
strip setting, body ghost, the aim-tap switch, the matrix twist limit, the memory rule, the allocator choice (MEM9c made the default). Open:

1. **CLAUDE.md rule line** (queue, standing gates): AGENTS.md carries "Keep the status pages current" (line 32); the owner's CLAUDE.md does not. Recommendation: add the one line.
2. **B1** (ECS scheduler gate): the 8-thread gate says no executor; gate `Auto` only; keep `bevy_ecs` as a dev-dependency; start OPT-S with the next scheduler change; a quiet-machine run. Four items, all with a recommendation.
3. **S0.6 (2)**: D299 stays open (explored marks and berry and mushroom draws).
4. **Q338**: a script's error inside a finder's function is swallowed as in the stock; a `fix-` switch is small, say if wanted.
5. **S2.2 / S2.3 (1) and (2)**: the player plugin touched by one line under the "no new player pass before the audio pass" rule; character variables live in `pz-actors` (recommended as built).
6. **S2.6 (2)**: private build copy `.local/scratch/s26` (about 6 GB) to delete.
7. **S3.3 process note**: three class files were reverted with `git checkout` and restored from a copy; check `git diff` of `Food.rs`, `Clothing.rs`, `Moveable.rs` under `versions/.../zombie/inventory/types/` for lost edits.
8. **W-ONE (1)**: whether `pzr play`, `pzr script`, `pzr connect` move onto the shared world now (recommendation: leave until CL2).
9. **S0.4b (2)**: the played body at night: leave until the character pass lights it, or order a step.
10. **CO1 (1)**: poles, signs and wheelie bins walk through in the stock; the owner expected them to collide: keep the stock's behaviour (recommended) or an extension switch.
11. **SW1 (1) and (2)**: keep the client probes' goldens as working runs under `.local/ui` and `.local/motion`; sweep drives the 87 client probes through the window client or leaves them to the `ui_*` harnesses.
12. **MX-SEV (2)**: sign `docs/parity/matrix-small-signoff.md` (not signed; waits for the second stock run C-RUN; `fencebody_*` stays unsigned) and (3) the `standaim_*` fix targets.
13. **Aim-arms** (Recorded runs, 1 and 2; AML2/OA3 1 to 3): send a position-log recording of the arms bug with the three `options.ini` lines; say which moment looked wrong; the flip's side follows the pointer path; the bone log's size (default or `--bone-every 2`); a mark key in the client.
14. **AML-TAP-SWITCH (1) and (2)**: accept the hand sway of 0.044 or hold the spine and pelvis too; check by eye with the owner's own play.
15. **UI-SCROLL / SEED1 (2)**: the spawn screen waits for the map pane until the world map tasks build `UIWorldMapV3` (the owner's wrong scroll bar); a stand-in pane is an option.
16. **Disk (queue, Disk prune)**: older `.local/engine` outputs (8.8 GB), scratch folders, `reports/imgdiff`, and the Xvfb left from 2026-11-12 (pid 3547208) are held back.
17. **VER-API (1) to (4)**: the mod's view of the API (one profile per run first), the version folder under a profile, the pick rule, the base rewrite to 42.0.
18. **MEM1**: what program and column gave "about 90 MB" and "about 300 MB in the game"; the video memory budget after MEM7; the owner names the modpacks for the modded rows (the lead's pick of the most subscribed ones otherwise).
19. **MEM3 (a) and (b)**: listen once to the real client with live sound for a late start on a cold start; whether an in-place game update is a case to guard.
20. **MEM5/MEM5b**: the pause tuning and where MEM9 calls the trim.
21. **MEM9b/MEM9c**: whether a purge in the renderer's loading path is wanted (the owner chose the default feature set; the faults finding is recorded).
22. **GARAGE (a)**: if the owner means he does not want the stock's collapse of a building in front of him, that is a fix switch; otherwise send the position.
23. **KEYRING**: if batteries appear again in a fresh character's key ring, tell the profession and how.
24. **Owner decisions from this audit**: (a) the go for major gameplay (zombies, body, death, HUD health): section 1 A rows; (b) whether to schedule weather research (D257 to D284); (c) the order of the MODS-CLIENT task against the UI pause.

(24 lines; 1 to 23 trace to a "Needs owner review" paragraph with no answer in a decision paragraph, 24 is new. Several lines hold sub-questions.)

## 6. What the audit found about the tools and the docs

- **No missing-name log in a window run.** Only headless tests can read it; queue task NOT-YET-LOG asks for a `pzr` report option.
- `tests/oracle/ui/s0_names.py --still-missing` over-reports (see section 2); queue task S0-NAMES-FIX (a name match by short class name).
- The registry `deviations.md` has no column for the task that retires a row; the "Switch" column is used for it in a few rows (D295, D308, D514). A column "Retired by" would make this page unnecessary; queue task DEV-RETIRED-BY.
- Rows whose text may be stale: D114 (the look), D094 (the capsule is a fallback), D273 (still true: run 2 found 71 idle zombies).
