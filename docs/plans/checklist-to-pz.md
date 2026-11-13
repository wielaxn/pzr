# Checklist to Project Zomboid: what is missing (gap list, not a roadmap)

Written 2026-11-11 by the gap-list auditor (role `pzr-auditor`; read-only on `crates/` and `tools/`; no cargo, no stock run, no client start).
Held by the owner until every spec writer of the day had reported; it sees the loot, trait, sandbox and debug-mode specs and the
spec corrections of that day. It lists what is missing between this repository and the stock game, not what to do first (the order of
work is `to-playable.md`; the queue is `agent-queue.md`).

How the list was made. State of the code: the crate directories and their `DIRECTORIES.md` rows, the plugin source trees (read, not
built), the roadmap log, the design docs. State of the research: `spec/ledger/*.tsv` (2,580 rows at the time of writing), the specs in
`spec/`, `spec/QUESTIONS.md`. Stock features: the install's public structure (the folders of `media/lua`, `media/scripts`,
`media/maps`, `media/radio`, `media/videos`, the 185 timed-action files, the sound names) and a directory listing of the decompiled
tree to find out which features exist (class E, discovery only, no file opened, recorded in the gitignored
`.local/class-e-reads/gap-list-2026-11-11.txt`; no class, method or field name is written here). Nothing was run to check a gap: each
line says what it rests on. A ledger status says how far the RESEARCH is (`verified` through `unspecified`); it says nothing about
the code, which is why each block below reads the code too.

Checkbox key (greppable: `grep '^- \[ \] zombies\.'` lists the open lines of one feature; `grep -c '^- \[ \]'` counts the open lines):
`[x]` done (built and checked, or researched and verified), `[~]` partial (built or specified in part: the line says what is
missing), `[ ]` missing, `[-]` not applicable to this feature. Facets: `research` (a spec with oracle-confirmed rules), `impl`
(the rules in `crates/`, running in the simulation), `drawing` (the picture), `sound`, `ui` (windows, widgets, menus), `net`
(packets and replication), `save` (what is written and read). `(RG-n)` marks a missing research item; each has one queue line at
the end of `agent-queue.md` (section "Gap list research items"). `(Q-ID)` is an existing queue task.

Ledger status words: `verified` an oracle run confirmed it; `specified` measured in part; `source-only` read from the original and
not yet observed; `partial`; `unspecified` open; `implemented` coded, not yet verified by a harness.

---

# Section 1: Partial. What exists and what is missing

Each block: what we have (ledger ids, specs, crates), then one checkbox line per missing or partial piece.

## 1.1 Zombies (`zombies`)

Have: rows `sim.zombies.hearing.001`, `sim.zombies.toughness.002` (implemented); `sim.zombies.hearing.002`, `.senses.002`, `.speed.002`,
`.states.002`, `.attack.002`, `.thump.002` (the 8 `partial` rows of the area: six zombie rows from one client run each, plus `sim.doors.zombie.001` and `sim.clothing.zombie.001`); `sim.zombies.hearing.weather.002`
(verified); `sim.noise.spread.001` (implemented), `.footsteps.001`, `.makers.001` (specified); `sim.pathfinding.*` (1 implemented, 8
specified); the population rows `sim.population.spawn.001`, `.respawn.001`, `.virtual.001`, `.events.001` (implemented), `.outfits.001`
(specified). Code: `pz-zombies` (hearing, sight, route following, window and fence crossing, population, the fight cycle of lunge, attack,
stagger, knock-down, eat, thumps), `pz-nav`, `pz-vision`.

