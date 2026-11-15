# Architecture

Goal: near 1:1 behavioural parity with the pinned Project Zomboid build ([versioning](../versioning.md)),
running faster. Private project; see [clean-room](../clean-room.md) for what each role may read.

## Decisions so far

| Area | Decision | Status |
|---|---|---|
| Language | Rust for the engine | decided |
| Game scripts | The game's shipped Lua runs unmodified from the user's install on a Rust Lua runtime ([lua](lua.md)) | decided |
| Lua VM | Direct bindings (no `mlua`; owner accepted 2026-11-04, step 6.1) to a **patched LuaJIT with the JIT on** (owner wants JIT; spike 2.8): a seven-patch series against a pinned `luajit-src` (insertion-ordered tables with the game's constructor order, Java-style number text, Java `%`, lexer rules, library surface with FFI compiled out, text-to-number), plus the game's own `stdlib.lua` and a library-surface shim at VM start. Probe battery: 680 of 751 (patched 5.1: 665), identical with the JIT on, off and at `hotloop=1`; a randomised table-order model check passes (700k comparisons, 0 failures); compiled code beats the same build interpreted on all 12 per-tick workloads (0.38 to 0.92). Patched stock Lua 5.1.5 (4 small patches) stays as the reference baseline and fallback. The game's shipped Lua and mods are never modified. 5.2-compat mode not used | decided (2026-11-03) |
| Simulation storage | Entities and components in packed storage, with no scheduler ("EC without the S"). `hecs` behind an internal facade (owner's decision, 2026-11-03). `bevy_ecs` was considered and not chosen | decided |
| Custom storage backend | A port of a custom archetype backend with fused components is a possible later swap behind the facade, only if profiling justifies it | deferred |
| Rendering | `wgpu` with WGSL; shaders written from a visual spec, not translated from the game's GLSL | decided |
| Window, input, gamepad | SDL3 or winit with gilrs | open |
| Audio | Load the user's installed FMOD libraries (2.03.09 core and Studio, measured) at runtime through our own declarations of 159 functions; never shipped. New crate `pz-audio` (trait, silent default, FMOD loader, minimal fallback mixer); SDL3 stays window, input and the fallback output device. Design: [audio](audio.md). Licence reading and open questions for FMOD and TIS: [legal notes](../legal-notes.md) | decided 2026-11-04 (assistant, on the owner's rule "SDL3 unless replicating FMOD is impossible or very hard"); licence answer pending |
| Video | Skip Bink playback | decided |
| Steam | Load the user's installed `libsteam_api.so` at runtime | to verify |
| Multiplayer | In scope, with full wire compatibility: vanilla clients join our server and our client joins vanilla servers. Same protocol, same replication behaviour | decided |
| Saves | Goal is reading and writing vanilla saves; format specs come from oracle runs and spec writers | open |
| Java mods | Not supported | decided |
| Libraries | Few, well-tested. Write our own only where PZ is domain-specific | policy |

## Crate layout (planned)

**Since the cutover of 2026-11-07 ([ecs.md](ecs.md) section 47)** the workspace is `crates/` (plugins, apps, the scheduler core and the shared libraries under `crates/libs`); the layout described in this section is the one before the cutover: a bare crate name in the tables below (for example `audio/src/fmod/`) is a path of that layout; the shared libraries of group A, `pz-core`, `pz-data*`, `pz-content`, `pz-erosion`, `pz-save`, `pz-protocol`, `pz-lua` and `pz-probe-kit`, moved to `crates/libs/`). The dependency table in force is `xtask/src/allowed.rs`; `crates/DIRECTORIES.md` lists the directories.

44 workspace crates (43 under `crates/` plus `xtask`) in a one-way dependency graph, split by gameplay domain. Domain names are our own gameplay terms, not
the original's package names ([clean-room](../clean-room.md): copying its structure is a derivation).
Horizon's layout (38 crates, one 510k-line gameplay crate, late splits re-exported under old paths) is the
cautionary reference: draw the boundaries now.

### Foundation

