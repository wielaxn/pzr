# The way to a playable game (owner question, 2026-11-08)

The order of work from the engine as it is today to "this is Project Zomboid", leaving out vehicles, animals and deep crafting (the owner puts those after everything else is implemented, with the extensions in `extensions.md`). Each phase lists what it needs, where the spec stands, and the tasks already in `agent-queue.md`. The order follows what blocks what; work that touches different files can run in parallel.

Status of the engine on 2026-11-08: the ECS tree runs (simulation plugins for the world, items, actors, zombies with their fight, nav, vision, climate; the vanilla client/server net backend; the Lua runtime in the dedicated-server role only; saves; silent audio; the 2D vanilla renderer in a window). The client shows the world from a free camera or a stand-in player; there is no character, no UI, no input to actions, no lighting beyond the coarse pass.

## Phase 1: a character in a lit world (single player, no UI)

1. **Renderer correctness** (running): the tree fade rebuild, the gate/fence differences, the rest of the cutout audit (peek and the other tasks), the texture-limit tiling, the file moves and the shader split.
2. **Camera plugin** (running): `spec/render/camera.md`.
3. **Player plugin**: creation, locomotion (walk, run, sprint, sneak, turning, start-up curves), collision, states (the 98 player states), traversal (fences, windows, falls), stealth and noise made by the player. Specs: `spec/sim/player-*.md`. First task replaces the D048 stand-in.
4. **Drawn actors** (split by owner decision, 2026-11-08: 4a to 4c are shared by the player, zombies and animals; 4d and 4e are what differs; tasks M1 to M14 of `agent-queue.md`):
   - **4a. Animation foundation (pure, shared):** M1 asset readers (text mesh, skeleton and clips, game text model, later FBX and glTF), M2 skeleton, clip sampler, pose mixer, root-motion extraction. Checked against the reference reader and the ease-curve checks.
   - **4b. Animation plugin (shared by character, zombie, animal):** M3 the action state machine and the animator over the animation-set data, generic over the actor kind, plus the events (footsteps, hit frames); the player's walk switches from the fitted speed lines to the clips' travel (player-locomotion).
   - **4c. 3D model drawing (shared renderer pass):** M6 model camera, skin palette, character shader, depth rule with the measured offset into the shared depth buffer, the shadow (MS13) and the character alpha fade (MS16). Draws a bind-pose body first, so the first visible step replaces the capsule with an unclothed body before animation (4b) makes it walk.
   - **4d. Character look:** M4 assembly (body, clothing meshes, hair and beard; needs the Lua runtime running `BodyLocations.lua`, so it waits for the client Lua role of phase 2; until then the body stays unclothed), M5 texture composer (skin, dirt, blood, clothing tint), M8 held and worn items.
   - **4e. Zombie and animal variants:** M9 zombie gaits, variety and rot-stage skins (needs outfits from 4d), M10 animals; thin data-driven layers over 4a to 4c.
   - After phase 3 (owner's order): M11 vehicles, M12 ragdolls (needs the physics plugin), M13 corpse and world item atlases and the 3D preview widget. M7 (character lighting) belongs with item 5.
5. **Lighting and vision darkening**: squares the player cannot see are dark in the stock; the night, light sources, lamps, flashlights, the coarse lighting pass. **Specified 2026-11-08** (research whole, like the camera): `spec/render/lighting-sky.md`, `lighting-grid.md`, `lighting-sources.md`, `lighting-draw.md`, `lighting-switches.md`, `vision-darkening.md`, `lighting-coverage.md`, ledger `spec/ledger/lighting.tsv`; implementation tasks in `agent-queue.md` (night and darkness first).
6. **Weather and day/night drawing**: rain, fog, snow, sky colour curve (climate numbers exist: `spec/sim/calendar-climate.md`); the rendering side is **not researched**.

## Phase 2: the shipped Lua and the UI (the real test of the Lua runtime)

7. **Client Lua role**: the host has only the dedicated-server role and implements 24 of 1,664 engine functions the stock UI calls (`spec/ui/call-census.md`). Tasks U0 to U8: boot to the main menu, the element tree and drawing, textures, fonts and text, input dispatch, windows, options, the HUD. The shipped gameplay Lua (timed actions, inventory UI, crafting UI, health UI, farming, skills) comes with this API: most of the game's rules that live in Lua arrive once the engine side exists.
8. **Main menu to a new game**: character creation (professions, traits, appearance), world and sandbox options, spawn regions, loading screens. Specs: player creation (131 rows verified), UI flow. **Not researched**: sandbox option effects (269 options), the loot and story generators.
9. **Input to actions**: key bindings, mouse and controller, context menus, the timed action queue, the interaction ranges (`spec/sim/player-interaction.md`).

## Phase 3: the core gameplay loop

10. **Zombies in the live game**: population and respawn, senses, fight with the player (the 26 open fight rows), bites, infection, knockdowns, death and reanimation. Specs exist; the player-side combat (melee, shove, stomp) is specified, **aimed firearms need a native-subsystem spec first**.
11. **Body and needs**: health, injuries, moodles and stats, hunger, thirst, fatigue, temperature, sickness, skills and XP, traits' effects (`spec/sim/body-skills.md`, `injury-medicine.md`, `eating.md`, `skills-traits.md`). The trait effects (97 traits, HB-18) are **not specified**.
12. **Inventory, containers, equipment, clothing**: transfer rules and times, worn items, weight, loot containers (`spec/sim/items-containers.md`, `containers-moveables.md`, `clothing.md`).
13. **World interaction**: doors, windows, barricades, fences, climbing, fire, power and water shutoff (`ShutoffDays` has no reader), generators, basic building and carpentry as far as it is not deep crafting.
14. **World content**: loot spawning and decay, randomized stories, foraging, fishing and trapping (HB-27, HB-48: **not specified**), farming (specified).
15. **Single-player saves**: save and load of the world, the player and the map knowledge (`spec/save/*`; the save plugin writes chunks today).

## Phase 4: the rest of the client

16. **Audio**: the install's FMOD loaded at run time, the silent default is in place; the sound events and the UI sounds (`spec/audio/*`, UI sounds not observable headless).
17. **World map and minimap**: ten tasks in `agent-queue.md` (`spec/ui/map-*.md`).
18. **Radio and TV**: **not researched** (data format radio line codes exist).
19. **Options and polish**: the options screens, language and translations, performance targets, memory and startup measurements.

## Phase 5: multiplayer

20. **Join and play in a real simulated world**: the packet writers that build the connection details, the chunk streams and the player from the world's own resources; replication parity (`spec/protocol/replication.md`); chat, factions, safehouses, PvP, admin tools and the 76 console commands (`spec/protocol/*`).

## After (the owner's order)

Vehicles (`spec/sim/vehicles.md`, the physics research), animals (`spec/sim/animals-farming.md`, `spec/save/animals.md`), deep crafting (`spec/sim/crafting.md`, `craft-recipes.md`), then the extensions of `extensions.md`.

## Research still missing for this list

Weather and sky drawing; sandbox option effects; trait effects; loot stories, foraging, fishing, trapping; radio and TV; aimed firearms (native); and the stock-client sessions the specs wait on (sneak speed, the remaining player and camera client runs).
