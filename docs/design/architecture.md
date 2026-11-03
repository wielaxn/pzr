# Architecture

Goal: near 1:1 behavioural parity with the pinned Project Zomboid build ([versioning](../versioning.md)),
running faster. Private project; see [clean-room](../clean-room.md) for what each role may read.

## Decisions so far

| Area | Decision | Status |
|---|---|---|
| Language | Rust for the engine | decided |
| Game scripts | The game's shipped Lua runs unmodified from the user's install on a Rust Lua runtime ([lua](lua.md)) | decided |
| Lua VM | `mlua` over a **patched LuaJIT with the JIT on** (owner wants JIT; spike 2.8): a seven-patch series against a pinned `luajit-src` (insertion-ordered tables with the game's constructor order, Java-style number text, Java `%`, lexer rules, library surface with FFI compiled out, text-to-number), plus the game's own `stdlib.lua` and a library-surface shim at VM start. Probe battery: 680 of 751 (patched 5.1: 665), identical with the JIT on, off and at `hotloop=1`; a randomised table-order model check passes (700k comparisons, 0 failures); compiled code beats the same build interpreted on all 12 per-tick workloads (0.38 to 0.92). Patched stock Lua 5.1.5 (4 small patches) stays as the reference baseline and fallback. The game's shipped Lua and mods are never modified. 5.2-compat mode not used | decided (2026-11-03) |
| Simulation storage | Entities and components in packed storage, with no scheduler ("EC without the S"). `hecs` behind an internal facade (owner's decision, 2026-11-03). `bevy_ecs` was considered and not chosen | decided |
| Custom storage backend | A port of a custom archetype backend with fused components is a possible later swap behind the facade, only if profiling justifies it | deferred |
| Rendering | `wgpu` with WGSL; shaders written from a visual spec, not translated from the game's GLSL | decided |
| Window, input, gamepad | SDL3 or winit with gilrs | open |
| Audio | Load the user's installed FMOD libraries at runtime instead of writing a decoder | to verify |
| Video | Skip Bink playback | decided |
| Steam | Load the user's installed `libsteam_api.so` at runtime | to verify |
| Multiplayer | In scope, with full wire compatibility: vanilla clients join our server and our client joins vanilla servers. Same protocol, same replication behaviour | decided |
| Saves | Goal is reading and writing vanilla saves; format specs come from oracle runs and spec writers | open |
| Java mods | Not supported | decided |
| Libraries | Few, well-tested. Write our own only where PZ is domain-specific | policy |

## Crate layout (planned)

28 crates in a one-way dependency graph, split by gameplay domain. Domain names are our own gameplay terms, not
the original's package names ([clean-room](../clean-room.md): copying its structure is a derivation).
Horizon's layout (38 crates, one 510k-line gameplay crate, late splits re-exported under old paths) is the
cautionary reference: draw the boundaries now.

### Foundation

| Crate | Owns | May depend on |
|---|---|---|
| `pz-core` | IDs, math, time and tick types, RNG types, error types | nothing |
| `pz-entities` | Facade over the component store: spawn and despawn, typed queries, tags, generational handles, event queues, deferred commands, dirty flags | core |
| `pz-data` | **Readers only** for the user's install data: item, recipe, vehicle and other scripts, tile definitions, animation sets, map files. Turns files into plain data records, with the normalisation the loaders apply (defaults, merging, name and id rules). No gameplay rules, no world building, no random draws. Read-only. Also the `pz-prepare` binary (below) | core (and `probe-kit`, dev only) |

### Simulation domains (headless)

| Crate | Owns | May depend on |
|---|---|---|
| `pz-items` | Items, containers, inventory, weight, fluids, food, and crafting recipes | core, entities, data |
| `pz-world` | Squares, chunks, cells, objects on squares, rooms and buildings, map loading from the local cache | core, entities, data, items |
| `pz-climate` | Time of day, seasons, weather, temperature | core, entities, world |
| `pz-light` | Light propagation and per-square light (a native subsystem) | core, world, climate |
| `pz-nav` | Pathfinding, collision queries, polygon clipping (native subsystems) | core, world |
| `pz-actors` | What every character shares: body and injuries, moodles, skills and traits, state machines, animation state | core, entities, data, items, world, climate |
| `pz-zombies` | Zombie behaviour, perception, attacks, and population management (a native subsystem) | actors, nav, light, world |
| `pz-animals` | Animals and their care | actors, nav, world |
| `pz-vehicles` | Vehicles, parts, physics (a native subsystem), seating | actors, items, world, nav |
| `pz-sim` | Composition: the tick loop and the hand-ordered update phases, events. No Lua, no I/O | all domain crates, entities |
| `pz-save` | Reading and writing vanilla saves | sim, data |

### Scripting

| Crate | Owns | May depend on |
|---|---|---|
| `pz-lua` | Lua VM binding, event registry, handle userdata, the compat-suite runner. Knows nothing about game domains | core |
| `pz-lua-api` | The Lua-visible API: generated glue from the API surface list (`spec/lua-api/`) plus hand-written implementations | lua, sim, and all domains |
| `pz-lua-ports` | Rust ports of built-in gameplay Lua (Track P, `origin: ported`, step 6.5), each behind a run-time toggle; its own crate so the release gate can replace or drop it | core, lua, lua-api, sim |

### Network

| Crate | Owns | May depend on |
|---|---|---|
| `pz-protocol` | The vanilla wire protocol: packet types and codecs, handshake, version checks. Pure data, no I/O. Specified from packet captures and oracle sessions | core |
| `pz-net` | Transport compatible with the original's (reliability, ordering, channels), connection handling, replication to and from vanilla clients, Steam integration (loads the user's installed library) | core, entities, protocol, sim |
| `pz-server` | Headless dedicated server library and binary: sim, Lua, net, save | sim, lua, lua-api, net, save |

### Client

| Crate | Owns | May depend on |
|---|---|---|
| `pz-assets` | Runtime decoding of textures, texture packs, models, animations, fonts | core, data |
| `pz-render-shared` | The renderer core: `gfx` (device, resources, render graph), `scene` (the snapshot read from the sim), `overlay` (the 2D drawing layer the Lua UI calls, used by every view), and the pass and buffer interfaces that views plug into. **Built so far (M1 first slice, 2026-11-03), pure CPU with no GPU dependency:** the scene file and its shots, the projection, the render sidecar, sprite images with their depth levels, the squares of the world as the map files place them, the field of view and level rules, and the `Frame` (atlas plus sprites in drawing order) that a view draws. The `gfx` layer stays in the view crate until a second view needs it | assets, data (the readers the scene builder uses), domain crates (read-only state), wgpu (when `gfx` moves here) |
| `pz-render-vanilla` | The isometric view that reproduces the vanilla look. The parity target; built first. Holds the wgpu device (hardware, or a software adapter when there is no GPU), the WGSL tile shader and the offscreen draw; `examples/offscreen` is the offscreen render mode | render-shared |
| `pz-render-enhanced` | Far future: the 3D first/third-person view and visual effects, plugged into the render graph through shared's interfaces ([plan](../plans/enhanced-rendering.md)). The crate exists from day one as an empty no-op placeholder and stays empty until that plan starts. Never required to run the game | render-shared |
| `pz-platform` | Window, input, gamepad, audio (loads the user's installed FMOD) | core, SDL3 or winit |
| `pz-client` | Client executable. Single player talks to an in-process `pz-server` through the same interface as a remote one | render-shared, render-vanilla, render-enhanced (optional, behind the `enhanced` cargo feature, default off), platform, assets, net, server, lua-api |

### Tools

| Crate | Owns | May depend on |
|---|---|---|
| `pz-harness` | Scenario types shared with the oracle runner, snapshot encoding, comparison helpers | core, sim, lua-api |
| `pz-probe-kit` | Created in step 4.4 (2026-11-03). What every crate's harness probe (`examples/probe`) shares: install paths, common command-line options, JSON text and the dump line encodings of the harness format. A dev dependency of the crates that have probes (`pz-data`, `pz-items`, and the others as their rules move); no game logic | nothing |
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
- Only the `pz-render-*` crates, `pz-platform` and `pz-client` depend on `wgpu`, the window library or audio.

### What belongs in `pz-data` (owner decision, 2026-11-03)

`pz-data` reads files into plain records. It is not where rules live. Rule of thumb: if the original does it while
reading a file (defaults, merging, name and id rules), it stays; if it is a gameplay or world rule that could be
called on its own, it goes to the domain crate that owns that behaviour. The first pass put several rules in
`pz-data` because the harnesses compared them as parsed output. They move, and the harness probes follow (a harness
declares the crate its probe lives in, so this costs nothing in the runner):

| Now in `pz-data` | Moves to | Why |
|---|---|---|
| `maps/objects/` (placing tiles into squares, floors, trees, windows, curtains when a chunk is created) | `pz-world` | World building, not file reading. The file readers (`maps/` headers, squares, rooms) stay |
| `vehicle_scripts/crawl.rs` (crawl offsets from wheel geometry) | `pz-vehicles` | Vehicle geometry rule. Script parsing stays; the derived offsets are computed by the vehicle crate from the parsed script |
| `tiles/rules.rs` multi-tile grid solving (`apply_sprite_grid` and its facings) | `pz-world` (the tile registry's derived rules) | Spatial placement rule. Reading the tile files stays |
| `character_definitions/exclusion.rs` (transitive trait exclusion closure) | `pz-actors` | Character rule. Reading the definitions stays |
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

- **Local prepare step.** The `pz-prepare` binary (in `pz-data`) converts the user's install data into a local
  cache under `.local/` (parsed scripts and tiles, a map index). The engine loads the cache, so it does not parse
  1.8 GB of maps on every start. The cache is never shipped and is rebuilt from the install.
- **One probe binary per substantial crate.** Each domain crate has `examples/probe/` with one binary and a
  module per probe, as `horizon-world` does. Harness selection can then follow compile dependency info, which
  works only because the boundaries above are fine-grained.
- **Generated Lua glue.** A tool in `tools/gen_lua_api` reads `spec/lua-api/*.toml` (the API surface list) and
  writes the glue into `pz-lua-api/src/generated/`, as `horizon-mod-api-gen` does for mods. Hand-written
  behaviour lives in separate files, so regenerating never touches it.
- **Small crates, few of them.** Merge pairs if one never changes without the other. Do not split further
  without a build-time or harness-selection reason; measure with a build-times script like Horizon's.

## Simulation storage: entities and components, no scheduler

- The world's squares and chunks are plain arrays. Dynamic entities (zombies, players, animals, vehicles, items
  on the ground) are entities with components in packed storage. There is no system scheduler: each update
  phase is a plain function that iterates queries, and `pz-sim` calls the phases in a fixed, hand-written order.
- Sim code does not call the storage library directly. It uses the small facade in `pz-entities`: spawn and
  despawn, typed queries, tags, event queues, deferred commands. This keeps a later storage swap local.
- No scheduler is deliberate: the original's update logic is imperative loops in a fixed order, so implementing
  it from specs as plain phase functions is simpler and less error-prone than declaring scheduler
  parameters and ordering edges for every rule.
- Structural changes (spawn, despawn, adding or removing a component) made during iteration are deferred and
  applied at phase boundaries.
- Relationships (a vehicle's passengers, a container's items) are components that hold entity ids.
- Change tracking for replication and render dirty flags is explicit: a dirty component or flag set by the code
  that changes the value. The storage library provides none.
- Parallelism is manual: crowd updates run over query batches on worker threads, joined before any Lua callback.
- Entities are exposed to Lua as userdata (or a table/pair), never as a bare number: the raw handle bits
  (`generation << 32 | slot`) stop fitting a Lua 5.1 double once a slot's generation reaches 2^21 (spike 2.4).
  Handles are generational ids plus a kind tag, never raw pointers. A Lua method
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

## Client and server

- The dedicated server (`pz-server`) is `pz-sim` plus `pz-lua`, `pz-lua-api`, `pz-net` and `pz-save`, no renderer.
- Single player follows the pattern that worked for Horizon: the client talks to an in-process server through
  the same interface as a remote one.
- Server-side Lua (`media/lua/server`) and client-side Lua (`media/lua/client`) run in their own contexts, as in
  the original.
