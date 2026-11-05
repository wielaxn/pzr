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

30 crates in a one-way dependency graph, split by gameplay domain. Domain names are our own gameplay terms, not
the original's package names ([clean-room](../clean-room.md): copying its structure is a derivation).
Horizon's layout (38 crates, one 510k-line gameplay crate, late splits re-exported under old paths) is the
cautionary reference: draw the boundaries now.

### Foundation

| Crate | Owns | May depend on |
|---|---|---|
| `pz-core` | IDs, math, time and tick types (including the tick rate, a parameter of the world), RNG types, error types | nothing |
| `pz-entities` | Facade over the component store: spawn and despawn, typed queries, tags, generational handles, event queues, deferred commands, dirty flags | core (and `probe-kit`, dev only) |
| `pz-data` | **Readers only** for the user's install data: item, recipe, vehicle and other scripts, tile definitions, animation sets, map files. Turns files into plain data records, with the normalisation the loaders apply (defaults, merging, name and id rules). No gameplay rules, no world building, no random draws. Read-only. Also the `pz-prepare` binary (below) | core (and `probe-kit`, dev only) |

### Simulation domains (headless)

| Crate | Owns | May depend on |
|---|---|---|
| `pz-items` | Items, containers, inventory, weight, fluids, food, and crafting recipes | core, entities, data |
| `pz-world` | Squares, chunks, cells, objects on squares, rooms and buildings, map loading from the local cache | core, entities, data, items |
| `pz-climate` | Time of day, seasons, weather, temperature | core, entities, world |
| `pz-erosion` | Erosion: how the natural ground gets its grass, plants, bushes and trees by position, clock and date ([spec](../../spec/data/erosion.md)): the draw table loader (prepare-step file, hash checked, refused when missing), the noise lattice, soil class, record decision, growth by the clock, pictures, the calendar of seasons and the clock, and the chunk-load hook as a plain function. Added 2026-11-04 as its own crate because the rules need only numbers and sprite names, not the world, so they can run in the harness without the world crate; the world loader and the renderer call it (the render world source since 2026-11-04). Third-party: `sha2` (fingerprint of the draw table); the probe uses `serde_json` | core (`pz-data` for tile definitions and `probe-kit`, dev only) |
| `pz-light` | Light propagation and per-square light (a native subsystem) | core, world, climate |
| `pz-nav` | Pathfinding, collision queries, polygon clipping (native subsystems) | core, world |
| `pz-actors` | What every character shares: body and injuries, moodles, skills and traits, state machines, animation state | core, entities, data, items, world, climate |
| `pz-zombies` | Zombie behaviour, perception, attacks, and population management (a native subsystem) | actors, nav, light, world |
| `pz-animals` | Animals and their care | actors, nav, world |
| `pz-vehicles` | Vehicles, parts, physics (a native subsystem), seating | actors, items, world, nav |
| `pz-sim` | Composition: the tick loop (rate set by the mode: server 10, client and solo 60 per second) and the hand-ordered update phases, events. No Lua, no I/O | core, entities, all domain crates |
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
| `pz-render-shared` | The renderer core: `gfx` (device, resources, render graph), `scene` (the snapshot read from the sim), `overlay` (the 2D drawing layer the Lua UI calls, used by every view), and the pass and buffer interfaces that views plug into. **Built so far (M1 first slice, 2026-11-03), pure CPU with no GPU dependency:** the scene file and its shots, the projection, the render sidecar, sprite images with their depth levels, the squares of the world as the map files place them, the field of view and level rules, and the `Frame` (atlas plus sprites in drawing order) that a view draws. The `gfx` layer stays in the view crate until a second view needs it | assets, data (the readers the scene builder uses), erosion (the world source dresses level 0 with the erosion results at chunk load; added 2026-11-04), domain crates (read-only state), wgpu (when `gfx` moves here) |
| `pz-render-vanilla` | The isometric view that reproduces the vanilla look. The parity target; built first. Holds the wgpu device (hardware, or a software adapter when there is no GPU), the WGSL tile shader and the offscreen draw; `examples/offscreen` is the offscreen render mode | render-shared |
| `pz-render-enhanced` | Far future: the 3D first/third-person view and visual effects, plugged into the render graph through shared's interfaces ([plan](../plans/enhanced-rendering.md)). The crate exists from day one as an empty no-op placeholder and stays empty until that plan starts. Never required to run the game | render-shared |
| `pz-platform` | Window, input, gamepad, audio (loads the user's installed FMOD) | core, SDL3 or winit |
| `pz-client` | Client executable. Single player talks to an in-process `pz-server` through the same interface as a remote one | render-shared, render-vanilla, render-enhanced (optional, behind the `enhanced` cargo feature, default off), platform, assets, net, server, lua-api |

### Tools

| Crate | Owns | May depend on |
|---|---|---|
| `pz-harness` | Scenario types shared with the oracle runner, snapshot encoding, comparison helpers | core, sim, lua-api |
| `pz-probe-kit` | Created in step 4.4 (2026-11-03). What every crate's harness probe (`examples/probe`) shares: install paths, common command-line options, JSON text and the dump line encodings of the harness format. A dev dependency of the crates that have probes (`pz-data`, `pz-items`, and the others as their rules move); no game logic | nothing |
| `pz-settings` | Created 2026-11-04. Engine settings ([engine settings](engine-settings.md)): the switch registry (id, slug, leaf namespace, kind, scope, restart flag, description, declared as plain constants by the owning crates and passed in at start-up), namespace-tree profiles resolved to a boolean per switch with the reason, the `pzr-settings.toml` loader, the default < file < command-line chain, `explain` and `list`, and the server-wide values sent to joining clients. No domain crate and no game logic. Third-party: `toml`, `serde` | nothing (`core` allowed, not used yet) |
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
  The save format is not specified yet: a spec writer measures the object and chunk part with the oracle (load a world,
  save, diff the files) before `pz-world`'s layout is final; players, vehicles, zombies and world data follow later.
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
- **Storage consequence (decide now, because `pz-entities` is new).** One `hecs` World cannot be mutated by many threads. Region
  sharding means one World per region (or a few per worker) and **handles that survive migration**: a handle is (shard, slot,
  generation, kind) behind a small indirection table, so Lua's userdata handle and the dirty sets stay valid when an entity moves
  between regions. The facade already hides `hecs`, so this is a change inside `pz-entities`, but it must be settled before `pz-world`
  and the Lua bridge depend on the handle shape.
- **What stays serial:** anything the original does in a strict order that a spec marks ordered; the cutaway and fog-of-war flags of the
  local player (small); saving and replication assembly (done per chunk in parallel, then ordered).
- **Costs and risks.** Cross-border cases are where bugs hide (hordes crossing, vehicles, line of sight and light spanning regions);
  parity tests must cover borders on purpose (add a border case to every sim harness). Order-dependent behaviours of the original
  that read fresh values mid-tick would see last-tick halo values: acceptable under the statistical tier, to be checked per rule.
  The earlier spike found one World with a parallel phase paying only above 50 ns per entity and slowing at 32 threads (cause
  unknown); sharding is expected to fix contention but is not proven.
- **Decision spike (small, before `pz-world`):** benchmark, on a zombie-like workload (movement, perception reading neighbours, a few
  cross-region messages, 100k to 1M entities), (A) one World with parallel phases against (B) region-sharded Worlds with mailboxes, at
  1, 4, 8, 16 and 32 threads, quiet and loaded, on both chiplets of the development CPU; also measure the migration cost and the
  handle indirection cost. Pick the design from the numbers and record it here. Also confirm by oracle which of the original's
  native subsystems (pathfinding, lighting, population) already run on their own threads, so the port does not serialise what the
  original parallelises.

### What goes on threads, and how to keep parity (owner question 2026-11-04; assistant plan, to confirm with measurements)

Sort every candidate by two questions: does it change what the simulation decides, and how much time does it take? Thread the work that
cannot change a result first, then the sim work that is independent by construction, and keep the rest serial.

| Class | Work | Why it threads well | Parity risk | Order |
|---|---|---|---|---|
| Presentation only (client) | character animation and bone math, mesh and draw-list building, chunk texture baking and caching, culling and sorting for the depth rules, shadow quads, particles and weather, sound mixing and world sound mixing | No sim state is written; a render thread reads a snapshot of the last tick; pipelining lets tick N+1 simulate while N is prepared | None for the simulation; the render parity harnesses compare pixels, which must not depend on thread count (test it) | 1 |
| I/O and codecs | chunk and map file reading and inflating, texture and model loading, saving each chunk, backup creation, packet encode and compress per client, packet receive | Independent, per chunk or per client; the server pause the original's backups cause goes away | None if outputs are assembled in a fixed order | 1 |
| Native-replacement subsystems | pathfinding queries, lighting and visibility propagation, population (spawn and migration per cell), sound propagation | The original runs them as separate native libraries behind simple requests; requests and regions are independent | Statistical or exact per spec; they already return through asynchronous results in the original (to confirm with the oracle) | 2 |
| Crowd simulation | zombie perception, target choice, movement and steering; animals; vehicles' non-physics updates | Many similar entities, disjoint writes (region sharding, mailboxes across borders) | Statistical tier; border cases; order-dependent rules stay serial. In multiplayer the dedicated server does not move zombies (clients do), so the gain is largest in single player and on clients | 3 |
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
