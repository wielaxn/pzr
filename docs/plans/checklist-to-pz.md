# Checklist to Project Zomboid: what is missing (gap list, not a roadmap)

**Updated 2026-11-15 (path follower line player.impl.interact, items.ui.inventory) and for the weather lines (1.13: spec writer, then the implementer of tasks W1 to W4; the other lines as of 2026-11-14)**; **Updated 2026-11-14** (role: spec writer, docs only; from the roadmap log, the queue status paragraphs, the registries and the ledger statuses of 2026-11-12 to 2026-11-14; no code read, no stock run). What moved: the live world behind Play (S0.1 to S0.6), the item and container engine half (S1), the timed action engine half (S2.1 to S2.3, S2.6), world containers and floor items (S3.1 to S3.4), the loot rolls and first fill (LS-1), traversal (TRV1, TRV2, TRV5, TRV6), the climate manager, version profiles for the Lua classes (VER-API), the memory work (MEM1 to MEM9b), the bone log and the arm cosmetic fix, the command line and the logging crate. A line changed by that work carries the date `2026-11-14` or `2026-11-12`; every other line is as written on 2026-11-11 and was not re-read against the code. Counts that could not be derived again from the files say "not re-measured since" a date. As of 2026-11-15 the interact key and door toggle (S4a.1, S4a.2), the window states (S4a.3) and the loot item state (LS-2) are built and counted in [milestones](milestones.md); this page's lines for them are not re-read since 2026-11-14. In progress 2026-11-15 and not counted: INV-STACK, KEYRING-3, TRASH-TAKE, INV-LOCK. The allocator default is done since 2026-11-15 (MEM9c and MEM9d: the client runs on jemalloc with no decay and a purge of its free pages at load and drop moments; [allocators](../performance/allocators.md)), not counted as a feature line here. **Rule: a task that finishes updates the lines it changes here and in [milestones](milestones.md), in the same change, with the date** (`agent-queue.md`, "Standing gates for every task").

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
- [~] zombies.research.states: every state beyond the chase: wander, idle, sitting, lying and fake dead, getting up, the crawler transition, burning, falling, reanimation (about 79 state classes counted in the original). 2026-11-17 (LEDGER-THIN-AREAS): 53 rows `zombie.*` in `spec/ledger/zombies.tsv` and a source-read catalogue `spec/sim/zombie-catalogue.md` (ZC1 to ZC41: attack, crawlers, fake dead, eating, wander, trampling, vehicles, rot); every number in it is source only, no stock run yet (queue "Zombie catalogue runs") (RG-2) 2026-11-17 (ZC-RUN-1 to 3, harness author, stock client): attack range, wall and door, held-down player, slow factor, the bite update, crawler and vehicle-hit shares and the sight cut-off at options 1 and 3 are measured (`spec/sim/zombie-catalogue.md` "Oracle runs"; 2026-11-18: the older run sees a tail at 22 and 30 squares, so the build holds the older share law and no cut-off, QUESTIONS verify.all.001); fake dead, eating a body and idle wander did not reproduce on script-made zombies and stay open.
- [ ] zombies.research.ownership: who decides that a zombie hears a sound in multiplayer (`sim.noise.ownership.001`, unspecified) (RG-3)
- [x] zombies.impl.chase: hearing, sight, reaction timing, route following, crossings, thumps, population, respawn; 2026-11-12: the session makes the start population from the sandbox options with the zombie-free start (S0.6; the slice's new-game default is no zombies, D350, the stock's count 4 gives the stock's population)
- [~] zombies.impl.attack: 2026-11-17 ZOMBIE-ATTACK, debug game only: an active zombie attacks at the measured range (0.683, 0.631, 1.001), the bite lands 33 updates later as an event (no wound, TR-5), walls, closed doors and a player on the floor stop it, shove rules and a sprinter's slow factor are built on markers the player does not carry yet, a weapon hit flags 1 in 30 as a future crawler; bites that wound, infection, crowds, drag-down and the population's attacks are open
- [~] zombies.impl.wander: wandering, idling, sitting, fake dead, getting up (2026-11-17 ZOMBIE-MOVE: idle wandering built behind the `Wanderer` marker with the catalogue's source-only numbers for the debug game's active zombies, D1520; sitting, fake dead, getting up after a crawl and reanimation not built; the population's zombies do not wander)
- [ ] zombies.impl.infection: infection by a bite, the mortality option, reanimation of a corpse (`sim.body.infection.001` partial, `mp.bodies.002` source-only)
- [ ] zombies.impl.vehicles: zombies hit by vehicles, zombies attacking vehicles, crawling under vehicles (sandbox `CrawlUnderVehicle`, SO-3)
- [~] zombies.drawing.zombie: the population's zombies are not drawn; the zombies a tester places in a game started with `-debug` are drawn in the live window (outfit on a rot-stage skin, simulated idle, stagger, fall and lying poses, shadow, every zoom; 2026-11-17 ZOMBIE-TESTBED-LIVE, D1513, D1514); 2026-11-17 ZOMBIE-MOVE: an active zombie is drawn walking with the walk node of its walk type; the lunge, attack, thump and climb nodes, hair by the outfit's chances and the seen rule are open (task M9) 2026-11-18: a debug game's zombies are drawn in one depth order with the played body and are left out where the player cannot see them (source-only rule CO-M1 to CO-M3, hidden at once, D1557; no stock picture yet).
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
- [~] fight.research.shove: shoving and stomping (`sim.combat.shove.001`, unspecified; about 20 hand cases) (RG-5); 2026-11-17: the weapon side (shove and stomp nodes, hit list size, stomp damage, spiked armour) is `spec/sim/weapon-melee.md` WM3, WM7, WM11 (source only); the zombie side stays open (DEP-Z)
- [~] fight.research.durability: weapon wear and breaking (`sim.combat.durability.001`; 409 weapons) (RG-6); 2026-11-17: specified from source in `spec/sim/weapon-wear.md` (WW1 to WW14, rows `weapon.wear.*`, `weapon.repair.*`, `weapon.parts.*`), probes WPN-PROBE-WEAR-1 and 2 queued
- [ ] fight.research.firearm-aim: the aimed-shot ray and capsule query is a native subsystem (`sim.player.combat.firearm.aim.001`, unspecified) (RG-7)
- [~] fight.research.explosives: thrown weapons, molotov, pipe bombs, traps that explode, bullet impact on objects (see PM-10); 2026-11-17: thrown items researched from source in `spec/sim/weapon-thrown.md` (WT1 to WT10, rows `weapon.thrown.*`; no flares or flare gun exist in this build; bullet impact on objects is not covered), probe WPN-PROBE-THROW-1 queued
- [x] fight.impl.numbers: damage, critical, jam, swing, weapon level as functions (no system calls them: the player does not attack)
- [ ] fight.impl.attack: the player's attack system (start, hit list, apply to zombie, apply to player, noise of a swing or shot), shove, stomp, reload, rack, magazine handling (the shipped Lua timed actions need the engine half, items 1.6); 2026-11-17: the task list WPN-1 to WPN-16 (equip, melee, guns, thrown, wear) with gates is in `agent-queue.md` "SPEC-WEAPONS"; owner order: weapons before the zombies, body, death and health-panel chain; 2026-11-17 WPN-1 done (the item surface of a weapon: damage, reach, ammunition, chamber, spent cases, fire mode, sharpness, head condition, parts as Lua getters and setters, checked on the 22 guns, 5 melee and 3 thrown items); 2026-11-17 WPN-2 done (the `Weapon` type with its ten values, `rangedWeapon`, the hand masks and the punch flags follow the hands: 21 of 21 stock states, and the typed stances' idle, walk and sprint clips play); 2026-11-17 stock probes (equip menu and queue, swing timing, reload counts, hand leaving) are measured: `spec/QUESTIONS.md` "WPN-PROBES"; the attack itself is not built 2026-11-18 (harness author, WPN-PROBES-2): the stock probes GUN-1, GUN-2, GUN-3, MELEE-1, MELEE-2, the traversal drops and the bag menu trace have run: aim and recoil delay and noise equal the specs; melee reach, shove edge, delays, kinds, damage by level and arm pain measured; the aimed shot's hit table measured with an unexplained hard per-gun reach (WPN-12 to WPN-16 need the owner's choice, queue `WPN-PROBES-2 status`); the spec's sprint-vault drop is wrong (WPN-4c); `weapon.gun.aimdelay.001`, `recoil.001`, `noise.001`, `weapon.melee.delay.001` are spec-verified.
- [ ] fight.impl.wounds: (2026-11-17 ZOMBIE-ATTACK: a zombie's bite now lands as an event 33 updates after its attack starts, but the played character has no damage path yet, so no wound is made: TR-5) the three-threshold wound draw with side, attackers, weapon skill and `RearVulnerability` (task SO-2; `zombie_wound.rs` is the rear case only)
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
direction, gait, speed from clip travel and the start-up curves, turning, collision, character separation, aiming; since 2026-11-14 the fence vault, the height above the level, falls, landing and stairs), `pz-animation`
(98 player states are specified; the traversal states run since TRV1), the camera plugin (follows the height since 2026-11-14), the connected client plays its own player (2026-11-08), the played character is made from the creation screens (S0.3, 2026-11-12). Ledger counts of this block (315 rows) not re-measured since 2026-11-11; `sim.player.traversal.*` and `sim.player.timedaction.*` rows were added and set to specified or verified by TRV0 and S2 (2026-11-12).