| Crate | Owns | May depend on |
|---|---|---|
| `pz-core` | IDs, math, time and tick types (including the tick rate, a parameter of the world), RNG types (`WorldRng`, and `rng::SeedRandom`, the generator that reproduces the original's worlds from a seed text; moved from `pz-data` 2026-11-05, data-split step A1), the world seed (`WorldSeed`: the text and the number derived from it), error types, the one SHA-256 helper (`hash::sha256_hex`; third-party: `sha2`), the repository root and the install named in `.local/config.toml` (`local_config`) | nothing |
| `pz-entities` | Facade over the component store: spawn and despawn, typed queries, tags, generational handles, event queues, deferred commands, dirty flags | core (and `probe-kit`, dev only) |
| `pz-data` | **The core of the readers** of the user's install data: the script text format, the order of the script files and the registry (`script`), the value readers and the shared kind reader every script kind uses, the small XML reader and its inheritance (`xml`), the hash orders, the name tables, the lenient JSON reader, the number text, `profanity` and the small file formats (`misc_formats`), the error type, and the `testing` feature with the helpers for the tests of the kind crates (`test_support`). Every reader crate below depends on it. No gameplay rules, no world building, no random draws. Read-only. | core (an optional dependency, switched on by the `testing` feature for `test_support`, and a dev dependency for the tests; `probe-kit`, dev only) |
| `pz-data-items` | Readers for the script kinds that describe items and what is made of them, above `pz-data`: items merged into typed properties with the key tables, tags and components (`items`), fluids and energies with the blend filters (`fluids`), craft recipes and entity recipes with their links, the world-start checks and the values that follow from settings (`recipes`), evolved recipes, fixings, and the unused kinds (string lists, item and fluid filters, unique and legacy recipes); and `item_world`, the item side of the world read at once (items, fluids, recipes, evolved recipes, linked). One crate because these kinds import each other. Readers only: the weights and ranges worked out from an item are `pz-items`. Added 2026-11-05, data-split step C11 (see [data-split](data-split.md)); read by `pz-items`, `pz-content`, `pz-world`, `pz-actors`, `pz-data-vehicles`, `pz-data-characters` and `pz-data-entity-scripts`; the probe `data_items_probe` writes the `data_fluids` dump | core, data (and `probe-kit`, dev only) |
| `pz-content` | What the install and its mods hold, put together, above the readers of `pz-data`: mod folders, `mod.info`, the version folder, availability, the enabled list and the order the Lua files run in (`mods`; `pz-lua-api` runs the files in that order), and every script kind read once, the recipes linked to the items and the errors that refuse the world collected (`LoadedScripts`, `load_scripts`, `load_world`, `world_or_refusal`). Reads only through `pz-data` and the kind crates above it (`pz-data-items`, `pz-data-presentation`, `pz-data-vehicles`, `pz-data-characters`, `pz-data-entity-scripts`): no rules, no random draws, read-only. Added 2026-11-05, data-split step C1 (see [data-split](data-split.md)); the engine callers are `pz-lua-api` and `pz-server` later, the probes of `pz-actors` and `pz-vehicles` now; the appearance file-reading probe moved to `pz-data-appearance` in step C4 | data, data-items, data-presentation, data-vehicles, data-characters, data-entity-scripts (core and `probe-kit`, dev only) |

### Simulation domains (headless)

| Crate | Owns | May depend on |
|---|---|---|
| `pz-data-text` | Readers for the texts the game shows, above `pz-data`: language folders, the 30 translation tables, `getText`, the named lookups and argument formatting (`translations`), and radio and television channels, scripts, broadcasts and lines (`radio`). Readers only: the lenient JSON reader, the number text helper and the small XML reader they use stay in `pz-data`. The advert segment draws of the radio registry use the world generator of `pz-core`. Added 2026-11-05, data-split step C2 (see [data-split](data-split.md)); no engine caller yet (server boot and the client's language choice will be the first) | core, data (and `probe-kit`, dev only) |
| `pz-data-options` | Readers for the option files the player and the server owner edit, above `pz-data`: the sandbox options and presets (tables, files, the world's saved copy, derived values), the server options with `<server>.ini`, start-up flags and the spawn files a new server gets, the client `options.ini`, and options declared by mods. Readers only: the script text format and the number text helper they use stay in `pz-data`. Added 2026-11-05, data-split step C3 (see [data-split](data-split.md)); no engine caller yet except the probes of `pz-world` (dev only); server boot and the client menu will be the first | core, data (and `probe-kit`, dev only) |
| `pz-data-appearance` | Readers for the files that decide how a person looks, above `pz-data`: clothing items, outfits, decals, the file guid table, the base game's clothing file table, hair, beard and voice styles, and the game, mod and `common/` folders they are read from (`AppearanceData`, `AppearanceSource`). Readers only: the small XML reader they use stays in `pz-data`; the choices made when a character is dressed are `pz-actors` (`looks`). Its `testing` feature gives the tests of `pz-actors` invented appearance files. Added 2026-11-05, data-split step C4 (see [data-split](data-split.md)); engine callers: `pz-actors` | data (and `data-items`, `data-text`, `probe-kit`, dev only: the probe reads the item scripts and the translation tables) |
| `pz-data-presentation` | Readers for the script kinds that describe how things look and sound, above `pz-data`: models and their attachments (`model_scripts`), sounds and their clips (`sound_scripts`), and the small kinds (`small_kinds`: mannequins, sound timelines, clocks, physics shapes, animation meshes, engine RPM tables, runtime animations). Readers only: the script text format and the shared kind reader they use stay in `pz-data`. Added 2026-11-05, data-split step C5 (see [data-split](data-split.md)); read by `pz-content` now, the renderer and `pz-audio` later | data |
| `pz-data-vehicles` | Readers for vehicle scripts and vehicle templates, above `pz-data`: `vehicle` and `template vehicle` blocks merged and finished into vehicles with parts, areas, wheels, seats, containers and physics shapes (`VehicleCatalog`, `VehicleScript`). Readers only: the crawl-in offsets worked out from them are `pz-vehicles` (`crawl`). Its finish step looks key ring items up in the item catalog, so it reads the item catalog of `pz-data-items`. Added 2026-11-05, data-split step C6 (see [data-split](data-split.md)); read by `pz-content` and `pz-vehicles` | data, data-items |
| `pz-data-characters` | Readers for the script kinds and files that describe characters, above `pz-data`: traits and professions (`character_definitions`), timed actions (`timed_actions`), ragdoll and physics hit reaction lists (`ragdolls`), and animation set and action group XML with its inheritance (`animsets`). Readers only: the trait exclusion closure is `pz-actors` (`trait_exclusions`). Hit reactions look item names up in the item catalog and trait experience boosts use the perk list, so it reads `pz-data-items` (items, recipes). Added 2026-11-05, data-split step C7 (see [data-split](data-split.md)); read by `pz-content` and `pz-actors`; the probe `data_characters_probe` writes the `xml_inherit` dump | data, data-items (and `probe-kit`, dev only) |
| `pz-data-entity-scripts` | Readers for entity scripts and UI skin scripts, above `pz-data`: entities with their components, sprite and UI configuration and crafting menus (`entities`), and skins built from `xuiSkin` scripts and their imports, the style variables and the system colours (`xui_skins`; the two import each other, so they share a crate). Readers only: the script format, the value readers and the number text (`text_number`, which the skin colour texts share with the option files) stay in `pz-data`. They look at item components and craft recipes, which are `pz-data-items`. Its `testing` feature gives the tests of `pz-content` an invented skin config. Added 2026-11-05, data-split step C8 (see [data-split](data-split.md)); read by `pz-content`; the probe `data_entity_scripts_probe` writes the `data_colors` dump | data, data-items (and `probe-kit`, dev only) |
| `pz-data-maps` | Readers for the map files, above `pz-data`: the `Map` setting and map folders (`map.info`, lot directories), cell headers, squares files, rooms and buildings combined over folders into the meta grid, chunk zombie intensity and collision summaries, the zone tables and street zones, spawn point files and spawn regions, the world map file, the small Lua data reader these files need (`lua_tables`), and the basement files (stamps, `basements.lua` definitions and locations, the saved placement file). Readers only: the rules that build a world from them (spawn draw, zombie-free noise, basement placement, stamping, the objects of a new chunk) are in `pz-world`. Its `testing` feature gives the tests of `pz-world` invented map folders. Added 2026-11-05, data-split step C10 (see [data-split](data-split.md)); read by `pz-world`; the probe `data_maps_probe` is the load-time survey `map-survey`, and the map dumps of the harnesses are written by `pz-world`'s `world_map_probe` | data (and `probe-kit`, dev only) |
| `pz-data-tiles` | Readers for the tile definition files and the sprite name table, above `pz-data`: the binary tile files of the install and of mods (`stock_tile_files`, `mod_tile_files`), the entity scripts' sprites, the sprite table with each sprite's id, object type, properties and flags (`SpriteTable`, `Sprite`, `load_sprite_table`), the rules over each tileset that the table stores (open doors, car stoppers, moveable groups, offsets and sprite grids: `rules`, kept whole), the values Lua reads from a sprite (`view`), and the companion files of the renderer (`companion`: seating, seams, geometry, sprite models, depth). Readers only: the weight of a moveable item is `pz-items`. Added 2026-11-05, data-split step C9 (see [data-split](data-split.md)); read by `pz-world`, `pz-erosion`, `pz-items` and `pz-render-shared`; the probe `data_tiles_probe` writes the dumps of the harnesses `data_tiles` and `tiles_companion` | data (and `probe-kit`, dev only) |
| `pz-items` | Items, containers, inventory, weight, fluids, food, and crafting recipes; also the weight a moveable item takes from its world sprite (`moveable_weight`, moved from `pz-data` 2026-11-05, data-split step A3) | core, entities, data, data-items, data-tiles (and `data-appearance`, `probe-kit`, dev only: the probes) |
| `pz-world` | Squares, chunks, cells, objects on squares, rooms and buildings. Builds the world for a seed from `pz-data` and `pz-erosion` (`WorldBuilder`, `WorldMap`, since 2026-11-04 step W2) and exposes it through the `WorldView` and `WorldLoad` traits; The stored zombie intensity of a chunk through the noise mask is `zombie_map` (`ZombieIntensity`, `IntensityMask`, `MapIntensity`; 2026-11-06, read by the zombie population); `FlatWorld`, the hand-built test double, sits behind the `testing` feature ([world](world.md)). Saves overlay the world through `pz-save` (step W11, read only: chunk files replace making a chunk; writing is later). Also the spawn draw (`spawn_draw`: where a new player starts) and the zombie-free noise mask (`intensity_noise`), moved from `pz-data` 2026-11-05 (data-split step A1). The state of doors, windows, curtains, light switches and barricades (`object_state`: the state types, the pure rules and the changes; kept by the chunk, so every `&dyn WorldView` answers `object_state`, [world](world.md) deviation 20; 2026-11-06) | core, entities, data, data-items, data-maps, data-tiles, items, erosion, save (and `probe-kit`, `data-options`, dev only) |
| `pz-climate` | Time of day, seasons, weather, temperature | core, entities, world |
| `pz-erosion` | Erosion: how the natural ground gets its grass, plants, bushes and trees by position, clock and date ([spec](../../spec/data/erosion.md)): the draw table loader (prepare-step file, hash checked, refused when missing), the noise lattice, soil class, record decision, growth by the clock, pictures, the calendar of seasons and the clock, and the chunk-load hook as a plain function. Added 2026-11-04 as its own crate because the rules need only numbers and sprite names, not the world, so they can run in the harness without the world crate; the world loader and the renderer call it (the render world source since 2026-11-04). Third-party: `sha2` (fingerprint of the draw table); the probe uses `serde_json` | core (`pz-data`, `data-tiles` for tile definitions and `probe-kit`, dev only) |
| `pz-light` | Light propagation and per-square light (a native subsystem) | core, world, climate |
| `pz-vision` | What a viewer can see, one shared implementation (owner decision 2026-11-04): the line of sight between squares (`line_clear`, could-see per level, the dedicated server's variant), the view cone with the cosine law and the near circle, the cone value and its smoothing, the seen memory per local player, level and chunk. Reads the world only through `WorldView` (including the state of doors, windows and curtains, and the barricades that stop sight, 2026-11-06); the brightness of the viewer's square is a parameter, not a dependency. Fog of war, the cut-away flags, the server's player visibility and zombie senses read its results, render only draws ([vision](vision.md)). Added 2026-11-05 | core, world (and `probe-kit`, `entities`, dev only: the probe, and the tests that change door states with the world editor) |
| `pz-nav` | Pathfinding, collision queries, polygon clipping (native subsystems). Built so far (2026-11-06, [nav](nav.md)): the path finder, a pure query `PathFinder::find_into(&dyn NavView, PathRequest, &mut Route)` over a read-only view of squares (obstacle, edge pieces, stairs), costs as data (`Tunables`), the request/answer delay rule apart (`AnswerQueue`), a hand-built `Arena` for tests and probes, and `WorldNavView` + `NavCache`, the view over a real `WorldView` (tile facts `WalkFacts` from the catalog, door and window state from `object_state`, cache per chunk revision; `door_is_open_between` for the zombie desk); collision queries and polygon clipping not yet | core, world (and `probe-kit`, `entities`, dev only: the probes and the real-map tests) |
| `pz-actors` | What every character shares: body and injuries, moodles, skills and traits, state machines, animation state, and how a character looks when created (`looks`: the clothes of an outfit, the hair, beard and hair colour drawn for it; reads the appearance files of `pz-data-appearance`; and `trait_exclusions`, the traits a trait excludes once granted traits are counted, moved from `pz-data` 2026-11-05, step A3) `placement` (where a character stands and which way it faces: `Position`, `Facing`; 2026-11-06, for the zombies and the players they follow). | core, entities, data, data-appearance, data-characters, data-items, items, world, climate (and `probe-kit`, `content`, dev only) |
| `pz-zombies` | Zombie behaviour, perception, attacks, and population management (a native subsystem). Built 2026-11-06: stats drawn from the `ZombieLore` options, sounds and hearing, sight, reaction timing, following a route and crossing what is on it, the Zombies phase's `ZombieSystem` ([zombies](zombies.md)); no combat. The population (2026-11-06, [zombies](zombies.md) section 7): `population/` makes the zombies of a loaded area from the chunks' intensity and the options, keeps records of the areas that are left and gives them back, and handles redistribution, respawn, console events and called hordes; state, pure rules and a thin wrapper kept apart | core, entities, actors, nav, light, world, vision (and `probe-kit`, dev only). `core` and `entities` added 2026-11-06 (both below `actors`' own edges); the crate cannot depend on `sim`, so the harness probe lives in `sim/examples/zombie_probe` |
| `pz-animals` | Animals and their care | actors, nav, world |
| `pz-vehicles` | Vehicles, parts, physics (a native subsystem), seating; so far the crawl offsets worked out from a vehicle script (`crawl`, moved from `pz-data` 2026-11-05, data-split step A3) | actors, items, world, nav, data, data-vehicles (and `probe-kit`, `content`, dev only) |
| `pz-sim` | Composition: the tick loop (rate set by the mode: server 10, client and solo 60 per second) and the hand-ordered update phases, events. No Lua, no I/O. The Zombies phase runs `pz-zombies`' `ZombieSystem` over every zombie, hears the sounds posted to the `NoiseQueue` and asks routes of the path service through `ZombieDesk` (2026-11-06, [zombies](zombies.md)). The Zombies phase first gives the optional `PopulationService` the players' loaded areas and the world age (`World::enable_population`, [zombies](zombies.md) section 7). The Nav phase hands back route answers: `PathService` (route requests of characters over `WorldNavView`, answered after the measured delay, [nav](nav.md) section 5). Also the day the public water, electricity and alarm batteries stop, drawn when a world begins (`shutoff`, moved from `pz-data`'s sandbox option values 2026-11-05, step A3; it needs no `pz-data` edge) | core, entities, items, world, climate, light, nav, actors, zombies, animals, vehicles; vision (allowed in `allowed.rs`; a dev edge since 2026-11-06 for the doors and windows probe) (and `probe-kit`, dev only: the engine-path case runner, 2026-11-04). Table matched to `allowed.rs` and the manifests 2026-11-05: the shorthand "all domain crates" is the explicit list |
| `pz-save` | Reading and writing vanilla saves: codecs with no engine state (dropped `pz-sim` on 2026-11-04, `pz-world -> pz-save -> pz-sim -> pz-world` was a cycle; applying a save to the engine belongs to the domain crates and `pz-server`; the unused `pz-data` edge was dropped by data-split step D1, 2026-11-05) | core (and `probe-kit`, dev only) |

### Scripting

| Crate | Owns | May depend on |
|---|---|---|
| `pz-lua` | Lua VM binding, event registry, handle userdata, the compat-suite runner. Knows nothing about game domains. Its own Lua (the failure rules) is a `.lua` file in `crates/libs/lua/lua/`, embedded with `include_str!` through `engine_script` (2026-11-05) | core |
| `pz-lua-api` | The Lua-visible API: the run-time API surface list installed as placeholders (`spec/lua-api/`) plus hand-written implementations; the stale-handle check over the entity store; the boot shims as `.lua` files in `lua-api/lua/`, embedded at compile time (2026-11-05) | lua, sim, entities, items, world, climate, light, nav, actors, zombies, animals, vehicles; vision (allowed in `allowed.rs`, no manifest edge yet); audio (the sound trait and request types only); data and data-presentation (the sound scripts' files for the client's sound table, 2026-11-11) (and `probe-kit`, dev only). The shorthand "all domains" is the explicit list (2026-11-05) |
| `pz-lua-ports` | Rust ports of built-in gameplay Lua (Track P, `origin: ported`, step 6.5), each behind a run-time toggle; its own crate so the release gate can replace or drop it | core, lua, lua-api, sim |

### Network

| Crate | Owns | May depend on |
|---|---|---|
| `pz-protocol` | The vanilla wire protocol: packet types and codecs, handshake, version checks. Pure data, no I/O. Specified from packet captures and oracle sessions | core |
| `pz-net` | Transport compatible with the original's (reliability, ordering, channels), connection handling, replication to and from vanilla clients, Steam integration (loads the user's installed library) | core, entities, protocol, sim |
| `pz-server` | Headless dedicated server library and binary: sim, Lua, net, save | sim, lua, lua-api, net, save. `lua-ports` was allowed in `allowed.rs` but never a dependency; removed from the allowed row 2026-11-05 (add it back with the first port that the server runs, step 6.5) |

**`pz-net` shape (2026-11-05, roadmap 7.1).** The transport and the sessions are pure state machines: received datagrams and a
clock in (`handle_datagram(now, bytes)`, `update(now)`), datagrams to send (`pop_datagram`) and typed events (`pop_event`) out,
plus `next_wake` for a socket loop. Only `socket` touches `std::net::UdpSocket`. Layers, bottom up:
`transport::Connection` (reliable, ordered and split delivery, delayed acknowledgements, resends, NAK, pings, the silence
timeout; it does not know which side it is on), `transport::ClientTransport` (the client's offline and connected handshake around
a `Connection`), `session::ClientSession` (the login script and the first seconds in the world, the same steps as the Python bot).
Settings (`transport::Settings`) hold every timer with its source; `Settings::server()` already carries the server's measured
values (40 ms resend, 10 s silence). **Server role (built 2026-11-05, step 7.2 first slice):** `transport::ServerTransport` answers the offline handshake for any
number of clients (replies 1 and 2, the unconnected pong, the incompatible-protocol reply) and keeps one `Connection` per client
address with `Settings::server()`; `server::Server` ties it to one `ServerSession` per client (the server half of the login
script `spec/protocol/login-handshake.md` L1 to L12, the answers in the world, and the packets the server repeats on its own:
clock sync every 10 s, health every 0.5 s and so on). Everything is a pure state machine; `socket::ServerEndpoint` is the
socket adapter, sharing `socket::UdpSocketHandle` with the client's `UdpEndpoint`. What the server sends that comes from a world
is asked of a `server::ServerContent`, the seam where the world and the simulation plug in. Today its only implementation is
`replay_content::ReplayContent`, a **replay stub**: recorded stock-server traffic (cap12 and two more captures, prepared by
`tools/protocol/replay_content.py` under `.local/golden/net_replay/`, never committed) played back byte for byte, with no game
logic (owner decision 2026-11-05: test a vanilla client against a server of ours early). The replay tests in `net/tests/`
(recorded server traffic into the client) have their mirror in `server_link.rs` (the client session against the server through a
lossy link) and `server_session.rs` (the server session on its own). Harnesses: `net_stub_bot` (Python bot and Rust client over
UDP) and `net_stub_client` (the stock client). The example binary is `net/examples/stub_server`.
`pz-net` currently depends on `pz-protocol` only; `pz-entities` and `pz-sim` come back with replication.

**New tree (2026-11-07, ecs.md section 39).** `crates/plugins/runtime/net` is the same `pz-net` as a plugin: the transport and the client session are `logic/` (taken over), the server session is the components of a session entity with its rules in `logic/script`, `Server` is a chain of 18 single-purpose systems in the `Net` stage, `ServerContent` stays the seam (a resource with builder systems), and `AccountBook` is a resource. It is the vanilla backend only; the owner's own networking plugin is not part of it.

### Client

| Crate | Owns | May depend on |
|---|---|---|
| `pz-assets` | Runtime decoding of textures, texture packs, models, animations, fonts (the unused `pz-data` edge was dropped by data-split step D1, 2026-11-05) | core (and `probe-kit`, dev only) |
| `pz-render-shared` | The renderer core: `gfx` (device, resources, render graph), `scene` (the snapshot read from the sim), `overlay` (the 2D drawing layer the Lua UI calls, used by every view), and the pass and buffer interfaces that views plug into. **Built so far (M1 first slice, 2026-11-03), pure CPU except the `gpu` and `view` modules (2026-11-05: `GpuContext`, the `RenderView` trait, `ViewDescription`, `RenderTarget`, `FrameMaker`):** the scene file and its shots, the projection, the render sidecar, sprite images with their depth levels, the squares of the world as the map files place them, the field of view and level rules, and the `Frame` (atlas plus sprites in drawing order) that a view draws. The `gfx` layer stays in the view crate until a second view needs it | core (the one hash helper, `pz_core::hash::sha256_hex`), assets, data-tiles (tile definitions and the client files: geometry, door skins, overlay tables; no `maps` readers since W9; `pz-data` itself no longer since C9), world (reads squares through `WorldView`; since W3), vision (could-see and can-see for the cut-away flags; since W9), domain crates (read-only state), settings (since 2026-11-05: `switches.rs` declares the render switches and builds `RenderRules` from the resolved values; no profile logic in the render crates), options (since 2026-11-10: the typed group `AimMarkerOptions`, the stock's own options for the aim marker, read under the stock's names), wgpu (the `gpu` device and the `view` interface, 2026-11-05; no `pz-erosion` since W9), entities (dev only: the tests of object states, 2026-11-06) |
| `pz-render-vanilla` | The isometric view that reproduces the vanilla look. The parity target; built first. Holds the wgpu device (hardware, or a software adapter when there is no GPU), the WGSL tile shader and the offscreen draw; `examples/offscreen` is the offscreen render mode | render-shared (and `core`, dev only: the offscreen example) |
| `pz-render-ui` | The painter of the interface (interface step U2): the draw list of one interface frame (`pz-ui`'s quads and clip changes) as pixels on a texture, in one render pass with a stencil for the clip; the last pass after the world's passes. Pure planning (clip state, batches) apart from the GPU half | ui, assets, render-shared |
| `pz-render-enhanced` | Far future: the 3D first/third-person view and visual effects, plugged into the render graph through shared's interfaces ([plan](../plans/enhanced-rendering.md)). The crate exists from day one as an empty no-op placeholder and stays empty until that plan starts. Never required to run the game | render-shared |
| `pz-platform` | Window, input, gamepad, and the audio output device for the fallback mixer (SDL3 audio stream). Audio logic does not live here | core, SDL3 (the `sdl3` crate, in use since 2026-11-04) |
| `pz-audio` | Created 2026-11-05 (tasks A2 and A3 of [audio](audio.md)). The sound backend trait `SoundBackend` (`backend`), generation-safe `SoundId`s, the `Silent` and `Recording` backends, `SoundTable` (the sound scripts' view) and `Emitter` (the Lua-visible emitter model), `EventCatalogue` (what the loaded banks hold), `AudioMode` and `open_backend` (`audio.mode` and `PZR_AUDIO`, silent by default), and the `Fmod` backend (`fmod`): the dynamic loader for the user's installed FMOD, 159 declared functions, one audio thread with a bounded command queue. `unsafe` lives in `fmod::sys` only. **Still to build:** the fallback mixer (task A10). Knows no window library | core (third party: `libloading`; `serde_json` for the probe example, dev only) |
| `pz-client` | Client executable. Single player talks to an in-process `pz-server` through the same interface as a remote one | core (the repository root and the install of `.local/config.toml`), render-shared, render-vanilla, render-enhanced (optional, behind the `enhanced` cargo feature, default off), platform, audio, settings, assets, net, server, lua-api, render-ui (the main menu window), allocator (the process's `#[global_allocator]`). `lua-ports` was allowed in `allowed.rs` but never a dependency; removed from the allowed row 2026-11-05 |

### Tools

| Crate | Owns | May depend on |
|---|---|---|
| `pz-harness` | Scenario types shared with the oracle runner, snapshot encoding, comparison helpers | core, sim, lua-api |
| `pz-allocator` | The program's memory allocator (queue task MEM9, 2026-11-14): names the allocator of a build by Cargo features (glibc's by default; jemalloc, mimalloc, rpmalloc), `release_free_memory` for the glibc trim after a world drop; the client installs it as its `#[global_allocator]` and the probes' counting allocator forwards to it. [allocators](../performance/allocators.md) | none |
| `pz-probe-kit` | Created in step 4.4 (2026-11-03). What every crate's harness probe (`examples/probe`) shares: install paths (`repo_root`, the oracle install of `.local/config.toml`), common command-line options, JSON lines (an ordered JSON value that `serde_json` writes), JSON file helpers, the value files with which a domain crate's probe hands a moved rule's result to a `pz-data` dump line (`rule_values`) and the dump line encodings of the harness format. A dev dependency of the crates that have probes (`pz-data`, `pz-data-items`, `pz-content`, `pz-data-appearance`, `pz-items`, `pz-erosion`, `pz-entities`, `pz-assets`, `pz-actors`, `pz-vehicles`, `pz-save`, `pz-world`, `pz-lua-api`; not `pz-render-vanilla`, whose rule is to depend on `pz-render-shared` only); no game logic | core, allocator (matched to `allowed.rs` 2026-11-05; allocator 2026-11-14, the counting allocator forwards to the build's allocator) |
| `pz-log` | Created 2026-11-12 (logging task L1; [logging](../plans/logging.md)). The logging facade: levels, categories (native, with the stock category the same line also goes under), the `error!`..`trace!` macros whose call sites cache which outputs want them per filter generation, the compat sink (the stock's console and `Logs/` files in the stock's shapes) and the native sink (own text or JSON-lines files), the ring of the last lines, the redactor. No workspace dependency; every crate may use it | none (third party: `libc` for the local time of the stamps) |
| `pz-settings` | Created 2026-11-04. Engine settings ([engine settings](engine-settings.md)): the switch registry (id, slug, leaf namespace, kind, scope, restart flag, description, declared as plain constants by the owning crates and passed in at start-up), namespace-tree profiles resolved to a boolean per switch with the reason, the `pzr-settings.toml` loader, the default < file < command-line chain, `explain` and `list`, and the server-wide values sent to joining clients. No domain crate and no game logic. Third-party: `toml`, `serde` | nothing (`core` allowed, not used yet) |
| `pz-options` | Created 2026-11-08. The stock game's own options as resources ([engine settings](engine-settings.md), "Two layers"): the client options `options.ini`, the server ini and the sandbox variables over the readers of `pz-data-options`, typed groups of the client options, `option.NAME=VALUE` overrides, write-back in the stock's formats and the setter API for the Lua class. The engine's own settings (`pz-settings`) never repeat a name it holds | `pz-entities`, `pz-data-options` |
| `xtask` | Repository tasks, the dependency-rule check, the public-tree check | nothing in the game |

### Rules

- A crate may depend only on what its row lists. `xtask` fails the build on any other workspace dependency.
- Domain crates know nothing about Lua, networking, rendering or windowing. `pz-sim` knows nothing about Lua.
- Domain crates talk to each other through entities, components and events, not through each other's internals. If two
  domains need each other, the shared part moves down (usually into `pz-actors` or `pz-world`) or the link
  goes through `pz-sim` events.
- `pz-render-vanilla` depends only on `pz-render-shared`. Vanilla never depends on `pz-render-enhanced`, enhanced
  depends only on shared, and `pz-client` links enhanced only behind the `enhanced` cargo feature (default off),
  so the game builds and runs without it. The enhanced crate is an empty placeholder until the far-future plan
  starts.
- Server state and client presentation state are separate types. There is no single type that holds both.
- Only the `pz-render-*` crates, `pz-platform`, `pz-client` and `pz-audio` depend on `wgpu`, the window library or audio; `pz-lua-api` also depends on `pz-audio`, for its trait and request types only. `pz-audio` itself knows no window library.
- **The world is built by `pz-world` and read through the `WorldView` trait** (owner decisions 2026-11-04; design in
  [world](world.md)). Render, the shared vision crate, zombies and the Lua API read squares, objects, rooms and buildings through the
  view and never load map files; the sim writes through `WorldEditor` and deferred `WorldCommands`. Rows edited 2026-11-04 with
  `xtask/src/allowed.rs` (steps W0 to W2): `pz-world` gains `pz-erosion`, `pz-save` and `probe-kit` (dev), `pz-save` lost `pz-sim` (a cycle
  otherwise) and is now core, data, probe-kit, and `pz-zombies`, `pz-sim` and `pz-lua-api` may depend on the vision crate `pz-vision`.
  The `pz-vision` row (core, world, probe-kit dev) was added with the crate on 2026-11-05 (owner approval 2026-11-04) and the crate count is 31 here and in `CLAUDE.md`.
  The edge `pz-light` to `pz-vision` is not approved (the brightness of the viewer's square is passed in as a parameter). Still to come:
  `pz-render-shared` lost `pz-erosion` and gained `pz-vision` on 2026-11-05 (step W9, first half: the cut-away flags read the vision crate); it
  already had the `pz-world` row. `pz-client` and `pz-render-vanilla` rows are unchanged: the client reaches the world and the GPU device
  through `pz-render-shared` types (the `view` and `gpu` modules, `world::open_world`) and names a renderer in one place, `views.rs`.

### What belongs in `pz-data` (owner decision, 2026-11-03)

`pz-data` reads files into plain records. It is not where rules live. Rule of thumb: if the original does it while
reading a file (defaults, merging, name and id rules), it stays; if it is a gameplay or world rule that could be
called on its own, it goes to the domain crate that owns that behaviour. The first pass put several rules in
`pz-data` because the harnesses compared them as parsed output. They move, and the harness probes follow (a harness
declares the crate its probe lives in, so this costs nothing in the runner):

| Now in `pz-data` | Moves to | Why |
|---|---|---|
| `maps/objects/` (placing tiles into squares, floors, trees, windows, curtains when a chunk is created) and the basement rules `maps/basements/{placement,merge,world,chunk}.rs` | `pz-world` | World building, not file reading. The file readers (`maps/` headers, squares, rooms, stamp files, `basements.lua`, the saved placement file) stay (since step C10 in `pz-data-maps`). **Done 2026-11-05** (`pz_world::objects`, `pz_world::basements`) |
| `maps/spawn_draw.rs` (a new player's spawn draw), `maps/intensity_noise.rs` (the zombie-free noise mask) and `seed_random.rs` (the seed-text generator) | `pz-world` (`spawn_draw`, `intensity_noise`) and `pz-core` (`rng::SeedRandom`) | World rules and the one RNG home. **Done 2026-11-05** ([data-split](data-split.md) step A1) |
| `appearance/dressing/` (wearing an outfit) and `appearance/hair_choice/` (the hair, beard and hair colour drawn for an outfit) | `pz-actors` (`looks`) | Character rules with random draws. The appearance file readers stay (step C4 moved them to `pz-data-appearance`). **Done 2026-11-05** ([data-split](data-split.md) step A2); the probe lines are `pz-actors`' `actors_probe looks` |
| `vehicle_scripts/crawl.rs` (crawl offsets from wheel geometry) | `pz-vehicles` (`crawl`) | Vehicle geometry rule. Script parsing stays; the derived offsets are computed by the vehicle crate from the parsed script. **Done 2026-11-05** ([data-split](data-split.md) step A3); the script no longer stores them |
| `tiles/rules.rs` multi-tile grid solving (`apply_sprite_grid` and its facings) | stays whole in `pz-data-tiles` (moved with `tiles`, step C9) | Not moved (step A4 dropped 2026-11-05, [data-split](data-split.md)): it runs inside the sprite table build, below `pz-world`, and writes stored sprite properties, so it is tile-file normalisation, not a placement rule |
| `character_definitions/exclusion.rs` (transitive trait exclusion closure) | `pz-actors` (`trait_exclusions`) | Character rule. Reading the definitions stays. **Done 2026-11-05** (step A3); the catalog lists each trait's own exclusions and the owner applies the closure |
| `tiles/moveables.rs` (the weight of a moveable item from its sprite) | `pz-items` (`moveable_weight`) | Item rule. **Done 2026-11-05** (step A3); the edges are to `pz-data` (`items`) and, since step C9, `pz-data-tiles` |
| `options/sandbox/derived.rs`, the shutoff-day draw only | `pz-sim` (`shutoff`) | A random draw at world start; `pz-sim` owns the clock and the world's random streams. The tables of derived values (day length, start hour, compost hours) stay. **Done 2026-11-05** (step A3) |
| `items/derived.rs` (weapon ranges, discomfort, defence caps, spice, loot category) and `items/fluid_container.rs` random draw | `pz-items` | Gameplay rules and spawn-time randomness. The parsed item record keeps the raw values. **Done 2026-11-03**: `pz-items` `loot`, `use_rules`, `fluid_spawn`; the typed key reads stay in `pz-data` (`items/accessors.rs`) |

New crates are allowed where a rule has no good home in the existing ones (owner, 2026-11-03): for example a
`pz-chunkgen` for building squares from map chunks if `pz-world` gets too large, or a `pz-rules` for small pure
rules shared by several domains. The implementer proposes each new crate in the roadmap log with its allowed
dependencies, adds it to the workspace, `xtask/src/allowed.rs` and the crate table here, and keeps the graph one-way.
Do not create one crate per function; a new crate needs more than one module's worth of code or a different set of
dependencies.

`pz-data` itself never draws random numbers and never depends on a domain crate. If a harness compares a derived
value, the probe lives in the crate that owns the rule. Tracked as roadmap step 4.4.

### Ideas taken from Horizon

- **Local prepare step.** The `pz-prepare` binary (not built yet; it will live in `pz-content`) converts the user's install data into a local
  cache under `.local/` (parsed scripts and tiles, a map index). The engine loads the cache, so it does not parse
  1.8 GB of maps on every start. The cache is never shipped and is rebuilt from the install.
- **One probe binary per substantial crate.** Each domain crate has `examples/probe/` with one binary and a
  module per probe, as `horizon-world` does. Harness selection can then follow compile dependency info, which
  works only because the boundaries above are fine-grained.
- **The Lua API list is run-time data, not generated source** (decision 2026-11-05, [lua](lua.md), "Where the API list
  lives"). `tools/gen_lua_api` writes `.local/lua-api/surface.txt` from the oracle runs; `pz-lua-api` reads it at start and
  installs a placeholder for every name. Nothing generated is committed and the crate builds without the file.
  Hand-written behaviour lives in ordinary modules and replaces placeholders by name.
- **Small crates, few of them.** Merge pairs if one never changes without the other. Do not split further
  without a build-time or harness-selection reason; measure with a build-times script like Horizon's.

## Simulation storage: entities and components, no scheduler

- **As much as possible is an entity (owner, 2026-11-03):** the player, zombies, animals, vehicles, items on the
  ground, and also the objects on squares: doors, windows, walls, furniture, containers, trees, lights, plants,
  stairs. Each is an entity with components (position, sprite, flags, and kind components such as door state, window
  state, container contents, light source). Reason: one storage, one query model, per-component dirty tracking, and
  cache-friendly iteration for the systems that touch them (lighting, fire, growth, rendering).
- **What stays an array:** the terrain grid. Squares and chunks are dense arrays indexed by coordinates (square flags,
  room ids, collision summary, floor). Each square also holds an **ordered list of the entity ids on it**: the order is
  part of the behaviour (objects on one tile are painted in list order, `spec/render/draw-order.md`), and Lua's
  `getObjects()` returns that list. The list is the spatial index; there is no separate one.
- **Stateless decoration lives in the terrain grid (owner, 2026-11-03):** a plain floor, wall or ground-cover sprite that
  nothing can change is stored in the square as a packed sprite id, not as an entity. No spike needed. The square's
  ordered object list holds either a packed sprite or an entity id, in the original's order, so draw order and
  `getObjects()` still see one list. A packed sprite is promoted to an entity the first time something needs it to have
  state or a Lua handle (a mod asks for the object, the player interacts with it, a property is changed); the promotion
  keeps its place in the list and its handle stays stable from then on.
  Stateless means no state beyond existing and having a sprite, not unchangeable: destroying or replacing a packed
  object (a sledgehammer on a wall, picking up furniture) is an edit of the square's list that marks the square dirty
  for replication and saving, and needs no entity.
- **One packed store for every inert object, whoever made it (owner, 2026-11-03):** map-placed and player-built objects
  with no behaviour live in the same place, the square's ordered object list, in the same packed form. There is no
  separate "built objects" table. A packed object is a small record: sprite id, flags and a few bytes of inert state
  (health, material, owner id). Walls, floors, fences and other simple pieces are packed no matter who placed them.
- **Stateful or behavioural objects are entities, never packed:** contents (containers), changing state (doors, windows,
  lights with fuel or power), growth or processes (plants, generators), attachments (barricades), mod data, or a Lua
  handle held by something. Their entity id sits in the same square list, so the list stays one ordered list of packed
  records and entity ids. A packed object that gains such state is promoted to an entity in place (list place and
  handle stable); no demotion.
- **Updates to the packed store must stay cheap.** The list per square is a small inline array (most squares hold a
  handful of objects) that spills to the heap only when long; insert and remove are edits of that short list, and each
  edit sets a per-chunk dirty bit for replication and saving. No per-edit allocation in the common case, no global
  lock, no rebuild of a chunk-wide structure. Measure edit cost with the loaded-area benchmark (add an edit case:
  place and remove thousands of packed objects per second) before `pz-world`'s layout is final.
  **Saves must round-trip (design constraint, owner question 2026-11-03):** a save is a serialised description of each
  object and the in-memory form is a cache of it. Writing turns a packed record into the original's object record, an
  entity into its full record. Reading decides per record: if it carries only what the packed record holds it is packed,
  otherwise it becomes an entity or keeps its extra bytes attached unparsed; nothing is ever silently dropped. The
  square list order is saved as it is. Every save we can make must load and save back unchanged (the step 9.1 gate).
  The save format is specified for the server world folder (`spec/save/`, version 251: layout, chunk files, item records, vehicles, player head, world dictionary; 1,344 of 1,344 chunk files round-trip byte for byte in `tools/save/`). Still open: corpses, the player's stats and body-damage tail, about 14 world-level files, single-player layout (`spec/QUESTIONS.md`, `save.*`).
  **Layout decision (owner delegated, 2026-11-03; edit-rate benchmark, `docs/plans/spikes/entity-store.md`, "Packed-store
  edit rate"):** `pz-world` stores square object lists in a chunk arena: per-square ranges inside one allocation per chunk,
  rooms starting at 4 elements, intrusive free lists, 12-byte list elements (a packed record, or an entity id marked by a
  flag bit), a per-chunk dirty bit set by every edit. Reasons: fastest walks and mixed workload, about ten times fewer
  allocations per edit, one allocation per chunk load, and chunk-wise save and send map straight onto it. Edits measured
  10 to 65 ns, promotion about 100 ns. Revisit the room table once real objects-per-square counts and the save format
  (step 9.1) are known; the hand-written inline array of four is the fallback.
  What the original keeps per built object, and which built objects are inert, is for the item and world specs to
  measure (the oracle can build things). Measured so far (`docs/plans/spikes/entity-store.md`): packed about 11 bytes and
  1.7 ns per object to walk, entity about 53 bytes and 19 ns, so the packed form wins on memory and walks and the
  difference is small at loaded-area sizes; the tiering is for consistency with the world, saves and network.
- Dynamic entities (zombies, players, animals, vehicles, items on the ground) are entities with components in packed storage. There is no system scheduler: each update
  phase is a plain function that iterates queries, and `pz-sim` calls the phases in a fixed, hand-written order.
- Sim code does not call the storage library directly. It uses the small facade in `pz-entities`: spawn and
  despawn, typed queries, tags, event queues, deferred commands. This keeps a later storage swap local.
- No scheduler is deliberate: the original's update logic is imperative loops in a fixed order, so implementing
  it from specs as plain phase functions is simpler and less error-prone than declaring scheduler
  parameters and ordering edges for every rule.
- Proposal (2026-11-06, not decided): a scheduler and plugin model ported from the owner's own engine, built as a second tree; see [ecs](ecs.md). The bullets above stay in force until the owner accepts it.
- Structural changes (spawn, despawn, adding or removing a component) made during iteration are deferred and
  applied at phase boundaries.
- Relationships (a vehicle's passengers, a container's items) are components that hold entity ids.
- Change tracking for replication and render dirty flags is explicit: a dirty component or flag set by the code
  that changes the value. The storage library provides none.
- Parallelism is manual: crowd updates run over query batches on worker threads, joined before any Lua callback.
- Entities are exposed to Lua as userdata (or a table/pair), never as a bare number: the raw handle bits
  (`generation << 32 | slot`) stop fitting a Lua 5.1 double once a slot's generation reaches 2^21 (spike 2.4).
  A handle is a directory slot, a generation and a kind (12 bytes), never a raw pointer and never a place: the directory (one 16-byte
  slot per handle) says which shard stores the entity and its id there, so the handle stays valid when the entity migrates between
  shards (built and measured 2026-11-04, `docs/plans/spikes/entity-store.md`, "Region sharding and the migration-safe handle"). Queries
  and deferred commands use the quick shard-local `EntityId`, which is valid only until the entity despawns or migrates. A Lua method
  checks the components it needs, and a stale handle raises a Lua error.
- Use a fixed timestep. No global singletons: world state is passed in.

## The Lua bridge in this architecture

How the Lua-Java bridge semantics ([lua](lua.md), "Bridge semantics") map onto the crates. No change to the crate
layout is needed.

- **Class registry.** `pz-lua-api` holds a registry of the Lua-visible classes. Each class has a kind tag, the
  components its methods need, and a parent class. Method tables chain from parent to child, which reproduces
  inheritance without inheritance in the entity model. Methods are plain Rust functions over an entity id and
  its components. Each class's method table is an ordinary mutable Lua table reachable through
  `__classmetatables[Class.class].__index`, so mods can hook methods as they do now. A hook affects Lua-side
  calls only, because calls made by Rust code do not go through the table.
- **Lua state ownership.** The Lua state belongs to the host, not to `pz-server`. `pz-server` receives a handle to
  a Lua environment. In single player, where the original appears to use one environment for client and server
  files (to verify, roadmap step 6.6), the host gives the same state to both halves, so globals set by a server
  file are visible to client files. A multiplayer client and a dedicated server each own their own state.
- **Teardown and reload.** The state is destroyed and rebuilt at launch, on exiting a save and on a debug reload.
  The engine never keeps Lua references: entities are exposed to Lua as ids with a kind tag, and events are
  delivered by name at sync points.
- **Hot path.** Instance calls (tens of thousands of call sites) go from the userdata to its class method table to
  a Rust function, with one component lookup. Keep that path allocation-free.
- **Engine Lua is a file.** The Lua the engine ships (shims, rule scripts) lives in `crates/<crate>/lua/*.lua`, starts with a marker line that `cargo xtask check-tree` requires, and is compiled in with `include_str!` (`pz_lua::engine_script`); never a long string in Rust ([conventions](../dev/conventions.md), "Lua the engine ships").
- **Rebuild cost.** `pz-lua-api` depends on every domain crate, so any domain change rebuilds it. Split the generated
  glue by area into modules, and keep behaviour in the domain crates, not in `pz-lua-api`.
- **Ports of built-in Lua (Track P, roadmap 6.5).** They live in their own crate, `pz-lua-ports` (above
  `pz-lua-api`, created 2026-11-03 at the owner's request: never inlined in the domain crates), so they stay separable
  for the release gate. Every port can be switched back to the shipped Lua per file (and per function), for mod
  compatibility ([lua](lua.md), "Rust ports"). One module per ported shipped-Lua file or area. Domain crates never depend on it; if a port
  needs a rule that also lives in a domain crate, it calls that crate. Split into several crates by area only if build
  times demand it.

## Threading and the Lua boundary

- Lua event handlers mutate the world synchronously from the simulation thread, and Lua expects to read back
  what it wrote immediately.
- Parallel phases therefore run between Lua callbacks, never during one. Every Lua callback is a sync point:
  pending parallel work finishes and deferred commands are applied first.
- Parallel updates can change the order in which entities are processed. That is acceptable under the
  statistical parity tier ([workflow](../parity/workflow.md)), not for exact rules.

### Threading is an extension on top of a baseline that works like the original (owner decision, 2026-11-04; supersedes "day one" below)

The baseline is built **the way the original is threaded** (one simulation thread plus whatever helper threads the original has) and has
to reach parity that way first. Region-parallel simulation and the other deep threading below are an **option**: an extension, off in
the baseline and in the `faithful` profile, because it can cause severe logic changes (cross-border effects, halo reads, message
order). Nothing in the baseline waits for it. Only the cheap insurance is built now: the handle shape that survives entity migration
(see the storage note below) and the worker-count-invariance test.

How to have an extension without duplicating the rules (the pattern used for every extension, not only threading):

1. **Rules are written once, against a narrow view.** A phase function takes a view of "the entities and squares it may touch" and a
   context (random stream, outgoing effects), never the whole world. The baseline passes the whole loaded world as one region and applies
   effects immediately, in the original's order. The parallel extension passes many regions and applies effects as ordered messages at a
   barrier. The rule code is the same; only the executor differs.
2. **The executor is a trait the baseline defines** (serial executor in the baseline; `pz-ext-parallel` provides the region-parallel one
   and registers it at start-up, like switches register with `pz-settings`). Dependencies point one way: the extension crate depends on
   the baseline crates, never the reverse; an extra build feature removes it from a build entirely.
3. **A phase declares whether it may run in parallel** (`Ordering::Strict` for rules that read their own writes within the tick or are
   marked ordered in the spec; `Ordering::Independent` otherwise). Strict phases always run serially, so a rule that cannot be
   parallelised needs no second implementation.
4. **Where a second implementation is unavoidable** (a different algorithm, such as halo reads for line of sight across a border), it
   lives in the extension crate and is checked against the baseline: the baseline is the oracle for the extension. A differential harness
   runs the same scene on both and compares (exact for deterministic rules, statistical for random ones), so duplication is tested, not
   trusted.
5. **Runtime toggle through the settings system.** Namespace `ext.parallel` (not under `faithful`); the `faithful` profile never
   includes it; the worker count is a setting. Parity harnesses run the baseline executor.
6. **Data stays shared.** The extension may not change save formats, protocol bytes or the Lua-visible API; it changes only how the same
   state is computed.

What the original actually does with threads is **unmeasured**: before the baseline's thread layout is fixed, a spec writer lists the
stock game's and stock server's threads and what each does (a thread dump of the running oracle, per thread name and busy time), and
records the result in `native-subsystems.md`. The baseline copies that layout.

### Multithreaded from day one (owner question 2026-11-04; plan, not built; read the decision above: it is an extension)

Yes, and part of the groundwork exists (`pz-entities` per-worker dirty marks and merge, `pz-sim` per-worker random streams derived from
seed, tick, phase and index, deferred commands applied at phase boundaries, a determinism test over 4 threads). The original is
mostly one game thread with a few helper threads, so most of the gain is in overlap and in the heavy phases, not in "everything
parallel". The rules:

1. **Threads that exist from the start** (cheap, always right): network receive and send, chunk and map file reading with decompression,
   texture and model loading, audio, and the render thread on the client (it reads a snapshot of the last tick; interpolation between
   ticks). The simulation thread owns the world and the Lua state.
2. **The simulation tick stays one ordered list of phases** ([time and determinism](time-and-determinism.md)). A phase may fan out
   across workers over disjoint sets of entities or chunks, join, then apply deferred commands. A rule that needs an order (the
   original's y-then-x passes, anything the spec marks ordered) runs in a sequential phase.
3. **Which phases fan out is decided by measurement, not by hope.** The earlier spike measured a parallel phase paying only above
   roughly 50 ns of work per entity and about 8 worker threads, and a slowdown at 32 threads (cause unknown). So: crowd work (zombie
   updates, perception, pathfinding requests, lighting and fire propagation, chunk generation), not tiny per-entity rules. A phase is
   fanned out only when its benchmark shows a win on a quiet and on a loaded machine.
4. **Lua is the sync point.** Lua runs on the simulation thread only; pending parallel work finishes before any callback, and
   callbacks see a consistent world. Hot Lua is kept off the critical path by the Rust ports, not by threading the VM.
5. **Determinism stays testable.** Same seed and same inputs give the same world for any worker count (tested at 1, 4 and 8 workers
   in `pz-sim`); parity harnesses on random behaviour are statistical, so the processing order may vary but the distributions may not.
6. **Pool choice.** A small purpose-built worker pool (fixed count, a setting, pinned optionally) or `rayon` behind the `pz-sim` API;
   decide with the first fanned-out phase. No other crate spawns threads for simulation work.
7. **Storage rules that make it safe:** disjoint component access by construction (`&mut` queries per phase), no shared mutable state
   between workers except through per-worker buffers merged at the join, and the square object lists in one allocation per chunk so
   a chunk is the natural unit of work.

Costs to watch: synchronisation at every phase boundary, cache effects between chiplets (measured up to 3x on this CPU), and more
tests. The first deliverable is the worker-pool API and the 1, 4 and 8 worker determinism test run in CI; actual fan-out starts
with the zombie update phase when it exists.

### True multithreading: region-parallel simulation (owner, 2026-11-04; the extension `pz-ext-parallel`, design proposal, to be decided by a spike)

The owner wants the heaviest parts of the engine to run on many threads, not only I/O and a few fan-outs. The design that does that
without giving up determinism or the Lua contract:

- **Regions.** The loaded world is cut into regions (a block of chunks, size set by measurement). Each region owns the entities inside it
  and its part of the terrain grid and square lists. A worker thread updates one region at a time, in parallel with the others, and
  writes only to its own region.
- **Messages across borders.** An effect on another region (a zombie biting across a border, a sound heard across a border, a vehicle
  or character crossing, fire spreading, a thrown item) is a message into that region's mailbox. Messages are applied at the barrier in
  a fixed order (tick, source region, sequence number), so the result does not depend on thread timing. Reads across borders see the
  neighbour's state from the end of the previous tick (a halo copy), which is what makes regions independent.
- **One tick, three lanes.** (1) Parallel lane: every region's phases for the tick. (2) Barrier: apply messages, migrate entities
  that crossed a border, update halos. (3) Serial lane: Lua callbacks and events, global systems (climate, time, sandbox rules), the
  network send. Lua stays single-threaded and always sees a consistent world, as the shipped Lua requires; the Rust ports of hot Lua
  shrink this lane. The tick is still one ordered list of lanes ([time and determinism](time-and-determinism.md)).
- **Storage consequence (decided and built 2026-11-04, because `pz-entities` is new).** One `hecs` World cannot be mutated by many
  threads. Region sharding means one World per region (or a few per worker) and **handles that survive migration**: a handle is
  (slot, generation, kind), and a small directory maps the slot to (shard, shard-local id), so Lua's userdata handle and the dirty sets
  stay valid when an entity moves between regions (`Entities::migrate`, 80 ns per entity). The shard is in the directory, not in the
  handle, because a shard number in the handle would go stale on migration. The facade hides `hecs`, so this is a change inside
  `pz-entities` that `pz-world` and the Lua bridge can now depend on.
- **What stays serial:** anything the original does in a strict order that a spec marks ordered; the cutaway and fog-of-war flags of the
  local player (small); saving and replication assembly (done per chunk in parallel, then ordered).
- **Costs and risks.** Cross-border cases are where bugs hide (hordes crossing, vehicles, line of sight and light spanning regions);
  parity tests must cover borders on purpose (add a border case to every sim harness). Order-dependent behaviours of the original
  that read fresh values mid-tick would see last-tick halo values: acceptable under the statistical tier, to be checked per rule.
  The earlier spike found one World with a parallel phase paying only above 50 ns per entity and slowing at 32 threads (cause
  unknown); sharding is expected to fix contention but is not proven.
- **Decision (spike done 2026-11-04; numbers and conditions in `docs/plans/spikes/entity-store.md`, "Region sharding and the
  migration-safe handle"; the machine was busy for every run, so the ranking is firm and the absolute figures are pessimistic).**
  Workload: movement, perception of neighbours within a radius read from the previous tick, a few cross-region messages per tick, 100,000
  and 1,000,000 entities, 8 to 64 regions, 1 to 32 threads, both chiplets. Results:
  1. **The extension's executor is one World with parallel phases, not region-sharded Worlds.** One World (design A) scales to an
     efficiency of 0.87 to 0.93 at 8 threads and keeps gaining up to 32 hardware threads (about 1.0 per physical core); the earlier
     slowdown at 32 threads did not reproduce with 200 ns of work per entity. Region-sharded Worlds with mailboxes and halos (design B)
     were 1.04 to 1.38 times faster than a single World at 8 threads, but all of that is cache locality: the same single World with its
     entities stored in spatial order (A2) was 1.08 to 1.10 times faster than B at 8 threads and 1.12 to 1.5 times at 32, and 1.4 to 1.5
     times faster than the unsorted single World at 1,000,000 entities. B also needs at least about 2 regions per thread (efficiency 0.4 at
     16 threads with 8 regions) and adds halos, mailboxes, migration, six barriers a tick and a directory.
  2. **So keep one `hecs` World per simulation (the baseline's layout), parallelise phases over query batches or chunk bands, and keep
     storage in spatial order** (spawn in chunk order; re-sort rarely, for example when a chunk loads). Expected speed-up of the extension
     on a crowd phase of about 200 ns per entity: about 7 times at 8 threads, 12 to 14 times at 16 (eight cores with both hardware
     threads, or sixteen cores) and 16 to 17 times at 32 hardware threads on this CPU, before the serial lane (Lua, ordered rules, structural changes) is
     counted. Results are bit-identical for any worker count (tested at 1, 4 and 8 workers) when rules read the previous tick's snapshot and
     cross-entity effects commute.
  3. **The migration-safe handle is built anyway** (cheap insurance; the Lua path got faster: 21.7 to 17.5 ns at 1,000,000 entities, limit
     30). `Entities::with_shards`, `spawn_in`, `migrate` and the handle-based accessors exist and are tested, but the baseline uses one shard.
  4. **Revisit sharding only for structural changes:** the single World applies spawns, despawns and component changes serially at the
     boundary (about 120 to 130 ns per deferred spawn). A phase limited by that, or a NUMA machine, would justify shards as the unit of
     structural change. Not measured; the handle and directory already allow it. Registering deferred spawns walks the main shard (0.78 ms
     at 1,000,000 entities per boundary that applied a spawn); optimise when a profile shows it.
  Still open: confirm by oracle which of the original's native subsystems (pathfinding, lighting, population) already run on their own
  threads, so the port does not serialise what the original parallelises (a spec-writer item).

### What goes on threads, and how to keep parity (owner question 2026-11-04; assistant plan, to confirm with measurements)

Sort every candidate by two questions: does it change what the simulation decides, and how much time does it take? Thread the work that
cannot change a result first, then the sim work that is independent by construction, and keep the rest serial.

| Class | Work | Why it threads well | Parity risk | Order |
|---|---|---|---|---|
| Presentation only (client) | character animation and bone math, mesh and draw-list building, chunk texture baking and caching, culling and sorting for the depth rules, shadow quads, particles and weather, sound mixing and world sound mixing | No sim state is written; a render thread reads a snapshot of the last tick; pipelining lets tick N+1 simulate while N is prepared | None for the simulation; the render parity harnesses compare pixels, which must not depend on thread count (test it) | 1 |
| I/O and codecs | chunk and map file reading and inflating, texture and model loading, saving each chunk, backup creation, packet encode and compress per client, packet receive | Independent, per chunk or per client; the server pause the original's backups cause goes away | None if outputs are assembled in a fixed order | 1 |
| Native-replacement subsystems | pathfinding queries, lighting and visibility propagation, population (spawn and migration per cell), sound propagation | The original runs them as separate native libraries behind simple requests; requests and regions are independent | Statistical or exact per spec; they already return through asynchronous results in the original (to confirm with the oracle) | 2 |
| Crowd simulation | zombie perception, target choice, movement and steering; animals; vehicles' non-physics updates | Many similar entities, disjoint writes (one World, parallel phases over spatially ordered storage; region sharding was measured 2026-11-04 and is not needed) | Statistical tier; border cases; order-dependent rules stay serial. In multiplayer the dedicated server does not move zombies (clients do), so the gain is largest in single player and on clients | 3 |
| Serial lane | Lua callbacks and events, the order of those events, global systems (climate and time), rules a spec marks ordered, replication ordering | Lua needs one consistent world and ordered events | n/a | stays serial |

Rules that maximise compatibility and parity while still getting the speed:

1. **Same answer for any thread count.** Same seed and inputs give the same world at 1, 4 and 8 workers (test in `pz-sim`); every parity
   harness runs at two worker counts as well. Parallelism never changes what a mod, a save or a client sees.
2. **Never reorder what Lua can see.** The sequence of events and callbacks (for example per-entity update events) follows the order the
   original uses (a spec item), produced from the parallel results by a fixed sort; `getObjects()` lists, containers and anything a
   spec marks ordered are not rebuilt from unordered parallel output.
3. **Presentation first.** The client's big wins (animation and bone math, meshing, texture baking, culling) change no simulation state and
   are checked pixel for pixel, so they are the safe first threads.
4. **Pipeline, do not just fan out.** Overlap simulation of the next tick with render preparation of the last (double buffered
   snapshots) and with I/O. This gains without touching the order of any rule.
5. **Fan out only where measured to pay**, on quiet and loaded machines, with the work per entity above the break-even found by the
   spike (about 50 ns, 8 workers); small rules stay in a serial pass.
6. **Keep Lua cost off the critical path** by the Rust ports (per-file switchable) and the JIT, since the serial lane limits the total
   speed-up (Amdahl): the original spends roughly 4 to 17 percent of a frame in Lua, so the serial lane, not the thread count, will set
   the ceiling; measure it after the first port.
7. **Border and thread-count cases are part of every sim harness**, as is a run with a deliberately skewed worker count.
8. **Server separately from client.** The dedicated server's heavy parts are packets, chunk loading, saving and population; the client's
   are presentation and zombie movement. Plan the thread layout per mode ([time and determinism](time-and-determinism.md): server 10 Hz,
   client and solo 60 Hz).

The ranges of gain are unmeasured guesses until the first benchmarks; the earlier notes on the original's costs
([performance](../performance/approach.md)) name the same candidates (zombie animation and bone math, per-character update, lighting
reads, chunk texture baking, world sound propagation).

## Client and server

- The dedicated server (`pz-server`) is `pz-sim` plus `pz-lua`, `pz-lua-api`, `pz-net` and `pz-save`, no renderer.
- Single player follows the pattern that worked for Horizon: the client talks to an in-process server through
  the same interface as a remote one.
- Server-side Lua (`media/lua/server`) and client-side Lua (`media/lua/client`) run in their own contexts, as in
  the original.