- [~] zombies.research.chase: the chase, hearing, sight and speeds are measured but six rows rest on one client run each (RG-1)
- [ ] zombies.research.states: every state beyond the chase: wander, idle, sitting, lying and fake dead, getting up, the crawler transition, burning, falling, reanimation (about 79 state classes counted in the original; no ledger row) (RG-2)
- [ ] zombies.research.ownership: who decides that a zombie hears a sound in multiplayer (`sim.noise.ownership.001`, unspecified) (RG-3)
- [x] zombies.impl.chase: hearing, sight, reaction timing, route following, crossings, thumps, population, respawn
- [ ] zombies.impl.wander: wandering, idling, sitting, fake dead, getting up (code searched: no wander, no fake-dead, no reanimation)
- [ ] zombies.impl.infection: infection by a bite, the mortality option, reanimation of a corpse (`sim.body.infection.001` partial, `mp.bodies.002` source-only)
- [ ] zombies.impl.vehicles: zombies hit by vehicles, zombies attacking vehicles, crawling under vehicles (sandbox `CrawlUnderVehicle`, SO-3)
- [ ] zombies.drawing.zombie: zombies are not drawn (no zombie in the renderer's scene: gaits, rot-stage skins, outfits are task M9)
- [ ] zombies.drawing.body: corpses are not drawn (`render.cutout.moving.corpses.001`, unspecified)
- [ ] zombies.sound.voices: zombie voices, thumps, bites (`audio.cat.zombies.001` unspecified; the audio pass has only done the interface)
- [-] zombies.ui: none (the stock has no zombie-specific window)
- [~] zombies.net.sync: zombie synchronization packets 48 and 49: envelope only, body not decoded (`net.packet.048.zombie-synchronization-unreliable`, `.049.` unspecified); ownership and the packer not built
- [~] zombies.save.records: the virtual population saves records and reads them back; the saved zombie body in chunks round-trips in `pz-save`; `zpop` bodies and the map zone files are open (roadmap 9.1)

## 1.2 Fight: the player against zombies (`fight`)

Have: `sim.combat.hit.002`, `.level.001`, `.crit.001`, `.crit.002`, `.jam.002`, `.jam.003`, `.swing.001`, `.config.001` (verified); `sim.combat.melee.001`,
`.firearm.001` (specified); `spec/sim/player-combat.md` (17 rows `sim.player.combat.*`: 16 source-only, 1 unspecified), `player-interaction.md` (10 rows, 8
source-only), `combat-hit.md`, `movement-combat.md`; `render.aimring.*` (the aim marker, 9 implemented). Code: `pz-actors` combat rules (hit on a
zombie, melee damage, critical, jam, weapon skills, the zombie wound draw), the aiming slice of `pz-player` and the strafe clips.

- [~] fight.research.player: the 16 source-only rows of the player's attack (start, collect the hit list, the collision-check moment, what the player receives) need client runs (RG-4)
- [ ] fight.research.shove: shoving and stomping (`sim.combat.shove.001`, unspecified; about 20 hand cases) (RG-5)
- [ ] fight.research.durability: weapon wear and breaking (`sim.combat.durability.001`, unspecified; 409 weapons) (RG-6)
- [ ] fight.research.firearm-aim: the aimed-shot ray and capsule query is a native subsystem (`sim.player.combat.firearm.aim.001`, unspecified) (RG-7)
- [ ] fight.research.explosives: thrown weapons, molotov, pipe bombs, traps that explode, bullet impact on objects: no spec or row (see PM-10)
- [x] fight.impl.numbers: damage, critical, jam, swing, weapon level as functions (no system calls them: the player does not attack)
- [ ] fight.impl.attack: the player's attack system (start, hit list, apply to zombie, apply to player, noise of a swing or shot), shove, stomp, reload, rack, magazine handling (the shipped Lua timed actions need the engine half, items 1.6)
- [ ] fight.impl.wounds: the three-threshold wound draw with side, attackers, weapon skill and `RearVulnerability` (task SO-2; `zombie_wound.rs` is the rear case only)
- [ ] fight.impl.death: player death, corpse, inventory transfer (`sim.combat.death.001` unspecified; `sim.player.death.*` 3 source-only)
- [~] fight.drawing.aim: the aim marker and reticle are built; attack and hit animations, muzzle flash, bullet tracers, blood drops and splatter, gibs are not (animation sets for combat are read, no attack node plays)
- [ ] fight.sound.weapons: weapon, swing, hit and gunshot sounds (`audio.cat.weapons.001` unspecified)
- [-] fight.ui: none beyond the shipped Lua (hotbar, equip) which belongs to the UI block
- [~] fight.net.hits: combat packets (hit, damage, shoot) have codecs (verified); server validation of hits and PvP (`spec/protocol/pvp.md`, `anti-cheat.md`) not built
- [-] fight.save: none

## 1.3 Player (`player`)

Have: `spec/sim/player-*.md` (14 specs, ledger `spec/ledger/player.tsv`: 315 rows: 135 verified, 63 specified, 115 source-only, 2 unspecified);
families `sim.player.loco` (36: 12 verified), `.collide` (13), `.creation` (143: 81 verified), `.traversal` (16: 7 verified), `.states` (29: 21
source-only), `.stealth` (7), `.interaction` (10), `.inventory` (7), `.death` (8), `.stats` (8), `.aim` (13). Code: `pz-player` (keys to a
direction, gait, speed from clip travel and the start-up curves, turning, collision, character separation, aiming), `pz-animation`
(98 player states are specified, a few run), the camera plugin, the connected client plays its own player (2026-11-08).

- [~] player.research.states: 21 of 29 state rows are source-only (sleep, sit, climb rope, ladder, vault, knocked down, ...) (RG-8)
- [~] player.research.shelter: the sneak shelter table of 95 tiles (`sim.player.stealth.shelter.001`, unspecified; the table is class E and cannot be committed: an oracle must rebuild it) (RG-9)
- [~] player.research.client: sneak speed and the remaining player and camera stock-client sessions the specs wait on (`to-playable.md`, "Research still missing") (RG-10)
- [x] player.impl.locomotion: walk, run, sprint, sneak, turning, start-up curves, collision, separation
- [ ] player.impl.interact: decide-interact (window, door, fence, wall climb, ladder, rope, bed), the timed-action engine half (clock in multiplier units, stop flags), PI1 to PI8 and PJ1 to PJ9
- [ ] player.impl.traversal: fence and window climbing, wall climb, falls, ladders, rope (7 rows source-only), vehicle entry and exit
- [ ] player.impl.stealth: noise made by the player (footsteps, `sim.noise.footsteps.001`), sneaking effect on zombies, shelter
- [ ] player.impl.creation: a new character from the creation screens (profession start, traits, items): `sim.characters.start.001`, `sim.professions.start.001` unspecified; the 143 creation rows are measured
- [ ] player.impl.sleep: bed, rest, sleep events (source-only), waking, sitting on the ground
- [~] player.drawing.pose: the clothed player walks and aims; no pose for climbing, sitting, sleeping, dying, hit reactions; held items not drawn (M8)
- [ ] player.sound.footsteps: footsteps, breath, voice (`audio.cat.footsteps.001` unspecified)
- [~] player.ui.hud: creation screens run in the shipped Lua (the bridge exists since 2026-11-11), no game HUD (clock, moodles, health, speed controls, action bar) in a played game
- [~] player.net.sync: `sync-player.md` codecs verified; remote players are not drawn and not simulated
- [~] player.save.row: player rows (`players.db`) round-trip in `pz-save`; the played character is not loaded from or saved to a save

## 1.4 Body: health, injury, needs, moodles (`body`)

Have: `sim.body.rates.001`, `.stats.002`, `.moodle.002`, `.nutrition.001` (verified), `sim.injury.parts.001`, `.update.001`, `.regen.001`, `.moodles.001`,
`.bandagelife.001`, `.bleeding.001` (verified), `sim.body.wound.001`, `.temperature.001`, `.clothing.001`, `.moodle.hypothermia.001`,
`sim.injury.woundinfection.001`, `.zombieattack.001` (specified), `sim.body.treatment.001`, `.infection.001`, `sim.injury.fall.001`, `sim.skills.passive.001`,
`.books.001` (partial), `sim.clothing.*` (8, 1 partial). Code: `pz-actors` body rates, stats, moodles, perks, body parts.

- [~] body.research.partials: treatment, infection, falls, passive experience, skill books, clothing on zombies are partial (one pass each; RG-11)
- [ ] body.research.sickness: colds, food poisoning, poison, drunkenness, pills, sleep deprivation effects, smoking (some in trait-effects P2): no row for the illnesses as a system (RG-12)
- [ ] body.impl.temperature: the thermoregulator (core, 17 skin temperatures, clothing nodes, wetness; `sim.body.temperature.001`) is specified and not coded
- [ ] body.impl.injury: wound creation from attacks and falls, infection, treatment (bandage, stitch, splint, disinfect: shipped Lua over engine calls), healing time
- [ ] body.impl.sickness: infection mortality draw, cold, poison, hangover
- [~] body.impl.needs: hunger, thirst, fatigue, stress, boredom, endurance rates are coded; the moodle levels are coded; effects of moodles on the body are not wired to a played character
- [ ] body.drawing.moodles: the moodle icons, the 17 body-part health overlay, the blood and dirt on the body (texture composer open: M5)
- [-] body.sound: coughing, groans (see player sound)
- [ ] body.ui.health: moodle panel, health window, character info (the engine-made widgets `MoodlesUI`, `NewHealthPanel`; drawing not examined: `spec/ui/widgets-java.md` "Not examined")
- [-] body.net: part of player sync
- [~] body.save.body: body damage record round-trips in `pz-save`; not loaded into a live character

## 1.5 Traits and professions (`traits`)

Have: `spec/sim/trait-effects.md` (TR0 to TR16, all 97 traits: 31 fully measured, 34 partly, 3 source only, 29 creation or data only), rows
`sim.traits.effects.*` (20 rows: 12 verified, 8 specified), `sim.traits.phobias.001`; `libs/data-characters` registers the 97 names; `pz-actors`
carries a 13-trait flag set; `sim.professions.start.001` and `sim.characters.start.001` unspecified; queue tasks TR-1 to TR-9.

- [~] traits.research.remaining: 3 traits source-only; the source-only rules that need a client or a world actor (endurance cost, noticing, climbing, bumping, vehicle terms, catching a cold) (RG-13)
- [ ] traits.research.professions: what a profession gives at the start (skills, items, granted traits, recipes, point balance) is unspecified (`sim.professions.start.001`) (RG-14)
- [ ] traits.research.recipes: reading a magazine or item teaches recipes (`sim.skills.recipes.001`; 199 learned-recipe lines) (RG-15)
- [~] traits.impl.set: 13 of 97 traits in the flag set (TR-1 to TR-9 queued)
- [-] traits.drawing: none (trait-driven looks belong to character creation)
- [-] traits.sound: Deaf muting is the audio pass (TR-9)
- [~] traits.ui.creation: the shipped creation screens run in the Lua host; the new-game screen needs task U6
- [-] traits.net: none beyond player sync
- [~] traits.save.traits: traits are stored in the player row; not loaded

## 1.6 Sandbox options (`sandbox`)

Have: `spec/data/sandbox-options.md` and `.tsv` (269 options), `spec/sim/sandbox-effects.md` (SB-*, rows `sim.sandbox.*`: 23, 15 verified, 8
specified: 169 options with a measured effect, 11 Lua or data only, 89 source only of which 14 unreached); the engine reads about 22 to 64 of the 269;
the sandbox options screen runs in the shipped Lua (2026-11-11). Queue tasks SO-1 to SO-9.

- [~] sandbox.research.source-only: 89 options source only (events, firearm penalties, the client-side zombie options, map options, the spawn-time vehicle options: SO-9) (RG-16)
- [~] sandbox.impl.readers: about 22 to 64 of 269 read; the `SandboxVars` copy rule (SO-1) is the first gap
- [-] sandbox.drawing: none
- [-] sandbox.sound: none
- [~] sandbox.ui.screens: the options screen runs; the presets and the per-game sandbox page need U6
- [~] sandbox.net.sync: server options and sandbox sync packets (codecs verified); the join-time copy to clients not built
- [~] sandbox.save.vars: `SandboxVars` file round-trips in the options plugin; world-creation write not wired

## 1.7 Items, inventory, containers, clothing (`items`)

Have: `sim.items.*` (30 rows: 25 verified, 3 specified, 1 partial, 1 open), `sim.containers.*` (4: 3 verified), `sim.moveables.*` (3),
`sim.clothing.*` (8), `sim.player.inventory.*` (7), data kinds (`data.items.*` verified). Code: `pz-items` (weights, containers, the item store, food
aging, drainables, fluids, conditions, loot, weapons), `pz-data-items`, `ItemContainer` and `InventoryItem` Lua classes.

- [~] items.research.rows: `sim.items.decay.microwave.001` (open), `sim.containers.floor.001` (partial: the client's drop limit), `sim.moveables.rules.001` (unspecified: who may pick up and place, how long, what happens to contents and connections) (RG-17)
- [~] items.research.clothing: wear, holes, patches, dirt and blood as the engine keeps them (`sim.clothing.*` specified, one partial) (RG-18)
- [ ] items.research.durability: condition loss of weapons and tools (`sim.combat.durability.001`, see fight)
- [x] items.impl.rules: weights, capacity, accept rules, food and fluid values, condition
- [ ] items.impl.transfer: the transfer, equip, wear, drop and hotbar actions (shipped Lua over the container operations; the engine half is the action clock)
- [ ] items.impl.world: dropping, picking up, floor items, item removal after hours (`mp.items.005` source-only), items in vehicles
- [ ] items.drawing: item sprites on the ground and on surfaces are not drawn (`render.items.*`, `spec/render/items-on-surfaces.md`; see 1.18), inventory icons come with the UI
- [ ] items.sound: item sounds (drop, equip, eat, open) on the audio pass
- [~] items.ui.inventory: the inventory pane, context menus, tooltips, drag and drop are shipped Lua; the engine names they call are placeholders (census: 1,664 engine names, about 570 methods built)
- [~] items.net.transfer: item transaction packets (codecs verified), server rejection rules (`mp.items.003` source-only), late joiner rules
- [~] items.save.items: item records round-trip (`save.items.*` verified); world items in chunks and container contents are read and written by `pz-save`, not by the live world

## 1.8 Loot spawning and randomized stories (`loot`)

Have: `spec/sim/loot-decay.md` (L1 to L20, rolls implemented in `pz-items` loot), `loot-spawning.md` (LT1 to LT39), `loot-stories.md` (LT40 to LT99); rows
`sim.items.loot.001` (verified), `.loot.002` (partial), `sim.loot.*` (13: 10 specified, 1 verified, 2 partial), `sim.stories.*` (7: 2 verified, 4 partial, 1
specified); queue tasks LS-1 to LS-9.

- [~] loot.research.open-questions: `sim.loot.respawn.002`, `.state.002`, `.rooms.001`, `.world.002`, `.vehicle.002`, `sim.stories.*` in QUESTIONS; a large census of triggers; one solo-host run for the seen-marking of zones (RG-19)
- [~] loot.research.stash: stash maps and annotated maps (`map.symbols.stash.001` source-only; 11 stash description files in the install; see PM-26)
- [~] loot.impl.rolls: the loot rolls L1 to L20 are in `pz-items`; fill at load and first open, item state, respawn, zombie bodies, stories, world fill, vehicles are LS-1 to LS-9
- [-] loot.drawing: none beyond world items and corpses (1.18)
- [-] loot.sound: none
- [-] loot.ui: none
- [~] loot.net.sync: the container fill is sent to clients (`sync-items.md`); stories send object packets (verified codecs)
- [~] loot.save.flags: explored and looted flags, the zone `hourLastSeen`, the story `seen` flag, loot respawn pass hour (specified; not written by the live world)

## 1.9 Crafting, cooking, fixing, building (`crafting`)

Have: `spec/data/craft-recipes.md` and the 965 plus 202 recipes read (`data.recipes.*` 7 verified), `evolved-recipes.md`, `fixing.md`, `timed-actions.md` (118
scripts), `spec/sim/crafting.md` (rows `sim.crafting.run.001`, `.build.001`, `.evolved.run.001` specified, `.fixing.run.001` verified, `.timed.001` partial); the
craft and fixing data readers in `pz-data-items`; no recipe executor in Rust.

- [ ] crafting.research.evolved: adding an ingredient to an evolved dish changes the food item (`gameplay.cooking.evolved.001`, unspecified; `sim.crafting.evolved.run.001` specified from the dedicated server) (RG-20)
- [ ] crafting.research.repair: repairing with a fixing: failure chance, condition restored, experience (`gameplay.fixing.repair.001`: unspecified here, `sim.crafting.fixing.run.001` verified: the two rows disagree in status; reconcile) (RG-21)
- [ ] crafting.research.strain: muscle strain of timed actions (`gameplay.muscle.strain.001`) (RG-22)
- [ ] crafting.research.entities: the data-driven crafting and build system (entity scripts, the crafting window, build stations, the 62 client and 6 shared entity Lua files, the `scripts/entities` folders: admin, agricultural, animals, appliances, barricades, blacksmith, fences_low, furniture, misc, outdoors) at the level of the engine API the Lua calls (RG-23)
- [ ] crafting.impl.executor: the recipe executor (inputs matched, kept, destroyed, produced; experience; time; the metabolic cost of an action)
- [ ] crafting.impl.build: placing a buildable, barricades, fences, walls, stairs
- [-] crafting.drawing: the placed object is a world object (1.10)
- [ ] crafting.sound: craft and build sounds on the audio pass
- [ ] crafting.ui.window: the crafting window, build menu, recipe lists (shipped Lua over entity and recipe API)
- [-] crafting.net: commands go through the Lua command channel (`mp.lua.*` verified)
- [-] crafting.save: the result is an object or an item (1.7, 1.10)

## 1.10 World objects: doors, windows, barricades, curtains, switches, moveables (`objects`)

Have: `sim.doors.*` (7: 3 verified, 2 specified, 2 partial), `sim.windows.*` (3: 2 verified, 1 partial), `sim.barricade.*` (2 verified), `sim.moveables.*`, `sim.world.*`; code:
`pz-world` object state for doors, windows, barricades, curtains, light switch flags, the edit machinery, stairs; the 31 object classes round-trip in `pz-save`.

- [~] objects.research.partials: double and garage doors (`sim.doors.multi.001`), curtains (`sim.windows.curtain.001`), zombie against a window or door (`sim.doors.zombie.001`), locked-door and key rules (specified) (RG-24); the player-side rules, window states and the E key per kind are in `spec/sim/world-interaction.md` (2026-11-12)
- [ ] objects.research.kinds: the object kinds with their own behaviour that have only a save format or a packet: stove, oven, fireplace, barbecue, clothes washer, dryer and combined unit, jukebox, car battery charger, wheelie bin, compost, mannequin (a spec per kind or a census of the shipped Lua's engine calls) (see PM-9)
- [x] objects.impl.state: door, window, barricade, curtain state and edits in the world
- [ ] objects.impl.behaviour: opening, closing, locking, breaking in, smashing, thump damage, barricading, sheet rope, light switches, containers of objects
- [~] objects.drawing.state: doors, windows, curtains and barricades draw by state (render rows verified); broken glass, blood drops, falling clothes, bullet holes, rain splashes are not drawn
- [ ] objects.sound: door, window, switch, stove sounds (audio pass)
- [~] objects.ui: the world context menu's builder is native in this build (`ISWorldObjectContextMenuLogic`); entries of doors, windows, floor items, beds, switches, generators captured: `spec/sim/world-interaction.md` WI40 to WI55 (2026-11-12); about 40 blocks not captured
- [~] objects.net.sync: object packets (`sync-world-objects.md`, 197 index quirk, verified codecs); apply on the server not built
- [x] objects.save.chunks: all 31 object classes read and written

## 1.11 Fire, electricity, water (`power`)

Have: `sim.fire.*` (9 rows: 3 verified, 2 specified, 4 partial), `sim.power.*` (8: 5 verified, 2 specified, 1 partial), `sim.generator.*`,
`sim.fluids.*` (8: 5 verified, 2 specified, 1 open), `sim.world.fire.001`, `.power.001`, `.water.001` (partial); `pz-items` fluids and tanks; the `ShutoffDays`
resource in `pz-world`; no fire or generator system.

- [~] power.research.fire: campfire, fireplace, brazier, wood stove, barbecue need client-built objects (not reachable on the dedicated server); fire in rain and indoors are partial (`sim.fire.campfire.001`, `.indoor.001`, `.rain.001`) (RG-25)
- [~] power.research.water: the shut-off day is not visible in a fixture's answer on a dedicated server (`sim.fluids.watershut.001`, open); rain barrels, sinks and sources at set rates (`sim.world.water.001` partial) (RG-26)
- [~] power.research.battery: hand torch and radio battery drain (`sim.power.battery.001` partial) (RG-27)
- [ ] power.impl.fire: fire spread, burning objects, putting out, fire from explosives; no system exists
- [ ] power.impl.generator: fuel burn, the powered area, vertical range, light and fridge draw (`sim.generator.*`; options SO-8)
- [ ] power.impl.shutoff: the shut-off days have no reader (`shutoff.rs` draws from the world seed; SO-4 changes the rule)
- [~] power.impl.fluids: fluid containers and transfers in `pz-items`; plumbing, rain barrels and fixtures not
- [ ] power.drawing: fire sprites and light, smoke, burnt tiles, flames on characters
- [ ] power.sound: fire, generator hum, water
- [ ] power.ui: the generator and fire context menus are shipped Lua; the engine names are placeholders
- [~] power.net: no packets for electricity and water (computed locally, `mp.world-objects.005`); fire packets verified codecs
- [~] power.save: generator and fire objects round-trip in chunks; the shut-off clock lives in the world files

## 1.12 Farming, foraging, fishing, trapping, global objects (`farming`)

Have: `spec/sim/farming.md` (7 rows specified, 55 crops, stage hours and yields as tables), `spec/data/crop-*.tsv`; `sim.foraging.chance.001`,
`sim.fishing.catch.001`, `sim.trapping.catch.001` unspecified (backlog HB-48: 1,678 forage definitions, 27 categories, 17 zones; 41 lures; 6 trap types);
`mp.world-objects.006` (global object commands, 130 rows). Lua in the install: farming 24 files, foraging 42, fishing 12, traps 14. No Rust code.

- [ ] farming.research.foraging: search chances by category, zone, month, weather and skill (RG-28)
- [ ] farming.research.fishing: catch by lure, rod, zone, skill (RG-29)
- [ ] farming.research.trapping: catch by trap type, bait, place (RG-30)
- [ ] farming.research.globalobjects: the engine side of the global object systems (farming, traps, rain barrels, feeding troughs, camping use them): a system's save, tick and network rules (RG-31)
- [ ] farming.impl.engine: the global object system API (the shipped Lua systems run on it), the plant clock, `PlantResilience`
- [ ] farming.impl.rules: crop growth, care, yield (specified, not coded)
- [ ] farming.drawing: plants by stage (sprites are tile data; the object kinds draw as objects), foraging and fishing UI effects
- [ ] farming.sound: tools, water, fish
- [ ] farming.ui: the farming, foraging, fishing windows are shipped Lua over the engine names
- [~] farming.net: global object commands specified (`sync-world-objects-lua-commands.tsv`); not built
- [ ] farming.save: the global object system files (plants, traps)

## 1.13 Weather, climate, day and night (`weather`)

Have: `spec/sim/calendar-climate.md` (clock rows `sim.clock.*` 4 specified, `sim.climate.channels.001`, `.natural.001` specified, `.weather.001` partial, `sim.world.weather.001`
partial), `spec/render/lighting-sky.md` and the sky light law; code: `pz-climate` has the clock, world age and start options only; `pz-light` the sky light from
the stored climate numbers; the renderer reads climate numbers from a scene sidecar; erosion (`pz-erosion`) follows the calendar.

- [~] weather.research.periods: rain, storm, snow and fog periods need many worlds for the distribution (`sim.climate.weather.001`) (RG-32)
- [ ] weather.research.draw: the rendering side of weather (rain, snow, fog, wind, thunder flashes, wetness) is not researched at all (`to-playable.md` item 6) (RG-33)
- [ ] weather.research.moon-flares: the moon and its phase, world flares (`render.lighting.sky.008` source-only) (RG-34)
- [ ] weather.impl.climate: the natural climate (13 float, 2 colour, 1 boolean channels), weather periods, forecast, admin overrides (SO-5), temperature of the world, thunder, wind on objects
- [ ] weather.drawing: precipitation, fog bank, cloud shadow, lightning, puddles, wet ground, snow on the ground; the weather mask of indoors (`render.cutout.weather.001` unspecified)
- [ ] weather.sound: rain, wind, thunder (`audio.cat.weather.001`, `.ambient.001` unspecified)
- [ ] weather.ui: the weather and forecast displays (shipped Lua over the climate API), TV forecasts
- [~] weather.net: weather and time packets (verified codecs); no live climate behind them
- [ ] weather.save: the climate manager state

## 1.14 Animals (`animals`)

Have: `spec/sim/animals-farming.md`, `spec/save/animals.md`, `spec/protocol/sync-animals.md`; rows `sim.animals.*` (18: needs, health, stages, old age, pregnancy, genome, production,
hutch, death, clock, genes specified; starve, wool, milk cap, season verified; eggs partial; world unspecified), `mp.animals.*` (6); `pz-animals` is an empty package.

- [ ] animals.research.world: wild and ranch animals in the world: zones, counts by option, migration groups, tracks (`sim.animals.world.001` unspecified; the stock spawn area held none) (RG-35)
- [ ] animals.research.behaviour: what animals do between hours: walk, graze, flee, follow, sleep, fight, the behaviour trees of the original (no row) (RG-36)
- [ ] animals.research.interaction: feeding, watering, milking, shearing, butchering, picking up, hutch and trough use, leading, naming, selling: the engine calls of the shipped Lua (RG-37)
- [~] animals.research.eggs: hatching and fertilised eggs not read (`sim.animals.eggs.001`) (RG-38)
- [ ] animals.impl.rules: the hourly needs, growth, pregnancy, production rules are specified; nothing is coded
- [ ] animals.impl.world: zones, spawns, migration, the virtual population, hutch manager
- [ ] animals.impl.interaction: the player's actions on animals and the animal as target, pets
- [ ] animals.drawing: animals are not drawn (M10: the 23 types' models, animation sets, shadow extents)
- [ ] animals.sound: animal voices (`audio` banks)
- [ ] animals.ui: animal info window, husbandry panels, trough and hutch windows (shipped Lua)
- [~] animals.net: animal sync packets specified (`mp.animals.004`, `.005`, `.006` source-only); not built
- [~] animals.save: hutch and nest-box animals read and written; live animal records open (roadmap 9.1)

## 1.15 Vehicles and physics (`vehicles`)

Have: `spec/sim/vehicles.md` (12 rows specified), `spec/sim/physics.md`, `docs/design/physics.md` (engine choice open: `sim.physics.engine_choice.001`), `spec/data/vehicles.md`
(241 scripts, 69 part ids; verified), `spec/render/models-vehicles.md` (anim.vehicles: 5 source-only), `sync-vehicles.md`, `player-vehicles.md`; `pz-vehicles` holds the crawl-in
positions only.

- [~] vehicles.research.physics: the class 1 numbers and the class 2 edge cases need a physics engine choice and a driver (`sim.physics.engine.001`, `.engine_choice.001`, `.net.001`, `.ragdoll.001` unspecified; no capture of a driving client) (RG-39)
- [ ] vehicles.research.parts: install, uninstall and repair with tools, skills and items (`sim.vehicles.parts.001` unspecified) (RG-40)
- [ ] vehicles.research.mechanics: alarms, lightbars and sirens, trailers and towing, hot-wiring, fuel pumps, dashboards (see PM-8)
- [ ] vehicles.impl.physics: no physics plugin; no driving, no collision between vehicles, no run-over
- [ ] vehicles.impl.rules: engine start, battery, fuel, mass, doors, locks, containers (specified); damage and hit on zombie
- [ ] vehicles.impl.spawn: parking stalls and road stories (LS-9 waits for the vehicle systems)
- [ ] vehicles.drawing: vehicles are not drawn (M11: part transforms, wheels, doors, paint shader, damage flags)
- [ ] vehicles.sound: the engine event with about 18 parameters, horn, skid, doors (`audio.cat.vehicles.001` unspecified)
- [ ] vehicles.ui: the vehicle gauge widget, the mechanics window, the radial vehicle menu (29 client Lua files)
- [~] vehicles.net: vehicle packets 71 and 72 (state) never captured; commands specified (`mp.vehicles.005`, `.006`)
- [~] vehicles.save: vehicle rows round-trip (71 rows); not loaded into a world

## 1.16 Radio, television, recorded media (`radio`)

Have: `spec/data/radio-data.md` (the data format: channels, broadcasts, line codes; `data.radio.001` verified); `audio.banks.radio-ids.001` and `audio.cat.radio.001` unspecified;
`sim.power.battery.001` partial (a world battery radio drains every 50 updates). The install holds 27 client, 2 server and 2 shared radio Lua files, 3 recorded media Lua files and the radio data file.
No Rust code.

- [ ] radio.research.devices: tuning, volume, power, the signal range, the ham radio, walkie-talkie, the device presets and their use by items and world objects (RG-41)
- [ ] radio.research.broadcasts: the schedule of broadcasts, how a line is shown and spoken, the codes in a line (skills, health, wounds), the emergency broadcast (RG-42)
- [ ] radio.research.media: recorded media (VHS, CD and tapes): learning from them, the jukebox, the alarm clock (RG-43)
- [ ] radio.impl.devices: the device data and the signal; world radios and televisions as world objects; the story sounds
- [ ] radio.drawing: television screen frames and the radio dial are shipped Lua; the world television light and static are not drawn
- [ ] radio.sound: radios and TVs through the device emitter (`audio.cat.radio.001`)
- [ ] radio.ui: the radio window, the TV window, the media window (27 Lua files) over the device API
- [~] radio.net: radio and media packets (codecs verified); no live device
- [~] radio.save: the device data is in the object records (round-trips)

## 1.17 Drawn actors: models, animation, clothing (`actors-draw`)

Have: `spec/render/models-*.md`, `animation-*.md`, `characters.md`, ledger `anim.*` (88 rows: 32 verified, 35 source-only, 14 specified, 6 implemented, 1 unspecified); built: M1, M2 (readers, pose
maths), M3 (animation plugin), M4 (assembly) and M6 (multi-mesh pass) in part, M5 in part; the clothed player is drawn and animated.

- [~] actors-draw.research.source-only: 35 of 88 `anim.*` rows are source-only (animator, mixing, ragdoll, assembly, lighting) until the queued client runs (`char-g1`, `anim_loco`; M14) (RG-44)
- [~] actors-draw.research.vehicles-damage: the mapping of part condition to damage flags (`anim.vehicles.damage.001`, unspecified) (RG-45)
- [~] actors-draw.impl.player: M7 character lighting, M8 held and worn items, M9 zombie gaits, M10 animals, M11 vehicles, M12 ragdolls, M13 corpse and item atlases and the 3D preview widget (see `agent-queue.md` "3D models and animation")
- [ ] actors-draw.drawing.others: zombies, animals, vehicles, remote players, corpses, ragdolls are not drawn
- [-] actors-draw.sound: footsteps by animation events: on the audio pass
- [~] actors-draw.ui.preview: the 3D preview widget in the creation screens (`UI3DModel` class exists; the preview is not drawn)
- [-] actors-draw.net: none
- [-] actors-draw.save: none

## 1.18 Items in the world, corpses, blood: the drawing (`world-items`)

Have: `spec/render/items-on-surfaces.md` and `objects.md` (rows `render.items.*` 2 specified, `render.objects.*` 10), the stack offsets; no floor item or corpse is drawn by the renderer.

- [ ] world-items.research.states: the floor item and corpse look rules are specified (items-on-surfaces); blood decals, drops and bodies' state by rot stage are not (`render.cutout.moving.corpses.001`, `render.cutout.objects.surface.001` unspecified) (RG-46)
- [ ] world-items.impl: the world item and corpse entities (needs the item store in a live world)
- [ ] world-items.drawing.floor: floor items and items on surfaces; corpses; blood and dirt decals on tiles; broken glass; giblets; bullet casings
- [-] world-items.sound: none
- [-] world-items.ui: none
- [~] world-items.net: item and body packets codecs verified
- [~] world-items.save: records round-trip

## 1.19 Render: cut-away, lighting, vision, depth (`render`)

Have: `spec/render/*.md` (34 specs), ledgers `render.tsv` (106), `lighting.tsv` (69), `cutout.tsv` (47), `camera.tsv` (70), `treefade.tsv` (9); the offscreen and window renderers draw the
real map with exact erosion, lit, cut away, with the vision polygon and tree fade; the lit window client holds 0 % unchanged pictures.
The 22 `unspecified` render rows: `render.cutout.walls.slope.001`, `.objects.fascia.001`, `.objects.surface.001`, `.fade.first.001`, `.levels.camera.001`, `.levels.gate.001`,
`.levels.blackout.001`, `.levels.orphan.001`, `.levels.occlusion.001`, `.levels.first.001`, `.moving.fade.001`, `.moving.snap.001`, `.moving.gate.001`, `.moving.cap.001`, `.moving.vehicle.001`, `.moving.corpses.001`,
`.weather.001`, `.splitscreen.001`, `render.order.character.001`, `render.lighting.fullbright.001`, `render.vision.los.boundary.001`, `render.lighting.levels.002`; and `render.aimring.reticle.spread.001`,
`render.cutout.sight.lookangle.001` (partial).

- [ ] render.research.cutout-source-only: the 18 unspecified cutout rows are source only and "not built" (ramps, fascia, first frame, level gate, black-out, orphan structures, character fade by sight, vehicle fade, weather mask, split screen) (RG-47)
- [ ] render.research.los-boundary: the stock's could-see differs from the reference line rule at shadow edges (3.5 percent of squares: `render.vision.los.boundary.001`) (RG-48)
- [ ] render.research.levels: the pole-head chain at level 3 and above (`render.lighting.levels.002`) and the character depth rule (`render.order.character.001`) (RG-49)
- [ ] render.research.fullbright: a fullbright view for pixel measurements (`render.lighting.fullbright.001`) (RG-50)
- [~] render.impl.cutout: cut-away, tree fade, level above and the sight rules are built in part; the 18 rows are not
- [~] render.impl.fitted: the fitted-constants audit (`docs/parity/fitted-constants.md`: 37 simulation groups, 36 runtime rows, 8 spec-only) lists 21 stand-ins to replace by the stock rule (tasks S23, R04, R28 and others in the queue); 15 ledger rows are `ported` (Track P, `pre-release-replacement.md`)
- [~] render.drawing.layers: weather, vehicles, zombies, animals, corpses, items on the ground, fire, smoke, foam, reflections of water, the world flares are not drawn; split screen and the picture-in-picture views are not built
- [-] render.sound: none
- [~] render.ui.overlays: our debug overlays (DB-7) and the stock debug toggles (DB-4) are queued
- [-] render.net: none
- [-] render.save: none

## 1.20 World: map building, zones, procedural content (`world`)

Have: `spec/data/map-files.md`, `map-extras.md`, `tile-definitions.md`, `erosion.md`; `data.maps.*` (14: 11 verified), `data.erosion.*`; `pz-world` builds a map for a seed from the install's map files with basements,
erosion, spawn draw, intensity noise, roof floors; ledger area `world`: 33 rows (13 specified, 10 verified, 5 partial, 5 unspecified).

- [~] world.research.partials: weather, water, doors (multi), windows (curtain), floor container (partial), see 1.10, 1.11, 1.13
- [ ] world.research.worldgen: the procedural generation of WorldGen zones (biomes, veins, roads, prefabs, blending) is read as zone data only (131 stock polygons) (see PM-1)
- [ ] world.research.commands: the 76 server console commands: text and effect (`world.commands.server.001`, unspecified; the packet side is verified `mp.commands.*` 71 rows) (RG-51)
- [ ] world.research.determinism: same seed same result at any thread count; 10 and 60 ticks agree within noise (`sim.determinism.001`, unspecified; `pz-sim-determinism` checks our own state hash) (RG-52)
- [~] world.impl.build: map, basements, erosion, intensity and zone data are built; metazones, vehicle zones, nav zones, room tones, animal zones, stash buildings and the story zone hooks are data readers only
- [-] world.drawing: see 1.19
- [-] world.sound: room tones and ambient zones belong to audio
- [-] world.ui: none
- [~] world.net: chunk streams built
- [~] world.save: see 1.26

## 1.21 World map and minimap (`map`)

Have: `spec/ui/map-view.md`, `map-render.md`, `map-knowledge.md`, `map-data.md`, `map-api.md`, `map-coverage.md`, ledger `map.tsv` (65: 45 verified, 14 source-only, 6 specified); the stock
screens run in the shipped Lua; the engine side is 10 queue tasks; the Lua class `UIWorldMap` is a 31-line placeholder; no readers.

- [~] map.research.source-only: second map folder priority, remote players, shared symbols, `MapAllKnown`, single-player `map_visited.bin`, item annotations, stash maps (14 rows) (RG-53)
- [ ] map.impl.plugin: readers (`worldmap.xml(.bin)`, `streets.xml`, `pyramid.txt`, `InGameMap.ini`), the knowledge grid, view maths, style evaluation, painter, symbols and text, Lua binding, saved state (map tasks 1 to 10)
- [ ] map.drawing: polygon fill, roads, forest pyramid, fog of the unknown, symbols, street labels, minimap panel
- [-] map.sound: none
- [ ] map.ui: the map window and the minimap panel are shipped Lua over the `UIWorldMap` object
- [ ] map.net: symbol sharing packets, per-user zips, the join download
- [ ] map.save: `map_visited.bin`, `map_symbols.bin`

## 1.22 User interface (`ui`)

Have: `spec/ui/*.md` (about 25 specs), ledger `ui.tsv` (727 rows: 297 verified, 293 source-only, 83 specified, 49 implemented, 5 unspecified); the Lua host boots the client Lua, the menu runs and draws, element tree, drawing, translations,
fonts, input, options, events, credits and interface sounds are built (U0 to U5, credits, U7 menu part); 171 Lua class files, about 570 methods of the 1,664 engine names the stock UI calls.

- [ ] ui.research.census-screens: screens not visited by the census: multiplayer and server screens, mods, challenges, radio and vehicle windows, controller menus, debug windows, chat (`ui.census.coverage.001`, `ui.screens.catalogue.001`, about 60 screens) (RG-54)
- [ ] ui.research.widgets: widgets "not examined": the clock (formats, date, 12 and 24 hour), the moodle icons and the 17 body-part overlays, `UI3DModel` internals, the speed buttons' states, the debug console, the nine-patch frame, the texture combiner and outline shader, the tutorial widgets (`spec/ui/widgets-java.md`, `drawing.md`) (RG-55)
- [ ] ui.research.atomui: the newer retained 2D interface (`AtomUI`, SDF text) and the data-driven UI scripts (`media/scripts/xui`, 12 skins read as data only) (RG-56)
- [ ] ui.research.joypad: the controller menus and focus (`ui.joypad.*`: 22 rows, 12 source-only; `spec/ui/joypad.md`) and the world side of mouse input (picking, drag objects) (RG-57)
- [ ] ui.research.text-input: the text box specialities (selection, clipboard, input methods for non-Latin text), the chat window, rich text, right-to-left (`input.md`, `fonts-and-text.md` "Not examined") (RG-58)
- [x] ui.impl.menu: boot, main menu, options, credits (U0 to U5)
- [ ] ui.impl.states: game states and the loading screen, the new-game screens, the solo start (U6), windows and the layout file (U8)
- [ ] ui.impl.hud: clock, moodles, health panel, speed controls, action bar, radial menu, tooltips, vehicle gauge, the debug console
- [~] ui.drawing.menu: the menu draws (34 rows equal); the world map, minimap and 3D widgets are open; the Bink menu video (owner decision 2026-11-11: load the install's runtime) is a task of U6
- [~] ui.sound.ui: interface sounds for the menu (`ui_menu_click` pass, `ui_menu_screens` 47 of 49 phases); the HUD and world sounds wait for a world
- [~] ui.net: server list, join, workshop and mods screens are shipped Lua over network and Steam names
- [~] ui.save: `options.ini` and `keysB42.ini` are read and written; the window layout file, the saves list and thumbnails are not

## 1.23 Audio (`audio`)

Have: `docs/design/audio.md`, `spec/audio/*.md` (banks and events, categories, FMOD runtime, Lua audio API, UI sounds), ledger `audio.tsv` (32 rows: 4 verified, 9 implemented, 6 specified, 13 unspecified);
`pz-audio` loads the user's FMOD at run time (silent by default), the sound table, emitter, banks, the 4 volume handles, the menu's click and screen sounds checked against stock traces.

- [ ] audio.research.categories: footsteps, zombies, weapons, ambient, weather, music, vehicles, radio are `unspecified` (8 rows `audio.cat.*`), occlusion and room parameters (`audio.occlusion.001`), return values of sound calls (`audio.lua.returns.001`), the radio bank (`audio.banks.radio-ids.001`) (RG-59)
- [ ] audio.research.options: the sound options and the user volume file to the volume handles (`audio.options.volumes.001`, task A8) (RG-60)
- [ ] audio.research.fallback: without usable FMOD a minimal mixer for the 39 music tracks and 16 sound names (`audio.fallback.mixer.001`; the gap is 99.5 percent of sound names silent) (RG-61)
- [x] audio.impl.engine: backend, banks, emitter, UI sounds, Lua sound surface, silent mode
- [ ] audio.impl.game: all world sounds, music, ambience, 3D listener, occlusion (a dedicated pass: `docs/dev/conventions.md`, "Audio is a dedicated pass")
- [-] audio.drawing: none
- [~] audio.ui.volume: the sound options page maps to the volume handles (A8)
- [~] audio.net: voice chat (`mp.world.009` unspecified; needs a client with a microphone), vehicle network sound
- [-] audio.save: none

## 1.24 Multiplayer and net (`net`)

Have: `spec/protocol/*.md` (28 specs), ledgers `protocol.tsv` (344: 242 verified, 53 source-only, 32 specified, 15 implemented, 2 unspecified), `multiplayer.tsv` (243: 171 verified, 41 source-only, 30 specified); `pz-protocol` codecs round-trip all captures; `pz-net` the RakNet-compatible
transport, login, chunk and detail streams, server host with a replay stub that a vanilla client joins and stays in, the client session that logs into a stock server and plays its own player, the account book.

- [ ] net.research.zombie-packets: packets 48 and 49 bodies (`net.packet.048`, `.049` unspecified) (RG-62)
- [ ] net.research.voice: voice chat (`mp.world.009`) (RG-63)
- [~] net.research.source-only: 12 replication rows, 7 `mp.people`, 7 `mp.*` and 53 packet rows are source-only (RG-64)
- [~] net.impl.server: a server that runs the simulation for real and replicates it (to-playable item 20: the replay stub holds recorded content; no world behind it)
- [ ] net.impl.features: chat, factions, safehouses, PvP, admin tools, the 76 console commands, anti-cheat, simulation ownership, the server's periodic saves and backups (`mp.persist.007`, `.010` source-only)
- [ ] net.impl.steam: Steam integration (roadmap 7.4: friends, workshop downloads, rich presence, achievements: see PM-4)
- [~] net.drawing: remote players, zombies and vehicles of other clients are not drawn
- [ ] net.sound: voice, vehicle network sound
- [~] net.ui: chat window, player list, admin panels, server list are shipped Lua; engine names are placeholders
- [x] net.net.codecs: the codecs (228 of 307 packet rows verified)
- [~] net.save: server persistence rules specified (`server-persistence.md`), not built

## 1.25 Lua API and mods (`lua`)

Have: `spec/lua-api/*.md`, `spec/lua-bridge`, `spec/lua-vm/*.md`, ledger `lua.tsv` (40: 21 implemented, 19 specified); the VM (patched LuaJIT, 47 clean patches plus one ported) passes the probe battery; the host boots the shipped
shared, server and client Lua; `pz-lua-classes` has 171 class files (about 570 methods) over placeholders for the other of the 1,044 classes and 850 global functions; the 267 events are registered; `libs/content` reads
mod folders; spec `mods/load-rules.md`.

- [ ] lua.research.signatures: argument counts and kinds of the exposed methods (`lua.api.signatures.002`, unspecified; about 22,700 declared public methods) (RG-65)
- [ ] lua.research.events: each event's arguments, firing time and handler order (`lua.api.events.002`; 267 events, 175 subscribed by shipped Lua) (RG-66)
- [ ] lua.research.differential: the same shipped pure Lua functions give the same answers on both runtimes (`lua.api.differential.001`; 18,552 functions) (RG-67)
- [ ] lua.sweep.probes: replay every oracle probe in our engine and diff against its stock golden (875 `.lua` files under `tests/oracle`, `tools/oracle_mod`, `tools/oracle`; 48 golden folders): inventory first (DONE 2026-11-12, `docs/parity/probe-inventory.md`: 814 probes under `tests/oracle`, 52 runnable today, 473 after engine names, 87 need a client, 202 without a usable golden), then the sweep with a per-probe verdict (pass, differ, errored: engine name missing, skipped: needs a client or world) and a baseline gate (plan: `docs/plans/lua-sweeps.md`, tasks SW1, SW2)
- [ ] lua.sweep.scripts: run the shipped Lua scripts themselves (entry points with fixed inputs, seed, clock, sandbox set, a small world fixture) on both runtimes and diff the outputs by file and by engine name involved (plan: `docs/plans/lua-sweeps.md`, task SW3; extends RG-67)
- [~] lua.impl.classes: the classes the menu and the sim cases call; the gameplay classes (characters, world objects, vehicles, animals, climate, global objects, radio, map) are placeholders; hot reload is task DB-1
- [ ] lua.impl.mods: mod manager, load order, mod options (the shipped Lua's `PZAPI`), world and item mod data (`ModData`), mod-provided maps and languages
- [-] lua.drawing: see ui
- [~] lua.sound: the sound surface is built
- [-] lua.ui: see ui
- [~] lua.net: the Lua command channel codecs are verified; the server module commands are not
- [-] lua.save: mod data is in the object records

## 1.26 Saves (`save`)

Have: `spec/save/*.md`, ledger `save.tsv` (24: 21 verified, 2 specified, 1 unspecified); `pz-save` reads and writes chunk files, items, the dictionary, bodies, mannequins, all 31 object classes, hutch animals, player rows and vehicle rows (4,416 chunk files byte-identical); `pz-persistence` writes the world's dirty chunks.

- [ ] save.research.world-load: whether the stock server loads a world our code wrote and shows the same world (`save.world.load.001`, unspecified, HB-42: needs one stock server run) (RG-68)
- [ ] save.research.layout: the single-player layout (`save.layout.001`), `map_meta`, `map_zone`, `zpop` bodies, live animal records, entity components, the climate and global object files (RG-69)
- [~] save.impl.chunks: chunks are written; the live player, vehicles, global objects, climate, map knowledge, the calendar are not written or read by the live game
- [-] save.drawing: none
- [-] save.sound: none
- [ ] save.ui: the load screen's save list, thumbnails, delete, backups
- [~] save.net: server persistence (PS rules)
- [x] save.format: round trip

## 1.27 Debug mode (`debug`)

Have: `spec/ui/debug-mode.md` (DB1 to DB131), `debug-options.tsv` (344 options), rows `ui.debug.*` (48: 14 verified, 31 specified, 3 unspecified), extension rows D234 and D235; queue tasks DB-1 to DB-9; today `getDebug()` is hard wired false.

- [~] debug.research.open: the Lua debugger, nine editor screens and the immediate-mode layer are large and ranked last (`ui.debug.screens.004`, `ui.debug.imgui.001`, `ui.debug.editors.001`); `ui.debug.tree.001` needs one more stock run (RG-70)
- [ ] debug.impl.engine: the flag, the registry of 344 options, the reflection helpers, hot reload, the renderer toggles, teleport and set time (DB-1 to DB-8)
- [ ] debug.drawing: the overlays (DB-7, `ui.debug.ext.001`)
- [-] debug.sound: none
- [ ] debug.ui: the shipped debug menu works on the Lua UI when the engine names exist
- [-] debug.net: none
- [-] debug.save: `debug-options.ini` is a file of the registry (DB-3)

---

# Section 2: Possibly missed. Not on any list

Stock features with no ledger row, no queue task and no step in `to-playable.md` or the roadmap. Sources: the install's public structure (class A), the game's feature list (class C, from memory, a pointer only) and the discovery listing (class E, recorded). "On a list" below means a row or a task; a feature that only appears in a save format or a packet row counts as not on a list. Size: S under a week of one agent, M a few weeks, L months; the count of Lua files in the install is given where it measures the engine API a gap needs. Each has one queue line (`PM-n`).

| # | Feature | Why it matters | Where in the stock | Size | On a list? |
|---|---|---|---|---|---|
| PM-1 | Procedural world generation: biomes, veins, roads, prefab structures and blending for zones flagged for it | Chunks inside those zones (131 stock polygons, more in mods) hold generated content; our world would build them from the map alone, so the pictures may differ (not measured on the stock maps) and `worldgen` (a server command) has no effect | `media/lua/server/WorldGen` (133 Lua files), zone data, the map files; engine package of about 50 files | L | zone polygons read as data only (`map-extras.md`) |
| PM-2 | Challenge mode: 4 scripted challenges with their own maps, rules and start | A main menu button; challenge screens and the scripted start; the event row exists, no behaviour | `media/lua/client/Challenge` (5 files), `media/maps/challengemaps`, 4 videos | M | `ui.events.OnChallengeQuery.001` only |
| PM-3 | Tutorial: a scripted map and step machine that takes control of the UI | New players start here; the UI has a "tutorial holds control" rule | `media/lua/client/Tutorial` (6 files + UI), `media/maps/Tutorial` | M | `ui.tree.control.001` source-only |
| PM-4 | Achievements, statistics and Steam stat counters; the death screen's survival summary | Visible after death and in Steam; the statistics packet 186 has a codec only | engine statistics package (7 files), the death UI | S | `net.packet.186.statistics` |
| PM-5 | Corpses as objects: carry, drag, throw over a fence or through a window, put into a container, burn, bury and fill a grave, rot and decay, reanimation timing | A daily action in the stock; 9 timed-action files and a drag Lua; only the save record and two packets are listed | `media/lua/shared/TimedActions` (burn, bury, grab, drop, throw files), `BodyDragging`, the dead-body object | M | save record and `mp.bodies.*` only |
| PM-6 | Digging and ground covers: pick axe, trowel, graves, removing grass, bushes, brick and ground-cover pick-up, scything | Tools and resources of the survival loop | `media/lua/client/Mining`, timed actions for grass, bush, ground cover, scythe | S | none |
| PM-7 | Tree chopping, tree health and falling, wood gathering | Main source of wood; trees are drawn and faded, never damaged | tree object, chop timed action, trait `axeman` row only for the speed | S | none |
| PM-8 | Vehicle mechanics around the physics: alarms, lightbars and sirens, trailers and towing, hot-wiring, fuel pumps and gas stations, dashboards, engine rpm | Half of what a driver sees; the physics and parts rows do not cover them | 29 client and 7 server vehicle Lua files, the vehicle package of 42 files | M | `sim.vehicles.*` covers engine, battery, locks, containers only |
| PM-9 | World object kinds with their own behaviour: stove and oven, fireplace, barbecue and propane, clothes washer, dryer and combined unit, jukebox, car battery charger, wheelie bin, compost, mannequin, light fixtures and candles | Base building and survival; each is only a save class and a sync row | iso objects package, 20 timed actions (BBQ, washer, charger, compost, lanterns), `media/lua/shared/Moveables` | M | save and packet rows only |
| PM-10 | Explosives and thrown fire: molotov, pipe bomb, aerosol bomb, noise maker, flares and the flare gun | Combat and base defence; noise and fire interplay | molotov object, flare effects, `FireFighting` server Lua, world flares | S | `render.lighting.sky.008` only |
| PM-11 | Fire fighting: extinguisher and its sound, burnt tile restore, ashes | Part of the fire loop | `media/lua/server/FireFighting` (2 files), put-out and clear-ash timed actions | S | none (`fire.md` mentions) |
| PM-12 | Camping: tents, campfires, sleeping bags, the camp kit, the camp fire light | Shelter in the survival loop; 17 Lua files | `media/lua/*/Camping` (3 client, 7 server, 7 shared) | M | none |
| PM-13 | Hair, beard, make-up and dye as player actions: cutting, trimming, dyeing, applying make-up, bathing and drying, graffiti cleaning | Appearance changes visible in the world | timed actions (cut hair, dye, trim beard, make-up, wash, dry) | S | make-up drawing only (`anim.materials.makeup.*`) |
| PM-14 | Medical actions beyond the body rules: herbal poultices (comfrey, garlic, plantain), disinfect, stitch, splint, bandage cleaning and washing, pills, burn cleaning | The medicine loop; the shipped Lua needs the body API | 10 timed actions | S | `sim.body.treatment.001` partial |
| PM-15 | Clothes: repair with patches, wringing, washing, drying, sheets and curtains, bag and backpack handling, tailoring | Clothing is half the loot economy | timed actions (repair clothing, wash, wring, patch, bag) | S | `sim.clothing.*` rules only |
| PM-16 | Fitness exercises and the fitness UI; reading books; writing and the journal | Skill progression | `ISFitnessAction`, read and write actions | S | `sim.skills.*` rules; the actions none |
| PM-17 | Sheet rope, window and door forcing, lock picking, padlocks with codes, key rings, alarm clocks, smashing windows | Break-in and escape | timed actions (padlock, force, rope) | S | interaction rows partly |
| PM-18 | Seating and sleeping furniture: sit on chairs, the bed quality and the sleeping bag | The sleep loop and comfort | `media/seating.txt`, tile geometry, get-on-bed action | S | `data.tiles.companion.001`; states source-only |
| PM-19 | Rain collectors, water purification, bottle filling, wells and pumps (plumbed fixtures) | Water supply after the shut-off | rain barrel Lua (5 files), fluids (9 files) | S | `sim.world.water.001` partial |
| PM-20 | The sleeping nightmare event, the AI director's meta events (gunshots, helicopter, alarms) as scheduled behaviour | World pacing: the helicopter and noise events | metazone Lua (3), server meta package, `sim.sandbox.events.001` options only | S | `sim.player.states.sleep.event` source-only; options only |
| PM-21 | Safehouse claims, non-PvP zones, the faction and trade UI, the admin support tickets | Server features; packets verified, behaviour only partly | `mp.*` rows; shipped Lua UI | M | mostly on the multiplayer list |
| PM-22 | Mod options, mod manager, workshop item handling, mod-provided maps and sandbox presets | Mods are a project goal; today only the data layer reads mod folders | `media/lua/client/PZAPI` (20 files), `docs/design/mods.md` | M | `mods/load-rules.md` (data) |
| PM-23 | The animal tracks, hunting and trapping animals, butchering, dung and carcass use | A loop of the new animal system | animal tracks package, butchering timed actions | M | `sim.trapping.catch.001` unspecified |
| PM-24 | The skill books, recipe research and the learn-by-doing XP of crafting (`ISResearchRecipe`) | Progression | `sim.skills.recipes.001` unspecified | S | listed as unspecified |
| PM-25 | The loading screen tips, the Bink intro videos, the main menu lightning and the logo state | First impression; U6 covers some | `media/videos`, boot flow | S | `boot-and-flow.md` (spec), U6 queued |
| PM-26 | Photo and map items: annotated maps, map items in the inventory, the scrapbook of stash maps | Exploration | map items, stash descriptions (11 files) | S | `map.symbols.stash.001` source-only |
| PM-27 | Profanity filter for names and chat; text filters on servers | Server and name entry | `media/profanity`, data format row only | S | `data.misc.formats.001` (format) |
| PM-28 | Creative-mode rectangles and the editor gizmos (polygon editor, 3D scene editor) | Debug and modding tools | gizmo package, creative package | S | `ui.debug.screens.*` partly |
| PM-29 | Cheats and god mode beyond the debug panel (admin cheat flags, the Cheats window setters) | Admin play | `ui.debug.*` rows | S | DB-6 queued |
| PM-30 | The per-player split screen (up to four local players), the per-player camera, UI and audio | Co-op | `render.cutout.splitscreen.001` unspecified, 4 UI roots | L | `splitscreen` row only |
| PM-31 | Hearing protection, night vision goggles, sunglasses effects on vision and sound | Gear that changes senses | trait and vision specs mention | S | none |
| PM-32 | Weapon upgrades and parts: scopes, slings, magazines, ejecting, loading rounds, repair of weapons | Firearm play | timed actions (upgrade, rack, magazine) | M | `sim.combat.jam.*` only |

Dropped candidates (checked and found on a list): the survival guide (`ui.core.guide.001` verified), the sleeping event (`sim.player.states.sleep.event`), the basements (done in the world builder), foraging and fishing (1.12), the radio and TV (1.16), body dragging inside the player states (the state rows exist; the corpse object is PM-5).

---

# Counts per area

Three views. None is a percentage of parity (`docs/parity/ledger.md`: count rows by status, do not report a percentage).

**A. The checklist lines of section 1** (counted from the checkbox lines of this file; `[-]` lines are facets the feature does not have). The lines name gaps and partial pieces, so the `research` facet has no `[x]` line here: what is researched and verified is in view B.

| Area (blocks) | Lines | Done `[x]` | Partial `[~]` | Missing `[ ]` | Not applicable `[-]` |
|---|---|---|---|---|---|
| Zombies and fight | 27 | 2 | 6 | 16 | 3 |
| Player and character | 41 | 1 | 19 | 14 | 7 |
| Items, loot, crafting | 30 | 1 | 10 | 13 | 6 |
| World systems | 51 | 2 | 16 | 30 | 3 |
| Animals, vehicles, radio | 32 | 0 | 8 | 24 | 0 |
| Rendering | 26 | 0 | 10 | 8 | 8 |
| UI, map, debug | 26 | 1 | 6 | 15 | 4 |
| Audio | 9 | 1 | 2 | 4 | 2 |
| Multiplayer and net | 11 | 1 | 5 | 5 | 0 |
| Lua and mods | 10 | 0 | 3 | 4 | 3 |
| Saves | 8 | 1 | 2 | 3 | 2 |
| **All** | **271** | **10** | **87** | **136** | **38** |

By facet (all blocks):

| Facet | Done | Partial | Missing | Not applicable |
|---|---|---|---|---|
| research | 0 | 25 | 52 | 0 |
| impl | 7 | 12 | 41 | 0 |
| drawing | 0 | 6 | 14 | 8 |
| sound | 0 | 2 | 13 | 11 |
| ui | 0 | 8 | 12 | 6 |
| net | 1 | 19 | 1 | 6 |
| save | 1 | 15 | 3 | 7 |

**B. Ledger rows by research status** (`spec/ledger/*.tsv`, mapped by id prefix to the same areas; the status describes the research, not the code). `source-only` rows were read from the original and not yet observed.

| Area | Rows | verified | implemented | specified | source-only | partial | unspecified | open |
|---|---|---|---|---|---|---|---|---|
| Zombies and fight | 42 | 9 | 9 | 13 | 0 | 6 | 5 | 0 |
| Player and character | 414 | 180 | 1 | 107 | 115 | 6 | 5 | 0 |
| Items, loot, crafting | 148 | 103 | 9 | 20 | 0 | 9 | 6 | 1 |
| World systems | 65 | 20 | 0 | 28 | 0 | 11 | 5 | 1 |
| Animals, vehicles, radio | 46 | 7 | 0 | 26 | 5 | 1 | 7 | 0 |
| Rendering | 379 | 128 | 62 | 90 | 75 | 2 | 22 | 0 |
| UI, map, debug | 792 | 342 | 49 | 89 | 307 | 0 | 5 | 0 |
| Audio | 32 | 4 | 9 | 6 | 0 | 0 | 13 | 0 |
| Multiplayer and net | 585 | 413 | 15 | 60 | 94 | 0 | 3 | 0 |
| Lua and mods | 46 | 0 | 21 | 22 | 0 | 0 | 3 | 0 |
| Saves | 24 | 21 | 0 | 2 | 0 | 0 | 1 | 0 |
| Other (harness, constants) | 7 | 0 | 0 | 7 | 0 | 0 | 0 | 0 |
| **All** | **2580** | **1227** | **175** | **470** | **596** | **35** | **75** | **2** |

**C. Section 2 and the queue.** 32 features not on any list (PM-1 to PM-32: S 20, M 10, L 2); 70 research items in section 1 (RG-1 to RG-70); one queue line each at the end of `agent-queue.md`.

Other measures quoted above: 171 hand-written Lua class files (about 570 methods) of 1,044 classes and 1,664 engine names called by the stock UI; 22 `render` rows `unspecified`; 596 `source-only` rows of 2,580; the fitted-constants audit lists 37 + 36 + 8 groups (`docs/parity/fitted-constants.md`); 15 rows are `ported` (`docs/plans/pre-release-replacement.md`).

---

# Dependencies and the critical path (as they fall out of the gaps)

Only what the gaps above show; the order of work stays `to-playable.md`.

- Most gaps in 1.3 to 1.15 need the same four pieces first: (1) a live world with a played character that loads and saves (1.3, 1.26), (2) the timed-action engine half and the interaction decision (1.3, 1.7), (3) the Lua gameplay class set (1.25: about 570 of 1,664 engine names), (4) the game HUD widgets (1.22). Without them the shipped Lua for farming, medicine, crafting, building and vehicles cannot run, so no feature there can be checked in play.
- Drawing gaps follow the same pieces: zombies, corpses, items, vehicles and animals need a live world of entities (1.17, 1.18); weather needs the climate model first (1.13).
- The research gaps that block implementation tasks already queued: zombie states (RG-2) for zombies in play; player states (RG-8) and the interaction decision for the player; the physics engine choice (RG-39) for every vehicle task; the weather draw (RG-33) for a lit rainy day; the corpse object (PM-5) for deaths.
- Audio and net are late by design (audio is a pass; replication needs the world); both wait on the same live world.
- Parallel to everything: the fitted-constants replacements and the 15 `ported` rows (`pre-release-replacement.md`) do not depend on features but gate any release.
- Not blocked by the above and can start now: sandbox and trait readers (SO-*, TR-*), loot fill (LS-1 to LS-3), debug registry (DB-1 to DB-3), the map readers, the research items marked RG with no client need (RG-5, RG-6, RG-17, RG-20 to RG-23, RG-28 to RG-31, RG-41 to RG-43, RG-51, RG-65 to RG-67, PM-1, PM-2, PM-4, PM-6, PM-7).