- [~] player.research.states: 21 of 29 state rows were source-only on 2026-11-11; the traversal states (vault, window, ladder, rope, falls, stairs, knocked down, get-up) were measured on the stock by TRV0 (2026-11-12, `spec/sim/player-traversal.md` TV1 to TV44; open: the tall fence's success path, the severe fall's knock-down, a rope capture, stairs going up with a run-up); sleep, sit and the rest stay source-only (RG-8, partly done)
- [~] player.research.shelter: the sneak shelter table of 95 tiles (`sim.player.stealth.shelter.001`, unspecified; the table is class E and cannot be committed: an oracle must rebuild it) (RG-9)
- [~] player.research.client: sneak speed and the remaining player and camera stock-client sessions the specs wait on (`to-playable.md`, "Research still missing") (RG-10)
- [x] player.impl.locomotion: walk, run, sprint, sneak, turning, start-up curves, collision, separation; 2026-11-17: tables, counters and desks (50 walks from every side beside fences and windows) equal the stock's after OB16, the low-fence flag of a square dropped where a wall stands on its edge (also the medical chair); 2026-11-15: shuttered windows, window states and porch posts equal the stock's walks (`spec/sim/object-collision.md` SH1 to SH6, 114 walks), the owner's phase-through report open (`sim.player.collide.shutter.front.001`); 2026-11-16 (turning audit, `docs/parity/turning-audit.md`): turning is equal to the stock on 560 scripts (hard-turn births 2,749 against 2,708) but NOT in the locked states (ours turns while knocked down, getting up or climbing: `LOCO-FALL-TURN-LOCK`), a character at heavy-load level 2 sprints where the stock runs (`LOCO-SPRINT-LOAD2`), no low sneak next to an obstacle (`LOCO-SNEAKLOW`); line stays [x] for the gaits and turns, the differences are queued; 2026-11-16 (matrix fixes LM4, WS2, WS1): the place is a 32-bit float pair as the stock keeps it, so the steady speed depends on the key direction as the stock's does (matrix 622 to 740 matches of 914), the sand and wet-ground terms of the speed variables are read from the square of the previous update for the played player (the 7 sand scenarios match), the matrix lists a wounded stock character apart (`stock state differs`, 59); zombies and animals keep a 64-bit place (`sim.player.loco.move.place.others.001`), the way up the hall's stairs is 26 spacings in the stock and 28 in ours (`sim.player.stairs.up.step.001`); 2026-11-16 (fall and get-up key rules, `docs/parity/turning-audit.md` section 8): turning is now locked while knocked down, getting up or lying (PL-T7; `LOCO-FALL-TURN-LOCK` done), a sprint at heavy-load level 2 runs (PL-G4a; `LOCO-SPRINT-LOAD2` done), a sprint into a tall metal fence does not knock down (`LOCO-WALLHIT-METAL` done); the low sneak next to an obstacle stays open (`LOCO-SNEAKLOW`); 2026-11-18: an over-encumbered start from standing has no start clip (the animation variable `isOverEncumbered` is set from the carried weight), so the loaded run is flat at its speed from the sixth update as in the stock (ld2 rows within 0.02 tiles a second) and not a climb to the unloaded run speed (owner report: faster as a sprint after a window, then slower)
- [~] player.impl.interact: the timed-action engine half is built (S2.1 to S2.3, S2.6, 2026-11-14: action stack and clock, the character's variables and animation calls, the stop-on-input rule PJ5); **the player's path follower and the walk actions are built (2026-11-15: the shipped walk-to action ends in the live game by the stock's timeline, arrival and door rule, PL-P2 to PL-P7; 2026-11-16: an open window on the route is climbed through (D1171); open: locked doors, shut windows and fences on a route, strafe of a very short walk, routes over stairs, the other `pathTo*` calls)**; decide-interact: the interact key and the hook (S4a.1), the door toggle (S4a.2) and the window states with their animation (S4a.3, 2026-11-15: tap and hold open and shut a window, the shipped action runs, the struggle at a locked window) are built; curtains, force open, seats, hops and climbs (S4a.4 to S4a.7, TRV3) are not
- [~] player.impl.traversal: 2026-11-16 (TRV3): the climb through a window is built and equals the stock's in 11 per-update comparisons (83 or 84 updates in the state, 0.015 tile): by the E key (hold at an open or smashed window, tap at one with the glass out), by the menu entry and by the walk action across an open window; the glass cut, the outcomes obstacle, fall and rope and the interruptions are not built (D1170); 2026-11-16: a vault's trip is followed by the scramble get-up (37 updates with a key held, 69 with none, its travel 1.0 / 0.66 / 0.36 tiles as the stock's) and a key held through it goes on as run or sprint, with no release needed (stock measured in 12 trips; gate `animation/tests/trip_keys.rs`; QUESTIONS `sim.player.getup.scramble.tie.001`); 2026-11-16: the way off the top of every stairs works as in the stock (a step towards the high end is tested on the level above; the climb used to stop at the top; gate `pz-player` `stairs_real_map`; spec rule open, QUESTIONS `sim.player.stairs.top.001`); built 2026-11-12 to 2026-11-14: the 14 states and 41 variables (TRV1), the fence vault from a run or sprint (TRV2), stairs, falls, landing, get-up and the sprint into a wall (TRV5, TRV6); not built: the fence hop by the interact key, the frame, low wall and tall wall climbs (TRV3), ladders and ropes (TRV4), wall climb, vehicle entry and exit 2026-11-16, VFD: vault and stumble pictures stock against ours at update-matched frames (`tools/parity/player_motion/vault_fall_diff.py`, `.local/engine/vault_fall_diff/`): clip times equal, character box within 1 to 10 pixels at the chain-link fence; the wooden fence is not taken.; 2026-11-16 (turning audit): the fall, knock-down, get-up, stumble and wall-hit lengths of 150 stock trials with changing keys equal ours within 2 updates except the knock-down after a release and press (81 against 53), the sprint get-up (115 against 141), the swap and loaded run get-ups (28 or 29 against 37) and the sprint into a tall metal fence (ours falls, the stock does not); the stock freezes the facing in the locked states, ours does not; sit and lie get-ups are not built (`docs/parity/turning-audit.md` 3, queue LOCO-ENCUMBERED status); 2026-11-16 (fall and get-up key rules): a vault's stumble is the same 37-update get-up for every key set, the facing, body and gait variables are frozen while down (63 stock stumbles, `animation/tests/stumble_get_up_keys.rs`), the knock-down after a release and press is 81 as the stock's (`fall_keys.rs`), tall metal fences do not knock a sprinter down; still open: the sprint get-up of a fresh game (stock 115, ours 141) and the scramble 28 or 29 against 37, decided by a flag the stock sets once (QUESTIONS `sim.player.getup.variant.001`), the climb one update short (`sim.player.vault.climb.001`)
- [~] player.impl.stealth: noise made by the player (footsteps, `sim.noise.footsteps.001`), sneaking effect on zombies, shelter (2026-11-17 ZOMBIE-MOVE: the player's footsteps are posted as sounds in the debug game by gait, D1523, and active zombies hear them; shouts, shots and other makers, the trait and shoe changes of the radius, shelter not built)
- [x] player.impl.creation: a new character from the creation screens (S0.3, 2026-11-12): skills and levels, traits, weight, recipes, the worn clothes, the items the shipped start Lua hands out; the stock's four starts' rows and the 131 creation rows equal; `sim.characters.start.001` and `sim.professions.start.001` are specified; fitted: the recipe rule of a level (D302, no hold-out); left in the queue "S0.3 done": the house key, decals, blood and dirt of the look, the Lua's character not simulated after the start (owner decision)
- [ ] player.impl.sleep: bed, rest, sleep events (source-only), waking, sitting on the ground
- [~] player.drawing.pose: the clothed player walks, aims, vaults low fences, falls, lands and gets up and is drawn at its real height on stairs and in a fall (2026-11-14); the window climb plays its clips (2026-11-16, picture check in the queue paragraph "TRV3 status"); no pose for wall, ladder or rope climbing, sitting, sleeping, dying, hit reactions; held items not drawn (M8); a bone log of the played game and a cosmetic fix for the aim arms (off in faithful, Q339) exist (2026-11-12, 2026-11-14) 2026-11-16, ANIM-HELD: the action animation nodes (288 files, masks, events) and the stance nodes per weapon type are specified (`spec/sim/action-animations.md`, `spec/sim/held-items.md`); the stock has no slow-down while a timed action runs. 2026-11-16, ANIM-HELD task A: the action poses (eat, drink, pills, read, equip, unequip, wear, drop) play on the upper body with the stock's clip, weight ramp and time (`action_tracks_compare.py`) and the real-window pictures agree (iou 0.91 to 0.93); the item in the hand is not drawn (task B).
- [ ] player.sound.footsteps: footsteps, breath, voice (`audio.cat.footsteps.001` unspecified)
- [~] player.ui.hud: creation screens run in the shipped Lua; Play enters the live game (2026-11-12) and the shipped page builder `createPlayerData(0)` runs without a Lua error (2026-11-14) with inert widgets; no game HUD (clock, moodles, health, speed controls, action bar) is drawn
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
- [~] body.impl.sickness: food poisoning and poison from eating are built (S2.6, 2026-11-14); a pill only uses up a dose (D416: what each pill does is `sim.body.pill.effects.001`); infection mortality draw, cold, hangover not built
- [~] body.impl.needs: hunger, thirst, fatigue, stress, boredom, endurance rates are coded; the moodle levels are coded; eating and drinking change the played body (S2.6, 2026-11-14: bite share, nutrition counters, poison, food sickness, alcohol; the stock's eat and drink cases equal); effects of moodles on the body are not wired to a played character
- [ ] body.drawing.moodles: the moodle icons, the 17 body-part health overlay, the blood and dirt on the body (texture composer open: M5)
- [-] body.sound: coughing, groans (see player sound)
- [ ] body.ui.health: moodle panel, health window, character info (the engine-made widgets `MoodlesUI`, `NewHealthPanel`; drawing not examined: `spec/ui/widgets-java.md` "Not examined")
- [-] body.net: part of player sync
- [~] body.save.body: body damage record round-trips in `pz-save`; not loaded into a live character

## 1.5 Traits and professions (`traits`)

Have: `spec/sim/trait-effects.md` (TR0 to TR16, all 97 traits: 31 fully measured, 34 partly, 3 source only, 29 creation or data only), rows
`sim.traits.effects.*` (20 rows: 12 verified, 8 specified), `sim.traits.phobias.001`; `libs/data-characters` registers the 97 names; `pz-actors`
carries a 13-trait flag set and, since 2026-11-12, all 97 traits by identifier on the played character (S0.3); `sim.professions.start.001` and `sim.characters.start.001` were set to specified on 2026-11-12 (`spec/sim/live-start.md`, `spec/ledger/start.tsv`); queue tasks TR-1 to TR-9.

- [~] traits.research.remaining: 3 traits source-only; the source-only rules that need a client or a world actor (endurance cost, noticing, climbing, bumping, vehicle terms, catching a cold) (RG-13)
- [~] traits.research.professions: what a profession gives at the start is specified and measured on the stock's four starts (2026-11-12, `sim.professions.start.001`); the recipe rule of a level is fitted on 131 rows with no hold-out (D302, QUESTIONS `sim.start.autolearn.inventive.001`) (RG-14, mostly done)
- [ ] traits.research.recipes: reading a magazine or item teaches recipes (`sim.skills.recipes.001`; 199 learned-recipe lines) (RG-15)
- [~] traits.impl.set: the played character holds all 97 traits by identifier and applies them at the start (levels, weight, recipes: S0.3, 2026-11-12); the effects of 13 of 97 are in the flag set (TR-1 to TR-9 queued); the XP multiplier of the skill traits is built (S2.6, 2026-11-14)
- [-] traits.drawing: none (trait-driven looks belong to character creation)
- [-] traits.sound: Deaf muting is the audio pass (TR-9)
- [~] traits.ui.creation: the shipped creation screens run in the Lua host and the character they describe is built (S0.3); since 2026-11-15 (CREATE-PREVIEW) the 3D preview is drawn and every control works: gender, hair, beard, voice (8 voices), the random button and names (a new description is random and named, the typed name reaches the key ring and the identity card), the clothing panel, the avatar's turn buttons and animation box (QUESTIONS `ui.create.controls.001`, `ui.create.names.001`; open: the random skin tone, the stock's tints for the picture comparison)
- [-] traits.net: none beyond player sync
- [~] traits.save.traits: traits are stored in the player row; not loaded

## 1.6 Sandbox options (`sandbox`)

Have: `spec/data/sandbox-options.md` and `.tsv` (269 options), `spec/sim/sandbox-effects.md` (SB-*, rows `sim.sandbox.*`: 23, 15 verified, 8
specified: 169 options with a measured effect, 11 Lua or data only, 89 source only of which 14 unreached); the engine reads about 22 to 64 of the 269;
the sandbox options screen runs in the shipped Lua (2026-11-11). Queue tasks SO-1 to SO-9.

- [~] sandbox.research.source-only: 89 options source only (events, firearm penalties, the client-side zombie options, map options, the spawn-time vehicle options: SO-9) (RG-16)
- [~] sandbox.impl.readers: about 22 to 64 of 269 read on 2026-11-11 (not re-measured); since 2026-11-12 the build copies the screens' `SandboxVars` into the options (S0.2, the `SandboxVars` copy rule), the start population reads `Zombies`, `Distribution`, `ZombieConfig.*`, `ZombieLore.*` (S0.6) and the loot fill reads the kind multipliers, `RollsMultiplier`, the removal list and the world-age options (LS-1, 13 variants checked, 2026-11-14)
- [-] sandbox.drawing: none
- [-] sandbox.sound: none
- [~] sandbox.ui.screens: the options screen and the custom sandbox page run on the shipped Lua (2026-11-15: pages, controls, vanilla presets, saved presets as the stock's `Sandbox Presets/<name>.cfg` files, Save and Del, the page equals the stock's picture); the per-option effects are SO-2 to SO-9
- [~] sandbox.net.sync: server options and sandbox sync packets (codecs verified); the join-time copy to clients not built
- [~] sandbox.save.vars: `SandboxVars` file round-trips in the options plugin; a new game writes `map_sand.bin` with the options of the screens and Continue reads it (2026-11-15, S0.7 and S0.8); the server file `Server/<name>_SandboxVars.lua` is written and read by the options object (`saveServerLuaFile`, `loadServerLuaFile`), the solo game writes none (the stock writes none either)

## 1.7 Items, inventory, containers, clothing (`items`)

Have: `sim.items.*` (30 rows: 25 verified, 3 specified, 1 partial, 1 open), `sim.containers.*` (4: 3 verified), `sim.moveables.*` (3),
`sim.clothing.*` (7 rows; ledger audit 2026-11-17: 1 implemented, 2 partial, 4 specified; the defense and condition cases agree with the stock through `sim_clothing_lua`), `sim.player.inventory.*` (7), `sim.inventory.*` (29 rows; 2026-11-17: 23 verified against the S1 and S2 probe goldens, 3 implemented, 2 partial, 1 specified), data kinds (`data.items.*` verified). Code: `pz-items` (weights, containers, the item store, food
aging, drainables, fluids, conditions, loot, weapons; since 2026-11-12 item creation by the script, the container operations and finders, hands, worn and attached lists, the floor and the world item object, containers made from a sprite, dead bodies, eating and drinking, the loot fill), `pz-data-items`, the `ItemContainer`, `InventoryItem` and `IsoObject` Lua classes. The row counts of this block (30 + 4 + 3 + 8 + 7) are not re-measured since 2026-11-11; 19 `sim.inventory.*` rows and 8 `sim.player.timedaction.*` rows were added on 2026-11-12.

- [~] items.research.rows: `sim.items.decay.microwave.001` (open), `sim.moveables.rules.001` (unspecified: who may pick up and place, how long, what happens to contents and connections) (RG-17); `sim.containers.floor.001` was closed to specified on 2026-11-12 (the floor limit of a drop is a Lua rule, measured)
- [~] items.research.clothing: (2026-11-15: the clothing getters of every clothing item equal the stock but the covered parts and two `canBe3DRender` rows, `s1_clothing_getters` 2,822 rows; the worn-clothing tooltip lacks the covered-parts rows, `sim.clothing.coveredparts.001`) wear, holes, patches, dirt and blood as the engine keeps them (`sim.clothing.*` specified, one partial) (RG-18)
- [~] items.research.durability: condition loss of weapons and tools (`sim.combat.durability.001`, see fight); 2026-11-17: weapons are specified in `spec/sim/weapon-wear.md`; tools used outside combat wear by their own actions (not researched)
- [x] items.impl.rules: weights, capacity, accept rules (2026-11-15, KEYRING: the shipped accept functions run on the live Lua path; stock rows `s1_accept` 0 differences), food and fluid values, condition
- [~] items.impl.transfer: the transfer, equip, wear, drop, grab, eat and read actions of the shipped Lua run over the engine in the probe host and in the live game (S1, S2.1 to S2.3, S2.6, S3.3, S3.4, 2026-11-14): constructor rows, `xfer.*`, `equip.*`, `wear.*`, `takeoff.*`, `drop`, `grab` equal the stock's; `s2_actions` is at 4 differences (the stock's pain noise); not built: the end-to-end parts of S2.4 and S2.5, animation events and the hotbar (S2.7), holes and patches, a pointer or menu that starts an action 2026-11-16, ANIM-HELD tasks D and A: the stop-on-walk and stop-on-run rules and the speed during eat, drink, pills, read, equip, unequip, wear and drop equal the stock rows (`action_motion`); the actions' animations play; the events do not yet reach the action Lua (S2.7). 2026-11-17, WPN-3: equip, swap and unequip through the pane menu in the live game equal the stock rows (five cases, the handgun, both-hands and light rules, the wound conditions of the menu); the hotbar, the drops and the hand models are WPN-4 to WPN-6. 2026-11-17, WPN-3 follow-up and WPN-4: 46 stock menus and the bag, floor, generator, corpse and sprayer queues equal the stock's, `setMultiplier` is honoured by the action clock, the hands drop on a hard landing, a sprint stumble and a stumble's knee routine (specified, not measured; flop and death not built), a broken primary weapon leaves the hands when the aim key is held, the shipped `OnBreak` of a bat, knife and hammer leaves the stock's hands; no Unequip entry for a bag yet (`weapon.equip.menu.003`). 2026-11-18 (WPN-4c, WPN-4d): Unequip on a bag in a hand or worn runs the stock's action (`equip_swap.rs`, 16 tests), the hand drops follow the measured fall threshold (1.6, not 1.45), stumble draws and no drop at a sprint-vault landing.
- [~] items.impl.world: dropping, picking up and the floor are built (the world item object, placement, the weight sum, the Ground entry; S3.2 to S3.4, 2026-11-14: five dropped and one grabbed in a live game equal the stock's order and weights); not built: removal after hours (S3.5; `mp.items.005` source-only), the saved floor items of a loaded chunk, the radio object and the corpse body, items in vehicles
- [ ] items.drawing: item sprites on the ground and on surfaces are not drawn (`render.items.*`, `spec/render/items-on-surfaces.md`; see 1.18), inventory icons come with the UI
- [ ] items.sound: item sounds (drop, equip, eat, open) on the audio pass
- [~] items.ui.inventory: the inventory pane, context menus, tooltips, drag and drop are shipped Lua; the shipped loot page builds in the live game and lists the stock's 5 of 5 loot lists (2026-11-14) and `createPlayerData(0)` runs without a Lua error; the pane, loot window and hotbar draw item rows with icons, a pointer drag into the inventory works and a hover shows a name-and-weight tooltip (INV-UI, 2026-11-15; open: tooltip rows per kind, layout helpers, fluid mask); stacks expand, collapse and drag whole, and items come out of street bins, mailboxes and outdoor boxes by drag, double click and Take All; a bag's inside is never filled by looking at it (INV-STACK, TRASH-TAKE, KEYRING-3, 2026-11-15; open: the bin and mailbox overlay sprite names, the context menu's recipe names, a walk to a container beyond two squares: built 2026-11-15, a double click on a container six squares away walks to it and the items arrive); the surface list of 427 inventory members was at 155 implemented at S1.3 (2026-11-12) and is not re-measured; the stock UI's census (1,664 engine names) was 570 built on 2026-11-11 and is not re-measured **2026-11-17 (WHEEL-UI-BLOCK): the wheel does not zoom the camera while the pointer is over any interface element or the Escape menu (the player's profile; `extra-no-wheel-zoom-over-interface`, Q346; the stock's results with it off); open: the HUD clock is not an element yet (WS-HUD)**
- [~] items.net.transfer: item transaction packets (codecs verified), server rejection rules (`mp.items.003` source-only), late joiner rules
- [~] items.save.items: item records round-trip (`save.items.*` verified); world items in chunks and container contents are read and written by `pz-save`, not by the live world

## 1.8 Loot spawning and randomized stories (`loot`)

Have: `spec/sim/loot-decay.md` (L1 to L20, rolls implemented in `pz-items` loot), `loot-spawning.md` (LT1 to LT39), `loot-stories.md` (LT40 to LT99); rows
`sim.items.loot.001` (verified), `.loot.002` (partial), `sim.loot.*` (13: 10 specified, 1 verified, 2 partial), `sim.stories.*` (7: 2 verified, 4 partial, 1
specified); queue tasks LS-1 to LS-9 (LS-1 built 2026-11-14, LS-2 2026-11-15).

- [~] loot.research.open-questions: `sim.loot.respawn.002`, `.state.002`, `.rooms.001`, `.world.002`, `.vehicle.002`, `sim.stories.*` in QUESTIONS; a large census of triggers; one solo-host run for the seen-marking of zones (RG-19)
- [~] loot.research.stash: stash maps and annotated maps (`map.symbols.stash.001` source-only; 11 stash description files in the install; see PM-26)
- [~] loot.impl.rolls: the loot rolls L1 to L20 are in `pz-items`; LS-1 (2026-11-14) fills the first container of an object at first sight and the second container and corpses at the first open, with bags and the options: the first fills of the stock's 294 (room kind, container kind) pairs agree in 294 of 294 at 1,000 fills, the loot kind of 3,282 of 3,282 table items equals the stock's, 13 option variants by 7 containers all agree; LS-2 (2026-11-15) gives every spawned item its state by the list's switches (LT10 to LT19: worn tools, part-used drainables, rotten, cooked and burnt foods, torn and wet clothing, firearm rounds and spares; 946 statistics of the stock's 11 lists and 9,021 of its survey of 5,092 item types agree at 5 sigma; shares fitted, D520); not built: fill at chunk load, respawn (LS-3), zombie bodies and attached weapons (LS-4), stories (LS-5 to LS-7), world fill (LS-8), vehicles (LS-9)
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
- [~] objects.impl.behaviour: containers of objects are built (a sprite makes its containers: 1,266 of 1,266 sprites equal; S3.1, 2026-11-14); opening, closing, locking, breaking in, smashing, thump damage, barricading, sheet rope, light switches and moveables are not (S4a.1 and S4a.2, the interact key and the door toggle, were being built on 2026-11-14)
- [~] objects.drawing.state: doors, windows, curtains and barricades draw by state (render rows verified); a highlighted object (the Lua's `setHighlighted`) draws tinted in the highlight colour, 2026-11-17 (OBJ-HIGHLIGHT, D1550); the stock also draws an outline (tint plus outline on the loot window's selected container, outline alone on a hovered container button; measured 2026-11-17, OBJ-HIGHLIGHT-3, spec object-highlight OH15), ours draws it since 2026-11-17 (OBJ-HIGHLIGHT-3, D1553: silhouette layer in the canvas thickened at the window's resolution, widths and colour as measured, over the fog and the black, the character cut out of an object behind it; the tint stays 5 to 10 of 255 darker, QUESTIONS `.014`); which Lua call and game call sets it, for whom and for how long: specified 2026-11-17 (spec writer, `spec/ui/object-highlight-callers.md`); built 2026-11-17 (OBJ-HIGHLIGHT-2: the floor-item setter, `Key.setHighlightDoors` without a seen test in the played game (D1554), the blink and thickness setters, one picture for a flag set once; the loot page's flags for the shown and the hovered container tested in a game; not built: a character's outline, model items, the aim-at-a-window and zone highlights); broken glass, blood drops, falling clothes, bullet holes, rain splashes are not drawn 2026-11-16, ANIM-HELD: only doors and gates with a sprite model animate (284 sprites: a clip `Open` or `Close` at 1.5 times speed, 0.306 s standard doors, 0.333 s others); all other objects swap their sprite at once (`spec/render/object-animations.md`); **built 2026-11-17 (ANIM-HELD task C):** a toggled door or gate swings from its mesh at the clip's time, the animating flag 11 and 12 updates as the stock's; garage leaves, drawers, crates, fridges, windows and curtains swap at once (no stock run of those: QUESTIONS "ANIM-HELD task C").
- [ ] objects.sound: door, window, switch, stove sounds (audio pass)
- [~] objects.ui: the world context menu's builder is native in this build (`ISWorldObjectContextMenuLogic`); entries of doors, windows, floor items, beds, switches, generators captured: `spec/sim/world-interaction.md` WI40 to WI55 (2026-11-12); about 40 blocks not captured. Built 2026-11-15 (S4b, `world_menu` of `pz-client`, engine Lua `crates/plugins/runtime/lua_classes/lua/world_menu/` over Rust facts): pointer picking (`IsoObjectPicker`, the object events), the Grab, Extended 3D Placement, Door and Window blocks and the tail, equal to the stock's captures but for the barricade, `Disassemble` and `Gardening` entries; not built: bed, light switch, generator, stove and microwave, corpse, fence, the barricade entries and about 30 more blocks **2026-11-17 (CONTAINER-HITBOX): the pointer pick reads the window's own camera, so a container, door, window and floor item are picked where they are drawn at every zoom level and with an aim pan (`pick_zoom` of `pz-client`, 13 zooms; real window `pick_zoom_window.py`, 10 levels, 50 of 50); with no window camera the neutral one (D484, D652); open: the sub-pixel picture phase in the pick (`ui.world.pick.phase.001`)**; **2026-11-17 (OBJ-HIGHLIGHT): the stock draws no highlight from a hover; an object the Lua flags is drawn tinted in the highlight colour (D1550, `spec/render/object-highlight.md`), the flags per player are kept; not built: the outline (D545), model items (D1551), what the shipped Lua flags and when (QUESTIONS `ui.object.highlight.004`)**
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
- [~] farming.impl.engine: the global object systems' Lua names exist on both sides, so the shipped campfire, farming, trap, rain-barrel and feeding-trough systems get their `instance` (D460, D461, 2026-11-14); their save, load and network halves, three unmeasured rules (QUESTIONS `sim.world.globalobjects.rules.001`), the plant clock and `PlantResilience` are not built
- [ ] farming.impl.rules: crop growth, care, yield (specified, not coded)
- [ ] farming.drawing: plants by stage (sprites are tile data; the object kinds draw as objects), foraging and fishing UI effects
- [ ] farming.sound: tools, water, fish
- [ ] farming.ui: the farming, foraging, fishing windows are shipped Lua over the engine names
- [~] farming.net: global object commands specified (`sync-world-objects-lua-commands.tsv`); not built
- [ ] farming.save: the global object system files (plants, traps)

## 1.13 Weather, climate, day and night (`weather`)

Have: `spec/sim/calendar-climate.md` (ledger audit 2026-11-17: clock rows `sim.clock.*` 4 verified by `sim_time_lua`, 466 of 466 cases, run again that day; `sim.climate.natural.001`, `.weather.001`, `sim.world.weather.001` and 8 of the `sim.weather.*` rows verified by the `pz-climate` tests against the stock goldens, all passing that day; `sim.climate.channels.001` implemented, `sim.world.climate.001` partial; [audit](../parity/ledger-audit-2026-11-17.md)), `spec/render/lighting-sky.md` and the sky light law; code: `pz-climate` has the clock, world age, start options and, since 2026-11-12, the climate manager (natural channels equal the 2,059 stock samples; seasons, moon, the 16 getters, one update a game minute: S0.5); `pz-light` the sky light from
the stored climate numbers; the renderer reads climate numbers from a scene sidecar; erosion (`pz-erosion`) follows the calendar.

- [x] weather.research.periods: DONE 2026-11-15 (`spec/time/weather.md`, ledger `sim.weather.*` 20 rows `specified`): the fronts, the period generator (1,058 of 1,058 stage lists and strengths of ten stock worlds equal), the strength curve (3,684 of 3,684 hours), the channel overrides (2,495 hours), the fog day roll (110,761 of 110,761 hours in ten worlds), the view distance (13,464 of 13,464), the global light colour and intensity (780 and 1,455 hours), snow strength and the wet-ground rates (runs `w3_snow_a`, `w5_wet`), thunder (source; solo run queued), the forecast, 120 simulated worlds for the distributions; open: `Rain` 1, 2, 4, 5 worlds, the Winter-is-Coming challenge, the saved state (QUESTIONS "Weather") (RG-32)
- [~] weather.research.draw: `spec/render/weather-draw.md` 2026-11-15 (WD1 to WD15): the particle layers and their counts (rain pixels linear in the mapped intensity), slant, zoom, the row fog with its radial alpha table, the indoors mask, the snow tiles by a noise model, puddles, lightning, the sound parameters; pictures of run `wx-1`; open: fog qualities 1 and 2, particle speed, the puddle sky reflection, wind sway of objects, a sound trace (RG-33)
- [~] weather.research.wind-objects: 2026-11-15 `spec/render/wind-objects.md` (WO1 to WO18, ledger `render.wind.*`): **by default nothing in the stock sways** (`doWindSpriteEffects` is off); with it on trees, bushes and plants with the tile property `MoveWithWind` shear by four-corner shifts of 90 shared random-target effects that follow the gust (class table, segment rules, cosine ease, pixel units); fire smoke does not bend, vehicle windows get no rain, the other wind movers and the audio items are listed; tasks W11b (draw) and W11c (state). Open: the hit effects' sizes, the building-corner exemption (QUESTIONS `render.wind.*`).
- [ ] weather.research.moon-flares: the moon and its phase, world flares (`render.lighting.sky.008` source-only) (RG-34)
- [~] weather.impl.climate: the natural climate channels, the seasons, the moon and `OnClimateTick` are built and feed the live sky light (S0.5, S0.4b, 2026-11-12); **built 2026-11-15 (tasks W1 to W4, `pz-climate`)**: the fronts and weather periods (1,165 of 1,165 periods of ten stock worlds equal, the host's daylight-saving shift as the stock), the strength curve, the channel overrides, the 40-day forecast, the trigger and stop calls, the `OnWeatherPeriodStart/Stage/Stop` events, fog days (110,761 of 110,761 hours), the view distance, the wind direction, the global light colour and intensity, snow strength, wet ground and puddles, thunder clouds with `OnThunderEvent`, and the Lua classes `WeatherPeriod`, `WeatherStage`, `ClimateForecaster`, `DayForecast`, `ForecastValue`, `ThunderStorm`, `ThunderCloud`, `IsoPuddles` and `RainManager.isRaining`; not built: the climate cycles 3 to 6 (D760), the modded period calls (D761), the thunder flash and sound, wind on objects (W11), the multiplayer sync of puddles, the effects of the weather on the world (1.13 weather.effects)
- [~] weather.drawing: precipitation, fog bank, cloud shadow, indoors mask and snow on the ground built 2026-11-15 on the world-picture path (W5 to W8: pictures against the stock's `wx-1` and `wx-3`, gates in `tests/oracle/weather/check_weather_draw.py`); lightning is the sky flash (done); **the played client draws it since 2026-11-16 (task W5L: rain, snow, cloud, the row fog and the snow ground over the window's part of the canvas, the options `renderPrecipitation`, `precipitationSpeedMultiplier`, `fogQuality` and the sandbox caps; window run `tools/parity/client_window/weather_live.py`, test `weather_over_canvas.rs`, `weather_live.rs`)**; not built: puddles and wet ground (W9), the fog quality 2 ellipse, snow on roofs and upper levels, the thunder flash; specified 2026-11-15 (`weather-draw.md`, `render.cutout.weather.001` answered by WD8)
- [ ] weather.sound: rain, wind, thunder: the parameters, the rain ambience rule and the thunder one-shot are written from source (`weather-draw.md` WD13 to WD15, 2026-11-15; no call trace yet); not built (task W10, the audio pass)
- [ ] weather.ui: the weather and forecast displays (shipped Lua over the climate API), TV forecasts
- [~] weather.net: weather and time packets (verified codecs); no live climate behind them
- [ ] weather.save: the climate manager state: specified from source 2026-11-15 (weather WP22), not built (task W12; the manager now holds the period, forecast, snow and puddle state that W12 must save)

## 1.14 Animals (`animals`)

Have: `spec/sim/animals-farming.md`, `spec/save/animals.md`, `spec/protocol/sync-animals.md`; rows `sim.animals.*` (18: needs, health, stages, old age, pregnancy, genome, production,
hutch, death, clock, genes specified; starve, wool, milk cap, season verified; eggs partial; world unspecified), `mp.animals.*` (6); `pz-animals` is an empty package.

- [ ] animals.research.world: wild and ranch animals in the world: zones, counts by option, migration groups, tracks (`sim.animals.world.001` unspecified; the stock spawn area held none) (RG-35)
- [~] animals.research.behaviour: what animals do between hours: walk, graze, flee, follow, sleep, fight, the behaviour trees of the original. 2026-11-17 (LEDGER-THIN-AREAS): 42 rows `animal.*` and the source-read `spec/sim/animal-behaviour.md` (AB1 to AB21); source only, no stock run with a walking animal yet (RG-36)
- [~] animals.research.interaction: feeding, watering, milking, shearing, butchering, picking up, hutch and trough use, leading, naming, selling: the engine calls of the shipped Lua. 2026-11-17: rows `animal.accept.001`, `.pet.001`, `.feedhand.001`, `.lure.001`, `.tie.001`, `.carry.001`, `.milk.action.001` and the butchering rows; the player-side numbers are source only (AB10 to AB17) (RG-37)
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
- [~] vehicles.research.parts: install, uninstall and repair with tools, skills and items (`sim.vehicles.parts.001` unspecified). 2026-11-17 (LEDGER-THIN-AREAS): the shipped Lua's part rules are written down in `spec/sim/vehicle-catalogue.md` (VC1 to VC17: fuel use, engine heat, wear, tyres, trunk spill, access, skill success chance) with rows `vehicle.*`; the Lua runs unmodified, a replay check is the gate (RG-40)
- [~] vehicles.research.mechanics: alarms, lightbars and sirens, trailers and towing, hot-wiring, fuel pumps, dashboards (see PM-8). 2026-11-17: alarms, horn, siren, pump and keys have rows (VK1 to VK3, VN1); trailers, towing, repair actions, tyres pump, wash and fire are rows with no spec yet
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
- [~] actors-draw.impl.player: M7 character lighting, M8 held and worn items, M9 zombie gaits, M10 animals, M11 vehicles, M12 ragdolls, M13 corpse and item atlases and the 3D preview widget (see `agent-queue.md` "3D models and animation"); the played body is drawn at its height on stairs and in a fall (2026-11-14, D500); the worn clothes against a stock picture (2026-11-15, WEAR-STOCKPIC, `tools/parity/wear_stockpic`): jacket, trousers, shirts and a cap agree within one to two pixels in place and shape, differences queued (ground shadow, one pixel fringe, one pixel higher, skin lighting) 2026-11-16, CHAR-SHADOW: the ground shadow under the played body is drawn (stock picture, 1.3 tile quad, depth tested, lit by the square; standing body within 1 percent of the stock's darkness at nine zooms; in a vault and a tumble the stock's is 1.3 to 1.8 times wider: QUESTIONS `render.chardepth.shadow.vault.001`, `render.chardepth.shadow.pose.001`); not done: the fringe and the half pixel placement (`render.chardepth.fringe.001`, `render.chardepth.place.001`), the capsule's and other characters' shadows. 2026-11-16, ANIM-HELD: the held-item rules are specified and measured (`spec/sim/held-items.md`: hand weapons, bags, torches and attached items drawn; food and tools that are not weapons not drawn; `Weapon` ten values, ours two); not built (queue task B). **2026-11-17, CHAR-SHARP-COLOUR:** the 3D body and its shadow are drawn at the window's resolution at zoom 0.5 and 0.25 and the silhouette is hard (D1290, D1291), the season tint of the whole picture (Li13) is drawn in the played window; open: the body at zoom 0.75, the body's lighting (QUESTIONS `render.char.light.001`, `render.char.zoom075.001`); `tools/parity/char_sharp_colour/` 2026-11-17, CHAR-SHARP-COLOUR follow-up: M7 character lighting measured again on the owner's pavement (stock skin 0.80 and hair 0.72 of our unlit body, road 0.96 to 0.98, kitchen 0.93); the rule of `models-materials.md` MM15, MM16 built and reverted: right geometry (white ambient reproduces the pavement), wrong ambient colour elsewhere (QUESTIONS `render.char.light.001`). 2026-11-17, WPN-2 (ANIM-HELD B1, B2): `Weapon` has its ten values (ours had two) and `RightHandMask`, `LeftHandMask`, `canShoveW*` are computed from the hands; the stance and arm-mask clips play (`pz-animation` test `held_stance`); the hand models are still not drawn (queue WPN-6, B3 to B5). 2026-11-18, WPN-6: the held and attached items of the played character are drawn (hand models on `Bip01_Prop1` and `Bip01_Prop2` with the model script's attachments, bag and can stand-ins, torches, the item an action's override shows, attached items at the body attachments; DirectX and FBX item models); `held_live` 6 of 6; picture gate `tools/parity/held_stockpic` ran (what the hands add: 50 of 70 rows pass); missing: weapon parts, fluid model, `isHideWeaponModel`, other characters' hands.
- [~] actors-draw.drawing.others: 2026-11-17: a zombie is drawn as a body in the offscreen tool and the 3D-pass test (ZOMBIE-TESTBED; the live window draws only the played body); animals, vehicles, remote players, corpses and ragdolls are not drawn
- [-] actors-draw.sound: footsteps by animation events: on the audio pass
- [~] actors-draw.ui.preview: the 3D preview widget (2026-11-15, CREATE-PREVIEW: `UI3DModel` draws the dressed character through the 3D pass in the creation screens' avatar panel and the character window's Info tab; turn buttons, animation box and the pickers re-dress it; panel RMSE 5.6 percent, SSIM 0.92 against the stock's creation picture; open: the preview light and camera are fitted (D630, D632), the idle fidgets, a stock run with equal descriptions: QUESTIONS `ui.preview.model.001`)
- [~] actors-draw.ui.skills-tab: the character window's Skills tab and the trait icons of its Info tab (2026-11-16, SKILLS-TAB: `PerkFactory.PerkList` was empty, so the Skills tab drew no rows; the skill objects, `getPerkBoost`, the description's boost map and the traits' packed pictures now answer as the stock's; the tabs' elements and the perk, level, experience and boost rows equal the stock's for a profession start and a trait start, `crates/apps/client/tests/skills_tab.rs`, spec `spec/ui/skills-tab.md`, D1020; open: `getTotalXp` (QUESTIONS `ui.skills.totalxp.001`), mod-made skills (`ui.skills.perkmods.001`), the number of `Perks.Melting`)
- [-] actors-draw.net: none
- [-] actors-draw.save: none

## 1.18 Items in the world, corpses, blood: the drawing (`world-items`)

Have: `spec/render/items-on-surfaces.md` and `objects.md` (rows `render.items.*` 2 specified, `render.objects.*` 10), the stack offsets; since 2026-11-15 (S3.6) the renderer draws floor items from their models (12 item types of the stock run `items-g2` agree in shape and place, light fitted; items with no model of their own, the model index, the fade under a surface and the order against furniture are open: QUESTIONS "Floor items drawn"); no corpse is drawn.

- [ ] world-items.research.states: the floor item and corpse look rules are specified (items-on-surfaces); blood decals, drops and bodies' state by rot stage are not (`render.cutout.moving.corpses.001`, `render.cutout.objects.surface.001` unspecified) (RG-46)
- [~] world-items.impl: the world item object, its placement and the dead body's container exist in the item store of a live world (S3.2, S3.3, 2026-11-14; the dead body is a placeholder made by `createRandomDeadBody`); the corpse entity with its rot, drag and burn rules is not built
- [~] world-items.drawing.floor: floor items and items on surfaces are drawn from their models at their place, turn and height (S3.6, 2026-11-15: the live game's dropped items are in the scene, 310 of 310 baseline pictures unchanged; not built: items with no model, the fade and the order against furniture, mods' items); corpses; blood and dirt decals on tiles; broken glass; giblets; bullet casings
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
- [~] render.research.vision-smooth: the cone in the stock does not follow the character instantly: the look turns 9.4 degrees an update, the flags (lit and dimmed squares, seen memory, cut-away input) refresh every 66.7 ms (15 a second) from a view 100 to 120 ms old, object alpha fades 0.056 up and 0.016 down per frame starting 8 to 11 updates after the flag, wall pieces snap; the light and multiplier of a square change in one step with the seen flag; ours turns its cone at the command's own update (VIS-SMOOTH step 1 done 2026-11-15, measured with `tools/parity/vision_smooth/`, evidence in `spec/QUESTIONS.md` "Vision cone smoothing"; step 2a, the spec rows VS1 to VS5 with their gate, done 2026-11-15 in `spec/render/vision-smooth.md` (the flag timer is 66.7 ms, not 4 updates; flags 100 to 120 ms old); step 2b, the renderer's and the vision plugin's lag with a flag log, was built 2026-11-15 as VIS-SMOOTH-2b: the played character has a viewer, the flags are renewed by the timer of D600, the polygon is cast along the look of the frame, `--flag-log` (D610) and `tools/parity/vision_smooth/gates.py` give G1 to G6 and G8 on ours; open: the picture of the window by video (G9) and the object fades (VS4, CO-F1)) (RG-71)
- [ ] render.research.levels: the pole-head chain at level 3 and above (`render.lighting.levels.002`) and the character depth rule (`render.order.character.001`) (RG-49)
- [ ] render.research.fullbright: a fullbright view for pixel measurements (`render.lighting.fullbright.001`) (RG-50)
- [~] render.research.water: `spec/render/water.md` 2026-11-17 (WD1 to WD16): the option (default High draws the shader; the owner's pictures are the Low look), the water and shore squares, the layer order and the depth rule, the surface (a numpy model matches the mean colour to 1.4 of 255), the 5.02 s breathing, flow, wind (Q347), rain rings, the shore band; open: the live sky picture, Low and Medium captured, intermediate winds, the owner's pier, walkability, fishing splashes (WATER-DRAW, WATER-DRAW-IMPL)
- [~] render.impl.cutout: 2026-11-16: the basement and upper-floor scenes of `ca-g4` against ours show no cut-away difference after the stairs fix (0.7 to 10 percent of pixels changed, items and doors); cut-away, tree fade, level above and the sight rules are built in part; the 18 rows are not (2026-11-14: the trailer cabin with two storefront glass panes and the ghost door, window and table shapes was compared with the stock, run `cabin-1`: same picture, RMSE 1.7 to 3.2 percent; the owner's report was stock behaviour, roadmap log of that date) (2026-11-15: garages checked, runs `gar-1`, `gar-2`: collapse of a garage in front of the player equals the stock at 1 to 4 squares, a seen garage door is the stock's ghost (D574); open: the strip and ghost of an open garage door, `render.cutaway.garage.001`; 2026-11-15, LIGHT-GARAGE: the ghost's cover 0.64 (fitted) and its unlit doorway outline built, `render.garage.door.light.001` closed, the air conditioner, the curtained window and the wall lamp's spill equal the stock's in the garage scenes (D720, D721); the stock's shut curtains at world start are an input only, `render.curtains.start.001`, curtains not built in the world, S4a.4) (2026-11-15, owner's "garages are broken": the door toggle opened three of the four leaves of a four-leaf garage door (fixed, D515), and an open garage door's leaves are now cut with their row and drawn as the stock's ghost frame (D574, `render.cutaway.garage.001` partly answered); `r_gate_map_10738_9556` is a cut-selection difference, not this)
- [~] render.impl.zoomsampling: 2026-11-15, STILL-ALIASING: zoomed in by a whole number (0.5, 0.25) the picture follows the exact camera to the window pixel with the stock's 0.44 pixel lower place (`ViewDescription::picture_phase`: all eight camera positions of the stock run `still-alias-3` equal ours at zoom 0.25, whole-pixel positions equal at 0.5) and the objects the stock draws one by one (furniture, windows, fading objects) are read smoothly at the window's resolution (Q344, D900; trash can region error 1.35 to 0.54, window and carpet 1.65 to 0.74). Open: the 3D body is square pixels (the stock's is smooth), faded objects (alpha below half), the half-pixel camera positions, zoom 0.75 and above 1, a hold-out scene; the owner's still-against-moving remark not reproduced (QUESTIONS "Zoomed-in sampling") 2026-11-17: the 3D body is now drawn at the window's scale at 0.5 and 0.25 too (D1290, CHAR-SHARP-COLOUR); zoom 0.75 keeps it in the picture. 2026-11-17, CHAR-SHARP-COLOUR follow-up: at 0.75 and every zoomed-out level the 3D body and its shadow are drawn at the window's resolution over the filtered picture (D1440), as the stock draws them: at 2560 by 1440 the body's interior detail ours over the stock's 0.35 to 0.67 before and 0.98 to 1.39 after, the world's sharpness and the shadow's total darkness unchanged and within 8 percent of the stock's (`tools/parity/char_sharp_colour/levels_window.py`, `levels.py`).
- [~] render.impl.fitted: the fitted-constants audit (`docs/parity/fitted-constants.md`: 37 simulation groups, 36 runtime rows, 8 spec-only) lists 21 stand-ins to replace by the stock rule (tasks S23, R04, R28 and others in the queue); 15 ledger rows are `ported` (Track P, `pre-release-replacement.md`)
- [~] render.drawing.layers: weather, vehicles, zombies, animals, corpses, fire, smoke, the water pass (animated surface, sky reflection, soft shore; specified 2026-11-17 in `spec/render/water.md`, ours draws the stock's lowest water option; there is no foam in the stock), the world flares are not drawn; split screen and the picture-in-picture views are not built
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
- [~] world.impl.build: map, basements, erosion, intensity and zone data are built; since 2026-11-12 Play builds the real world behind the loading screen (S0.2) and one world serves the game (W-ONE); metazones, vehicle zones, nav zones, room tones, animal zones, stash buildings and the story zone hooks are data readers only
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
fonts, input, options, events, credits and interface sounds are built (U0 to U5, credits, U7 menu part); 196 Lua class files registered on 2026-11-14 (171 on 2026-11-11); the methods built of the 1,664 engine names the stock UI calls were about 570 on 2026-11-11 and are not re-measured since.

- [ ] ui.research.census-screens: screens not visited by the census: multiplayer and server screens, mods, challenges, radio and vehicle windows, controller menus, debug windows, chat (`ui.census.coverage.001`, `ui.screens.catalogue.001`, about 60 screens) (RG-54)
- [ ] ui.research.widgets: widgets "not examined": the clock (formats, date, 12 and 24 hour), the moodle icons and the 17 body-part overlays, `UI3DModel` internals, the speed buttons' states, the debug console, the nine-patch frame, the texture combiner and outline shader, the tutorial widgets (`spec/ui/widgets-java.md`, `drawing.md`) (RG-55)
- [ ] ui.research.atomui: the newer retained 2D interface (`AtomUI`, SDF text) and the data-driven UI scripts (`media/scripts/xui`, 12 skins read as data only) (RG-56)
- [ ] ui.research.joypad: the controller menus and focus (`ui.joypad.*`: 22 rows, 12 source-only; `spec/ui/joypad.md`) and the world side of mouse input (picking, drag objects) (RG-57)
- [ ] ui.research.text-input: the text box specialities (selection, clipboard, input methods for non-Latin text), the chat window, rich text, right-to-left (`input.md`, `fonts-and-text.md` "Not examined") (RG-58)
- [x] ui.impl.menu: boot, main menu, options, credits (U0 to U5)
- [~] ui.impl.options: the options screens (2026-11-16, `docs/parity/options-audit.md`): all 157 options and 118 screen controls; 82 take effect (34 at once: window mode, size and frame, vertical sync, frame cap, pause on focus loss, pointer lock, volumes, camera, aim marker, run and sprint toggles, key bindings; 5 at the next start; 43 by the shipped Lua), 74 are stored only (weather drawing, HUD, combat, vehicles, voice, textures); not built: the first-run window rule, the record device and controller lists, a live light renewal rate; stock capture partial (QUESTIONS `ui.options.*`)
- [~] ui.impl.states: the loading screen, the new-game screens and the solo start run (S0.1 to S0.4, 2026-11-12: Play builds the world, makes the character and starts the live game in the menu's window); the first save, Continue and Load (S0.7, S0.8), the in-game windows and the layout file (U8) are not built
- [ ] ui.impl.hud: clock, moodles, health panel, speed controls, action bar, radial menu, tooltips, vehicle gauge, the debug console (2026-11-14: the shipped `createPlayerData(0)` builds with inert widgets for the gauge, radial menu and health panel, none drawn) (2026-11-16, window sweep: the Fitness window equals the stock's, `Fitness` reads and `getItemDisplayName` answer; the Health tab's body panel outline, bar and heart (`ui.health.newpanel.size.001`; its size is the stock's since 2026-11-16, UI-CLIP-CLOSE, and the debug-mode panel runs with no Lua error), the item tooltip layout (`ui.itemtooltip.001`) and the engine-made HUD elements are missing; `docs/parity/window-sweep.md`)
- [~] ui.drawing.menu: the menu draws (34 rows equal); the title video and the new-game previews play through the install's Bink runtime (VID1, 2026-11-12; broken by a picture-number clash and fixed 2026-11-15, gate `menu_picture`; 2026-11-15 CLEANUP: the new game previews gated at three sizes and after a game, `new_game_video_drawn.py`; 2026-11-17 VIDEO-RETURN: after the tutorial button, an exit to the menu or a reset the window painted the old world's textures and the videos froze, fixed and gated, `menu_return_video_drawn.py`); the world map, minimap and 3D widgets are open
- [~] ui.sound.ui: interface sounds for the menu (`ui_menu_click` pass, `ui_menu_screens` 47 of 49 phases); the HUD and world sounds wait for a world
- [~] ui.net: server list, join, workshop and mods screens are shipped Lua over network and Steam names
- [~] ui.save: `options.ini` and `keysB42.ini` are read and written, and a change of either reaches the running client (2026-11-16); the window layout file, the saves list and thumbnails are not

## 1.23 Audio (`audio`)

Have: `docs/design/audio.md`, `spec/audio/*.md` (banks and events, categories, FMOD runtime, Lua audio API, UI sounds), ledger `audio.tsv` (32 rows: 4 verified, 9 implemented, 6 specified, 13 unspecified);
`pz-audio` loads the user's FMOD at run time (silent by default), the sound table, emitter, banks, the 4 volume handles, the menu's click and screen sounds checked against stock traces.

- [ ] audio.research.categories: footsteps, zombies, weapons, ambient, weather, music, vehicles, radio are `unspecified` (8 rows `audio.cat.*`), occlusion and room parameters (`audio.occlusion.001`), return values of sound calls (`audio.lua.returns.001`), the radio bank (`audio.banks.radio-ids.001`) (RG-59)
- [ ] audio.research.options: the sound options and the user volume file to the volume handles (`audio.options.volumes.001`, task A8) (RG-60)
- [ ] audio.research.fallback: without usable FMOD a minimal mixer for the 39 music tracks and 16 sound names (`audio.fallback.mixer.001`; the gap is 99.5 percent of sound names silent) (RG-61)
- [x] audio.impl.engine: backend, banks, emitter, UI sounds, Lua sound surface, silent mode; the bank files are mapped and loaded in place since 2026-11-14 (MEM3: 311 MB less, the call trace equal)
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
shared, server and client Lua; `pz-lua-classes` has 196 registered class files (171 and about 570 methods on 2026-11-11; the methods are not re-measured) over placeholders for the other of the 1,044 classes and 850 global functions; the 267 events are registered; `libs/content` reads
mod folders; spec `mods/load-rules.md`.

- [ ] lua.research.signatures: argument counts and kinds of the exposed methods (`lua.api.signatures.002`, unspecified; about 22,700 declared public methods) (RG-65)
- [ ] lua.research.events: each event's arguments, firing time and handler order (`lua.api.events.002`; 267 events, 175 subscribed by shipped Lua) (RG-66)
- [ ] lua.research.differential: the same shipped pure Lua functions give the same answers on both runtimes (`lua.api.differential.001`; 18,552 functions) (RG-67)
- [ ] lua.sweep.probes: replay every oracle probe in our engine and diff against its stock golden (875 `.lua` files under `tests/oracle`, `tools/oracle_mod`, `tools/oracle`; 48 golden folders): inventory first (DONE 2026-11-12, `docs/parity/probe-inventory.md`: 814 probes under `tests/oracle`, 52 runnable today, 473 after engine names, 87 need a client, 202 without a usable golden), then the sweep with a per-probe verdict (pass, differ, errored: engine name missing, skipped: needs a client or world) and a baseline gate (plan: `docs/plans/lua-sweeps.md`, tasks SW1, SW2)
- [ ] lua.sweep.scripts: run the shipped Lua scripts themselves (entry points with fixed inputs, seed, clock, sandbox set, a small world fixture) on both runtimes and diff the outputs by file and by engine name involved (plan: `docs/plans/lua-sweeps.md`, task SW3; extends RG-67)
- [~] lua.impl.classes: the classes the menu, the sim cases, the start path (S0.1), the items and containers (S1), the timed actions (S2), the world objects with containers, the floor and dead bodies (S3), the climate (S0.5), the global object systems and the interface widgets of `createPlayerData` (2026-11-14) answer; the other gameplay classes (vehicles, animals, radio, map, most of the characters and the world) are placeholders; hot reload is task DB-1
- [ ] lua.impl.mods: mod manager, load order, mod options (the shipped Lua's `PZAPI`), world and item mod data (`ModData`), mod-provided maps and languages (2026-11-15: the module layout, the manifest, the loader, the vanilla shim that carries the measured mod rules, the install finder and the version-support check are specified in `spec/mods/pzr-layout.md`, tasks PZR-MODS-1 to 12; 2026-11-16: the install finder and verifier are built as the library `pz-install-finder` (PZR-MODS-6, fixture-tested, not wired into the client or the shim yet), the version-support table has its lookup and the pinned row only; 2026-11-17: the module manifest, loader and shipped-files check are built as the library `pz-modules` (PZR-MODS-3 to 5: manifest and glob rules with the release gate, the one shared load-order function with soft edges, conflicts, `only_with`, standalone game modules, the Lua file lists per role, the hash list, the start check, `pzr repair`, `cargo xtask bundle`, `pzr modules`; 115 tests, not used by the client's start yet), the rest is not built)
- [~] lua.impl.versions: the class files sit under the pinned build's folder and a version profile (rename, hide, move, replace, shim; data) composes a class set; the window of a mod picks the profile (VER-API, 2026-11-14, D359); no profile ships, no loader hook-up, no signature crawl of a second build
- [-] lua.drawing: see ui
- [~] lua.sound: the sound surface is built
- [-] lua.ui: see ui
- [~] lua.net: the Lua command channel codecs are verified; the server module commands are not
- [-] lua.save: mod data is in the object records

## 1.26 Saves (`save`)

Have: `spec/save/*.md`, ledger `save.tsv` (24: 21 verified, 2 specified, 1 unspecified); `pz-save` reads and writes chunk files, items, the dictionary, bodies, mannequins, all 31 object classes, hutch animals, player rows and vehicle rows (4,416 chunk files byte-identical); `pz-persistence` writes the world's dirty chunks.

- [ ] save.research.world-load: whether the stock server loads a world our code wrote and shows the same world (`save.world.load.001`, unspecified, HB-42: needs one stock server run) (RG-68)
- [ ] save.research.layout: the single-player layout (`save.layout.001`), `map_meta`, `map_zone`, `zpop` bodies, live animal records, entity components, the climate and global object files (RG-69)
- [~] save.impl.chunks: chunks are written; since 2026-11-15 the live game writes and reads its folder (S0.7, S0.8): the player's row (`players.db`, the record codec of `pz-save`), the clock (`map_t.bin`), the sandbox options (`map_sand.bin`), the map list, the generation parameters, the item dictionary and the floor items (`pzr_floor_items.bin`, D672); chunk files for the live world, vehicles, global objects, climate, map knowledge are not written (queue SAVE-CHUNKS, SAVE-MISC)
- [-] save.drawing: none
- [-] save.sound: none
- [~] save.ui: the load screen's save list and Continue run on the shipped Lua (2026-11-15: `getSaveInfo`, `getFullSaveDirectoryTable`, the checks of the main menu; `save_continue`); thumbnails, delete, backups are not tested
- [~] save.net: server persistence (PS rules)
- [x] save.format: round trip

## 1.27 Debug mode (`debug`)

Have: `spec/ui/debug-mode.md` (DB1 to DB131), `debug-options.tsv` (344 options), rows `ui.debug.*` (48: 14 verified, 31 specified, 3 unspecified), extension rows D234 and D235; queue tasks DB-1 to DB-9; 2026-11-16: `getDebug()` follows the `-debug` flag.

- [~] debug.research.open (2026-11-15: the `-imgui` layer is specified as windows of our own framework, `spec/ui/debug-framework.md`; its window content is inferred from names until captured, task DBG-A0, `ui.debugfw.imgui.content.001`): the Lua debugger, nine editor screens and the immediate-mode layer are large and ranked last (`ui.debug.screens.004`, `ui.debug.imgui.001`, `ui.debug.editors.001`); `ui.debug.tree.001` needs one more stock run (RG-70)
- [~] debug.impl.engine: the flag, the registry of 344 options and the reflection helpers are built (2026-11-16, tests `debug_mode` of `pz-lua-api`, `pz-options` unit tests; server wiring open, `ui.debug.server.flag.001`); hot reload, the renderer toggles, teleport and set time (DB-1, DB-4, DB-5) open
- [ ] debug.drawing: the overlays (DB-7, `ui.debug.ext.001`); 2026-11-15: specified as Rust overlay systems keyed by the `Pzr` options plus framework windows (DBG-D0, DT4, DT11, DT12 of `spec/ui/debug-framework.md`)
- [-] debug.sound: none
- [~] debug.ui: the shipped debug menu works on the Lua UI when the engine names exist; 2026-11-16: the framework's first slice is built, `pz-ui-kit` (window, panel, column, row, label, button, scroll, theme, layout file, built-in font; DBG-A1a, six ledger rows `implemented`, pictures by `window_picture`); the input and data widgets, the launcher, the fallback menu, the 17 windows and the 13 testing tools are specified (`spec/ui/debug-framework.md`, D901 to D906) and not built
- [-] debug.net: none
- [x] debug.save: `debug-options.ini` is a file of the registry (DB-3), written by `save()` and read at the start (2026-11-16)
- [~] debug.unittests: the shipped Debug Menu's Unit Tests window (82 tests, one category "Timed Actions", run as a conformance suite; 2026-11-16, task UNIT-TESTS): inventory [stock-unit-tests](../parity/stock-unit-tests.md) and `spec/ledger/unit_tests.tsv`, harness `tools/parity/unit_tests/` (stock and ours through one Lua body), stock result 61 pass and 21 fail of 82 (the stock fails its own tests for items missing in this build), ours: the window opens with the same 82 names, 0 of 82 pass as it stands (a missing clock name), 7 of 82 behind one stand-in; the fix tasks by system (UT-1 to UT-8) are in [unit-tests-status](../parity/unit-tests-status.md) and the queue paragraph UNIT-TESTS; the standing gate `check.py` (passing tests never go down) has a baseline

---

# Section 2: Possibly missed. Not on any list

Stock features with no ledger row, no queue task and no step in `to-playable.md` or the roadmap. Sources: the install's public structure (class A), the game's feature list (class C, from memory, a pointer only) and the discovery listing (class E, recorded). "On a list" below means a row or a task; a feature that only appears in a save format or a packet row counts as not on a list. Size: S under a week of one agent, M a few weeks, L months; the count of Lua files in the install is given where it measures the engine API a gap needs. Each has one queue line (`PM-n`).

| # | Feature | Why it matters | Where in the stock | Size | On a list? |
|---|---|---|---|---|---|
| PM-1 | Procedural world generation: biomes, veins, roads, prefab structures and blending for zones flagged for it | Chunks inside those zones (131 stock polygons, more in mods) hold generated content; our world would build them from the map alone, so the pictures may differ (not measured on the stock maps) and `worldgen` (a server command) has no effect | `media/lua/server/WorldGen` (133 Lua files), zone data, the map files; engine package of about 50 files | L | zone polygons read as data only (`map-extras.md`) |
| PM-2 | Challenge mode: 4 scripted challenges with their own maps, rules and start | A main menu button; challenge screens and the scripted start; the event row exists, no behaviour | `media/lua/client/Challenge` (5 files), `media/maps/challengemaps`, 4 videos | M | `ui.events.OnChallengeQuery.001` only |
| PM-3 | Tutorial: a scripted map and step machine that takes control of the UI | New players start here; the UI has a "tutorial holds control" rule | `media/lua/client/Tutorial` (6 files + UI), `media/maps/Tutorial` | M | `ui.tree.control.001` source-only; 2026-11-15: the TUTORIAL button builds no world and returns to the menu with one log line (D640, TUT1-NOP) |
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
| PM-25 | The loading screen tips, the Bink intro videos, the main menu lightning and the logo state | First impression; U6 covers some | `media/videos`, boot flow | S | `boot-and-flow.md` (spec); the intro and title videos play (VID1, 2026-11-12), U6 built in part |
| PM-26 | Photo and map items: annotated maps, map items in the inventory, the scrapbook of stash maps | Exploration | map items, stash descriptions (11 files) | S | `map.symbols.stash.001` source-only |
| PM-27 | Profanity filter for names and chat; text filters on servers | Server and name entry | `media/profanity`, data format row only | S | `data.misc.formats.001` (format) |
| PM-28 | Creative-mode rectangles and the editor gizmos (polygon editor, 3D scene editor) | Debug and modding tools | gizmo package, creative package | S | `ui.debug.screens.*` partly |
| PM-29 | Cheats and god mode beyond the debug panel (admin cheat flags, the Cheats window setters) | Admin play | `ui.debug.*` rows | S | DB-6 queued |
| PM-30 | The per-player split screen (up to four local players), the per-player camera, UI and audio | Co-op | `render.cutout.splitscreen.001` unspecified, 4 UI roots | L | `splitscreen` row only |
| PM-31 | Hearing protection, night vision goggles, sunglasses effects on vision and sound | Gear that changes senses | trait and vision specs mention | S | none |
| PM-32 | Weapon upgrades and parts: scopes, slings, magazines, ejecting, loading rounds, repair of weapons | Firearm play | timed actions (upgrade, rack, magazine) | M | `sim.combat.jam.*` only; 2026-11-17: researched in `spec/sim/weapon-firearms.md` WF13 to WF22 and `weapon-wear.md` WW9 to WW13 (rows `weapon.gun.*`, `weapon.parts.*`, `weapon.repair.*`), not built |

Dropped candidates (checked and found on a list): the survival guide (`ui.core.guide.001` verified), the sleeping event (`sim.player.states.sleep.event`), the basements (done in the world builder), foraging and fishing (1.12), the radio and TV (1.16), body dragging inside the player states (the state rows exist; the corpse object is PM-5).

---

# Counts per area

Three views. None is a percentage of parity (`docs/parity/ledger.md`: count rows by status, do not report a percentage).

**A. The checklist lines of section 1** (recounted 2026-11-14 from the checkbox lines of this file with the same grouping of blocks, the old counts were 10, 87, 136, 38 of 271; `[-]` lines are facets the feature does not have). The lines name gaps and partial pieces, so the `research` facet has no `[x]` line here: what is researched and verified is in view B.

| Area (blocks) | Lines | Done `[x]` | Partial `[~]` | Missing `[ ]` | Not applicable `[-]` |
|---|---|---|---|---|---|
| Zombies and fight | 27 | 2 | 6 | 16 | 3 |
| Player and character | 41 | 2 | 23 | 9 | 7 |
| Items, loot, crafting | 30 | 1 | 12 | 11 | 6 |
| World systems | 51 | 2 | 20 | 26 | 3 |
| Animals, vehicles, radio | 32 | 0 | 8 | 24 | 0 |
| Rendering | 26 | 0 | 11 | 7 | 8 |
| UI, map, debug | 26 | 1 | 7 | 14 | 4 |
| Audio | 9 | 1 | 2 | 4 | 2 |
| Multiplayer and net | 11 | 1 | 5 | 5 | 0 |
| Lua and mods | 13 | 0 | 4 | 6 | 3 |
| Saves | 8 | 1 | 2 | 3 | 2 |
| **All** | **274** | **11** | **100** | **125** | **38** |

By facet (all blocks):

| Facet | Done | Partial | Missing | Not applicable |
|---|---|---|---|---|
| research | 0 | 26 | 53 | 0 |
| impl | 8 | 23 | 30 | 0 |
| drawing | 0 | 6 | 14 | 8 |
| sound | 0 | 2 | 13 | 11 |
| ui | 0 | 9 | 11 | 6 |
| net | 1 | 19 | 1 | 6 |
| save | 2 | 15 | 3 | 7 |

**B. Ledger rows by research status** (`spec/ledger/*.tsv`, mapped by id prefix to the same areas; the status describes the research, not the code). **The per-area rows are as of 2026-11-11 and were not re-derived (the id-prefix mapping is not scripted); the "All" row is the file count of 2026-11-14: 2,777 rows, 1,261 verified, 225 implemented, 556 specified, 605 source-only, 54 partial, 74 unspecified, 2 open (17 ledger files, `spec/ledger/start.tsv` is new), so the area rows no longer add up to it.** `source-only` rows were read from the original and not yet observed.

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
| **All** (2026-11-11) | **2580** | **1227** | **175** | **470** | **596** | **35** | **75** | **2** |
| **All** (2026-11-14) | **2777** | **1261** | **225** | **556** | **605** | **54** | **74** | **2** |

**C. Section 2 and the queue.** 32 features not on any list (PM-1 to PM-32: S 20, M 10, L 2); 70 research items in section 1 (RG-1 to RG-70); one queue line each at the end of `agent-queue.md`.

Other measures quoted above: 196 registered Lua class files on 2026-11-14 (171 with about 570 methods on 2026-11-11; the methods are not re-measured) of 1,044 classes and 1,664 engine names called by the stock UI; 22 `render` rows `unspecified` (2026-11-11, not re-measured); 605 `source-only` rows of 2,777; the fitted-constants audit lists 37 + 36 + 8 groups (`docs/parity/fitted-constants.md`); 15 rows are `ported` (`docs/plans/pre-release-replacement.md`).

---

# Dependencies and the critical path (as they fall out of the gaps)

Only what the gaps above show; the order of work stays `to-playable.md`.

- Most gaps in 1.3 to 1.15 need the same four pieces first: (1) a live world with a played character that loads and saves (1.3, 1.26), (2) the timed-action engine half and the interaction decision (1.3, 1.7), (3) the Lua gameplay class set (1.25: 196 class files, the engine names answered not re-measured since 2026-11-11), (4) the game HUD widgets (1.22). Status on 2026-11-14: (1) is built except the save and load (S0.1 to S0.6 done, S0.7 and S0.8 not); (2) the engine half is built (S1, S2.1 to S2.3, S2.6, S3.1 to S3.4) and the interaction decision (S4a.1) was being built; (3) is built for the start path, items, containers, timed actions and the floor; (4) is not built. Without them the shipped Lua for farming, medicine, crafting, building and vehicles cannot run, so no feature there can be checked in play.
- Drawing gaps follow the same pieces: zombies, corpses, items, vehicles and animals need a live world of entities (1.17, 1.18); weather needs the climate model first (1.13).
- The research gaps that block implementation tasks already queued: zombie states (RG-2) for zombies in play; player states (RG-8) and the interaction decision for the player; the physics engine choice (RG-39) for every vehicle task; the weather draw (RG-33) for a lit rainy day; the corpse object (PM-5) for deaths.
- Audio and net are late by design (audio is a pass; replication needs the world); both wait on the same live world.
- Parallel to everything: the fitted-constants replacements and the 15 `ported` rows (`pre-release-replacement.md`) do not depend on features but gate any release.
- Not blocked by the above and can start now: sandbox and trait readers (SO-*, TR-*), loot fill (LS-1 built 2026-11-14; LS-2 and LS-3 next), debug registry (DB-1 to DB-3), the map readers, the research items marked RG with no client need (RG-5, RG-6, RG-17, RG-20 to RG-23, RG-28 to RG-31, RG-41 to RG-43, RG-51, RG-65 to RG-67, PM-1, PM-2, PM-4, PM-6, PM-7).
