# The ECS port: plugins, schedules and systems from the owner's engine, in `pz-entities`

> Naming note (2026-11-08): the second tree `crates1/` named in the older sections is `crates/` since the cutover of 2026-11-07 (section 47), and the old tree is `attic/crates-v0/`. The older sections keep the names they were written with.

Status: **accepted by the owner (2026-11-06); steps L0 (freeze) and T (tools) done 2026-11-06** ([l0-freeze](../plans/l0-freeze.md): frozen test counts, harness output hashes, state hash traces, `hecs` baseline, `tools/l0_verify.py`; `parity.py --tree`, `cargo xtask --tree` and `check-shared`, the empty second workspace `crates1/`); **step SP (the storage and scheduler spike) done 2026-11-06, results in section 19: `hecs` stays the store behind the `Store` seam (the port does not beat it by the 7.6 margin), the federated graph is accepted (all four 5.7 conditions hold)**; **then the owner decided on a whole port of el's backend (section 20); step K1a (the store layer, `crates1/core`, package `pz-entities`) built 2026-11-07, results in section 21**; next is the owner's review of the store API, then K1b (world, resources, events) to K3. Written by the designer (Track C, 2026-11-06; docs only, no code changed). It replaces the
earlier idea of a small hand-made scheduler. The owner's direction (2026-11-05 and 2026-11-06): do not write a scheduler from scratch;
port the plugin and system architecture of his own C++ engine, **eldritch** (`/home/user/Desktop/horse/el/engine`, called *el* below),
to Rust; make `crates/entities` the whole ECS package; use el's API as it is and rewrite every caller; unsafe code is allowed **for the
ECS storage only**, provided it is safe by design (no safe use can cause undefined behaviour); migrate by building a **second tree** (`crates1/`) beside the old one, structured like el, and cutting over when it passes everything;
the end state has the **entire game under the scheduler**. Ported besides the core: el's window plugin, its input plugin (in full) and its
networking stack (with upstream credits). Not ported: el's generic renderer.

el is the owner's own code (Apache-2.0, `LICENSE` and `NOTICE` at its root), not game material, and not restricted by the clean-room
rules. Its networking plugin is itself a port of two upstream Rust crates (lightyear, bevy_replicon), whose credits and licences must be
kept (section 16.4). Nothing in this page comes from the original game's source.

**Dates.** Every line count of the repository's crates and of el quoted here is "as read on 2026-11-06" (a `wc -l` and an import scan that day; the import scan classifies files by a text match and is a first cut, ±15%). They go stale; the references are frozen by step L0 (12.4).

Contents: 1 goals · 2 what el is and why · 3 the mapping table · 4 the model in Rust · 5 determinism and the conflict rules · 6 `_direct`
and `_defer`, and the cost of synchronisation points · 7 storage: `hecs` or a port of el's archetype backend · 8 crate layout, `unsafe`
and plugin placement · 9 how today's systems fit · 10 debug facilities · 11 benchmark plan (head to head with `hecs`) · 12 migration: the new tree, the
crate table, the port order, the cutover, the exit checklist · 13 Rust-side modding through plugins · 14 risks, alternatives,
open questions · 15 feature catalogue, the window and input plugins · 16 networking · 17 single-purpose systems and typed handoff · 18 provenance ·
19 spike results (SP).

## 0. Summary

- **Recommendation (safest sequence).** (1) The owner commits a checkpoint; freeze the references: test counts, harness output hashes, a per-tick
  state hash, the `hecs` numbers (L0). (2) A **time-boxed, throwaway spike** of a ported archetype store against `hecs`, with the scheduler
  core and the handoff prototype, decides the storage **before** the core is written (SP). (3) Build the **new tree** `crates1/` (a second Cargo
  workspace, same package names, laid out like el, 12.2): the core first (K1 to K3), then plugin by plugin in dependency order (12.4), each
  re-derived from the old crate's logic, rules and tests and held to the **same harnesses with identical outputs** (`parity.py --tree both`).
  (4) The old tree stays the shipping tree and frozen except maintenance. (5) Cut over when the exit criteria of 12.6 hold: archive `crates/`,
  rename `crates1/` to `crates/`. Serial execution first, parallelism only after the synchronisation benchmark passes.
- **Spike result (SP, 2026-11-06, section 19).** Storage: `hecs` stays behind the `Store` seam; the ported subset of the archetype store (a partial port, table 19.0) (2,525 lines, Miri-clean, 54 tests) matches it on
  heavy kernels and wins 27 to 29% on chunk loops and 20 to 26% on handle lookups, but is 11 to 28% slower on the flat iterator, 12 to 32% slower on inline structural moves and uses 69% more
  memory, so the 7.6 margin is not met. Scheduler: the federated graph is accepted (all four 5.7 conditions hold, with the serial fast path of 6.4); single and federated plans are equal. Findings for K1 to K3 in 19.5.
- **What to port first** (ranked in 15.4): plugin, stage, system with declared access, `Commands`, resources; run conditions and sets;
  change cursors; events and mailboxes; deterministic replay with the state hash; the window and input plugins; relationships; states.
- **What not to port.** Dynamic loading of C++ objects (`eatll`), thread-slot command replay, global
  `replaces<T>`, wall-clock conditions in the simulation, the 52 numeric schedule ids, the catch-up accumulator, the generic renderer, and
  everything el's own `CLAUDE.md` lists as a trap (2.3).
- **End state** (12.1): the simulation, renderer, net, audio, Lua host, saves, input, UI, loading, window events and the game loop are
  plugins with systems in named stages; only the ECS core and a thin app are outside; stateless libraries stay libraries; **every system does
  one thing** (17.0). 12.3 places all 44 current crates in the new tree; 12.8 is the automatable exit checklist (`cargo xtask check-plugins`).
- **Crate placement.** The new tree is el's layout (12.2): `core/` is `pz-entities`, the whole ECS; `store/` is `pz-store` only if an own
  storage is chosen (the only place `unsafe` is allowed, Miri target); stateless libraries in `libs/`; one folder per plugin under
  `plugins/{core,simulation,tools}/`, each with `src/{ecs,logic,types}`; thin `apps/`. Gameplay plugins live in their own plugin crates;
  `pz-entities` holds engine-level plugins only. `pz-sim` disappears into the plugins (12.3).
- **Federated graph kept** (owner, 2026-11-06): each plugin owns a scheduler that compiles its own systems into a local graph; a master
  stitches the plugins into one deterministic order (5.7). The single planner of 5.1 to 5.3 is the **fallback**, taken only if the synchronisation
  benchmark of the spike misses its budget at pzr's real schedule count (11.3 is an explicit go or no-go).
- **Access declaration in two sentences.** A system is a function whose parameters (`Res<T>`, `ResMut<T>`, `Query<&mut A, &B>`,
  `EventWriter<E>`, `Commands`, `Rng`) are the only handles to the world it ever receives; each parameter type declares what it reads and
  writes, so the planner knows every system's access without a second list and a system cannot touch what it did not declare. Two
  systems that conflict are always ordered by registration order, so a parallel run is, by construction, the same as the serial run.
- **Synchronisation points.** Keep them few by construction (6.5): a stage is a parity phase (about 13 sync points a tick today, at most
  about 20 later), a boundary with nothing to apply costs a few loads, a stage goes to the pool only when its measured serial work is above a
  threshold, and the micro benchmark of 11.3 runs before anything is parallelised.
- **Single-purpose systems and typed handoff** (17, owner rule and idea): every system does one thing; systems return values and the scheduler
  passes them on as typed slots, fuses chains (and per-entity passes into one batched loop), skips dead chains and prints the data-flow graph as
  the documented order of a phase. It makes mods (replace one rule), maintenance (one spec rule per system, one test) and lifecycles and
  dependencies (small declared pieces) easier. In el 38 of 99 deferred writes are such handoffs (6.6); it does not lower the 13 parity
  boundaries, it stops them growing (+9 for the zombie chain, about +35 for a fully split sim).
- **Size** (agent sessions, guesses): about 57 to 81 to the cutover (core 12 to 17, simulation plugins 19 to 26, platform and input 6 to 8,
  Lua 3 to 5, renderer 6 to 10, persistence, apps and cutover 5 to 7, vanilla net 6 to 8); the native net stack 12 to 17 more (12.4).

## 1. Goals, non-goals and the constraints that stay

Goals: a real plugin model (dependencies, build order, named stages and sets), systems whose access is declared and checked, parallelism
that never changes a result, the same machinery usable by first-party crates and later by mods (section 13), and an API the owner likes.

Non-goals: no framework for its own sake; no change to the original's observable order of rules; no Lua systems running in parallel; no
render schedules in the simulation crate (the client has its own loop and reads a snapshot).

Constraints carried over unchanged:

| Constraint | Source | What it means for the port |
|---|---|---|
| Fixed phase order is the parity truth | [time and determinism](time-and-determinism.md), "Tick phases"; `Phase::ALL` | The stage list is explicit data, written once, changed only with a ledger note. A **stage is a documented phase**; systems are placed *inside* stages. Plugins never add stages |
| Same inputs, byte-identical outputs at any thread count | [architecture](architecture.md), "Threading"; time-and-determinism rule 2 | The reference result is the serial run; a parallel run must equal it. Tested at 1, 2 and 8 threads with a per-tick state hash (section 10) |
| Named RNG streams, no global generator | time-and-determinism rules 1 and 2 | `phase_seed` stays as it is, so migrated phases draw the same numbers; per-entity streams stay `for_stream(seed, entity)` |
| Lua runs on the simulation thread between stages | architecture, "Threading and the Lua boundary" | Lua callbacks are boundary steps (section 9.4); never inside a parallel batch |
| Parallelism is an option, off in the baseline and in `faithful` | architecture, "Threading is an extension" | The baseline executor is serial. The parallel executor is chosen by the setting `ext.parallel` (worker count is a setting). Same rules, same code, different executor |
| Parity gates | CLAUDE.md, roadmap | `zombie_senses`, `nav_paths`, `nav_map_paths` identical at every step; later `zombie_population`, `world_doors` |
| `unsafe` | [conventions](../dev/conventions.md) | New exception, owner 2026-11-06: **only in the ECS storage**, safe by design (section 8.2) |

## 2. What el is, and why it is the way it is

### 2.1 What was read

`engine/CLAUDE.md`, `README.md`, `TODO.md`, `NOTICE`, `docs/scheduler_architecture.md`, `docs/ecs_traps_and_paradigms.md`,
`docs/archetype_fused_jit.md`, `engine/core/CLAUDE.md`; the core (`engine/core/src`, 12,992 lines of headers); `engine/backend_archetype`
(16,985 lines including 1,225 of tests); the core conformance suite `engine/core/tests` (11,296 lines, about 252 `it(...)` cases, run
against any backend through `BackendFactory`); the plugin layer `engine/plugins/{core,simulation,tools}` as reference implementations;
`vendor/eatll` (the in-memory ELF loader behind dynamic plugins); and the git history (86 commits).

| Area in el | Files | Lines |
|---|---|---|
| Scheduling (local and master schedulers, schedules, systems, injector, conditions, plugins) | `scheduler.hpp` 530, `scheduler_master.hpp` 1618, `types/scheduler.hpp` 378, `types/scheduler_master.hpp` 320, `operations/scheduler.hpp` 537, `types/schedule.hpp` 312, `types/system.hpp` 483, `ecs/injector.hpp` 191, `ecs/conditions.hpp` 151, `types/plugin.hpp` 123, `operations/plugin.hpp` 227, `ecs/plugin.hpp` 120 | about 5,000 |
| World API and queries | `types/world.hpp` 1448, `world.hpp` 1191, `types/markers.hpp` 1143, `types/query.hpp` 147, `registry.hpp` 673 | about 4,600 |
| Resources, events, commands, states, relationships, history | `operations/resource.hpp` 412, `operations/event.hpp` 437, `ecs/resources/event.hpp` 355, `ecs/resources/command_buffer.hpp` 279, `ecs/systems/apply_commands.hpp` 251, `operations/state.hpp` 128, `types/relationship.hpp` 65, `operations/history.hpp` 46, others | about 3,400 |
| Storage seam | `types/world_storage_backend.hpp` (145 lines, about 90 pure virtual functions) | 145 |
| Archetype backend | `backend_archetype/src`: query execution 1,933, component add 1,619, `impl.hpp` 1,479, component remove 921, query resolution 869, archetype move 831, spawn 823, delete 598, history 385 + 345 + 357 + 199, JIT promotion 301, others | 15,760 + tests 1,225 |

The git history explains little: most of its 86 commit messages are one line ("stuff from the past few weeks", "Son", "optimize
relationships more i think"). The reasons below come from his documents, the comments in the code, `CLAUDE.md` and the tests. Where a
reason is a guess, it says so.

### 2.2 Design intent, per decision

| el decision | Why (source) | Does it apply to pzr? |
|---|---|---|
| **Plugin** groups resources, systems and setup into a unit with a dependency list; `add_plugin` throws if a dependency is missing; build order is the order of adding (`types/plugin.hpp`, `operations/plugin.hpp`) | Modular engine features (physics, renderer, networking, editor) | Yes. Mirrors the crate graph, and is the mod unit later |
| **Per-plugin scheduler**, compiled into a local DAG, stitched by a master scheduler (`docs/scheduler_architecture.md`) | Avoids one global graph compile of O(N log N) when systems are added or removed at run time (editor, hot-loaded plugins); keeps each plugin's execution data contiguous; plugins need no global registry | **Yes (owner's choice), redesigned for determinism and a small sync count (5.7).** The run-time add and remove is not needed; the per-plugin ownership is, because it matches the plugin model and mods. Fallback: one planner, decided by the benchmark |
| **Schedules** (52 ids: startup, fixed, render, subtick, debug, each with a *Flush* twin) | Three loops with different rates (64 Hz fixed, uncapped render); a flush after every logic schedule makes deferred changes visible in a known place | Partly. pzr's stage list is the parity phases; a stage has a boundary (el's flush) after it. No render or debug schedules in the simulation |
| **`_defer` inside systems, `_direct` only outside** (`CLAUDE.md`, "ECS mutations") | A direct structural change moves archetypes and invalidates pointers other running systems hold | Yes. In Rust the borrow checker states it (section 6.1) |
| **Explicit mutation marking** (`Mutated<T>` never fires by itself; `Added` and `Removed` do) (`core/CLAUDE.md`; `ecs_traps_and_paradigms.md` 2.2) | "Mutation pollution": thousands of unchanged entities snapshotted or processed by reactive logic | Yes, and it is what pzr's `DirtySets` already do |
| **Two reactivity indexes** (fixed 0, render 1) | The simulation and the renderer clear their "changed" flags at different times, so one must not hide changes from the other | Yes, generalised: one **cursor per consumer** (render snapshot, replication, save) |
| **Fused components and ghost rows** (JIT promotion by measured churn) (`archetype_fused_jit.md`) | Cheap transient-state components and cheap spawn and death of particle-like entities | Not needed at pzr's measured churn (spawn about 120 to 130 ns, tag toggle about 100 to 180 ns). A later option for the storage |
| **Secondary indices** (`DATABASE_TABLE`, `query.where(...)`) | Gameplay queries by value (`faction_id == 1`) without a scan | No. pzr's lookups are by square and chunk, in the world grid |
| **History** (shadow history per component with a depth; timeline scrubbing) | Editor time travel, tick stepping, networking prediction and rollback | Not for gameplay (the vanilla protocol has no rollback). Useful as a debug tool (section 10) |
| **Relationships** (`ChildOf`/`Children`, `MemberOf`/`GroupMembers`, `linked_spawn`) | Transform hierarchies, grouping | Yes: vehicle parts, container contents, passengers |
| **Events** double buffered, per-thread channels drained at flush | Cheap writers from any thread, readers see a stable list | Yes, with per-system buffers instead of per-thread (determinism) |
| **Execution modes and core preference** (`Concurrent`, `MainThread`, `ThreadShare`, `Isolated`, `Background`; performance, efficiency, L3 groups) | His CPU has chiplets and hybrid cores; cache locality across chiplets measured up to 3x on this machine (architecture, "Costs to watch") | Idea kept (pinned pool, section 5.6); the rest later |
| **Run conditions and sets with conditions** | Switch parts of the engine on and off (states, resources, tick rate) | Yes. Also the natural home of settings switches and Lua-port toggles |
| **Change-skipping** (skip a system when none of its declared components were written since it last ran) | Saves work for systems over static data | Only as an opt-in per system; it is unsafe for rules that depend on time |
| **Dynamic plugins** (eatll loads relocatable ELF objects with vtables, RTTI and exceptions) | He wanted native C++ mods with the template-heavy developer experience, without a scripting language; costs: exact compiler and standard-library match, manual symbol packaging (`vendor/eatll/README.md`) | Not as it is. See section 13 |

### 2.3 What el's own notes say not to inherit

The owner's `engine/core/CLAUDE.md` lists the traps. The port answers each by design:

| el trap | Port |
|---|---|
| No automatic access-conflict detection; concurrent order among independent nodes is arbitrary | Access is declared by the parameter types; conflicts are ordered by registration order; a parallel run equals the serial run |
| Command buffers replay by thread slot index, categories in a fixed order, last write wins per entity and component | Per-system buffers, chronological inside a system, merged in the fixed system order (section 4.6) |
| `Isolated` runs like `MainThread` | `Exclusive` really is exclusive: it runs alone and gets the whole world |
| Run conditions gate execution, not ordering; a skipped node still costs a full dispatch | Conditions are evaluated once at the start of a stage and skipped systems are pruned from the stage's plan |
| Set conditions are evaluated for every configured set on every schedule (the doc says "50+ times per frame") | Only the sets that have a member in the stage are evaluated, once |
| `require_plugin` silently drops the system; `dependencies.systems` is dead | Missing plugins or resources are errors when the plan is built |
| `Res<T>` is null when missing | A system whose resource does not exist fails at plan time (or asks for `Option<Res<T>>`) |
| `replaces<T>` is global, by type, order-dependent when two plugins replace the same type | Ported on 2026-11-07 with the traps fixed (section 28): `SystemBuilder::replaces(f)`, resolved when the app is finished; a second replacement of one function, a function nobody registered, a ring and a replacement in another stage are plan errors, and the replaced system's sets and run condition pass to the replacement |
| Component and resource ids are link-order dependent and must never be persisted | Dense ids by registration order, deterministic given the plugin order, never persisted |
| Custom schedules are never flushed | Every stage has a boundary by construction |
| `Readonly<T>` is const-correctness only | `&T` versus `&mut T` is the declaration, enforced by the type system |
| A throw in a system is `terminate` | A panic in a system is caught, reported with the system name, and rethrown on the simulation thread (a panic in the server is a bug) |
| The fixed-step accumulator catches up | Not ported. pzr does not catch up lost ticks ([time and determinism](time-and-determinism.md)) |
| `run_on_timer` reads wall-clock time | Never in simulation stages (rule 5 of time-and-determinism); allowed only in client loops |

## 3. The mapping table

"When": **N** now (first steps), **L** later (trigger named), **X** never (reason). Section numbers point to the Rust form.

| Concept | el name and file | Rust form in `pz-entities` | When | What changes because of Rust | Needs from storage |
|---|---|---|---|---|---|
| Plugin | `Plugin<T>`, `types/plugin.hpp`, `operations/plugin.hpp` | `trait Plugin { name, dependencies, build(&self, &mut App), finish, cleanup }` (4.1) | N | No CRTP; dependencies are `PluginKey::of::<P>()`; `cleanup` in reverse order | none |
| Default plugins | `DefaultPlugins`, `ecs/plugin.hpp` | `CorePlugin`: registers the boundary steps, relationships, change cursors | N | one boundary function instead of seven systems per flush (6.4) | none |
| Startup hooks | `first_startup` to `last_startup` | `finish()` after all plugins are built, and a `Startup` stage list run once | N | explicit order, no hash-map iteration | none |
| Dynamic plugin loading | `mount_dynamic_plugin`, `vendor/eatll` | none | X | No stable Rust ABI; see section 13 | none |
| Local scheduler per plugin | `Scheduler`, `types/scheduler.hpp` | `PluginSchedule` per plugin and stage: its systems compiled into a local graph of fused nodes (5.7) | N | indices instead of raw `Scheduler*`; no hash-map iteration | none |
| Master scheduler (cross-plugin stitching, global offsets) | `MasterScheduler::link_cross_plugin_dependencies`, `scheduler_master.hpp` | the stitch of 5.7: cross edges from sets and conflicts, order R by (plugin index, local index) | N | deterministic; equal to the single planner's order (tested) | none |
| Worker pool, executors | `MasterScheduler` workers, queues | `Executor` trait: `Serial`, `Parallel` (5.6) | N (serial), L (parallel) | rayon or an own pool; `Send + Sync` bounds on components and resources | none |
| Schedules | `Schedule::*`, `types/schedule.hpp` | `enum Stage` (the phases) plus `Startup` stages; typed labels for others (4.2) | N | an enum, not 52 integers | none |
| Flush schedules | `*Flush` | the **boundary** after each stage (4.2) | N | a function, not a schedule of systems | none |
| System | `System<T>`, `update(IWorld&, ...)`, `types/system.hpp` | a function with parameters, or a struct implementing `System` (4.3) | N | no `IWorld&` first parameter; the escape hatch is an `Exclusive` system | none |
| Injector | `Injector<Res<T>>`, `Injector<Query<...>>`, `ecs/injector.hpp` | `trait SystemParam` with `init` (declares access) and `fetch` (4.3) | N | templates become trait impls, up to 16 parameters by macro | none |
| System sets | `SystemSet`, `SystemSetConfig`, `types/system_set.hpp` | `trait SystemSet` on enums, `SetConfig { before, after, conditions }`; flat, no nesting (4.4) | N | typed labels exported by the domain crates | none |
| Ordering | `before<T>()`, `after<T>()`, `require_system` | `.before(label)`, `.after(label)`; a label is a set or a function item (4.4) | N | function items are zero-sized and have a `TypeId` | none |
| Run conditions | `RunCondition`, `ecs/conditions.hpp` | `Condition` functions over read-only resources (4.4) | N | evaluated once at stage start | resources |
| Typed handoff (not in el) | none | `In<T>`, `InMut<T>`, `InTake<T>`, `InAll<T>`, returned `T: Handoff` in typed slots, chain fusion (17) | L (step K3, first consumer step PZ) | possible in Rust, not in C++ | none |
| One-shot systems | `run_once_defer`, `remove_self` | `Commands::run_once(system)` | L (first consumer) | | none |
| System-local state | `Local<T>` | `Local<T>` (in the system's state; reset rules written down) | N | | none |
| Queries | `Query<...>`, `types/query.hpp`, `markers.hpp` | `Query<D, F>` over `QueryData` and `QueryFilter` traits (4.5) | N | borrowed from the world for the system's run; `.chunks()` becomes `iter_batched` | iteration, filters |
| Query filters | `With`, `Without`, `Option`, `Or`, `Added`, `Mutated`, `Removed`, `Readonly` | `With`, `Without`, `Option`, `Or`; `Added`, `Mutated`, `Removed` through change cursors (4.8); `Readonly` is `&T` | N / L | | change cursors |
| Related, Foreign queries | `Related<>`, `Foreign<>` | `RelationshipQuery` helpers (`parent_of`, `children_of`) | L (first consumer) | | relationships |
| Secondary indices | `DATABASE_TABLE`, `query.where` | none | X | pzr indexes by square and chunk | none |
| Bundles | `Bundle`, `types/bundle.hpp` | tuples implementing `Bundle`; named bundles as functions | N | | spawn |
| Markers (tags) | zero-size components | zero-size components | N | | add and remove |
| Resources | `Resource<T>`, `Res<T>`, `operations/resource.hpp` | `Resource` trait, `Res<T>`, `ResMut<T>`, dense `ResourceId`, one `RwLock` slot each (4.6) | N | borrow rules replace "null if missing" | none |
| Events | `Event<T>`, `EventReader`, `EventWriter`, `ecs/resources/event.hpp` | `Events<E>` (broadcast, per-reader cursor) and `Mailbox<T>` (take all, in posted order) (4.6) | N | per-system buffers merged at the boundary | none |
| Command buffer | `CommandBuffer`, `ecs/resources/command_buffer.hpp`, `apply_commands.hpp` | `Commands` per system, typed operations, merged at the boundary (4.6) | N | components are moved, not cloned: no copy-constructible rule, no arena | structural change at the boundary |
| `_direct` / `_defer` | `operations/*` | methods on `&mut World` versus on `Commands` (6.1) | N | the receiver type says which | |
| States | `operations/state.hpp`, `run_if_state_*` | `State<S>` resource plus `NextState<S>`, `just_entered` and `just_exited` conditions | L (client menus, loading) | | none |
| Relationships | `ChildOf`/`Children`, `MemberOf`/`GroupMembers`, `operations/relationship.hpp` | `Relationship` and `RelationshipTarget` traits, maintained in the boundary (4.9) | L (first consumer: vehicle parts or containers) | `Vec` of handles instead of an intrusive list (decided at build time) | component access, despawn hook |
| History | `ResourceHistoryPolicy`, shadow history, `ResourceTimeline` | debug-only snapshots and a `Timeline` resource (section 10, item 5) | L (optional) | | per-row ticks if native |
| Reactivity | `ResourceReactiveRegistry`, double-buffered bitsets | **change cursors**, one per consumer (4.8) | N (Added, Removed via the boundary), L (Mutated) | explicit marks as today | row ticks if native |
| Loop control | `ResourceLoopControl` | `TickRate`, `Tick`, `RawMultiplier` resources; `UpdatePacing` stays | N | no accumulator, no catch-up | none |
| Timeline | `ResourceTimeline` (pause, step) | `Timeline { paused, step_requested }` for the debug console | L | | none |
| Entity ids | `EntityId` index + generation, `types/entity.hpp` | `Handle` (slot, generation, kind) through a directory; the in-store id stays private | N | | stable ids |
| Subsystems | `world.sub<T>()` (unchecked) | resources | X | | |
| Reflection | `reflect/`, `REFLECT_TYPE` | none (`Debug`, and a state hash trait for tests) | X | | |
| Tracy zones | `ZoneScopedN` | spans in the profiler format of [tool formats](../dev/tool-formats.md) section 5 | N | | |
| Plugins of el | `plugins/{core,simulation,tools}` | pattern only: transforms, physics, renderer, editor and `edict` are other domains | X | replicon's change-driven replication informs `pz-net` later | |
| Storage seam | `IWorldStorageBackend` | `Store` trait, static dispatch (7.2) | N | no `void*`, no component ids in the interface | |
| Archetype backend | `backend_archetype` | `hecs` inside `store/` first; a port only if the spike says so (7) | spike | `unsafe` confined to one module or crate (8.2) | |

## 4. The model in Rust

Names follow el (Plugin, Schedule-as-Stage, SystemSet, Res, Query, Local, Option, Or, With, Without, Added, Mutated, Removed,
EventReader, EventWriter) because they are the owner's vocabulary. Methods use Rust spelling.

### 4.1 Plugins and the App builder

```rust
pub trait Plugin: 'static {
	fn name(&self) -> &'static str;                         // "zombies"; used by profiles and errors
	fn dependencies(&self) -> Vec<PluginKey> { Vec::new() } // PluginKey::of::<NavPlugin>()
	fn build(&self, app: &mut App);                         // register components, resources, systems, sets
	fn finish(&self, _app: &mut App) {}                     // after every plugin is built (el: post-startup hooks)
	fn cleanup(&self, _world: &mut World) {}                // reverse registration order
}
```

`App::add_plugin` checks the dependency list (error, not a silent drop, when one is missing) and keeps the registration order, which is
part of the deterministic system order. A plugin that names another plugin's type in `dependencies` needs that crate in its
`Cargo.toml`, so for plugins that live in domain crates **the plugin graph cannot disagree with the crate graph**: `cargo xtask
check-deps` already enforces it (section 8.3).

### 4.2 Stages and boundaries

`Stage` is an enum whose variant order is the order of the original's measured phases: today `Clock, Climate, World, Light, Nav, Items,
Characters, Movement, Zombies, Animals, Vehicles` (11 phases, `Phase::ALL`). `Stage::ALL` is the single source of truth and a change to
it needs a ledger note, as now. Two pseudo-stages, `Start` and `End`, carry only boundary hooks (today's `TickStart` and `TickEnd`).

Each stage is followed by a **boundary**, el's flush. The boundary is one function with a fixed sequence, each step skipped when it has
nothing to do: apply entity commands (all systems, in the fixed system order), apply world-edit commands, merge dirty marks into the
change cursors, append events and mailbox posts, apply state changes and resource commands, maintain relationships, run the engine hooks
(Lua, section 9.4). This is today's `apply_boundary` and hook point, generalised to many systems per stage.

Startup stages (`Startup`, five stages in el) are a separate short list run once; they exist so that plugins can initialise in order.

### 4.3 Systems, parameters and access

```rust
fn hear_sounds(
	tick: Res<Tick>,
	mut sounds: MailboxTake<Sound>,
	mut zombies: Query<(&Position, &ZombieStats, &mut Mind), With<ZombieKind>>,
	mut rng: EntityRng,
	mut out: Commands,
) { /* ... */ }

app.add_system(Stage::Zombies, hear_sounds.in_set(ZombieSet::Hear).after(ZombieSet::Notice));
```

```rust
pub trait SystemParam {
	type State: Send;                         // per-system state: Local values, event cursors, output buffers
	type Item<'w, 's>;
	fn init(world: &mut World, access: &mut Access) -> Self::State;             // declares what it reads and writes
	fn fetch<'w, 's>(world: &'w WorldRef, state: &'s mut Self::State) -> Self::Item<'w, 's>;
	fn finish(state: &mut Self::State, out: &mut StageOutput);                  // buffers handed to the boundary
}
```

`Access` records, by dense id: component reads and writes, resource reads and writes, event and mailbox channels, RNG streams, and a
flag `exclusive`. Because the access comes from the parameter types, the declaration cannot drift from the code: the system receives
nothing it did not ask for. el derives only the query shapes and event ids from the signature (`SystemSignatureAnalyzer`,
`types/system.hpp`) and leaves conflicts to the programmer; here the same signature walk produces the full conflict data.

Kinds of system: **parallel** (the default: parameters only), **exclusive** (gets `&mut World`; runs alone; used for Lua hooks,
snapshots and one-off setup; el's `Isolated` in name only), **background** (later: I/O off the simulation thread, never touching the
world). A struct implementing `System` is allowed for systems with state; `Local<T>` lives in the system's state.

Refinement for pzr: every entity has exactly one `Kind` component (`EntityKind`), so two queries filtered by `With<ZombieKind>` and
`With<AnimalKind>` are **disjoint** even if both write `Position`. The registry marks the kind components as mutually exclusive, and the
conflict test uses it. This lets zombies, animals and vehicles run side by side on the same component types.

### 4.4 Sets, ordering and conditions

Sets are flat tags (enums implementing `SystemSet`), as in el (no nesting; membership is OR for skipping). `configure_set(stage, set,
SetConfig { before, after, conditions })` orders sets against sets. **Cross-plugin ordering is by sets, never by another plugin's system
functions**, so a plugin only needs the set labels of crates it already depends on. Ordering inside the plan: explicit edges first, then
conflicts (section 5).

Conditions are plain functions `fn(&ConditionCtx) -> bool` over resources, evaluated **once at the start of a stage**, on the simulation
thread, in registration order, before any system runs; so they cannot observe the stage's own writes and need no synchronisation. Ported:
resource exists, state in or just entered or exited, tick modulo, not, all, any, once; plus pzr's own: a settings switch is on, a Lua port
is enabled, an entity count is non-zero. Not ported to the simulation: wall-clock timers.

### 4.5 Queries

`Query<D, F = ()>` where `D: QueryData` (`&T`, `&mut T`, `Option<&T>`, `Handle`, tuples to 8) and `F: QueryFilter` (`With`, `Without`, `Or`,
`Added`, `Mutated`, `Removed`). `QueryData` carries `fn access(&mut Access)`, which is what makes the declaration automatic. Operations:
`iter`, `iter_mut`, `get(handle)`, `par_batches(n)` for work inside one system (batches cut per archetype, results joined in batch order),
`is_empty`, `count`. The query language is our own trait, implemented over the store; with `hecs` underneath it delegates to
`hecs::World::query`, which borrow-checks per component column at run time (a conflict panics; the planner keeps conflicts from running
together, so a panic means a declaration bug).

### 4.6 Resources, events, mailboxes and commands

**Resources**: typed singletons, one slot per type, ids dense in registration order. Each slot is guarded by a `RwLock` taken by the
parameter (`Res` read, `ResMut` write). With a correct plan the lock is never contended; in debug builds `try_lock` failing is the
access-violation panic (section 10, item 1). This is safe Rust, no `unsafe`.

**Events** (`Events<E>`): broadcast with a cursor per reader, so each reader sees each event once, not twice across the two buffers el
keeps (`prev` + `current`, `ecs/resources/event.hpp`). **Mailbox** (`Mailbox<T>`): single consumer, take-all, in posted order; this is
exactly `NoiseQueue`, whose rule is "a sound is heard by the first Zombies phase after it is posted, once". Writers are per-system
buffers; the boundary appends them **in system order**, so event order does not depend on threads. el's per-thread channels would make
the order depend on which worker ran what.

**Commands** (`Commands`): typed operations recorded in the order the system issued them: `spawn`, `despawn`, `insert`, `remove`,
`add_tag`, `remove_tag`, `mark_dirty`, `edit_world` (today's `WorldCommands`), `set_state`, `insert_resource`, `run_once`.
`reserve()` gives a handle before the spawn is applied, as `Entities::reserve` does now. At the boundary the buffers are applied in the
fixed system order, kind by kind in a fixed sequence (entities, then world edits, then marks, then events), which is today's boundary
sequence. el replays by category and coalesces last-write-wins per entity and component, because its buffers are per thread and cloned
through vtables; with per-system moved buffers, chronological replay is simpler and is what `hecs::CommandBuffer` and today's `Commands`
already do.

### 4.7 States

`State<S>` with `NextState<S>`, change tick, `just_entered` and `just_exited` conditions; for game modes (loading, in game, paused) and
client menus. Not needed by the simulation today (`SimMode` is fixed at start), so later.

### 4.8 Change cursors (reactivity)

pzr has three readers of "what changed": the render snapshot, replication to clients, and the save layer (chunk dirty bits). A single
drained `DirtySet` serves one of them. A **cursor** is a reader's own position in a change log: `Added<T>`, `Removed<T>` come free from
structural commands (the boundary knows what it inserted and removed), `Mutated<T>` stays explicit (`mark_mutated`, as in el, and as the
current rule "replicated state changes only through methods that mark"). el's two reactivity indexes are this idea with N = 2. The
current `DirtySets` keep their dedupe rule (by slot and generation, despawned dropped when drained) and become the first cursor.

### 4.9 Relationships

`Relationship` (a component pointing to a target, e.g. `PartOf(vehicle)`) and `RelationshipTarget` (the target's list, e.g.
`Parts(Vec<Handle>)`), registered with `linked_spawn` (despawning the target despawns its sources) as in `relationship_register`. The
boundary maintains target lists after commands are applied, rejects cycles and supports re-parenting (el tests: `cycles`, `reparenting`,
`siblings`, `recursive_delete`, `hierarchy`, 5 files). Order of children is insertion order, because lists such as passengers and seats are
order-sensitive. First consumer decides the details.

## 5. Determinism and the conflict rules

### 5.1 The reference order

(Built by the federated graph of 5.7 or, as the fallback, by one planner; the text below is the same for both.)

Within a stage the **reference order R** is the stable topological order of the systems: explicit edges (`before`, `after`, sets) first,
ties broken by registration index (plugin order, then the order of `add_system` within the plugin). R is computed once when the plan is
built. The serial executor runs R.

### 5.2 Conflicts become edges

Two systems **conflict** if one writes a component, resource, channel or RNG stream that the other reads or writes, with the kind-disjoint
refinement of 4.3, or if either is exclusive. For every conflicting pair, an edge is added from the earlier to the later in R. The
resulting graph is the explicit edges plus conflict edges oriented by R. el stops at the first part and leaves the second to the
programmer.

**Property:** a run that respects this graph produces the same state as the serial run of R, provided systems interact only through
declared access and buffered outputs merged in R order. Non-conflicting systems commute; conflicting ones keep R's order. The remaining
holes (a `static`, interior mutability captured in a closure, I/O, a Lua call) are exactly what the chaos mode of section 10, item 2 hunts.

### 5.3 Waves

For a stage of about 1 to 12 systems the simplest correct executor is **waves**: the wave of a system is the length of the longest
path to it in the graph; systems of one wave are mutually non-conflicting and run together; a barrier separates waves. No atomics or
dependency counters are needed. el's atomic counters (`m_deps_storage`) would let a system start the moment its own dependencies finish,
but at this size the difference is below the noise of the first benchmark; counters stay a later option (section 11).

A stage with one wave of one system runs directly on the calling thread, with no pool (the common case today).

### 5.4 Merging outputs

Each system's outputs (commands, events, mailbox posts, dirty marks, world edits, profile spans) sit in its own state until the stage
ends, then the boundary merges them **in R order**. Resource writes (`ResMut`) are visible to later systems in R, as in the serial run.

### 5.5 Random numbers

`phase_seed` stays: `derive(derive(world_seed, tick), stage_key)`, so a stage that holds one migrated phase draws exactly what it draws
today. A new system in a shared stage gets its own key from `(stage_key, system registration index)`. `EntityRng` is
`WorldRng::for_stream(phase_seed, entity)` as in `step_all`. The sequential `WorldRng` is a resource: a system that uses it is a writer and
is ordered like any other.

### 5.6 Threads

- **One thread:** the serial executor runs R. No pool exists. This is the baseline and the `faithful` profile.
- **Pool choice:** `rayon` first (already measured in the entity-store spike, MIT or Apache-2.0, already in the lockfile through `wgpu`
  dependencies, pinned `=1.12.0` there), as a **dedicated pool of a configured size** (default 8, never "all logical cores": the spike measured
  a slowdown at 32 threads for light kernels), behind an `Executor` trait so an own pool can replace it. Reason to expect an own pool later:
  rayon workers go to sleep within a short time, and the spike measured about 30 us extra on 8 threads when the pool was cold at a 20 ms
  cadence; a small own pool that spins briefly and then parks, and stays hot across the stages of one tick, may do better. Measure first
  (section 11.3). The crate policy in conventions asks for a measured reason; the spike is the reason for rayon, the micro benchmark
  would be the reason for an own pool.
- **Pinning:** an optional setting to keep the pool on one chiplet (el's `L3Cache` preference, architecture "Costs to watch": up to 3x).
  Not a baseline feature.

### 5.7 The federated graph: a scheduler per plugin, stitched by a master (owner's choice, 2026-11-06)

The owner keeps el's federated model. 5.1 to 5.3 describe the reference order R and the waves as if one planner built them; the federated
graph builds **the same R and the same waves** from per-plugin pieces. The single planner is the **fallback** (below). The plugin API is the same in
both, so the choice is reversible by numbers.

**How the pieces compose.**

1. **Local graph.** Each plugin has one `PluginSchedule` per stage: its systems in registration order, its own sets, its own explicit, data and
   conflict edges. When the plugin is finished (`finish`), the schedule compiles to a **local graph**: flat arrays of nodes (fused chains, 17.4) with
   local indices, initial dependency counts and local successor lists. Cost O(k log k) in the plugin's own system count k. It is recompiled only when
   that plugin's systems change (a plugin added or replaced at startup; pzr never adds a system at run time, so this is a startup cost).
2. **Interface.** Each local graph exports, per node, its access bitsets (components, resources, channels, RNG streams, kind), its sets and its
   labels; and, per plugin and stage, one **union summary** of what the plugin touches. Nothing else is visible to other plugins.
3. **Stitch.** At app finish the master builds, per stage, the cross-plugin edges, iterating plugins in **registration order** and nodes in local
   order (no hash map is iterated anywhere). Cross edges have only two sources: (a) ordering between sets or labels that different plugins export
   (`SetConfig::before/after`, `after(label)`); (b) access conflicts between nodes of different plugins, oriented by R (spike SP, 19.5 item 1: orienting by (plugin index, local index) makes a cycle when another plugin's sets reorder two systems of one plugin).
   For (b) the union summaries of plugin pairs are compared first, and node access is compared only for pairs whose summaries intersect; with 25
   plugins and about 40 nodes per stage this is a few thousand bit operations once. A cross edge is stored in its producer node as a
   (plugin, node) pair, with global offsets by prefix sum over plugins, as el's `cross_dependents` do, but as indices, not `Scheduler*`.
4. **One deterministic order.** R is the topological order of the stitched graph with ties broken by (plugin index, local index). The serial
   executor runs R. A test builds the same systems with the single planner and asserts equal R, equal waves and equal conflict edges.
5. **Run.** The parallel executor copies a precomputed array of initial dependency counts per tick and drives dependency counters (el's
   `m_deps_storage`); or waves, which need no atomics. Either way a result equals the serial run of R (5.2).

**How synchronisation points are counted.** A tick has B stage boundaries (13 today) plus, for each stage that goes to the pool, W barriers (the
number of waves, the longest path over fused nodes). Cross-plugin edges are dependency counts, **not barriers**: federation adds no barrier by
itself. A chain that crosses plugins is still a chain, and counts once. The count is printed by the plan dump (17.5) for every stage, so a
change is visible in review.

**How they are kept small.**
- **Fusion across plugins.** After the local fusion, the stitch fuses a node with its only successor when that successor is in another plugin and
  this node is its only predecessor (handoff chains such as nav answers to zombies). The fused task calls the nodes' function pointers in a row on one
  thread. So the chain length does not add barriers however many plugins it crosses.
- **Skipping without waking threads.** A plugin schedule has an active flag from its stage conditions, evaluated once at stage start (4.4), and a
  node can be skipped when its input handoff slot is empty (17.2). A skipped node does not enter a queue: a serial pre-pass on the control thread
  decrements the counters of its successors along its precomputed edge list. A plugin with no active node costs one flag check. No worker is woken for
  work that does not exist.
- **Empty-apply fast paths.** The boundary checks one bit per system output (6.4) and each plugin's output flag; a boundary with nothing to apply is
  a handful of loads.
- **Serial fast path.** A stage with one wave, or whose measured serial work is under the break-even (6.4, item 5), runs R on the calling thread and
  touches neither the counters nor the pool.
- **Few stages.** Plugins add systems and sets, not stages (R1 of 6.5).

**Go or no-go (explicit; measured in the spike, step SP; thresholds in 11.3).** The spike builds both strategies for the same systems and compares
them at pzr's real schedule count (13 stages, 25 plugins, about 500 systems) and at a stress count (50 stages, 100 plugins, 2,000 systems). The
federated graph is accepted only if all four hold; otherwise the **fallback is the single planner**, and the roadmap records the numbers:
(1) stitch plus all local compiles at startup at most 50 ms, and one plugin's recompile at most 5 ms; (2) per-tick overhead with empty systems at
most 100 us at one thread and at most 200 us at eight, and not more than 20% (or 15 us, whichever is larger) above the single planner's on the
same graph; (3) 20 inactive plugin schedules cost at most 5 us a tick together; (4) R, waves and conflict edges equal to the single planner's on
every test graph and on the zombie chain of 17.7, and the state hash equal at 1, 2 and 8 threads.

**Rust specifics.** Each `PluginSchedule` owns its systems (`Box<dyn ErasedSystem>`) in contiguous per-plugin vectors, so a plugin's nodes sit
together in memory (el's stated reason for the design); the master holds `Vec<PluginSchedule>` indexed by plugin order and only indices cross
between them, so there are no raw pointers and no borrow cycles. A plugin's schedule is built in `build` and frozen in `finish`; the app is
immutable afterwards, which is what makes sharing the graph across threads safe without locks.

## 6. `_direct` and `_defer`, and the cost of synchronisation points

The owner's concern: with many schedules, the synchronisation points (barriers, flushes) can become slow. This section looks at what el
does, what it costs, and what the port does about it. The numbers for pzr are estimates from the entity-store spike until the benchmark
of section 11.3 exists.

### 6.1 Where el uses `_direct` and where `_defer`, and the invariant each protects

| Use | Where | Invariant it protects |
|---|---|---|
| `_defer` (`entity_spawn_defer`, `component_add_defer`, `component_remove_defer`, `entity_delete_defer`, `component_mark_mutated_defer`, `state_set_defer`, `run_once_defer`, resource add and remove, events) | Inside every system in a logic schedule (`CLAUDE.md`: "never call `_direct` ... inside system `update()`") | **Iteration validity:** a structural change moves a row between archetypes, which invalidates pointers other running systems hold. **Determinism:** changes become visible at a known place. **Thread safety:** the buffer is per thread (`get_current_buffer`, a `thread_local` cache keyed by `instance_id`) |
| `_direct` | `Plugin::build()`, startup schedules, outside the loop, and `SystemApplyCommands` itself (it calls `*_direct` while replaying; it runs alone) | Only when nothing else can hold a pointer: the world is exclusive |
| One-shot `run_once_direct` | the calling thread, immediately | The caller owns the world at that moment |

What `_defer` costs, from the spike (hecs): a deferred spawn is applied at about 120 to 130 ns, a deferred tag toggle about 180 ns against
100 ns inline (1.7 to 2 times slower); recording is a push. The cost is small per change; the cost that matters is **how often a
boundary must run**, below.

In Rust the invariant becomes a type rule. Direct operations are methods on `&mut World`, which cannot exist while any system holds a
query (the borrow checker, or `hecs`'s `&mut self` on spawn and despawn). Deferred operations are methods on `Commands`, the only
mutation handle a parallel system gets. "Never call `_direct` in a system" stops being a convention. An exclusive system, a plugin's
`build`, and the boundary have `&mut World`. A system that needs to read its own change at once (Lua, a rule that reads what it wrote)
must be exclusive, or restructured to read from its own buffer.

### 6.2 Where the barriers are in el

Per `world.update(schedule)` (`operations/scheduler.hpp`, `scheduler_update`):

1. every plugin's `process_pending_systems_internal` (a loop over the plugin map);
2. two events (`EventScheduleStarted`, `EventScheduleEnded`);
3. `rebuild_dirty_schedules` (a check when nothing is dirty);
4. `run_schedule`: **set conditions are evaluated for every configured set on every schedule that has tasks** (`m_skipped_sets`; the
   owner's note: "a set condition lambda fires 50+ times per frame"); then either
   - the **fast path** (flush schedules, or 2 tasks or fewer): a sorted queue run on the calling thread, or
   - the **parallel path**: atomic dependency counters, a `std::mutex` plus condition variables per worker and a main-thread condition
     variable (`m_main_cv.wait`), a completion `notify_all`. The wait is a futex sleep and wake, not a spin.

A fixed tick runs **20** `world.update` calls (5 logic + 5 flush, and 5 + 5 debug twins), a render frame another 20, startup 10 once; 52
schedule ids exist. Each flush schedule runs the 7 systems of `DefaultPlugins` (apply commands; flush events to the fixed cache and to
the render cache, each looping over **all registered event types**; four relationship systems) on the main thread, 70 system dispatches
per fixed tick. `SystemApplyCommands` takes a mutex, walks every thread's buffer, and guards each category with an `empty()` check; so
a flush with nothing to do is cheap but not free, and it is paid at every flush whether or not anything was queued. A skipped node "still
costs a full DAG build and dispatch" (`core/CLAUDE.md`).

### 6.3 How the cost scales

Per tick, `T_sync = S_seq * c_seq + S_par * (c_wake + c_join) + B * c_boundary`, where `S_seq` is the number of stages run on the calling
thread (a call and a few loads), `S_par` the number sent to the pool, `c_wake` the cost of waking workers (grows with the thread count if
all are notified; the spike measured about 30 us extra at 8 threads from a cold pool), `c_join` the wait for the slowest worker plus the
latch, and `B` the number of boundaries with something to apply. Linear in the number of stages, and the constant is large exactly where
a stage is sent to a pool for little work.

For pzr: the sim has 11 phases and two hook-only pseudo-stages, so **13 synchronisation points a tick**: 130 a second on the server (10
ticks a second, a 100 ms budget), **780 a second** on a client or solo world (60 ticks a second, a **16.7 ms** budget). Growth is the risk:
population, doors, combat, fire, electricity, farming, fluids, light, vision each want a place. If every new area became its own stage,
30 to 50 sync points a tick is plausible.

Estimates for the 60 Hz budget, using the spike's cold cost of about 30 us per pool wake (to be replaced by measurement):

| Case | Sync points sent to the pool | Estimated cost per tick | Share of 16.7 ms |
|---|---|---|---|
| Today's list, all serial | 0 | under 5 us | under 0.03% |
| 13 stages, 3 of them parallel | 3 | about 100 us | 0.6% |
| 20 stages, all parallel, cold pool | 20 | about 600 us | 3.6% |
| 50 stages, all parallel, cold pool | 50 | about 1.5 ms | 9% |

The last two rows are what the design rules below prevent.

### 6.4 Mitigations in the port

1. **Few stages, fixed by parity.** A stage is a documented phase. New gameplay systems join the stage their rule belongs to (rule R1).
2. **A boundary with nothing to apply is free.** Each system's output buffer has a "touched" flag; the boundary checks one bit per
   system. Events track a list of types written, not a scan of all types (el scans `EVENT_VTABLES.size()` twice per flush).
3. **One boundary function** with early-outs, not seven systems per stage.
4. **Skip empty stages without waking anything.** A stage-level condition (entity count, switch) is evaluated before the stage; skipped
   systems are removed from the stage's plan before dispatch, never queued and popped like el's skipped nodes.
5. **Sequential fast path by cost.** A stage runs on the calling thread unless its plan has more than one wave **and** its measured
   serial time is above a threshold (initial: 50 us, from the spike's "do not parallelise phases under about 100 us"). Systems declare
   `parallel_above(n_entities)`; the default is never. Choosing by wall time affects only scheduling, never results.
6. **Batch the barriers.** One barrier per wave, not per system. Waves are as few as the conflict graph allows.
7. **Spin, then park.** If the micro benchmark shows wake latency above the budget, a small own pool that spins for a short window and keeps
   workers hot across the stages of one tick (they are dormant only between ticks), and wakes only as many workers as there are ready
   tasks (not `notify_all`).
8. **Stage fusion by proof only.** Two adjacent stages may share one boundary only when the access sets show nothing in the second reads
   what the first's commands change **and** the parity harnesses stay identical. Default: a boundary after every stage.
9. **Hooks cost only when registered**, as `has_any_at` does now.
10. **Federation adds edges, not barriers** (5.7): cross-plugin edges are counters, chains are fused across plugin boundaries, and inactive plugin schedules are skipped by a serial pre-pass.

### 6.5 Design rules that keep the number small by construction

- **R1** Stage count is the parity phase count (13 sync points now, a stated cap of about 20); plugins add systems and sets, not stages.
- **R2** A boundary step runs only if its input is non-empty; the empty case is a handful of loads.
- **R3** Parallelism lives inside a stage; at most one barrier per wave; a stage with one system is never sent to a pool unless that system
  asks to split its own work (`par_batches`), and only above its entity-count threshold.
- **R4** No wall-clock time, no timers, in simulation conditions.
- **R5** A system that does less than about 5 us of work does not need its own stage, set, or parallelism; it needs only an access list.
- **R6** Every new stage needs a line in the ledger and a result of the sync micro benchmark (section 11.3) at its position.

### 6.6 How much of el's deferred work is really a data handoff (counted)

The owner's idea (section 17): systems return values and the scheduler passes them on, so data that only travels from one system to
the next needs neither a command nor a flush. To see how much that would remove, every call site of a deferred operation in el's plugins
and in `core/src/ecs` (tests, examples and fuzz targets excluded; the definitions in `world.hpp` excluded) was classified by what the
deferred write is *for*. Method: a component write whose component carries a per-frame computed value for another system is a handoff (a);
a spawn, despawn, insert or remove that changes what an entity is, or creates it, is structural (b); a message that other systems or the
outside must observe, over ticks or stages, is an event (c); the rest is (d).

| Operation (deferred) | Sites | (a) handoff | (b) structural | (c) event | (d) other |
|---|---|---|---|---|---|
| `component_add_defer` | 54 | 38 | 16 | 0 | 0 |
| `component_remove_defer` | 14 | 0 | 14 | 0 | 0 |
| `entity_delete_defer` | 9 | 0 | 9 | 0 | 0 |
| `entity_spawn_defer` | 2 | 0 | 2 | 0 | 0 |
| `component_mark_mutated_defer` (change marks) | 18 | 0 | 0 | 0 | 18 |
| `state_set_defer`, `run_once_defer` | 2 | 0 | 0 | 0 | 2 |
| clone, bulk, resource add and remove (deferred) | 0 | 0 | 0 | 0 | 0 |
| **Total** | **99** | **38 (38%)** | **41 (41%)** | **0** | **20 (20%)** |

(c) is empty because events have their own API and are not deferred operations: 22 `EventWriter<...>` and 11 `EventReader<...>`
parameters appear in the same code, 33 event uses that already do what category (c) asks. Of the 54 component adds, **38 (70%) are
handoffs**: 27 of them are debug drawing (the physics debug visuals, the gizmos, the debug primitives and the text debug overlay writing
positions, rotations, scales, colours, shapes and meshes for a drawing system to read); the rest are the solver's extraction and export of
joint and contact state (7), the text layout (2), the mismatch tick of the prediction module (1) and a collider sync (1). Honest reading:
most of el's handoffs are in debug tooling, so the count shows the pattern, not a gameplay load. The 16 structural adds are markers and one-off
initialisation (`MeshIsVisible`, `MeshIsUploaded`, `SwapchainReady`, `IsSleeping`, `JointBroken`, window handle, solver state). All 14
removes toggle markers. The 18 change marks are what the change cursors (4.8) absorb: with tracked mutable access they disappear as calls.

The direct operations (176 sites): 71 in plugin `build`, 20 in the `edict` command compiler, 66 in 24 system files, 13 in helper logic,
6 elsewhere. The 66 inside systems are where immediate effect is wanted (the connect handler spawns a client entity and uses it at once; the
QUIC poll; rollback; command execution). 26 systems are registered `Isolated`, 85 `Concurrent`, 10 `MainThread`, out of about 147
registrations in the plugin files. In the Rust port these are the **exclusive** systems.

What this says. First, **call sites are not barriers.** el's 38 handoff sites do not cost 38 flushes: they force one boundary per
producer and consumer pair of schedules (the physics debug systems sit in `RenderFirstUpdate`, their readers in later schedules). The
barrier count of a design is the number of stage boundaries, and the question is what *adds* boundaries. Second, in el a deferred write is
visible only after the next flush, so **splitting one rule into single-purpose steps that communicate through components forces each step
into a later schedule: k steps cost k - 1 extra flushes.** That is the growth the owner worried about. Third, with typed handoff those
steps stay in one stage and cost no flush: the 38% handoff share of deferred writes would be zero commands and zero archetype traffic.

For pzr's phase list (11 phases and the two hook-only points, 13 sync points a tick, 780 a second at 60 Hz):

| Design | Sync points per tick | Per second at 60 Hz | Notes |
|---|---|---|---|
| Today: one function per phase | 13 | 780 | the zombie step's four passes are inside one function: no boundary |
| el style: each single-purpose step is a schedule with a flush, handoff through components | 13 - 1 + 10 = **22** for the 10-step zombie chain of 17.7; about **50** if every phase were split into ~4 steps | 1,320; about 3,000 | each hop also costs a deferred write and an archetype move for marker components |
| pzr stage model, split systems in one stage, handoff through resources or components | 13 | 780 | no boundary inside a stage, but every hop is a write and a read of shared state |
| pzr stage model with typed handoff and chain fusion | **13** | 780 | the 10 steps are one fused task: 10 calls and slot reads, no boundary, no command |

So the handoff does not lower the 13 parity boundaries; it **prevents growth**, which is worth up to 9 boundaries for the zombie chain and
about 35 for a fully split sim. Priced at the spike's cold wake of about 30 us, 35 extra parallel boundaries would be about 1 ms of a
16.7 ms tick (6%); with fusion they cost nothing. These are estimates until the benchmark of 11.3 and 11.5 runs.

## 7. Storage: `hecs` behind a seam, or a port of el's archetype backend

Research, not a decision. The owner is open to dropping `hecs` and thinks his backend is very good for games and engines, but is unsure
it brings a benefit. The comparison below is as concrete as the repository allows. One caution first: **el has no ECS benchmark** (its
`benchmarks/` folder holds only CMake and vendored files; the performance claims in `archetype_fused_jit.md` are analytical, a table of
complexities). There is nothing to compare with `hecs` numbers until someone measures.

### 7.1 Why el's backend is the way it is

Everything below comes from his documents and code; none of it is pzr's need.

| Feature | Reason stated | Evidence in el |
|---|---|---|
| Pages, archetype edge graph, compiled transition plans (`EdgeTransitionPlan`) | Make structural moves cheap and branch-free | `ecs/resources/archetype.hpp`, `operations/archetype/move.hpp` (831 lines) |
| Fused components: add or remove is a bit flip in a presence mask | Churny transient state without archetype moves | `archetype_fused_jit.md`; tests `fused_archetypes.cpp`, `fused_stress.cpp`, `jit_resurrection.cpp` |
| Ghost rows: delete clears a liveness bit, spawn recycles | Particle-like churn without swap-and-pop | same document, section IV |
| Heat telemetry promotes archetypes at run time | The user does not have to declare which components are hot | `jit_promotion.hpp`, `ResourceArchetypeTelemetry` |
| Per-component last-write ticks; double-buffered reactive bitsets | Change-skipping systems; `Added`/`Mutated`/`Removed` filters | `ResourceComponentLastWriteTick`, `ecs/resources/reactivity.hpp` |
| Shadow history | Time travel and prediction | `operations/history.hpp`, `history_capture.hpp`, test `history/basic.hpp` |
| Relationship ops in the backend (clone and delete hierarchy) | Hierarchy cost without an extra pass | `operations/entity/hierarchy.hpp` (244 lines) |
| A backend interface of about 90 virtual functions with `void*` and ids | One engine, several storage layouts; the owner's commit "composition backend api for archetype-like optimizations" | `types/world_storage_backend.hpp`, test factory `BackendFactory` |

### 7.2 The seam in Rust

A Rust trait cannot hide generic query tuples across two backends the way a virtual interface with `void*` does. The honest seam is a
**`Store` trait with static dispatch** covering: spawn, despawn, insert, remove, get, archetype or kind iteration for a `QueryData`,
structural application of a command list, and per-row facilities that a store may provide natively (change ticks, relationships,
history) or leave to the layer above. `QueryData` and `QueryFilter` are our own traits (needed anyway for access declaration), so a second
store implements them natively. This is the "storage backend trait implemented by hecs" the owner described, with the leak made explicit.

### 7.3 `hecs` against the port, on pzr's needs

| Need (source) | `hecs` 0.11.2 | Port of el's backend | Layer above `hecs` |
|---|---|---|---|
| Streaming iteration (spike: 0.5 ns per entity, 1.5 times a plain vector loop) | Measured | Unmeasured | |
| Parallel disjoint queries on one world (spike: 4.4 times at 8 threads, 5,000 heavy entities; 6.1 times at 50,000) | `World` is `Send + Sync`; per-column atomic borrow flags; `iter_batched` batches are `Send` (source: `world.rs`, `archetype.rs`, `query.rs`); safe Rust for us | Needs the same guarantees, built and proven (`unsafe`) | |
| Deferred structural changes (spike: 120 to 130 ns per spawn) | `CommandBuffer`; spawn and despawn need `&mut World`, so none can overlap an iteration | Per-thread arena buffers in el; ours would be per system | our `Commands` |
| Generational ids and handles (spike: 7 ns lookup; round trip) | `Entity` 32 + 32 bits; our directory gives Lua-safe handles | Own allocator and bitsets | directory stays |
| Change detection | None | Explicit mutation marks (same semantics we want), ticks and bitsets | `Added` and `Removed` from commands, `Mutated` explicit |
| Relationships | None | In the backend | in the layer, about 600 lines |
| History | None | In the backend | debug-only layer |
| Tag toggles (spike: 100 ns inline, 180 ns deferred; 10 ns as a bit) | Archetype move | Fused: bit flip | the "bits in one component" design for hot tags |
| Entity churn (2% per tick of 5,000) | Swap-and-pop, measured fine | Ghost rows | not needed at this churn |
| Serialisation | `serde` features | Reflection | pzr saves use the vanilla formats, not the store's; not needed |
| Maturity | A widely used crate with a public test suite and docs; 7,894 lines | One owner, one backend, "engine on hold"; 252 conformance cases and 5 backend tests | |
| `unsafe` in our tree | None (it is in the dependency) | Required for type-erased columns | |
| Determinism | Archetype order is creation order (a `Vec`); iteration is deterministic | Must be shown; el keeps hash maps in places (`gtl::flat_hash_map`) | |

The point of the table: **the features el has and `hecs` lacks (change tracking, relationships, history) are exactly the ones the
owner's own design makes explicit and layered, not storage-bound.** Only fused components, ghost rows and per-row ticks are storage-bound,
and pzr's measured churn does not call for them. A storage port gains a benefit only if the benchmark shows one.

### 7.4 What the port of the backend would cost

| Part | el lines (C++) | Estimated Rust lines | Notes |
|---|---|---|---|
| Columns, pages, archetypes, edges, spawn, despawn, move, entity allocator | about 5,500 | 2,500 to 3,500 | the core; type-erased storage, the only `unsafe` |
| Query resolution and execution, filters, batches | about 2,800 | 1,200 to 1,800 | |
| Command application | in `component/add.hpp` 1,619 + `remove.hpp` 921 | 800 to 1,200 | our `Commands` are typed; no vtable clone path |
| Reactivity, ticks | about 600 | 400 to 700 | |
| History | about 1,300 | 800 to 1,200 | optional |
| Fused, ghost rows, telemetry | about 1,600 | 900 to 1,500 | optional |
| **Subtotal storage** | about 15,800 | **4,000 to 6,000 core, up to 9,000 with the optional parts** | |
| Tests ported from `core/tests` and `backend_archetype/tests` | 11,296 + 1,225 | 4,000 to 6,000 | about 120 of the 252 cases are scheduler or plugin cases; the rest are storage and query behaviour and are the specification |

The Rust estimates assume a ratio of about 0.3 to 0.5 of the C++ line count, because the C++ carries vtable function pointers, `void*`
plumbing, id registries and one-parameter-per-line formatting that Rust expresses with generics. It is a judgement; the spike (7.6) measures
the real ratio on the core.

C++-specific and **not carried over**: plugin size and alignment queries (`_get_size`, `_get_alignment`) and the ELF loader, template
instantiation tricks (`System<Derived>::run` forcing instantiation), `ComponentVTable` clone and copy-construct slots (Rust moves
values), thread-local cache by instance id, `rpmalloc`. What maps to safe Rust: queries, archetype graph, entity allocator, commands,
reactivity. What needs `unsafe`: the type-erased column buffers and the raw access they give queries and batches.

### 7.5 The two routes, concretely

In the new-tree plan (12.2) the choice is made by the spike **before the core is written**: route A means the core starts on `hecs` behind the
`Store` seam, route B means it starts on the ported store. The table prices each.

| | Route A: new API, `hecs` inside, scheduler and plugins first | Route B: port the whole ECS at once (storage + scheduler + plugins) |
|---|---|---|
| New Rust in `pz-entities` | about 8,000 to 9,000 (scheduler and plugins 3,000 to 3,500; params, queries, access 1,200; resources, commands, events, states 1,500; cursors 500; relationships 600; debug tools 800; reworked handle, directory, kinds 1,000) plus 4,000 to 5,000 of tests | route A without the `hecs` glue (about 7,500) **plus** 4,000 to 9,000 of storage and 4,000 to 6,000 of storage tests: **about 12,000 to 17,000 plus 8,000 to 11,000 of tests** |
| Callers | not edited: the new tree's plugins are written against the final API (the 50 files of 7.7 are the list of what is re-derived) | the same |
| First working scheduler, plugins, `Added`/`Removed`/`Mutated`, relationships | After steps K1 to PZ of 12.4 (the storage is decided by the spike before K1) | Only after the storage is green on the ported conformance suite, which comes first because every query, command and test of the rest stands on it |
| Rough size in implementer sessions (guess, one session is one agent run of a few hours) | scheduler serial and typed systems: 6 to 9; parallel and benchmarks: 3 to 4 more | storage core and tests: 8 to 12 more before the scheduler can start |
| New risk | little: `hecs` is the proven part | undefined behaviour in the new storage; a long period with no working scheduler |
| What is kept | hecs maturity, serde (unused) | the owner's design end to end |
| What is lost | nothing | `hecs` maturity and its community; `serde` support (not needed: saves use vanilla formats); upstream fixes (the version is pinned anyway) |
| Storage-bound features | not available (fused, ghost rows, per-row ticks) | available if the benchmark shows a need |

Route A is a subset of route B (it builds the same scheduler on the same API, with `hecs` as the storage), so choosing A does
not close B: the `Store` seam and the ported conformance suite are exactly what a later swap needs.

### 7.6 Decision rule (the numbers decide)

Run the spike (step SP of 12.4). Adopt the ported storage as the primary store if **all** hold:

1. Iteration and parallel-batch groups (sequential, batched at 1, 2, 4, 8 threads, 5,000 and 50,000 entities) are within 10% of `hecs`
   or better, on the quiet and the loaded machine.
2. At least one of these is true: a storage-bound group (tag toggle churn, deferred structural changes, spawn and despawn churn,
   change reporting) is at least 1.5 times faster; or a feature pzr needs (per-row change ticks, relationship traversal inside a query)
   comes natively at no more than 10% iteration cost.
3. The storage core is under about 3,000 lines of Rust, `unsafe` is confined to one module under about 1,500 lines, and it passes Miri
   and the ported conformance suite.
4. Determinism: the per-tick state hash is equal at 1, 2 and 8 threads on the zombie scenario.

Otherwise `hecs` stays as the store behind the `Store` seam, and nothing about the architecture changes. The architecture row "Custom
storage backend: deferred, only if profiling justifies it" already holds this position; the rule above is its trigger.

### 7.7 Migration surface (the worklist, not a design constraint)

`pz_entities` is used outside the crate by **50 files** (55 references): `crates/sim` 24, `crates/world` 12, `crates/lua-api` 7,
`crates/zombies` 4, `crates/nav` 3; `hecs` appears only inside `crates/entities` (1,255 lines in `commands.rs`, `bundle.rs`, `handle.rs`,
`error.rs`, `store.rs` and the rest). What the callers use today:

| Item | References | Port |
|---|---|---|
| `Handle` | 37 | stays as a concept (slot, generation, kind) |
| `Entities` | 25 | becomes `World` (store + resources + registries) |
| `EntityKind` / kind tags (`ZombieKind` 7, `PlayerKind` 7, `WorldObjectKind` 3, `VehicleKind`, `AnimalKind`) | 9 + 19 | kind components, exclusive set |
| `Entity` (the `hecs` id) / `EntityId` / `id_to_raw` | 8 + 7 + 3 | internal; callers get `Handle` |
| `EntityError` | 4 | new error type |
| `With` | 3 | `With` filter |
| `Commands` | 3 | per-system `Commands` param |
| `DirtySets`, `WorkerMarks` | 3 + 1 | first change cursor |
| `ShardId`, `ComponentRef` | 1 + 1 | dropped (one world; sharding was measured as not needed) |

The old tests (39 in `crates/entities/tests` plus the module tests) are used for **behaviour only**: stale handles, wrong kind, commands
dropped for despawned entities, dirty dedupe by slot and generation, event queue lifetime, migration-safe handles (if kept). Not for API
shape.

## 8. Crate layout, `unsafe` and where plugins live

### 8.1 The core: one crate, laid out like el's `engine/core`

In the new tree (12.2) `core/` is the package `pz-entities`, the whole ECS, as the owner asked. It depends on `pz-core` only (plus `rayon`,
and `hecs` if it is the store). The module tree is el's `engine/core/src` in Rust (files under about 500 lines, none over 1,500):

| el folder or file | Rust module | Holds |
|---|---|---|
| `types/` | `types/` | the world interface, `Query` and filters (`QueryData`, `QueryFilter`), `System`, `SystemParam`, `Access`, schedule and stage labels, `Plugin`, markers (`With`, `Without`, `Option`, `Or`, `Added`, `Mutated`, `Removed`), `Handle`, errors |
| `operations/` | `operations/` | free functions over resources: resource, event, plugin (add, order, dependency check), scheduler (plan, run), state, history, relationship |
| `ecs/components/` | `ecs/components/` | `ChildOf`, `Children`, `MemberOf`, `GroupMembers`, `Collar`, `Tag`, the kind tags |
| `ecs/resources/` | `ecs/resources/` | `CommandBuffer` (per-system buffers), event caches, `LoopControl`, `Timeline`, `ReactiveRegistry` (change cursors), `HistoryPolicy`, `StateRegistry`, `RelationshipRegistry` |
| `ecs/systems/` | `ecs/systems/` | apply commands, flush events, relationship maintenance, change-cursor cycle (one boundary function that calls them in order) |
| `ecs/plugin.hpp` (`DefaultPlugins`) | `ecs/plugin.rs` | `CorePlugin` |
| `scheduler.hpp`, `scheduler_master.hpp` | `plan/`, `exec/` | the plan (R order, conflict edges, waves, fused chains), executors (serial, parallel), pool, boundary, runners |
| `world.hpp`, `storage.hpp`, `registry.hpp` | `world.rs`, `storage.rs`, `registry.rs` | `World`, the exclusive context, resource storage, the dense id registries |
| `reflect/` | none | not ported |
| `backend_archetype/` | `store/` (or the crate `pz-store`) | the storage behind the `Store` trait |

A split off the core is justified only for the `unsafe` storage: **`pz-store`** (type-erased archetype storage, its own tests, a Miri target)
if a port is chosen, el's `backend_archetype`. Reasons: the lint boundary (the workspace `forbid` cannot be lowered per module; `pz-lua` and
`pz-audio` use a crate with `unsafe_code = "deny"` and a local allow, see `crates/lua/Cargo.toml`), a small audited surface, Miri over one
crate. The new tree is its own workspace, so its crate count is its own; `pz-store` is justified because it has different rules (the only
`unsafe`) and more than one module of code. With `hecs` as the store, no split is needed.

### 8.2 The `unsafe` rule (owner, 2026-11-06)

Allowed **in the ECS storage only**, and only if it is safe by design: no use of the crate's safe API can cause undefined behaviour.
That means: every `unsafe` block sits in the store, behind an API whose types carry the invariants (lifetimes tie column borrows to the store
borrow; `Send` and `Sync` are implemented only with a written proof; a safe function never returns a reference that outlives a structural
change); each block has a comment on why it is sound; the store is covered by Miri, by property tests against a simple reference model (a
`Vec<Option<Row>>` store), and by the ported conformance suite. The conventions page gets one new line when this is accepted. Everything
outside the store, including the scheduler, uses no `unsafe`: resources and handoff slots are `RwLock` slots and queries use the store's
checked API.

### 8.3 Plugins live in their own crates, one folder each

`pz-entities` holds engine-level plugins only (`CorePlugin`: boundary steps, relationships, change cursors, profiler). Gameplay plugins are
in the plugin folder that owns the rules (`plugins/simulation/zombies`, ...), laid out as in 12.2. With `pz-sim` gone, the resources that
were its services live where their rules live: `PathService` in `nav`, the noise mailbox in `zombies`, the clock in `climate`, the item store
in `items`; the system function lives in the plugin that owns its rule and names only resources of its own crate and of crates it depends
on. A plugin's `dependencies()` can only name plugins whose types it can import, so the plugin graph cannot disagree with the crate graph, and
`cargo xtask check-deps` (with `--tree new`) guards both. Where two domains must talk and neither may depend on the other, the pattern is the
small trait in the lower crate (`RouteDesk`), or an event or mailbox type in the lower crate, which the higher plugin reads or writes.

### 8.4 Removing `hecs` (if the port wins)

In the new tree: do not add `hecs` to `core/Cargo.toml`; the old tree keeps it until the cutover. At the cutover the third-party rows follow
the new tree's manifest: `THIRD_PARTY_NOTICES.md` (drop the `hecs` row, and `spin`, and the `hecs` mentions on `foldhash` and `hashbrown` if
nothing else needs them; `rayon` moves from dev-dependency to dependency); `docs/dev/conventions.md` (the `hecs` row, the simulation rules
"No scheduler" and "overlapping access in `hecs` panics"); `docs/design/architecture.md` (the decision rows "Simulation storage" and "Custom
storage backend", this document supersedes them once accepted; the sentence "No scheduler is deliberate"). `spikes/entity-store` keeps `hecs`
as the baseline of the benchmark and is outside both workspaces.

## 9. How today's systems fit

### 9.1 The phases

The 11 phases become 11 stages of the new tree (`SimStage`, same order, same stream keys). The old phase functions are the logic reference
for the plugins, not code that runs there (12.9). The order never changes; the harnesses and the hash trace prove it.

| Phase now | Systems in the new tree | Main parameters |
|---|---|---|
| clock | `advance_clock` | `ResMut<WorldClock>`, `Res<RawMultiplier>` |
| nav | `deliver_path_answers` | `ResMut<PathService>`, `Handles` (read the directory to drop answers of characters that are gone) |
| characters, movement | `update_characters`, `update_movement` | `Query<(&mut Body, ...)>`, `Res<SimTunables>`, `Commands`, dirty marks |
| zombies | `zombies_update` (later split into read players, deliver answers, step, hand on) | `ResMut<PathService>`, `MailboxTake<Sound>`, `MailboxPost<Sound>`, `Query<...>`, `EntityRng` |
| climate, world, light, items, animals, vehicles | empty today | filled by their domain plugins |

### 9.2 The nav service and the path-request flow

`PathService` becomes a resource. A zombie asks in the Zombies stage; the finder runs at the request over the world as it is then; the
answer waits in the `AnswerQueue` and is handed back in the Nav stage three ticks later (a lone request; 8 at the third update and 4 more
at each after, for a burst). Nothing changes: `request` stays `ResMut<PathService>`, so two systems that ask in the same stage are
ordered by R and their ticket numbers are deterministic. The 3-tick delay is a property of `AnswerQueue` and does not depend on the
scheduler. That option was built (section 32): requests are accepted with their tickets in R order and solved as one batch, one finder per worker, before delivery.

### 9.3 The noise queue

`NoiseQueue` becomes `Mailbox<Sound>`: producers (footsteps, world events, zombies) hold `MailboxPost<Sound>`; the Zombies stage holds
`MailboxTake<Sound>`. Posts made before the stage in the same tick are in the take; posts made by the zombies in that stage wait for the
next tick, as now. It must be a mailbox, **not a broadcast event**: with two buffers a sound posted in an early stage would still be
readable at the next tick's Zombies stage and be heard twice (parity break). The order in the mailbox is the order of R.

### 9.4 Lua hooks

Hook points are boundary steps: `Start`, after each stage, `End`. At a hook the previous stage is finished, its outputs are merged and
applied, and `pz-lua-api` runs its callbacks on the simulation thread with `&mut World` (an exclusive context); Lua writes are applied
at once and set dirty marks immediately, so Lua reads back what it wrote. Commands a hook records are applied when it returns. Today's
`Hook = Box<dyn FnMut(&mut PhaseContext)>` becomes `Box<dyn FnMut(&mut ExclusiveCtx)>`, registered by `pz-lua-api` through `App`.
Rust events that Lua listens to are read by the hook adapter in a fixed order and translated into Lua event calls. Lua is not a plugin
of `pz-entities` (no Lua there), and **Lua never runs inside a parallel wave**.

### 9.5 The render snapshot and replication

The renderer reads a snapshot built at the `End` boundary by an exclusive system (a double-buffered `Arc`), using its own change cursor,
so it never touches the world. `pz-net` replication reads the replication cursor at `End` and builds per-client packets in parallel
per client, merged in client order. The save layer uses the third cursor. None of them is a stage, so none adds a sync point.

### 9.6 Population and the world reader

Both arrive as systems from their implementers. Population is a plugin of `pz-zombies` (adapter in `pz-sim` where it needs the world or
the clock); the world reader (`WorldReader { map, entities }`) is a `Res` over the terrain. They are written directly in the new form,
in the old tree as pure functions with thin wrappers, which is their logic reference; the new tree's plugins re-derive them (12.9 lists what to write now).

## 10. Debug facilities

1. **Access verification.** Layer one is the type system. Layer two is a debug build that takes every resource lock with `try_lock`
   and every `hecs` borrow as is: a failure panics with both system names and the component or resource, the planner's bug report. A
   debug build also records, per system, which component and resource ids were actually fetched and asserts they are within the
   declared access; exclusive systems are declared as everything.
2. **Chaos mode.** A seeded executor that shuffles the dispatch order of ready, non-conflicting systems and the batch order inside a
   system; results must equal the serial run. This finds hidden channels (statics, interior mutability, Lua, I/O) that no declaration
   covers.
3. **Determinism harness.** A scenario runs at 1, 2 and 8 threads and in chaos mode; the per-tick **state hash** must match the serial
   run's. The hash covers the entities (sorted by handle), the components registered as hashable (`app.register_hashed::<C>()`), and the
   resources that implement `StateHash`, in a canonical byte order, with `sha256_hex` of `pz-core` for reports and a fast 64-bit hash
   for the per-tick comparison. It extends `crates/sim/tests/ticks.rs` (four threads today). The same trace compared across **builds**
   (before and after a migration step) is the migration gate of section 12.
4. **Timing.** Spans per system and stage in the profiler format of [tool formats](../dev/tool-formats.md) section 5: `level:"system"`
   lines with `name` = `domain.rule` (`zombies.hearing`), `workers`, `spans` per worker, a header `phases` list taken from `Stage::ALL`.
   Collected into per-system buffers and merged at the boundary in R order. Off costs one branch per stage.
5. **History as a debug tool** (later): a ring of the last N tick state snapshots for registered components, and `Timeline { paused,
   step_requested }` for the debug console's `pause` and `step`. This is the useful part of el's history for pzr.

## 11. Benchmark plan: head to head with `hecs`

The benchmarks decide the storage question and are the regression baseline of the port. **Same workloads, two stores**: the current
`hecs`-based `pz-entities` (and the standalone `spikes/entity-store`) against the port.

### 11.1 What exists and is reused (do not duplicate)

| Code | Size | Covers |
|---|---|---|
| `spikes/entity-store/src/{bench,workload,components,facade,checks,harness,main}.rs`, `run-quiet.sh` | 2,043 lines | Groups (a) sequential iteration, (b) parallel batched iteration with rayon (5k and 50k, 5 and 20 layouts, batch sweep, cold start), (c) tag toggling churn, (d) spawn and despawn churn (2% per tick of 5,000), (e) random access by handle (100,000 lookups), (f) generational handle round trip, (g) change reporting (5% per tick); `checks` answers the design questions. A standalone project with its own `[workspace]` and `hecs =0.11.2`: **this is the `hecs` baseline** |
| `crates/entities/examples/entities_bench.rs` + `entities_bench/{big_base,edit_layouts,edit_rate}.rs` | 2,378 lines | The real facade at 100,000 and 1,000,000 entities: spawn, query, lookup, dirty marks; the loaded area; the packed-store edit rate (counting allocator from `pz-probe-kit`) |
| `crates/entities/examples/shard_bench.rs` + `shard_bench/*.rs` | 1,837 lines | Movement and perception at 100k and 1M entities, 1 to 32 threads, the `check` mode (same world at 1, 4 and 8 workers), handle indirection and migration |
| `crates/entities/tests/{handles_and_commands,handle_migration,dirty_and_events}.rs` | 781 lines, 39 tests | Behaviour suite for the first step |

Plan: keep `spikes/entity-store` as the baseline and add the port as a second implementation of the workload functions there (a `port`
feature or a second binary), so that `workload.rs` and `components.rs` are written once. The numbers already recorded in
`docs/plans/spikes/entity-store.md` are the first baseline; **rerun them** on the same day and machine as the port's numbers (quiet and
loaded, both chiplets, as the spike did), because the machine drifts.

### 11.2 Groups to run on both stores

Reuse (a) to (g) unchanged, plus: (h) relationship traversal (children of 10,000 parents; passengers), (i) change-cursor cost for three
consumers at 5% churn, (j) determinism check at 1, 2, 8 threads (the `check` mode idea), (k) memory per entity.

### 11.3 New: the scheduler and barrier micro benchmark (run first, before any parallel stage is built)

Shape: `sync_bench`, in `spikes/` first, then `crates1/core/examples/`. Parameters: stages per tick S in {1, 13, 24, 50, 100}; systems
per stage in {0, 1, 4, 16}; threads in {1, 2, 8}; work per system in {empty, 1 us, 20 us, 100 us, 1 ms}; commands per stage in {0, 10, 1000};
events per stage in {0, 100}; pool state hot (back to back) or cold (16 ms sleep between ticks, as a 60 Hz loop); executors: the current
hand-ordered phase list, the new serial executor, **the federated graph (5.7) against the single planner**, waves on rayon, waves on a spin-then-park pool, **each with and without handoff chain
fusion** (17.4; the stage built as k separate systems against the same work as one fused chain, and against an el-style layout where each
step is its own stage with a flush, to price the growth of 6.6). Report ns per stage boundary and per tick, p50, p99 and p99.9, quiet and
loaded.

Budgets to confirm: tick budget **16.7 ms at 60 Hz** (client and solo), **100 ms at 10 Hz** (server). Gates: scheduler overhead with
empty systems at the real stage list (13 stages, a plausible 4 systems each) at most **100 us per tick** on one thread (0.6% of 16.7 ms)
and at most **200 us** at 8 threads; a boundary with nothing to apply at most **0.2 us**; a stage sent to the pool pays back only if its
serial work exceeds the measured break-even (expected 50 to 100 us).

**Explicit go or no-go for the federated graph (5.7).** The same systems are built both ways at the real schedule count (13 stages, 25 plugins, about
500 systems; 40 systems per stage on average) and at a stress count (50 stages, 100 plugins, 2,000 systems), with the tick-level metrics above. Federated
is accepted only if: startup stitch and compile at most 50 ms, one plugin's recompile at most 5 ms; per-tick overhead (empty systems) at most 100 us at
one thread and 200 us at eight and within 20% (or 15 us) of the single planner; 20 inactive plugin schedules at most 5 us together; R, waves and
conflict edges equal to the single planner's and the state hash equal at 1, 2, 8 threads. A miss at the real count means the single planner, decided
by these numbers and recorded in the roadmap; a miss only at the stress count is a note, not a no-go.

### 11.4 Workloads that need real kernels

5,000 and 50,000 zombie-like entities with the real `step_zombie` through the probe path of `crates/sim/examples/zombie_probe` (idle,
walking, with routes); the path service with 100 requests a tick (about 26 ms serial at 260 us each); noise with a posted-sound storm. The
synthetic spike kernel (56 ns per zombie, 275 us at 5,000 sequential, 63 us at 8 threads, 4.4 times) is much lighter than the real step,
so only the real kernel decides `parallel_above`. A system is parallel only if it shows at least 1.5 times at 4 threads on both the quiet
and the loaded run.

### 11.5 Many tiny systems against merged ones

Defined in 17.8: chains of 1, 4, 16, 64 systems with 0 ns to 10 us of work and handoffs of 0, 100 and 5,000 records, as one merged function,
separate systems serial, waves without fusion, and with fusion, at 1, 2 and 8 threads. Gates: at most 50 ns per fused system over the merged
function, the 4-pass zombie split within 5% of the merged step at 5,000 zombies, a dead chain of 11 systems at most 0.5 us.

### 11.6 Status, 2026-11-12: the scheduler benchmarks exist; the store groups were dropped

Owner scope decision (2026-11-12): only the scheduler is benchmarked, because only the scheduler was ported (the store is `hecs`'s). Groups (a) to (k) of 11.2 and the store rows of
20.10 are therefore **not run**; the numbers of `docs/plans/spikes/entity-store.md` stay the `hecs` baseline. What was built and measured, with the three-run tables, the
fairness notes, the findings and the ranked list of what to optimise: [docs/performance/ecs-benchmarks.md](../performance/ecs-benchmarks.md); the code is
`crates/core/benches/` (`scheduler`: the grid and the gates of 11.3 printed PASS or FAIL; `vs_bevy`: the same schedules on `bevy_ecs`; `tick`: the old rows).

Outcome of the 11.3 gates (three runs, one machine, load 5.5 to 11, never quiet): all pass except one reading of one gate. The federated graph is **confirmed** at the real and the stress count
(startup, stitch and compile 0.27 ms against 50 ms, one plugin's recompile 0.23 ms against 5 ms, 20 inactive plugin schedules 0.11 us against 5 us, plans equal to a single planner's in every stage, state hash equal at 1, 2, 8 threads,
empty-system tick 1.1 us at the real count and 4.4 us at the stress count against 100 and 200 us). The one FAIL: with **every stage forced onto the pool** at 8 workers the real schedule takes
297 to 314 us (limit 200 us); the default `Serial` and the recommended `Auto` take 1.1 us. The break-even of the pool is 5 to 10 us of serial work per stage (the plan expected 50 to 100).
Not run: the real kernels of 11.4, the 4-pass zombie split of 11.5, the el-style stage-per-step layout, executors that no longer exist.

### 11.7 Against `bevy_ecs` (the scheduler only), 2026-11-12

Pinned `=0.20.1`, a development-dependency of `pz-entities`, never a normal one. On one thread the port's serial fast path is 5 times faster on the idle tick and 2.6 times faster at startup, and
equal when systems take time; it is **2.6 times slower for a system with a `Query` parameter** (the query's match is rebuilt on every run: bare `hecs` shows 17.7 us against 5.0 us prepared), 3 times slower for commands, and
1.4 times slower on a deep real-shaped plan on 8 workers (one pool dispatch per wave). With light stages on the pool the port is 1.4 to 2.7 times faster than bevy's multi-threaded executor. The findings for upstream:
`crates/core/UPSTREAM.md`.

## 12. Migration: a second tree beside the first, then a cutover

### 12.0 Decision and what it replaces

Owner decision (2026-11-06, replacing the strangler and the legacy bridge of the earlier draft): for the full ECS rewrite the existing
crates are **not edited**. A **new tree** is built beside them, structured like el, that holds the replacements. It is "technically
another clean room": the current crates are a **reference for logic only** (the rules, numbers, algorithms and tests), not for structure.
When the new tree passes everything, the old `crates/` is archived and the new tree takes its name. The owner commits a checkpoint
before the work starts. The harnesses, specs, models, checkers and goldens are tree-independent and shared, so the two trees can be
compared on the same cases.

What this changes in the plan: there is no bridge, no `PhaseContext` in the new tree, no half-migrated state to keep green, and no
storage "swap" slice (the storage is chosen by the spike before the core is written). It costs a longer period with two trees, a
cutover with a defined exit, and the discipline of 12.7.

### 12.1 The end state

- The simulation, the renderer, net and replication, audio, the Lua host and the Lua API surface, saves, input, UI, asset and world loading,
  window and platform events, and the game loop itself are **plugins whose systems sit in named stages**. The loop (fixed tick plus render
  rate, pause, step) is a resource and a runner of the core, not code in a crate.
- Crates talk through **resources, events, mailboxes, queries, commands and typed handoff**. Nothing but a system, an exclusive system or
  `build` mutates world state; no crate calls another crate's tick.
- **Every system does one thing** (17.0). A rule is a system; a mod replaces or extends a rule by replacing or adding one system; a
  plugin's lifecycle and dependencies are the sum of small, declared pieces.
- **Pure, stateless libraries stay libraries** and are not "outside the scheduler": path search, the sight law, tile rules, formulas,
  readers and parsers hold no state and touch no world. A library never implements `Plugin`.
- Outside plugins there are only the **ECS core** and a thin **app** per executable (`client`, `server`, the harness): build the `App` from a
  list of plugins, pick a runner, run.
- Not ported from el: its generic **renderer** plugin (the renderer stays pz specific, `RenderPlugin` is thin). Ported: its **window** plugin
  and its **input** plugin (15.2), its **networking** stack (16), and the whole core.

### 12.2 The new tree

**Name.** `crates1/` (the owner's working name) is kept: it says "the next `crates`", cutover renames it, and no tool has to learn a second
word. `engine/` (el's own name) was considered and rejected: after the cutover the tree must be called `crates`, and a different name for the
same thing would be one more rename.

**Workspace: a second Cargo workspace** with its own `crates1/Cargo.toml`, `Cargo.lock` and `target/`, **and the same package names** as the
old tree (`pz-entities`, `pz-zombies`, ...). Reasons: the old tree's `cargo test --workspace`, clippy and harnesses are not touched and do
not rebuild; the lockfile and build outputs cannot contaminate each other; the harness scenarios name packages (`cargo run -p pz-sim --example
zombie_probe`) and keep working with a manifest path; and the cutover is a directory move with no renaming of `use pz_...` lines. The price is
double third-party builds and disk, one more workspace for rust-analyzer (`linkedProjects`), and a tool option (12.5). Members of the same
workspace would force distinct names (`pz1-*`) and a rename of thousands of lines at the cutover. Recommended: separate workspace.

**Layout on disk, copied from el** (`engine/core`, `engine/backend_archetype`, `engine/plugins/{core,simulation,tools}`, `vendor/`):

```
crates1/
  Cargo.toml  Cargo.lock  rustfmt.toml  (own workspace)
  core/                   pz-entities   the ECS core                      (el: engine/core)
  store/                  pz-store      only if an own storage is chosen  (el: engine/backend_archetype)
  libs/                   stateless libraries, no ECS                     (el: vendor/ own libraries)
  plugins/
    core/                 window, input, assets, content, settings, time, lua      (el: plugins/core)
    simulation/           world, climate, vision, nav, items, actors, zombies, animals, vehicles    (el: plugins/simulation)
                          simulation only; `vision` stays here because the server needs it
    runtime/              lua, lua_ports, renderer, assets, light, audio, save, net  (owner, 2026-11-07)
    tools/                profiler, console, gizmos (debug draw)                   (el: plugins/tools)
  apps/                   client, server, harness binaries (thin: plugin list, runner)
  xtask/
```

**Inside one plugin** (el's convention, `plugins/simulation/physics/solver` and others):

```
plugins/simulation/zombies/        package pz-zombies
  Cargo.toml
  src/
    lib.rs                         re-exports the api and the plugin
    api.rs                         el api.hpp: the surface other plugins call (a WorldSub... struct over resources)
    ecs/
      plugin.rs                    ZombiesPlugin
      components/                  one type per file: zombie_stats.rs ...      ZombieStats      (impl Component)
      resources/                   zombie_tunables.rs ...                      ZombieTunables   (impl Resource)
      events/                      zombie_noticed.rs ...                       ZombieNoticed    (impl Event)
      systems/                     perceive_sight.rs ...: one function, one rule; systems/events/ for systems that react to events
    logic/                         pure functions and their unit tests: hearing, sight, reaction, crossing (no world, no resources)
    types/                         plain data that is not an ECS type
  tests/                           integration tests (el: tests/ with a suite)
  examples/                        probes and demos; the parity probes live here, as today's `examples/probe`
  fuzz/                            decoders and parsers
  (networking splits src into client/, server/, shared/, as el does)
```

Naming (owner, 2026-11-06): **Rust idioms with el's concepts and folder layout.** el's style guide (`docs/styleguide/naming.md`) puts role prefixes on
types (`ComponentPosition`, `ResourceWorldTick`, `SystemCameraUpdate`) because C++ has no trait to say what a struct is. Rust has: a type is
named for what it is (`Position`, `WorldTick`, `Noticed`), and its role is a trait (`impl Component for Position`, `impl Resource for WorldTick`,
`impl Event for Noticed`, `impl SystemSet for ZombieSet`); a system is a function named for the rule (`perceive_sight`), not a type. Kept from el:
noun first, and the folder name first in a file or item name where it prevents a clash (`light/point.rs` gives `light::Point`, one path instead
of a prefix); `Id` for sequential integers and `Handle` for opaque keys; `*Config`, `*Settings`, `*Options`, `*Data`, `*State`, `*Entry` with
el's meanings; lifecycle pairs `Added`/`Mutated`/`Removed`, `Created`/`Deleted`, `Started`/`Ended`, `Request`/`Result`; the `drained` variable
name for events pulled from a channel. Not kept: the `r_`, `q_`, `l_`, `evw_`, `evr_` parameter prefixes (the parameter's type already says
`Res`, `Query`, `Local`, `EventWriter`; a descriptive name such as `sounds` or `zombies` reads better and clippy and rustfmt do not object); the
`m_` member prefix; the `_defer` and `_direct` suffixes (receivers: `world.spawn` against `commands.spawn`, section 6.1). Rust spelling is the
standard one (`snake_case` functions and files, `PascalCase` types, `SCREAMING_SNAKE` constants). The conventions of pzr stay on top: tabs, the
readability limits (files about 500 lines), `Tunables` per plugin, comments say why and never cite the original, the `unsafe` rule of 8.2.

Core module tree (el's `engine/core/src`): `types/` (world interface, query, system, schedule, plugin, markers), `operations/` (free functions
over resources: resource, event, plugin, scheduler, state, history, relationship), `ecs/{components,events,resources,systems}` (the engine's
own: child_of, children, member_of, group_members, collar, tag; command buffer, event cache, loop control, timeline, reactivity, history
policy; apply commands, flush events, relationship maintenance), `plugin.rs` (`CorePlugin`, el's `DefaultPlugins`), plus `scheduler.rs`,
`world.rs`, `storage.rs`, `registry.rs`. The modules of 8.1 are the Rust mapping.

### 12.3 Where every current crate goes

Classes: **core**, **lib** (stateless, no ECS), **plugin** (exports exactly one `<Name>Plugin`), **app** (thin bootstrap), **tool**. "Re-derive" means
the plugin is written new in el's structure from the old crate's rules, tests and specs; **pure logic and its tests may be taken over with
edits** into the plugin's `logic/`; structure, services and systems are written new. "Share" means the new tree uses the old crate by path
during the port and the crate is moved (`git mv`) into `crates1/libs/` at the cutover. Which code is in which group is 12.3a (owner decision on
libraries, 2026-11-06).

| Old crate(s) (44) | Lines (old, with tests) | New home in `crates1/` | Package | Class | How |
|---|---|---|---|---|---|
| `pz-entities` | 1,255 (+ 781 tests) | `core/` | `pz-entities` | core | re-derive from el; the old tests are the behaviour suite (7.7) |
| (new) | | `store/` | `pz-store` | lib | only if the spike says go |
| `pz-core` | 1,210 | `libs/core/` | `pz-core` | lib | share (12.3a, group A); gains the `SimStage` labels |
| `pz-data`, `pz-data-items`, `pz-data-text`, `pz-data-options`, `pz-data-appearance`, `pz-data-presentation`, `pz-data-vehicles`, `pz-data-characters`, `pz-data-entity-scripts`, `pz-data-maps`, `pz-data-tiles`, `pz-data-models` | | `libs/data*/` | same | lib | share (12.3a, group A) |
| `pz-skeleton` (pose maths over `glam`: skeleton, clip sampler, mixer, skin matrices, root motion; 2026-11-08) | | `libs/skeleton/` | same | lib | share (12.3a, group A); the animation plugin and the renderer call it |
| `pz-erosion`, `pz-save`, `pz-protocol`, `pz-lua` | | `libs/erosion`, `libs/save`, `libs/protocol`, `libs/lua` | same | lib | share |
| `pz-probe-kit` | | `libs/probe-kit/` | same | tool lib | share |
| `pz-content` | | `plugins/core/content/` | `pz-content` | plugin (startup) | re-derive: `LoadedScripts` resource, load systems |
| `pz-settings` | | `plugins/core/settings/` | `pz-settings` | plugin (resource) | re-derive; the registry and resolver logic taken over |
| `pz-sim` (clock, pacing, options, tunables, collision, fluids, phases, hooks, noise, paths, zombie desk, characters, world API) | 9,400 | distributed: `plugins/core/time` (tick, rate, multiplier, loop control; `pz-time`), `pz-climate` (clock), `pz-nav` (paths), `pz-zombies` (noise), `pz-actors` (characters, movement), `pz-items` (fluids, `ItemStore`), `pz-world` (collision, terrain edits), `pz-lua` plugin (host `World` API); `SimStage` in `pz-core` | | | **the crate disappears**; its logic is the reference for each plugin (12.9) |
| `pz-world` | 17,200 | `plugins/simulation/world/` | `pz-world` | plugin | re-derive: `ResourceTerrain`, chunk systems, edit apply; building a world for a seed and the tile rules are `logic/` |
| `pz-climate` | 1 | `plugins/simulation/climate/` | `pz-climate` | plugin | new: `WorldClock`, calendar, weather |
| `pz-animals`, `pz-vehicles` | stubs | `plugins/simulation/{animals,vehicles}/` | same | plugin | shells that grow with their specs |
| `pz-light` | stub | `plugins/runtime/light/` | same | plugin | a shell that grows with its spec; lighting is a runtime concern, not a simulation rule (owner, 2026-11-07) |
| `pz-vision` | 3,100 | `plugins/simulation/vision/` | `pz-vision` | plugin (small) | rules to `logic/`; the seen memory is a resource |
| `pz-nav` | 5,300 | `plugins/simulation/nav/` | `pz-nav` | plugin | finder and queue to `logic/`; `PathService` and `NavCache` resources, delivery system |
| `pz-items` | 6,100 | `plugins/simulation/items/` | `pz-items` | plugin | rules to `logic/`; `ItemStore` resource |
| `pz-actors` | 7,100 | `plugins/simulation/actors/` | `pz-actors` | plugin | body, moodles, looks to `logic/`; characters and movement systems |
| `pz-zombies` | 6,200 | `plugins/simulation/zombies/` | `pz-zombies` | plugin | the single-purpose chain of 17.7 |
| `pz-lua-api`, `pz-lua-ports` | 11,600 + ports | `plugins/runtime/lua/` (host, API surface, boot, hooks) and `plugins/runtime/lua_ports/` | `pz-lua-api`, `pz-lua-ports` | plugin | re-derive the host over resources; the API surface list and shims taken over; ports keep `origin: ported` |
| `pz-net` | 9,700 | `plugins/runtime/net/` (vanilla backend only; el's `core/`, `transport/`, `sync/`, `replication/`, `prediction/` are the owner's own plugin and are not ported) | `pz-net` | plugin | the RakNet link and sessions taken over as the vanilla backend (16.2); built, section 39 |
| `pz-server` | | `apps/server/` | `pz-server` | app + plugin | accounts, saves as background systems |
| `pz-assets` | | `plugins/core/assets/` | `pz-assets` | plugin | decoders to `logic/`, caches as resources |
| `pz-render-shared`, `pz-render-vanilla`, `pz-render-enhanced` | 20,000 with the client | `plugins/runtime/renderer/{shared,vanilla,enhanced}/` | same | plugin | pz specific: re-derive the structure (extract, plan, canvas, compose), take over the render logic and its gates (12.10) |
| `pz-platform` | 1,300 | `plugins/core/window/` (SDL3 backend inside, el's `backend_sdl3`) | `pz-platform` | plugin | port of el's window plugin over the existing SDL3 code (15.2) |
| (new) | | `plugins/core/input/` | `pz-input` | plugin | the full port of el's input plugin (15.2) |
| `pz-audio` | | `plugins/runtime/audio/` | `pz-audio` | plugin | the `SoundBackend` and FMOD loader taken over |
| `pz-client` | | `apps/client/` | `pz-client` | app | plugin list and client runner |
| `pz-harness` | | `apps/harness/` | `pz-harness` | app / tool | headless runner and scenario types |
| `xtask` | | `xtask/` (new) and the old one extended with `--tree` | `xtask` | tool | 12.5 |

### 12.3a The libraries: three groups (owner decision, 2026-11-06)

Rule: **re-derive only what touches the world** (the world view, entities, simulation state, the live services) as plugins in el's layout. **Pure code
with no world coupling** (maths, parsers, formats, readers, the core of path search, the sight law, formulas, models) is **shared** and moves at the
cutover. The classification below is a first cut by an import scan of 2026-11-06 (a file is "coupled" when it mentions `pz_entities`, `Entities`,
`WorldView`, `WorldMap`, `PhaseContext`, `pz_sim`, `EditableWorld`, `WorldCommands`, `Handle`, `ChunkRef`, `ObjectRef` or `FlatWorld`); each plugin's
The final split of each plugin is written in its status section below. Lines are `wc -l` as read on 2026-11-06.

| Group | What | Where it lives | Lines | Sessions |
|---|---|---|---|---|
| **A. Shared crates** (pure, whole crates) | `pz-core` 1,210; the readers `pz-data` 4,864, `pz-data-items` 7,974, `pz-data-text` 2,933, `pz-data-options` 3,611, `pz-data-appearance` 3,433, `pz-data-presentation` 2,381, `pz-data-vehicles` 3,211, `pz-data-characters` 3,137, `pz-data-entity-scripts` 4,049, `pz-data-maps` 6,373, `pz-data-tiles` 4,041; `pz-erosion` 5,238; `pz-save` 13,417; `pz-protocol` 10,938; `pz-lua` 6,182; `pz-probe-kit` 819 | the new tree depends on them by path (`../crates/<name>`; a path dependency keeps its own workspace inheritance, to be confirmed in step T) and `git mv`s them into `crates1/libs/` at the cutover | **83,811** with tests and examples (about 70,000 in `src/`). The earlier figure of 60,000 was low | 0 to write; 0.5 for the move and the manifest edits |
| **B. Pure files inside plugin-natured crates** | taken into the plugin's `logic/` with edits, tests with them: `pz-actors` 4,754 (body, moodles, skills, looks, combat and movement rules), `pz-items` 3,733 (items, containers, weights, food, fluids, loot), `pz-nav` 2,535 (finder, search, hull, steps, squares, queue, view, clearance, arena, route, request, tunables), `pz-vision` 1,678 (cone, step, field, viewer, memory, tunables), `pz-zombies` 2,423 (stats, tunables, crossing, reaction, sound, and the population rules: absence, arrivals, load, amount, area, options, outfits, streams), `pz-world` 7,868 (map building, rooms, tile catalog, basements, spawn draw, noise mask, erosion glue), `pz-sim` 1,284 (clock, multiplier, options, tunables, fluids, noise queue, shut-off draw, skills, mode) | `plugins/**/<name>/src/logic/` | **24,275** `src/` lines | about 2, inside the plugin steps; a **sync guard** below |
| **C. World-coupled code, re-derived** | `pz-entities` 1,255 (becomes `core/`); `pz-sim` 2,473 (context, world, phases, hooks, paths, characters and movement updates, collision, zombie desk); `pz-world` 2,586 (view, edit, map state); `pz-vision` 1,414 (objects, line, server, lazy, client, block: the readers of the world); `pz-zombies` 2,513 (step, hearing, sight, mind, route, system, population system, indoor, spawn, ground); `pz-nav` 388 (world view and world square); `pz-lua-api` 2,090 coupled plus its 6,460 pure surface and boot code; `pz-render-shared` 1,096 | plugin systems, resources, components and events in el's layout | about **13,800** coupled `src/` lines in these crates | 9 to 13, **already inside** steps K1, PWo, PN, PA, PZ and PL |
| (plugin-natured crates, not libraries) | `pz-net` 9,699, `pz-audio` 6,357, `pz-render-*` about 15,600, `pz-platform` 1,261, `pz-client` 4,607, `pz-content` 5,209, `pz-settings` 2,372, `pz-assets` 699 | their plugins (12.3) | | inside their steps |

What the decision saves: re-deriving group A in el's layout would have cost about 15 to 25 sessions for no change in behaviour.

**Sync guard for group B.** While both trees exist, a file taken into `logic/` is a copy. `crates1/TAKEN_OVER.tsv` lists each one (old path, new
path, the hash of the old file at the time, `identical` or `edited` with a one-line reason). `cargo xtask check-shared` fails when an old file changed
and its row was not updated, so a fix made in the old tree under the maintenance rule (12.7) cannot be forgotten. At the cutover the old copies go
with the attic. (Alternative if the owner prefers literal sharing: the plugin includes the old file by `#[path]`; not recommended, it ties the new
layout to the old directory.)

### 12.4 Port order, gates and sizes

Common gate **G** for every step: rustfmt and `cargo clippy --all-targets -- -D warnings` in the new workspace, its tests, the new tree's
`check-deps` and `check-tree`, `python3 tools/spec_names.py --check`, and the harnesses available at that point **run on the new tree with
outputs equal to the old tree's** (12.5). The old tree stays green throughout. **Go or no-go per step:** go when G holds and, for hot paths, the
step is within 5% of the old tree's time on the same scenario; a harness difference without a recorded, reasoned cause is a stop; two
consecutive steps over twice their estimate stop the port for a review of this design. Sizes are agent sessions (one focused run of a few
hours, with tests): guesses from the old line counts (12.3), assuming the owner's expectation that throughput is high when the tests are
good. The step order is the dependency order of the plugins.

| Step | Work | Needs | Gate beyond G | Sessions |
|---|---|---|---|---|
| **L0** | Freeze the references: test counts per old crate, probe-output hashes of every harness, the per-tick state hash tool and its traces on the old tree, the `hecs` benchmark baseline. Stored under `.local/baselines/ecs/` | owner checkpoint | reproduces on a second run and at 1 and 4 threads | 1 |
| **SP** | **Storage spike** (7.6, `spikes/`, time box 2 sessions): ported archetype store against `hecs` on the benchmarks of 11, with the sync benchmark and the handoff prototype of 17.8. **Decides the storage before K1** | L0 | a table of both stores; the rule of 7.6 applied in the roadmap; **the federated-graph go or no-go of 5.7 and 11.3 applied** (federated or single planner) | 2 |
| **K1** | Core part 1: entity ids and handles, components, store (chosen), queries and filters, world, resources, `Commands`, events and mailboxes, change cursors; the old `pz-entities` tests (39) as the behaviour suite and el's storage-facing cases (about 120) ported | SP | suites green; Miri if `pz-store` | 4 to 6 |
| **K2** | Core part 2: stages, plugins and `App`, systems with parameters and declared access, sets and conditions, the plan (R order, conflict edges, waves), the serial executor, the boundary, the debug facilities of 10 (guard, chaos, state hash, profiler spans), runners (headless first) | K1 | el's scheduler, plugin and system cases ported; chaos equals serial; the plan prints | 3 to 4 |
| **K3** | Core part 3: typed handoff and fusion (17), the parallel executor behind `ext.parallel`, relationships, states, the sync benchmark and its gates (11.3, 11.5) | K2 | sync gates met; hash equal at 1, 2, 8 threads | 3 to 4 |
| **PW, PI** | `window` (port of el's window plugin) and `input` (full port) with the client runner skeleton | K2 | 15.2 gates; `client_window` smoke on the new client skeleton | 6 to 8 |
| **PT** | `time` (tick, rate, multiplier, loop control), `settings`, `content`, `climate` (clock) | K2 | the time, clock and options cases ported; `sim_time_lua` when Lua is there | 3 |
| **PWo** | `world`: terrain resource, chunk systems, edits as boundary step, builder as startup system | PT | `map_files`, `map_basements`, `map_noise`, `spawn_draw`, world edit tests; world gate data | 4 to 5 |
| **PN** | `nav`: finder and queue to `logic/`, `PathService` resource, delivery system | PWo | `nav_paths`, `nav_map_paths` identical to the old tree | 2 |
| **PA** | `items` and `actors`: containers, weights, body, moodles, skills, movement | PT | `sim_items_engine`, `sim_body_engine`, `sim_combat_engine`, `sim_move_engine` identical | 4 to 6 |
| **PZ** | `zombies`: the single-purpose chain (17.7), noise mailbox, per-entity RNG as in the old tree (`phase_seed`, same stage keys), then the parallel step | PN, PA | `zombie_senses` identical; hash equal at 1, 2, 8 threads; the speed gate of 11.4 | 4 |
| **PM** | small plugins: `vision`, `light`, `animals`, `vehicles`, `audio` | PWo | `vision`, audio silence test | 2 to 3 (vision, vehicles, light, animals done 2026-11-07, section 33; audio done 2026-11-07, section 34) |
| **PL** | `lua`: host as a plugin, boot, API surface, hooks as boundary steps, Rust events to Lua, `lua_ports` | PZ, PA | `lua_api_surface`, `lua_boot_globals`, `lua_audio_surface`, `sim_*_lua` | 3 to 5 |
| **PR** | `renderer` (shared, vanilla, enhanced shell) and `assets` (12.10) | PWo, PW | world gate (342 shots), render gates, timing thresholds | 6 to 10 |
| **PP** | persistence in `apps/server`: save and load systems, accounts | PL | `save_roundtrip` | 2 to 3 (chunk files done 2026-11-07, section 37; player and vehicle rows and accounts left) |
| **PNet** | `networking`: the RakNet link and sessions as the vanilla backend and the vanilla content systems (N1, N2); the native stack (N3 on) is an extension after the cutover (16) | PL, PP | 16.5 gates | 6 to 8 (vanilla), 12 to 17 (native) (vanilla backend done 2026-11-07, section 39; the owner's own networking plugin is not ported) |
| **PB** | `apps`: client, server and harness binaries, runners, the exit checklist | all | 12.8 | 2 |
| **CUT** | Cutover (12.6) | PB | the criteria of 12.6 | 1 to 2 |

Totals: core 12 to 17 sessions (L0, SP, K1 to K3); the simulation plugins 19 to 26; platform and input 6 to 8; Lua 3 to 5; renderer 6 to 10;
persistence, apps and cutover 5 to 7; vanilla net 6 to 8; **about 57 to 81 sessions** to the cutover, and 12 to 17 more for the native net stack.
With three agents in parallel (the plugins after K2 are largely independent) the elapsed time is a third to a half.

### 12.5 The tools, retargeted, and comparing the two trees

- **Parity runner.** `tools/parity.py` gets `--tree old|new|both` (default `old`; environment `PZR_TREE`). The scenario files keep their package
  names; the runner adds `--manifest-path <tree>/Cargo.toml` to the `cargo` commands, keys the pass cache by tree and by the source hash of the
  `crates = [...]` packages of that tree, and substitutes `{engine_out}` for the engine output directory, which becomes
  `.local/engine/<tree>/<harness>/` so both trees' rows exist side by side. A one-time mechanical change of the roughly 60 scenario files and
  their compare scripts replaces the literal `.local/engine/<harness>` by `{engine_out}`; probe sources move with their plugin (a harness
  declares the package; the example name stays).
- **`both`** runs old then new and compares: the probe output files hash-equal, or, for harnesses whose compare is statistical, the same
  rows with the same seeds. The new tree keeps the old derivation of random streams (stage keys, `for_stream(phase_seed, entity)`), which is
  what makes equal rows possible. A difference prints the first differing row and the harness section it belongs to (17.5). An accepted
  difference needs a line in the roadmap with the reason.
- **`cargo xtask`** takes `--tree`: `check-deps` reads the new tree's manifests against its own allowed table (and, once `Plugin::dependencies` exist,
  against them); `check-tree` accepts engine Lua under `crates1/**/lua/` with the marker line and rejects it elsewhere (today the rule is
  `crates/<crate>/lua/`); `check-silence` unchanged; `check-plugins` (12.8) and `check-shared` (the sync guard of 12.3a) new.
- **Unchanged:** `tools/regen_tables.py` and the case tables (`tests/sim/cases`) are generated from models and are tree-independent; the data gate
  and the world gate call probes by package name and follow `--tree`; the oracle runner and every golden are untouched.
- **The public-tree check and the pre-commit hook** scan `crates1/` like `crates/` (no game material, no `.local/`).
- **As built in step T (2026-11-06; see [l0-freeze](../plans/l0-freeze.md), "Step T")**, where it differs from the text above:
  `{engine_out}` is `.local/engine` for the old tree (so the old tree's paths stay exactly as they were) and `.local/engine/new` for
  the new one, not `.local/engine/<tree>/<harness>`; the runner also exports `PZR_TREE` and `PZR_ENGINE_OUT`, so one compare script
  serves both trees. The literal-path change is done only for the six harnesses the freeze scenes need (`nav_paths`,
  `nav_map_paths`, `zombie_senses`, `world_doors`, `zombie_population`, `vision`); a harness opts in with `tree_aware = true` when its
  plugin is ported (a mechanical edit of about nine lines, listed in the l0-freeze page), and `--tree new` leaves the others out.
  `outputs` (the files a harness's probes write) is declared by all 52 scenarios. `[runner.new]` lets a harness name other crates,
  probes or compare for the new tree. The sync guard stores the **git blob id** of the old file (`git hash-object`), not a SHA-256,
  so `xtask` needs no hash crate. The data gate and the world gate have no `--tree` option yet.

### 12.6 Cutover

**Exit criteria (all must hold):**
1. Every harness passes on the new tree and `parity.py run --tree both` is equal on every deterministic harness, and equal-or-reasoned on the
   statistical ones (`zombie_senses`, `nav_paths`, `nav_map_paths`, `world_doors`, `zombie_population` when it exists, the sim engine and Lua
   harnesses, the net harnesses `net_stub_bot`, `net_stub_client` with the stock client joining for 60 s, `net_session`, `protocol_codec`).
2. The world gate (342 shots) identical; `render_scene`, `render_projection`, `vision`, `client_window` (picture equality, keys, drag, zoom,
   resize), `moving_exact` and `canvas_probe` pass; the timing thresholds of 12.10 hold.
3. Determinism: the 1, 2, 8 thread and chaos runs pass on every sim scenario; the state hash trace equals the old tree's on the freeze scenarios.
4. Tests: every old test is either ported (a map `old test -> new test` is generated and checked in `crates1/PORTED.md`) or dropped with a one-line
   reason; behaviour tests of the specs are never dropped. As built (section 43): `python3 tools/ported_map.py --check` is the gate; 0 tests and 0 files missing on 2026-11-07.
5. The exit checklist of 12.8 passes, and the new tree's sim tick time is not worse than the old tree's by more than 5% on the standard scenarios.
6. The owner has played the client and the dedicated server for a session and signs off.

**Procedure.** One announcement; a last `--tree both` run; `git mv crates attic/crates-v0`; `git mv crates1 crates`; one commit that flips the
`--tree` default, fixes the paths in docs, tools and `xtask`, and removes `crates1` from the scan lists; the full gate run on `crates`; the attic
is deleted after an agreed period (git history keeps it). **Rollback:** revert that commit.

**Done 2026-11-07 (owner: "lets do it then"):** the cutover was made as described in section 47, with two differences from this text: the old tree was *moved* to `attic/crates-v0/` (its own buildable workspace, not deleted, and the shared libraries of 12.3a went to `crates/libs/` first), and, because the working tree had uncommitted work, the safety net was a source backup and a step-by-step log with the reverse of each step (47.4) instead of a revert.

### 12.7 Rules while the port runs

- **The old tree is frozen** except maintenance: a bug fix is made there only while it is the shipping tree, with a line in the roadmap
  ("mirror list"); every fix that touches a rule or a number is mirrored into the new tree at once if its plugin exists, and at its step otherwise.
  No new features in the old tree after the corresponding new plugin exists.
- **Agents who write code in the new tree are the port itself, the one allowed exception** to the engine freeze; everyone else keeps to research,
  specs, harnesses and tooling. The population and world-reader implementers now running finish in the old tree; what they write is logic
  reference: pure functions with their tests (12.9), thin wrappers, no new fields on `PhaseContext`.
- **Where a plugin came from is written in its status section** (the old crate, the sources read, the tests ported, the spec ids and harnesses), not in a
  file in its folder (owner, 2026-11-07: no per-plugin reference file). Nothing is copied structurally. Track C stays Track C: the port reads the old crates and the specs, never the decompiled source; Track P pieces keep
  `origin: ported` in the ledger.
- **Logic may be taken over, structure may not:** a pure function and its tests may move into a plugin's `logic/` with edits; the services, the
  per-tick behaviour and the one-off mutations are written new as resources, systems and commands.
- **Shared and tree-independent:** specs, models, checkers, goldens, case tables, scenario files, the oracle tools. A change there applies to both.

### 12.8 Exit checklist (each line automatable; `cargo xtask check-plugins --tree new` is the proposed home)

1. **One plugin per plugin crate.** `crates1/xtask` lists each crate's class next to its allowed table; the check finds exactly one
   `impl Plugin for` at the crate root of every plugin crate, named `<Name>Plugin`, and none in libraries.
2. **No bridge, no old context:** no symbol `legacy`, no `PhaseContext`; `Stage::ALL` holds only the parity phases.
3. **Nothing outside a system mutates world state.** In plugin crates `&mut World` and direct store calls are allowed only in `Plugin::build`,
   exclusive systems, `#[cfg(test)]` and `tests/`; enforced by clippy `disallowed_types` plus a grep rule with an allow list, and by the API.
4. **Declared plugin dependencies equal the crate graph** (and every used plugin's resource type is imported through a declared dependency).
5. **No direct tick call** outside the core's runners and the harness runner.
6. **No state in libraries:** no `Resource` or `Plugin` impl, no `static mut`, `thread_local!`, `OnceLock` or `Instant::now` in libraries and
   simulation plugins (named exceptions in an allow list).
7. **One thing per system:** every system has a `.spec(..)` or a stated purpose and a `domain.rule` name; a check flags systems that take more than
   one `ResMut` of different domains and one `Commands` plus a handoff output (a heuristic that asks for a split).
8. **Determinism:** 1, 2, 8 thread and chaos runs pass; golden plan files (17.5) are current.
9. **Every plugin builds alone** with its declared dependencies in a headless test app.
10. **Layout:** each plugin folder has `src/{ecs,logic,types}` as in 12.2 where it has such parts; names follow the rules of 12.2.
11. All parity harnesses equal the freeze; the render, client window, input and net gates of 12.10, 15.2 and 16.5 hold.

### 12.9 Reference map of the current sim code (what each piece becomes)

Classes: **(a)** pure rule code, goes to a plugin's `logic/`; **(b)** stateful service, becomes a resource; **(c)** per-tick behaviour, becomes
systems in a stage; **(d)** one-off mutation, becomes a command, a mailbox post or an event (and a method of the exclusive context for hosts);
**(e)** neither, to be split. The "New home" column names the plugin of 12.3.

| Where | Item | Class | Target shape | New home |
|---|---|---|---|---|
| `crates/sim/src/context.rs` | `PhaseContext` (the bag of everything) | e | no counterpart: its parts become typed parameters and resources | dissolves (typed parameters) |
| `crates/sim/src/world.rs` | `World`, `WorldState`, `step_after_interval`, `run_phase`, `run_hook_point` | e | no counterpart: the host API is the exclusive context; the phase calls become the stage list; the fields become resources | dissolves into plugins; hosts use the exclusive context |
| `crates/sim/src/phases.rs` | `Phase`, `Phase::ALL`, `stream_key` | c | `SimStage` in `pz-core` with the same keys (so `phase_seed` is unchanged); the phase functions become single-purpose systems | dissolves (typed parameters) |
| `crates/sim/src/hooks.rs` | `HookPoint`, `Hooks` | b | boundary hook registry resource, filled by the Lua plugin | `lua` plugin |
| `crates/sim/src/clock.rs`, `multiplier.rs` | `WorldClock`, `UpdatePacing` | b (formulas a) | resources in `pz-climate` and the pacing resource; `advance_clock` system | `time`, `climate`, `settings` |
| `crates/sim/src/paths.rs` | `PathService`, `AnswerQueue` use, `NavCache` use | b | `PathService` resource in `pz-nav`; `deliver_path_answers` system (Nav stage); the request is a method on the resource | `nav` |
| `crates/sim/src/world/paths.rs` | `request_path`, `path_answer`, `take_path_events` | d | host methods over the resource | `nav` |
| `crates/sim/src/noise.rs` | `NoiseQueue` | b | `Mailbox<Sound>` in `pz-zombies`; producers hold a post handle | `zombies` |
| `crates/sim/src/zombie_desk.rs` | `ZombieDesk` | e | disappears once `PathService` lives in `pz-nav`; `RouteDesk` stays as a test seam | `nav`, `zombies` |
| `crates/sim/src/world/zombies.rs` | `spawn_zombie`, `place_character`, `set_position`, `make_zombie_notice`, `post_sound` | d | `Commands` calls in systems; thin exclusive `World` methods for hosts | `zombies` |
| `crates/sim/src/world/zombies.rs` | `zombies_phase` | c | `ZombiePlugin` systems | `zombies` |
| `crates/zombies/src/system.rs` | `ZombieSystem::update` (four passes) | e | split into `read_players`, `deliver_answers`, `step` (parallel inside), `hand_on`; `tunables` become a resource | `zombies` |
| `crates/zombies/src/{step,hearing,sight,reaction,crossing,stats,route}.rs` | `step_zombie`, worth law, cone, reaction draw, crossings, stat draws | a | unchanged | logic stays as it is |
| `crates/zombies/src/{mind,sound,tunables}.rs` | `Mind`, `ZombieStats`, `Sound` | data | components, event payloads, resource | `zombies` |
| `crates/nav/src/{finder,search,steps,hull,clearance,squares,route,request}.rs` | the path finder | a | unchanged | logic stays as it is |
| `crates/nav/src/queue.rs` | `AnswerQueue` | a (value type held by the resource) | unchanged | logic stays as it is |
| `crates/nav/src/world_view.rs`, `world_square.rs` | `WorldNavView`, `NavCache` | b | cache inside the `NavPlugin` resource; keyed by chunk revision | `nav` |
| `crates/sim/src/character/{update,movement_update}.rs` | `characters_phase`, `movement_phase` | c | `ActorPlugin` systems with typed queries | `actors`, `items` |
| `crates/sim/src/character/mod.rs`, `world/characters.rs` | `spawn_character`, `despawn_character`, stat setters | d | `Commands` and host methods | `actors`, `items` |
| `crates/sim/src/character/skills.rs`, `crates/actors`, `crates/items` | skills, body, moodles, item rules | a / component data | unchanged | logic stays as it is |
| `crates/sim/src/world/items.rs`, `world/combat.rs`, `world/movement.rs` | accessors and the combat config | d / b | host methods; `CombatConfig`, `ItemStore`, `FluidTanks` become resources | `actors`, `items` |
| `crates/sim/src/collision.rs` | `can_step`, `can_hop`, `edge_contents` | a | unchanged | logic stays as it is |
| `crates/sim/src/{options,tunables}.rs` | `SimOptions`, `SimTunables` | b (read-only) | resources, filled at startup | `time`, `climate`, `settings` |
| `crates/sim/src/shutoff.rs` | shut-off day draw | a | a startup system calls it | `time`, `climate`, `settings` |
| `crates/world/src/edit/commands.rs` | `WorldCommands`, `WorldEdit`, `merge_workers` | d | the per-system output buffer of the terrain; the merge is the boundary step | `world` |
| `crates/world/src/edit/{editable,editor}.rs` | `EditableWorld::apply`, `WorldEditor` | c / d | `apply` is a boundary step; the editor is the exclusive-context API (Lua, tests) | `world` |
| `crates/world/src/edit/changes.rs` | `ChangeLog`, `EditTrail` revisions | b | a change cursor source; revisions stay as cache keys | core change cursors |
| `crates/world/src/{build,view,...}` | `WorldMap`, `WorldView`, builder | b / a | `Terrain` resource (read in parallel); builder runs in a startup system | `world` |
| `crates/vision/src/*` | line, cone, field, step, objects | a | unchanged | logic stays as it is |
| `crates/vision/src/memory.rs` | seen memory | b | resource of the vision plugin on the client | `vision` |
| `crates/entities/src/{dirty,events}.rs` | `DirtySets`, `WorkerMarks`, `EventQueue` | b | change cursors, events, mailboxes | core change cursors; `zombies` mailbox |
| `crates/net/src/*` | transport, sessions, `ServerContent` | b / a | section 16: link backend, pump systems, content systems reading cursors | `networking` |
| `crates/save/src/*` | codecs | a | unchanged; save and load systems live in `pz-server` | persistence (`apps/server`) |
| `crates/lua-api/src/sim_api/host.rs` and classes | `World` accessors for Lua | e | adapters over the exclusive context; hook registration through `App` | `lua` plugin |

**What the population and world-reader implementers should write now** (so their logic is portable): rules as pure functions of explicit
parameters (`&dyn WorldView`, a slice of components, `&mut WorldRng` or an entity stream, a small input struct) that return their effects as
values (a `Vec<Effect>` or an output struct), never `&mut PhaseContext`; state in plain structs that will become resources (no statics);
anything that needs another domain's state through a small trait in their own crate (the `RouteDesk` pattern); small functions, one rule each
(the rule of 17.0 starts here); sounds posted through `NoiseQueue::post` and edits through `WorldCommands`, which map to a mailbox and a
terrain output; tests named for the spec rule.

### 12.10 Platform and renderer in the new tree

The platform and input plugins (PW, PI) come first among the non-sim plugins: leaf plugins, tick-free, with exact gates, and the first code to
use the plugin API outside the simulation. The renderer (PR) comes after the world plugin it reads. It is **not** el's renderer: it re-derives the
structure of the pz render code as a second `App` on the scene thread, run on request (el has the same idea in its on-demand `Subtick`
schedule), with stages Extract, Plan, Check, Canvas, Compose; the canvas, the atlas and the per-chunk square cache are its resources; Extract is
fed from the sim by the render change cursor when the client talks to an in-process server. The logic (cut-away plan, sprite placement, the
check, the canvas rules) is taken over; its tests and gates come with it.

**Gates (render and client):** the world gate (342 shots identical), `render_scene`, `render_projection`, `vision` parity, `client_window`
picture equality, `moving_exact.py` (0 inexact), `canvas_probe` (0 differing pixels), and timing thresholds measured on the same day and machine
load as the old tree ([client frame](../performance/client-frame.md), [running the client](../dev/running-the-client.md)): first picture at
most +10% of 1.1 s, idle no thread above 1%, a new picture of a moving camera at most +10% CPU (0.14 to 0.26 ms), scene-thread answer median
at most +10% (1.7 ms at 1280x720, 2.4 ms at 1080p), cadence not worse. **No-go:** any differing pixel; any timing metric over its threshold on two
consecutive runs (find the cause; do not loosen the threshold).

## 13. Rust-side modding through plugins (research and options, not a decision)

### 13.1 What the project says today

- [mods](mods.md): Lua mods (including Workshop mods) are supported; Java mods are not; "native Rust mods as a second mod format" is
  listed as later and not designed, with the open questions of sandboxing (WASM versus approved native code), the mod API shape and
  version compatibility. "A Rust mod API should be built on the same engine API that the Lua bindings use."
- [extensions](../plans/extensions.md): extensions are separate crates behind cargo features, off in the parity baseline; they depend on
  baseline crates, never the other way.
- The compatibility rule ([parity policy](parity-policy.md)): no fix may make mods or data work here but not in vanilla.
- Multiplayer interoperates with vanilla clients over the original protocol. A server-side Rust plugin must not change what vanilla clients
  expect unless it is an opt-in extension; a plugin has full trust on a server.

### 13.2 Loading options

| Option | Safe | ABI | Speed | Effort | Notes |
|---|---|---|---|---|---|
| Compiled in (a custom build with chosen plugin crates, listed in a build manifest) | Yes (same trust as the engine) | none | native | smallest | The first-party route; a modder builds the engine |
| Dynamic library with a C ABI wrapper (or the `abi_stable` approach) | No sandbox | stable C layer; Rust types do not cross | native | large: a C-shaped API for systems, queries and components | `abi_stable` adds a dependency and a proc-macro layer |
| WASM sandbox | Yes (capabilities) | the host API surface | slower; per-entity calls cost | large: a host API for components and queries, a runtime dependency | Portable; fits "approved" mods; hot paths must stay in the host |
| Lua only for third parties; Rust plugins for first-party crates | Yes | none | Lua cost | none | What exists |

What el's loader shows: eatll maps relocatable ELF objects into the process and reads vtables and RTTI to find the plugin classes. Its
own README names the price: the exact same compiler, optimisation level, ABI and standard library as the host, manual symbol packaging,
x86-64 ELF only. The `_get_size` and `_get_alignment` virtuals on `PluginBase` exist so a loaded object can be allocated without the
host knowing the type. That works for one owner who controls the toolchain. Rust has no stable ABI, so there is no equivalent that
survives a compiler change; the Rust options are the C ABI, WASM, or compiled in.

### 13.3 What the plugin API must expose to be mod-friendly

Stable **names** for stages and sets (strings or enums with a stable text), registered components and resources with names and versions,
events and mailboxes by name, a plugin **API version** and a minimum engine version checked at `add_plugin`, dependency resolution (el
has it; here it errors rather than silently dropping), an enable or disable list per save and per server (a mod list that the save
records, as Lua mods already are), and determinism rules for plugin systems: RNG only from the provided streams, no wall-clock, no
unordered iteration of hash maps in results. Plugin data in saves and on the wire: the vanilla save and the original protocol cannot carry
unknown fields, so a plugin's persistent data goes to its own side file, and replicated plugin state either rides an opt-in extension
channel or is refused. Lua mods meet plugin systems only at the hooks between stages (section 9.4); plugin events can be exposed to Lua by
name; Lua may call a plugin's registered functions from a hook, never from inside a wave.

### 13.4 The safe sequence

1. **First-party crates are plugins from day one**, on the same `Plugin`, `App`, `Stage` and set API a mod would use, so the API is
   exercised by real code (steps K2 to PZ).
2. The plugin **API version number** and the check at `add_plugin` exist from the first commit of the core (owner, 2026-11-06), before there is any outside plugin.
3. **Defer third-party Rust plugin loading** until the API has settled, and decide then between compiled-in, WASM and a C ABI.

### 13.5 Open questions for the owner

Is third-party native code a goal at all, or are Lua mods plus compiled-in first-party plugins enough? If it is: sandboxing (WASM or
none), distribution (a build manifest, a package), and trust in multiplayer: a server plugin runs with full trust, so should vanilla
clients be protected (opt-in extension, server list marking), and how does anti-cheat treat a plugin that changes rules the vanilla
protocol assumes?

### 13.6 Owner answer (2026-11-12)

Third-party code is a goal, as wasm only (and Lua): no native dynamic libraries. A wasm mod is a plugin on this API, built from the engine's own source with no separate SDK; the version rule, the runtime (wasmtime), the compatibility stance and the sandboxing are in [wasm-mods](wasm-mods.md). Deferred until the API has settled (13.4 step 3).

## 14. Risks, alternatives and open questions

### 14.1 Risks

| Risk | Answer |
|---|---|
| The rewrite changes behaviour silently | The references are frozen first (L0); every step runs the harnesses on both trees and compares outputs (12.5); the order is data; the stage keys and random streams keep their derivation |
| Two trees drift apart while the port runs | The old tree is frozen except maintenance; every fix is on the mirror list (12.7); research outputs are shared and tree-independent |
| The port takes much longer than estimated | Each step has a gate and a go or no-go; two consecutive overruns stop the port for a review; the old tree ships throughout, so nothing is lost |
| Parallelism changes a result | The serial run is the reference; the 1, 2, 8-thread and chaos runs must match per tick |
| Synchronisation cost grows with stages or with single-purpose systems | Section 6 rules, fusion (17.4), the sync benchmark gates before the parallel executor is enabled |
| Hidden state escapes declarations | Chaos mode; exclusive systems are the only escape; the plan-print golden files |
| `unsafe` storage UB | Only if the spike chooses it; Miri, reference-model property tests, the confined store; the `hecs` store behind the same seam is the fallback |
| The API is wrong for the first consumers | The first consumers (zombies, nav, noise) are ported right after the core (steps PN, PZ), before the rest is built on the API |
| A harness depends on a path in the old tree | `--tree` and `{engine_out}` (12.5); the compare scripts are checked once with `--tree old` before any new code exists |

### 14.2 Alternatives considered

- **`bevy_ecs`** (rejected earlier, "bevy_ecs was considered and not chosen"): a large dependency with its own idea of schedules and change
  detection by ticks; the owner prefers his own design and a smaller surface; the schedule would have to be bent to the fixed phase order anyway.
- **Keep the hand-ordered list**: valid and zero cost; gives no declared access, no plugins, no parallel safety net, and makes mods and
  population harder.
- **The strangler with a legacy bridge** (the previous draft of this page): the new scheduler runs the old phase list as legacy systems, then
  peels them off one by one. Safe and revertible, but it keeps both structures alive in one tree for a long time and bends the new API around the
  old context. Replaced by the second tree on the owner's decision.
- **Rewrite in place in `crates/`** (a big bang in the old tree): rejected; the tree would not build or pass the harnesses for the length of the
  work.
- **One global planner** (the first draft of this page): the **fallback**. Simpler to read and to prove deterministic. The owner chose the federated
  graph (5.7); the planner is taken instead only if the spike's benchmark misses its budget (5.7, 11.3).
- **Port the federated scheduler exactly as it is** (cross edges by system type, raw scheduler pointers, atomics and condition variables, hash-map
  iteration): rejected; 5.7 keeps the federation and drops those.
- **A crate `pz-ecs` beside `pz-entities`**: rejected on the owner's instruction that `pz-entities` is the ECS.
- **Members in the same Cargo workspace** instead of a second workspace: rejected in 12.2 (distinct package names, a rename at cutover, shared
  lockfile and build).

### 14.3 Decisions recorded and open questions

**Decided (owner, 2026-11-06, and delegated to the coordinator).**

| # | Question | Decision |
|---|---|---|
| 1 | Libraries | Re-derive only the stateless code that touches the world, as plugins; share the pure crates by path and move them at the cutover; pure files in plugin crates are taken over with a sync guard (12.3a) |
| 2 | Naming | Rust idioms with el's concepts and folder layout: plain type names, traits for roles, `world.spawn` and `commands.spawn` receivers, no `r_`/`q_` prefixes (12.2) |
| 3 | Scheduler graph | **Keep el's federated per-plugin graph**; redesigned in 5.7; the single planner is the fallback if the spike's benchmark misses the budget (11.3) |
| 4 | Tree and core name | `crates1/` stays; the core keeps the package name `pz-entities` |
| 5 | `unsafe` | Only in a store crate (`pz-store`) under Miri, and only if the spike shows an own store is needed; otherwise none |
| 6 | Pool | `rayon` first behind an `Executor` trait; an own pool only if the benchmark asks |
| 7 | Native networking | An extension after the cutover; the vanilla-compatible mode is part of the port (16.3, 16.5) |
| 8 | Third-party native code for mods | A later decision; the plugin API is versioned from the start (13.4) |

**Still open for the owner** (each has a recommendation in the text; none blocks L0, SP or K1):
1. **Storage** by the rule of 7.6, after the spike.
2. **Command replay** chronological per system, systems in R order, instead of el's category order with last-write-wins (4.6).
3. **Events:** broadcast with a cursor per reader plus a `Mailbox` for take-all queues (4.6).
4. **Sharding:** drop shards and migration, keep the handle directory (7.7).
5. **History** debug-only, or not at all (10).
6. **Stage fusion** only by access proof plus identical harness output (6.4, item 8).
7. **One thing per system** as a checked rule, with the planner's batch fusion (12.8 line 7, 17.4), accepting a few percent against a merged loop if 11.5 says so.
8. **Origin note** in a notices line that the architecture is ported from the owner's eldritch engine (Apache-2.0).
9. **Sync guard** for group B files (12.3a) against literal sharing by `#[path]`.
10. **Timing:** start after the population and world-reader implementers report and after the owner's checkpoint commit (the agent queue assumes this).

Documents to update at the cutover: `docs/design/architecture.md` (rows "Simulation storage", "Custom storage backend", the crate tables, the
sentence "No scheduler is deliberate", the Threading sections), `docs/dev/conventions.md` (simulation rules, third-party table, the `unsafe`
exception, the naming rules), `THIRD_PARTY_NOTICES.md`, `docs/design/mods.md` and `docs/plans/extensions.md` (a pointer to this page, section 13),
`AGENTS.md` (crate count, layout table, docs list), `docs/parity/runner.md` (`--tree`), `xtask` (rules for `crates`).

## 15. Feature catalogue and what it enables for pzr

Read from el's core, backend, plugins, tests and documents. Each row says what the feature is and why it was built (source), what pzr does by
hand today (with the file), what the port would unlock **without changing a parity-relevant rule**, the parity risk, and a priority
(H high, M medium, L low). "Not found" means searched for and absent; nothing is guessed.

### 15.1 Core features

| Feature | What it is, and why (source) | Today in pzr | What it unlocks | Risk | Prio |
|---|---|---|---|---|---|
| **Change cursors** (`Added`, `Mutated`, `Removed`, two reactivity indexes; `core/CLAUDE.md`, `ecs/resources/reactivity.hpp`) | Per-component change flags for queries, double buffered, one set for the fixed loop and one for render, so neither hides changes from the other | `World::take_dirty(kind)` drains `DirtySets` for one reader; `World::take_terrain_changes()` drains the `ChangeLog` for one reader; chunk `revision` keys `NavCache` and the render's per-chunk square cache; `Chunk::is_dirty` and `mark_chunk_saved` for saves | Replication to vanilla clients, the render snapshot and the save layer each read their own cursor of one log; per-client cursors for acknowledged state; no re-scan of the world | none (marks go where marks go today) | **H** |
| **Deterministic replay** (a property of the model; el's `replication_deterministic` module is a 6-line placeholder, so only the idea is there) | Same inputs, same world: send inputs, not state | Scenario lines (`tests/sim/cases`, `setup.seed`), `WorldConfig.seed`; `crates/net/tests/replay_*` replay recorded *server traffic* byte for byte, which is a network replay, not a simulation replay | A **replay file** = seed + config + tick-stamped inputs (commands, posted sounds, Lua hook writes, path requests). Bug reports as replay files; a harness failure replays exactly; goldens of our own per-tick hash trace guard every refactor (this plan's L0); the oracle compare can re-run a recorded scenario on our side | none; needs every outside input to pass a recordable channel (`Commands`, mailboxes, the exclusive API logs its calls) | **H** |
| **History** (shadow history per component with a depth, per-entity overrides, `ViewOptions.at_tick` queries, `ResourceTimeline` pause, step, scrub; `operations/history.hpp`, `history_capture.hpp`, test `history/basic.hpp`) | Editor time travel and networking prediction | Nothing; probes dump rows at tick boundaries for the oracle compare | Ask the engine afterwards what a component was at tick N ("why did this zombie turn at 412?") without re-running; the debug console's `pause` and `step`. Memory grows with depth, so debug only | none if off by default | M (debug) |
| **Rollback and prediction** (module `prediction`, 771 lines: `ComponentPredicted`, mismatch check against history at the server tick, rollback prepare and initiate, snap to confirmed, visual correction) | Client-side prediction with correction against a server-authoritative state | Not needed: in the original the client owns the player's position and the server accepts it unchecked ([simulation ownership](../../spec/protocol/simulation-ownership.md)) | The far-future [desync](../plans/desync.md) plan and the native net mode (section 16); a rollback harness for our own client and server | high if used on the vanilla wire; so only in the native mode | L |
| **Relationships** (`ChildOf`/`Children` with `linked_spawn`, `MemberOf`/`GroupMembers`, `SharedFrom<T>`, `Collar`/`Tag`; tests `features/relationship/*` (5 files), `grouping`, `collaring`, `component/share`) | Hierarchies with automatic maintenance of the target list, groups, shared uniform data across instances, and a collar that lists an entity's tag names (kept sorted, deduplicated) | "Relationships are components that hold entity ids" and are cleaned by hand; items and containers are in `ItemStore`, not entities | Vehicle parts and seats (`PartOf`/`Parts`, insertion order = seat order), passengers, horde and herd groups (`MemberOf`), flyweight data (`SharedFrom`: script data shared by many entities), a collar as the inspector's and Lua's "which flags does this entity have" | list order is behaviour (seats, `getObjects()`): keep insertion order and test it | M to H, with the first consumer |
| **States** (`State` registry, `just_entered`, `just_exited`, `EventStateChanged`) | Game modes that switch systems | `SimMode` fixed at start; pause by not stepping | Client menu and loading states; the measured `PauseEmpty` rule of the server (the tick event and the clock stop when empty, [time](time-and-determinism.md)) as a state that gates stages | low; the rule needs its oracle number | M |
| **Run conditions and set conditions** (`conditions.hpp`) | Switch systems on and off per system or per set | `if` at the top of functions; settings switches checked ad hoc ([engine settings](engine-settings.md)) | One line per system: `run_if(switch("faithful.sim.spawn"))`, `run_if(lua_port_enabled(..))`, tick modulo for slow rules | none | **H** |
| **Loop control and timeline** (`ResourceLoopControl`: 64 Hz step, accumulator, a 50 ms clamp, frame pacing by GPU back-pressure; `ResourceTimeline`) | One loop with fixed ticks and a render rate | `TickDriver::for_client()`, `UpdatePacing`, `World::run_seconds` | The runner as a resource; the pause and step of the debug console; the client's frame pacing idea. The accumulator is **not** ported (pzr does not catch up) | none | M |
| **Time scaling** (`ResourceTimeline.playback_speed`) | A field; I found no reader of it | The oracle's one-minute-per-day clocks are `set_day_length_minutes` and `fix_raw_multiplier`; the sleeping multiplier (120 times) is a sim rule | Nothing from el. Headless fast-forward is the serial runner with no sleeps (thousands of ticks a second) | none | n/a |
| **Event buffers** (double buffered, drained at flush; opt-in recording when a reader exists) | Cheap writers from any thread, a stable view for readers | `EventQueue` (one phase to the next); Lua events are not wired to the sim yet | Typed gameplay events (zombie died, item added, hit) that `pz-lua-api` turns into the original's Lua events in a fixed order; the order is then a spec item, not an accident | the order of Lua callbacks must match the original | **H** |
| **Command buffer** (per thread arena, category replay) | Safe structural change from parallel systems | `Commands` + `WorldCommands` + `WorkerMarks`, three buffers | One typed `Commands`, merged in system order | none | **H** |
| **One-shot systems, `Local<T>`, `into_system` lambdas, `remove_self`** | Run once at a flush; per-system state; systems from closures | scenario setup calls, scratch vectors kept by hand | Scenario steps as one-shot systems at a chosen tick; allocation-free scratch buffers per system | none | M |
| **Query prefetch thread, `defrag`** | Warm the cache for the next system's queries from its static signature | n/a (0.5 ns per entity streamed) | Measure at 1,000,000 entities only | none | L |
| **Secondary indices** (`DATABASE_TABLE`, `query.where(...)`) | Bitset indexes on component fields | Chunk-band loops; spatial order measured 1.4 to 1.5 times faster at 1,000,000 entities (spike) | "Zombies in chunk (x, y)" counts for population ([zombie population](../../spec/sim/zombie-population.md)) without a scan; decide with the population implementer | none | L to M |
| **Reflection** (`reflect/`, `REFLECT_TYPE`); serialization of worlds: **not found** in the core | Inspector and editor | `Debug` | An entity inspector and the replay file need `serde` derives on command types and a `StateHash` trait, not reflection | none | L |
| **Dynamic plugins, hot reload** (`eatll`) | Native C++ mods and editor reload | Lua reload exists | Section 13 | n/a | n/a |
| **Profiling and tools** (Tracy zones; `tools/editor` inspector, console, viewport, asset browser, code editor; `gizmos` debug draw; `edict`, a command language stored as an entity tree) | Debugging a running engine | Planned: the profiler format and the console protocol ([tool formats](../dev/tool-formats.md) sections 4 and 5) | Spans per system (needed for 6.3), the console as a plugin, and debug draw of sight cones, hearing radii and paths as an overlay that the renderer plugin draws | none (cosmetic) | M |
| **Transform interpolation** (`core` plugin: record at the start of the tick, interpolate by the accumulator fraction at render) | Smooth motion between fixed ticks | "Rendering interpolates between ticks" (time and determinism); no code yet | A previous-position component recorded at tick start and read by the extract stage | none | M |
| **Query access by relationship** (`Related<>`, `Foreign<>`) | Read a component through a link inside a query | manual `get_by_handle` | Passenger and part reads in one pass | none | L |
| **Execution modes, affinity, core preference** | Pin work to cores, caches, background pool | none | The pool pinned to one chiplet (architecture: up to 3 times); `Background` systems for save writes | none | L |
| **Component dependency checks** (`dependencies()`, `Fused`, `auto_setup`) | Enforce that component A requires B at add time | none | A debug check for the kind tag plus `Position` rules | none | L |

### 15.2 The window and input plugins (ported; owner, 2026-11-06)

**Window plugin** (`plugins/core/window/{core,backend_sdl3}`: 118 + 576 lines, no tests). A window is an **entity** with a `Window`
component of plain data (title, resolution, position, mode `Windowed`/`BorderlessFullscreen`/`Fullscreen`, resizable, decorations,
transparent, focused, maximized, minimized, always on top, cursor visible, mouse captured, a flash request) and markers (`PrimaryWindow`,
a handle component). Systems on the main thread: an event pump and a flush (first stage of the render group), create (pre-startup and
again each frame, so windows made at run time open), update (applies changes of the component to SDL), cleanup. An SDL **event watch**
callback queues window events into a resource, so the window keeps getting events while the OS runs its own resize and drag loop.

Mapping onto `pz-platform` (1,261 lines: `Platform`, `Window` and `WindowSurface` in `window.rs` with the only two `unsafe` marker impls,
`convert.rs` 645 lines of SDL to typed events, `event.rs` typed `InputEvent` with `LocalPlayerId` and `ControllerId`, physical `Key`,
`TickDriver`):

| Kept | Replaced | Added by the port |
|---|---|---|
| The SDL3 binding (`sdl3` 0.22, `sdl3-sys` 0.7.3 on the system SDL 3.4.x through pkg-config; no change to `THIRD_PARTY_NOTICES.md`). el builds SDL from a submodule snapshot (`release-3.4.0-475`) and calls the C API; no SDL code is ported, only the way of using it, so there is no Zlib attribution to add. `WindowSurface` and its two documented `unsafe` impls. `convert.rs`. `LocalPlayerId`, `ControllerId`, `Key` | `Platform` and `Window` as stateful objects held by `pz-client`; `TickDriver` (the loop becomes the client runner and a `LoopControl` resource) | Windows as entities with a `Window` component, applied by a system; a primary-window marker; **events** for resize, focus, close requested, move, exposed, minimized, as `Events<WindowEvent>`; window state (size, scale, focus, mode) as read-only components or a resource; the event watch for redraw during live resize (check that the `sdl3` crate exposes `add_event_watch`; else a call through `sdl3-sys`, which is already in the build); gamepads kept open and reported as `GamepadAdded`/`Removed` events; several windows for the split-screen idea ([extensions](../plans/extensions.md)): one window per `LocalPlayerId` or one shared |

Display state: vsync and present mode belong to the renderer plugin (a `DisplaySettings` resource it reads); window mode and size belong to
the window component. `pz-render-*` and the generic renderer of el are not ported.

**Input plugin** (`plugins/core/input/{core,backend_sdl3}`: 3,283 + 914 lines, tests 761 lines in `mapping` and `processing`; ported **in
full**, even where nothing uses it yet). What it contains: devices (`DeviceId`, the logical keyboard and mouse, gamepads); raw events
(physical input id, state, analog value, timestamp, the window entity that received it); per-input trackers; **actions** (an enum value
resolved to a 64-bit id, so two enum types with the same number never collide); `ActionState` (pressed, just pressed, just released, axis
values, relative values); the `InputMap` with `bind_button`, **chords** (order-independent hash; a one-key chord degrades to a button),
**axis pairs** (composite directional input such as WASD to one two-axis action), **tap, hold and double tap** with a global timing
configuration (`ResourceInputTimingConfig`: tap maximum, hold minimum, double-tap interval) and per-mapping overrides, gestures, a relative
mouse reset on ticks without input; systems pre-update, process raw, update holds, chords, actions, gestures, reset relative, post-update,
cleanup; and `WorldSubInput` as the binding API. The SDL backend has an input watch callback feeding a queue flushed on the main thread,
and a key mapping from SDL scancodes to physical keys. The 16 cases cover taps, holds, double taps, chords suppressing single-key actions,
axis pairs, just-released after a release tick, analog capture, enum resolution and collision, chord hash stability, relative reset.
**Not found in el** (searched): contexts or layers of bindings, rebinding persistence or UI, text input and IME, input history or
buffering, recording or replay of input. The port keeps what is there and adds what pzr needs where those gaps are.

Mapping onto what pzr has:

| pzr today | Becomes |
|---|---|
| `pz-platform`: typed `InputEvent` (`Key`, `Text`, `MouseMove`, `MouseButton`, `MouseWheel`, `Resized`, `CloseRequested`, `Exposed`, focus, gamepad added, removed, button, axis), each with `LocalPlayerId` | The SDL backend turns SDL events into el-style `RawInputEvent`s (physical key id, state, value, time, window) and keeps `Text` as its own event (IME and text boxes of the Lua UI need it; el has none). `LocalPlayerId` stays the owner of an `InputMap` and an `ActionState`: **one pair per local player**, which is what split screen needs |
| `crates/client/src/options.rs` (command line), the client's key handling in `app.rs`, `zoom.rs` | Actions (`PanLeft`, `Zoom`, ...) bound through the `InputMap`; the client reads `ActionState`, not keys |
| The original's key names and codes seen by Lua, its key binding options and settings files | A **thin pz layer above the engine-level input**: the table of the original's key names and codes (class D, Lua-visible, in `pz-lua-api`), the reader of the key binding file (`pz-data-options`), and the named game actions (`Forward`, `Run`, `Interact`, ...) with their default bindings, kept by the plugin that consumes them. **Spec gap:** `spec/data/client-options.md` covers `options.ini`; the file and format of key bindings and the Lua-visible binding calls are not specified yet. A spec writer measures them with the oracle first; nothing is guessed |
| The scripted input file `pzr-input/1` ([tool formats](../dev/tool-formats.md) section 2: `click`, `wait`, `key`, `wait_for`, `checkpoint`), pushed "into the input layer directly" on our side | A **script source** that feeds `RawInputEvent`s at given ticks, and a **recorder** that writes the same format from a live run; replay of a recording gives the same hash trace and the same pictures |

Crate: the generic input layer has no SDL in it, so in the new tree it is its own plugin crate, **`pz-input`** at `plugins/core/input/` (core,
entities): testable headless, used by the harness and the server's scripted input, with its own tests ported from el. The SDL mapping lives in the
window plugin (`plugins/core/window/`, package `pz-platform`), which depends on `pz-input`, as el's `backend_sdl3` depends on the input core. **Gates
(steps PW and PI of 12.4):** el's 16 input cases ported to Rust; `cargo test -p pz-input -p pz-platform -p pz-client` in the new workspace;
`tools/parity client_window --tree new` with its keys, drag, zoom and resize cases; a recorded script replayed twice with equal hash traces and
pictures; Lua key cases once the spec exists.

### 15.3 Other plugins of el

| Plugin | Contents (found) | Decision |
|---|---|---|
| `simulation/renderer` (backend, ui) | a Vulkan renderer on a GPU abstraction (`vendor/qorhal`), geometry, text | **Not ported (owner)**: pz-specific render code stays; `RenderPlugin` is thin |
| `core/window`, `core/input` | 15.2 | **Ported** |
| `core/core` | transforms (local, world), interpolation, pop-in transition | interpolation idea only |
| `core/assets` | a virtual file system with hashed paths, content dedupe, no reference counting | not ported; `pz-assets` has loaders |
| `core/scene` | a skeleton (no component files found) | not ported |
| `simulation/networking` | section 16 | ported onto `pz-net` |
| `simulation/physics` (core, solver) | 2D and 3D solver with joints and fracture | not ported; a source of ideas for the shared physics crate (parity needs the original's measured vehicle behaviour, [physics](physics.md)) |
| `simulation/animation` (core, graph2) | an animation graph plugin | later, for zombie animation state; not scheduled |
| `simulation/audio` (core, SDL3 backend) | an audio plugin | not ported; `pz-audio` is more specific (user's FMOD) |
| `tools/{editor,gizmos,edict}` | inspector, console, viewport, debug draw, command language | ideas for debug tools (15.1) |

### 15.4 Ranked shortlist: what to port first because it unlocks the most

1. **Plugin, stage, system, parameters with declared access, `Commands`, resources** (steps K1 and K2): everything else stands on it.
2. **Run conditions and sets**: switches and Lua-port toggles from day one, no cost.
3. **Change cursors**: one change log read by replication, render and saves; removes the single-consumer drains.
4. **Events and mailboxes**: noise now, Lua events next, with the order made explicit.
5. **Deterministic replay and the state hash trace**: the cheapest large multiplier on testing, bug reports and every refactor.
6. **Window and input plugins** (owner's choice; complete): split-screen readiness, scripted input and recording.
7. **Relationships**: vehicle parts, seats, hordes, shared data, with the first consumer.
8. **States** and the **timeline** (`pause`, `step`): client modes, `PauseEmpty`, the debug console.
9. **Networking** (section 16): the vanilla join first, the native mode as an extension.
10. Later and optional: history as a debug tool, rollback and prediction, secondary indices, transform interpolation, animation graph.

## 16. Networking: porting el's net plugin onto `pz-net`

> **Note (owner, 2026-11-07):** the owner's own networking plugin (the lightyear and replicon based stack described below) is not ported now. Step PNet in this tree is the vanilla backend only: the RakNet-compatible link, the login script and the vanilla content as systems (N1 and N2, built in section 39). The native modes, `NativeLink`, replication, prediction and QUIC (N3 on) stay a plan for later.

### 16.1 What el's stack is

Read: `plugins/simulation/networking/{core,transport,transport_quic,transport_udp,sync,replicon,authentication,modules/*}` and their tests.
Most of it is a port of upstream Rust crates (lightyear, bevy_replicon), as its `NOTICE` and `LICENSE-THIRD` say.

| Module | Source lines / tests+fuzz | Status | What it is |
|---|---|---|---|
| `core` | 4,314 / 1,682 | real | server and client plugins and states; connect, disconnect, protocol check (a protocol hash exchanged at connect, `ProtocolMismatch`), an auth method resource; message registry, message buffers and queues with a back-pressure queue; channels (`ServerChannel::{Updates, Mutations}`, `ClientChannel::MutationAcks`, `Channel::reliable()`/`unreliable()`); network tick; entity maps between server and client ids; compact entity ids, varint, bloom filter; client messages, server messages, triggers as events (the RPC form) |
| `transport` | 1,642 / 655 | real | a link per connection as a component: app queues (messages per channel) and raw queues (datagrams); packet header manager with acks and a bitfield; packet builder; fragmentation; **six channel modes** (unordered unreliable with acks, unordered unreliable, sequenced unreliable, unordered reliable, sequenced reliable, ordered reliable), send frequency, priority, RTT-based resend |
| `transport_udp` | 6 | **placeholder** | |
| `transport_quic` | 1,427 / 184 | real | QUIC through the vendored `picoquic` and `picotls` |
| `sync` | 769 / 378 | real | ping and pong with an EWMA estimator (clock and RTT) |
| `replicon` | 6,433 / 3,244 | real | the port of bevy_replicon: replication rules and registry per component (serialize, diff, write, remove), replicated archetype sets, **updates** (full) and **mutations** (diffs, acknowledged per client tick), visibility filters per client, priority maps, removal and despawn buffers, related entities (hierarchies replicated together), client receive |
| `modules/prediction` | 771 / 397 | real | prediction and rollback (15.1) |
| `modules/{replication, interpolation, interpolation_render, replication_deterministic, integrations/input, integrations/physics}`, `authentication` | 6 each | **placeholders** | |

Authority in el: server authoritative; clients receive replicated state and send messages, triggers and acknowledgements. Interest
management is the visibility filter. Replication is driven by the change flags of the ECS (`Added`/`Mutated`/`Removed`, component last-write
ticks), which is why cursors (4.8) are on the shortlist. The server and client are separate plugin sets over the same world type.

### 16.2 What `pz-net` is, and the mapping

`pz-net` (6,496 lines, pure state machines): `socket` (the UDP adapters), `transport` (`Connection`: the RakNet reliability layer, ordered,
reliable, split packets, delayed acks, NAK, pings, silence timeout; `ClientTransport`, `ServerTransport`: the offline handshake and one
`Connection` per client), `session` (`ClientSession`: the login script and the first seconds), `server` (`Server`, `ServerSession` with the
server half of the login, `ServerContent` seam, accounts), `replay_content` (recorded traffic as the stub's content). It speaks the original's
RakNet-based protocol ([raknet transport](../../spec/protocol/raknet-transport.md): 3,727 of 3,727 datagrams re-encode exactly) and a stock
client joined the stub for 60 seconds.

The key observation: **el's reliability lives in its own transport above raw datagrams; the vanilla protocol's reliability lives in RakNet's
layer, which `pz-net` already implements.** So the common seam is not "raw datagrams" but the **link**: per connection, message-level send and
receive per channel, plus connection events. The six channel modes are RakNet's reliability kinds (unreliable, unreliable sequenced,
reliable, reliable ordered, reliable sequenced, unreliable with ack receipt), so a channel configuration maps one to one.

| el part | In `pz-net` terms |
|---|---|
| `ComponentTransportLink` app queues | the `Link` trait: `send(channel, bytes)`, `recv()`, `rtt()`, state, connection events |
| `transport` (own reliability over raw datagrams) | **`NativeLink`**, backend B (new) |
| (nothing: RakNet is the reliability) | **`RakNetLink`**, backend A = the existing `transport::Connection` with `ClientTransport`/`ServerTransport`, unchanged inside |
| `core` connect, disconnect, protocol check, auth | `NetPlugin`'s connection systems; for vanilla the login script L1 to L12 of the login-handshake spec is the connect handling and the version check is the "incompatible protocol" reply |
| `sync` ping/pong, EWMA | native clock sync; vanilla keeps its measured pings and the clock sync every 10 s |
| `replicon` | native mode only |
| `prediction`, interpolation | native mode only |
| `transport_quic` | later, with `quinn` and `rustls` instead of picoquic and picotls |

### 16.3 Two modes behind one plugin

| | Vanilla-compatible | Native |
|---|---|---|
| Wire | the original's packets, ids and layouts from `spec/protocol` (`packet-ids.tsv`, the packet specs) | el's stack: own packets, channels, protocol hash |
| Link | `RakNetLink` | `NativeLink` over UDP (QUIC later) |
| Who simulates what | the original's ownership ([simulation ownership](../../spec/protocol/simulation-ownership.md)): a connected client simulates the zombies near it and reports its own position, which the server accepts unchecked; the server holds health and world items | server authoritative, clients predict their own player (replicon + prediction), interest management by visibility filters |
| Content | systems that read the net cursor and build the original's packets from the specs (the real `ServerContent`) | rule-driven component replication |
| Role | the baseline; every parity harness | an extension, off by default, free to be better than vanilla ([desync](../plans/desync.md)) |

Consequences. (1) The ownership rule is a **simulation** fact, not only a net one: in vanilla mode the server's zombie system skips zombies
that a client owns, which needs an `OwnedBy(player)` component and the system's `Without<OwnedBy>` filter; native mode has no owner, so the
server simulates them. (2) A server may accept both kinds of client. As soon as any vanilla client is connected the whole server follows
vanilla ownership, and native clients on the native transport then play with vanilla semantics (they gain the better encoding only);
that is the only consistent rule for mixed play. (3) Saves do not change: the world is the same. (4) The Lua net surface (`sendClientCommand`,
`sendServerCommand`, `isClient`, `isServer`, the server options) is the original's and is served identically in both modes; native-only
features live under a new namespace so no mod notices them. (5) Parity harnesses run vanilla mode; nothing in native mode may leak into it
(extension rule: crate behind a feature, off by default).

### 16.4 Credits and licences

From el's `networking/NOTICE`, `replicon/NOTICE`, `LICENSE-THIRD` and the licence files in those directories:

| Upstream | Where it is in el | Licence | Copyright lines to keep | Action |
|---|---|---|---|---|
| **lightyear** (cBournhonesque, `github.com/cBournhonesque/lightyear`, snapshot `8f059d85...`) | `networking/` except `replicon/` (core, transport, sync, modules) | dual Apache-2.0 or MIT as el's NOTICE states, "matching the upstream" (verify against upstream's licence files at that commit before release) | "Copyright (c) 2023-2026 cBournhonesque" | notices row; ship `LICENSE-APACHE` and `LICENSE-MIT` from el's `networking/`; header on every ported file |
| **bevy_replicon** (Hennadii Chernyshchyk, `github.com/simgine/bevy_replicon`, snapshot `7bc0241145c3...`) | `networking/replicon/` | dual Apache-2.0 or MIT, same statement | "Copyright (c) 2023-2026 Hennadii Chernyshchyk" | the same, from `replicon/LICENSE-*` |
| picoquic, picotls | `vendor/third` (QUIC) | BSD-style, per their repositories | theirs | **not ported** (a Rust QUIC would use `quinn` and `rustls`: add their rows when chosen) |
| gtl, xsimd, Tracy | vendored | their own | theirs | not ported |

El's notices also say that the upstream authors are granted a licence to the port and that eldritch's attribution is waived; that
concerns the upstream authors' use of el's port and does not remove our duty to keep **their** notices. Rules for the Rust port: each ported
file begins with a header naming the upstream project and authors, its licence (`MIT OR Apache-2.0`), and "ported to Rust from the
eldritch engine's C++ port of it"; `THIRD_PARTY_NOTICES.md` gets one row per upstream with the URL, the commit, the licence and the
copyright line; the two licence texts go into a notices folder of `pz-net` (the project is private, so nothing is distributed yet, but the
files are right from the first commit). Files of el's net stack whose origin is not stated in a header (`bloom_filter`, `varint`, `swar`,
`compact_entity`, `backpressure_queue`) are checked one by one before the port: either they carry a credit, or they are the owner's own.
Outside el's net directory, el's own code is the owner's and needs no notice.

### 16.5 Order and gates

In the new tree net is step PNet of 12.4: it lands **after the Lua and persistence plugins exist (PL, PP) and the vanilla join works end to end with real
content** (roadmap step 7.2: `ServerContent` backed by the sim, not the replay stub). The native stack (N3 onward) is **an extension after the cutover** (owner, 2026-11-06); N1 and N2, the vanilla-compatible mode, are part of the port.

| Slice | Work | Gate | Sessions |
|---|---|---|---|
| N1 | `NetPlugin` shell taking over today's `pz-net` transport and sessions: pump systems (receive at `Start`, send at `End`), sessions as components, the `Link` trait with `RakNetLink` as backend A; nothing else changes | `cargo test -p pz-net` (7 test files: handshake, lossy link, replay session and transport, server link, server session and transport); `net_stub_bot`, `net_stub_client` (the stock client joins the stub for 60 s); `net_session`, `protocol_codec` | 2 |
| N2 | The vanilla content as systems: the net cursor to the original's packets (players, zombies owned by clients, health, items) from the specs; `OwnedBy`; the stub's replay content stays as a test | the same, plus the specs' per-packet cases; a stock client joins a world with sim content | 4 to 6 |
| N3 | Native core: `core`, `transport`, `sync` ported (about 6,700 C++ lines, about 2,500 to 3,500 Rust), `NativeLink` over UDP; el's tests (1,682 + 655 + 378 lines) ported | ported cases; two `pz-net` processes exchange messages on all six channel modes under a lossy link test (the existing `lossy_link` style) | 4 to 5 |
| N4 | `replicon` ported (6,433 C++ lines, about 3,000 to 4,000 Rust) on the change cursors; 3,244 lines of tests | ported cases; replicated world equal on both sides (state hash) | 4 to 6 |
| N5 | Prediction and interpolation (771 lines, plus the placeholders' scope) | ported cases; rollback equals re-simulation (hash) | 2 to 3 |
| N6 | QUIC with `quinn`, optional | ported cases | 2 to 3 |

A fuzz target for the native packet decoders is added with N3, as el has (`core/fuzz`, `transport/fuzz`, `replicon/fuzz`, `sync/fuzz`).

## 17. Single-purpose systems and typed handoff

Owner rule and idea (2026-11-06): **every system does exactly one thing**, as a global rule and not only where data is handed on; and systems
**return** values, which the scheduler passes as inputs to other systems. He could not do the second cleanly in C++ and never added it; Rust makes it
possible. The scheduler may get larger for it; it must not become much slower than one system doing everything. This section states the rule,
designs the handoff, and checks both against determinism, parity, cost and modding. The core must not make it impossible (slots in the plan, `In`
and output types in `SystemParam`).

### 17.0 The rule, and what it buys

A system does one thing when it can be described without "and": it applies one rule of a spec, or makes one transformation from its inputs to
its output. A rule of the original that has several clauses is several systems in the order the spec states. What it buys:

- **Modding.** To change a rule a mod replaces or extends one system, or inserts one on an edge (17.6); it never has to copy a 400-line function to
  change one number or one clause.
- **Maintenance.** One system is one spec rule, one name (`domain.rule`), one unit test, one harness section. A parity failure names the system
  (17.5). A system is read in a minute.
- **Lifecycles.** The resources a system uses, its `Local` state and its `init`/`cleanup` are small and declared. Switching a rule off is one
  condition on one system. A plugin's cleanup order is the reverse of its build order.
- **Dependencies.** A plugin's dependency list is the sum of what its small systems declare; the plan, the graph dump and the golden graph make every
  dependency visible and reviewed.

The cost to watch, measured by 11.5 before the rule is declared closed: a call and a parameter fetch per system per tick (target at most 50 to 100 ns;
500 systems would be 25 to 50 us, 0.3% of a 16.7 ms tick), the handoff of a value between systems (17.4), and a larger plan (built once at startup,
printed and diffed in CI, not rebuilt per tick). The escape valve, if a hot path ever exceeds its budget with the rule applied, is a **fused system
generated from the same single-purpose functions** by the planner (17.4), never a hand-merged system.

### 17.1 Prior art: what to take, what not

| Source | What it does | Take | Leave |
|---|---|---|---|
| Bevy system piping (`a.pipe(b)`, `In<T>`), and one-shot systems with input and output | A system returns a value; the next takes `In<T>`; the pair runs as one system | the `In<T>` spelling and the idea that a piped chain is one scheduling unit | piping is explicit and pairwise: one producer, one consumer, composed by hand; no fan-out, fan-in, ordering by type or skipping |
| Bevy `SystemParam` and `Local` | Custom parameter types describe their own access | the `SystemParam` trait of 4.3 (already the base of this design) | |
| `specs` and `shred` (`Read`, `Write`), `legion` schedules, Unity DOTS (`SystemBase.Dependency`, `JobHandle`, read-only containers) | The scheduler derives dependencies from declared access to data | the conflict-derived edges of 5.2 | DOTS safety handles that detect races at run time; here the plan proves them before the first tick |
| Render and frame graphs (Frostbite FrameGraph and its descendants) | Passes declare the resources they produce and consume; the graph derives order, lifetimes and barriers, and prunes passes with no consumer | **the closest model**: producer and consumer declared by type, graph built once, cycle and missing-producer errors at build, pruning of dead chains, buffer reuse | |
| Task-graph schedulers (Taskflow, Unreal's task graph with prerequisites, Intel TBB flow graph) | Tasks with explicit prerequisites; futures carry values | the graph as data that can be dumped and tested | dynamic task spawning per frame, futures, blocking waits: they would make order depend on timing |

### 17.2 The model

```rust
fn perceive_sight(players: In<Players>, zombies: Query<(&Position, &Facing, &ZombieStats, &Mind)>, world: Res<Terrain>) -> SightNotices { ... }
fn decide_target(sight: In<SightNotices>, heard: In<HearingResponses>) -> GoalChanges { ... }
fn apply_goals(goals: InTake<GoalChanges>, mut minds: Query<&mut Mind>) { ... }
```

- **Output.** A system that returns `T: Handoff` fills a typed slot, one per `(T, port)`, owned by the plan and alive for the tick. `Handoff` is
  `Default + Send + Sync + 'static` with `fn clear(&mut self)` and `fn is_empty(&self) -> bool`. To avoid per-tick allocation a system may
  instead take `Out<T>`, a `&mut T` already cleared, and fill it; both look the same to consumers. After warm-up the slot's buffers keep their
  capacity (the same rule as the reusable search buffers of `PathFinder`). A system may return a tuple `(A, B)`: two slots, ports by position.
  `Option<T>` is an optional output (an empty slot).
- **Input modes.** `In<T>` shared borrow, any number of consumers, they may run in parallel; `InMut<T>` exclusive borrow, to transform in
  place ("take T, return T"); `InTake<T>` moves the value out, leaving the empty default; at most one taker. `Option<In<T>>` is for a producer
  that may not be registered; `InAll<T>` is fan-in over several producers.
- **Edges.** A producer precedes every consumer of its slot: a **data edge**, stronger than registration order. Access conflicts add the
  edges of 5.2. Consumers on the same slot are ordered by mode and R: readers of one version run in parallel; a mutator or a taker runs after
  the readers that precede it in R and before the readers that follow it, so every consumer sees "the value as the previous writer left it".
  That is the same read and write conflict rule as for components, applied to the slot, with no new concept.
- **Plan-time checks** (errors at startup, naming the systems and the type): a consumer without a producer; two producers of one slot without
  distinct **ports** (`Out<T, SightPort>`) or an `InAll<T>` consumer; two takers; a cycle of data and explicit edges (the cycle is printed
  as a list of system names); two systems that disagree on the stage order (a consumer in an earlier stage than its producer).
- **Fan-out.** Several consumers borrow the output during the stage; a taker runs after all of its borrowers, by the rule above.
- **Fan-in.** `InAll<T>` yields the outputs of all producers of `T` **in R order**, concatenated or as a slice of slices. This is the
  deterministic merge; no order depends on which producer finished first.
- **Skipping.** A consumer registered `.skip_if_empty::<T>()` is not run when its input slot `is_empty()`; the check happens on the thread
  that finished the producer, in the fused chain, with no wake-up. Its own outputs are then marked empty without running it, so a dead chain
  (no sounds, so no hearing responses, so no goal changes, so no route requests) costs a flag check per system. Skipping is opt-in per consumer,
  because "empty input, nothing to do" is a rule of the system, not of the type.
- **Slot lifetime.** A slot lives from its producer's run to the end of the tick (cleared at the `End` boundary), so a consumer in a later
  stage of the same tick can read it. A slot never survives into the next tick.

### 17.3 Which mechanism carries what

| Mechanism | Carries | Lifetime | Visible when | Use it for |
|---|---|---|---|---|
| **Return handoff** (slot) | a value computed this tick by one system and needed by others this tick | to the end of the tick | at once, to the consumers after the producer | notices, decisions, requests, lists of moves: the steps of one rule chain; no structural change, no flush |
| **Components** | persistent per-entity state | until changed or the entity dies | after the stage's boundary if written through `Commands`; at once through a query `&mut` in the same stage | positions, `Mind`, health, anything saved or replicated, anything read next tick |
| **Resources** | persistent global or shared state | the run | at once through `ResMut` for later systems in R | `PathService` and its queue, the clock, caches, tunables |
| **Events and mailboxes** | a message that other stages, other ticks, Lua, net or audio observe | events: two boundaries with a cursor per reader; mailbox: until taken | after the boundary | sound posted by anything, "zombie died" for Lua, a request answered three ticks later |

Structural changes (spawn, despawn, insert, remove) still go through `Commands` and apply at the boundary; handoff does not replace them,
it removes the *use of a component or command as a courier*. A handoff may carry the data a `Commands` call is built from.

### 17.4 Performance: chain fusion

The planner builds the graph of tasks, and **fuses every chain** (a system whose only successor, through data or conflict edges, is the next one,
and that has no other predecessor) into a single task, run as consecutive calls on one thread. Within a chain there is no barrier, no queue and
no wake-up. Waves (5.3) are computed over tasks. Under the serial executor a whole stage is one chain anyway, so fusion matters when
parallelism is on: without it a chain of k systems takes k waves and k - 1 barriers; with it one task. So **one thing per system costs nothing in
synchronisation**; what is left is the cost of each hop: a call through a function pointer (target at most 50 ns per system), the slot access
(an uncontended `RwLock`, about 20 ns), and the memory traffic of the value.

The last cost matters for per-entity passes. Four single-purpose passes over 5,000 zombies that hand per-entity records to each other would write and
read four arrays (5,000 records of 16 to 32 bytes is 80 to 160 KB, in L2); at a few nanoseconds per entity per hop that is about 30 us against 280 us for the
whole step in the spike's heavy kernel (about 10%). So per-entity systems are not run as whole-set loops one after another. They are written as **kernels**:
a system over a query that processes a **batch of rows** (`fn(rows: Batch<Item>, ...) -> BatchOut<R>`), and the planner **fuses consecutive kernels over the same
entity set** (same query shape and filter, each consuming only the previous kernels' per-row records) into one **batched pipeline**: for each batch of 128
to 256 rows, run kernel 1 over the batch, then kernel 2, and so on. The per-row records live in a small per-batch scratch (`BatchSlot<T>`, reused, no
allocation, L1 resident), so the data never makes a round trip to main memory, and the indirect call is per batch per kernel (about once per 128 to 256 rows),
not per entity. Parallelism is then over batches (`par_batches`, 5.6), results merged in batch order. A kernel that needs a whole-set result of the one
before it (a minimum over all zombies, a count) is not fused with it and runs after it; that is a real dependency, not a cost of the rule.

> **Every system does one thing. The planner, not the author, merges the loops:** consecutive kernels over one entity set run as one batched pass,
> consecutive systems on a chain run as one task, and a dead chain is skipped. The author never merges two rules by hand to save time.

`step_zombie` today is such a chain written by hand: it calls the sight, hearing, reaction and follow functions in the order of the rules for one zombie. In
the new tree those functions become the kernels. The target is a batched pipeline within 10% of the merged `step_zombie` at 5,000 zombies (11.5); the
batch size is the tuning knob; if the target is missed the finding goes to the owner before the rule is relaxed anywhere.

### 17.5 Determinism and parity

The data-flow graph **is** the documented order of the phase. Each system registration carries the ledger or spec ids it implements
(`.spec(&["sim.noise.hearing.N3", "N9"])`) and each data edge is therefore traceable to a rule. Three facilities:

1. **Graph dump.** `cargo run -p pz-sim --example plan -- <stage>` prints stages, systems, the type on every data edge, conflict edges,
   fused chains, the specs, and the executors' waves.
2. **Golden graph.** The dump of every stage is stored in `tests/plans/<plugin>.plan`; a test fails when the graph differs from the stored file,
   with the diff as the message. A change in order is then a visible, reviewed change (updated with an explicit environment variable), never
   an accident of registration.
3. **Handoff trace.** The determinism harness (section 10, item 3) can hash or dump every slot after its producer runs; two builds or two thread counts that
   disagree show the **first slot that differs**, which names the system whose rule changed.

Parity failures localise because the checkers are per section: a differing sight cell points at `perceive_sight`, a differing worth law at
`perceive_hearing`, a differing reaction distribution at the decision system, a differing route at `follow_routes`.

### 17.6 Modding on a handoff edge

A mod (a first-party or approved plugin, section 13) can insert a system on an edge: take `T`, return `T`, with ordering labels:
`app.add_system(Stage::Zombies, boost_hearing.in_set(ZombieSet::AfterHear).before(ZombieSet::Decide))` where `boost_hearing(heard: InMut<HearingResponses>)`
edits in place. Several mods on one edge are allowed if all use `InMut` and are ordered (by label, then explicit priority, then plugin
order); the plan prints the resulting order. **Replacing** a system (`replace_system(label, new)`) is allowed once per label; a second
replacement is an error naming both plugins and the label. A mod that adds a producer for a slot that already has one gets "two producers of
`HearingResponses`: `zombies::perceive_hearing` and `mymod::my_hearing`; replace the first or give one a port". Lua hooks are edges only
between stages (boundary hook points); a Lua hook inside a fused chain would be an exclusive system that splits the chain in two, so it is
not offered in the first version.

### 17.7 Worked example: the zombie system, split

Today `ZombieSystem::update` (`crates/zombies/src/system.rs`, 186 lines) runs four passes and calls `step_zombie` (`step.rs`, 473 lines), which
uses `sight.rs`, `hearing.rs`, `reaction.rs`, `route.rs` and `crossing.rs`. The fine cut, the one the owner described, with the harness
section each system answers to (`zombie_senses`: `compare.py`, `tests/oracle/sim/check_noise.py`, `check_motion.py`; `nav_paths` for the
service):

| # | System (one thing) | Takes | Returns | Spec and harness |
|---|---|---|---|---|
| 1 | `collect_players` | `Query<(&Position), With<PlayerKind>>` | `Players` | targets are players; case `motion.sight` |
| 2 | `take_sounds` | `MailboxTake<Sound>` | `Sounds` | noise N1, N9 (a zombie's own sound draws none); `check_noise.py` |
| 3 | `collect_route_answers` | `ResMut<PathService>` | `RouteAnswers` | navigation N2 (three updates), N15; `nav_paths` |
| 4 | `perceive_sight` | `In<Players>`, zombies (free ones), `Res<Terrain>` | `SightNotices` | sight S1 to S8 (cone 115 degrees, share by distance, the 11% residue); sight cells at 5 sigma |
| 5 | `perceive_hearing` | `In<Sounds>`, zombies (free ones) | `HearingResponses` | hearing N3 to N9 (worth law, places, 3 squares per level); `check_noise.py` |
| 6 | `decide_goal` | `In<SightNotices>`, `In<HearingResponses>`, `In<RouteAnswers>` | `GoalChanges` | reaction draw N5 (0 to 0.8 s then 2.1 to 3.75 s), N8 the spot; the reaction two-sample test |
| 7 | `plan_routes` | `In<GoalChanges>`, zombies in `Walking` | `RouteRequests` | navigation N16, N22 (ask again at corners), 1.45 s repeat; probe numbers vs spec |
| 8 | `follow_routes` | `In<RouteAnswers>`, zombies, `Res<Terrain>` | `Moves`, `Crossings` | N16 to N22: speed, corners, doors N17, windows N18, fences N19, walls N20; speed rows `sim.zombies.speed.002` |
| 9 | `apply_moves` | `InTake<Moves>`, `Query<(&mut Position, &mut Facing)>` | | writes; dirty marks |
| 10 | `submit_route_requests` | `InTake<RouteRequests>`, `ResMut<PathService>` | | the path service asks at once (nav.md section 5) |
| 11 | `post_zombie_sounds` | `InTake<SoundsMade>`, `MailboxPost<Sound>` | | N9: heard by the next Zombies phase |

Systems 4 to 6 and 8 are per-entity kernels over the same set of free or walking zombies; the planner fuses 4, 5 and 6 into one batched pipeline
(sight and hearing read the same rows and hand their notices to the decision on the batch scratch) and 8 into the next, with 7 and 9 to 11 working on
the small global lists. Parity localises by system: the checker sections above name the system whose rule moved. The same eleven systems with fusion
switched off are the **test configuration**: they must produce the same state hash on the same scenario, which is both the proof of the split and the
many-tiny-systems benchmark. The cross-tick parts (`Mind.pending`, the path service queue) are components and a resource: mechanisms 2 and 3, not
handoff.

### 17.8 Benchmarks and the prototype

- **Many tiny systems against one merged function** (added to 11.3 as 11.5): chains of 1, 4, 16, 64 empty systems and of systems doing 100 ns,
  1 us and 10 us, as (i) one merged function, (ii) separate systems on the serial executor, (iii) separate systems on waves without fusion,
  (iv) with chain fusion, at 1, 2 and 8 threads, with a handoff of a `Vec` of 0, 100 and 5,000 small records. Gates: the fused chain costs at
  most 50 ns per system over the merged function at 1 thread; the eleven-system zombie chain with batch fusion costs at most 10% more than the
  merged step for 5,000 zombies, and the same chain unfused is reported beside it; 500 empty single-purpose systems cost at most 100 us a tick at 1
  thread. A miss is reported to the owner with the numbers before any rule is relaxed.
- **Skipping:** a dead chain (empty first slot) of 11 systems costs at most 0.5 us per tick.
- **Prototype (in the spike SP, 150 to 250 lines):** `fn(In<A>) -> B` chains with `TypeId`-keyed slots held as typed `Arc<RwLock<T>>` in the
  system state; a diamond (fan-out then fan-in); a taker; a cycle and a two-producer error; then the eleven-system zombie chain with the real
  `step_zombie` and the hash trace compared with the merged system.

### 17.9 Open Rust questions

1. **Borrowed handoffs across threads.** Slots are `RwLock<T>` (safe, no `unsafe`), `In<T>` holds a read guard for the system's run. A guard
   across a fused chain is not needed: each system takes and drops its own. Cost about 20 ns per access; measure against an `UnsafeCell` in the
   storage-only `unsafe` module (not allowed outside storage, so only if the lock shows in the benchmark and the owner extends the exception).
2. **Heterogeneous slots.** `Vec<Box<dyn Any + Send + Sync>>` indexed by a dense `SlotId` is opened once at `init`; the typed `Arc<RwLock<T>>` is
   kept in the system's state, so no downcast on the hot path.
3. **Compile-time or run-time graph.** Run time, at startup, because plugins compose it; the type errors (no producer, two producers, cycle) are
   startup errors that a plugin-in-isolation test (12.8 line 9) and the golden graph catch in CI. A macro could check one plugin's own pairs at
   compile time; not needed.
4. **Ergonomics.** `IntoSystem` for `FnMut(P1..Pn) -> R` with `R: SystemOutput` (unit, `T: Handoff`, `Option<T>`, tuples), the system name taken from the
   function path (`domain::rule`, which becomes the profiler name), `.spec(..)`, `.skip_if_empty::<T>()` as methods. Up to 16 parameters by macro, as
   Bevy does.
5. **Per-entity records.** A stage-stable row index (`PerEntity<T>`: records aligned to the query's iteration order, checked in debug builds that
   producer and consumer iterated the same entities) against `(Handle, T)` pairs sorted by entity: the first is faster, the second is safer. The
   spike measures both.
6. **Output by return or by `Out<T>`.** Returning is the cleaner API; reuse needs `Out<T>`. The spike measures the allocation cost of returning a
   fresh `Vec` per tick (one allocation per system per tick, about 50 to 100 ns) against the reused buffer, to see whether plain returns are enough.
7. **Interaction with `par_batches`.** A parallel per-entity system returns one `Vec` per batch merged in batch order into its slot; the batch size
   rule (at least 4 batches per thread) and the entity-order guarantee of 5.2 stay.

## 18. Provenance, licensing and extractability (owner, 2026-11-06)

- **What it is.** The core of the new tree is explicitly a **port of the author's own C++ engine (eldritch engine, `el`) to Rust**:
  pzr is architected on it, and pzr is also a test of the engine's core ideas (whether its promises hold in a real game). It is not
  a clean-room work against someone else's code; it is the author's own code, ported. The clean-room rules about the game (no
  decompiled source, no game material) are unchanged and apply to everything that describes the game's behaviour.
- **Where it must be said.** In `THIRD_PARTY_NOTICES.md` (section 'The ECS core: a port of the author's own engine'), in the README
  of `crates1/core`, in a header comment in each ported file ('Rust port of eldritch engine (C++), by its author; source-available under BUSL-1.1 with the project grant'), and
  in the plugin's status section. The agent that builds the core adds these in the first commit of the core and checks them with a
  script (`tools/check_licences.py`: every `.rs` file in an engine-port directory has the header).
- **Licensing (superseded 2026-11-06, corrected 2026-11-07: the Rust port is source-available under the Business Source License 1.1, official text unmodified, with one Additional Use Grant that only adds permission; not Apache-2.0; docs/legal-notes.md 'Licence of
  the Rust engine port'). The licence is by directory:** `crates1/core/LICENSE` and `spikes/ecs-core/LICENSE` hold the text (parameters open: `docs/plans/licence-todo.md`; optional questions: `docs/plans/licence-questions.md`),
  `tools/licence_dirs.tsv` lists which directory is an engine port, pzr game code or third-party (`crates1/DIRECTORIES.md`, `crates1/THIRD_PARTY_EXCLUSIONS.md`), and `python3 tools/check_licences.py` is the gate (headers, LICENSE
  files against the stored official text, the grant sentence, no Apache-2.0 claim about the port, every directory classified; run it with `cargo xtask check-tree` and `check-silence` before a K step is closed). el's own files carry Apache-2.0 (`LICENSE`, `NOTICE`: 'Copyright 2026 eldritch engine contributors'); the port's file headers say
  'Rust port of eldritch engine (C++) by its author; licensed under the Business Source License 1.1 with the project grant (see LICENSE)'. The pzr port keeps el's
  notice. Parts that come from lightyear and replicon keep their MIT/Apache-2.0 notices and credits (el's `NOTICE` and
  `LICENSE-THIRD` list them, including the SDL3 layer). Nothing under `crates1/` may use a component whose licence is not listed
  in `THIRD_PARTY_NOTICES.md`.
- **Extractability.** The author plans to release the engine as a project of its own, and is writing a language and porting the
  engine to it. So: the core and the engine-level plugins contain no pzr-specific game code and no dependency on `pz-*` game
  crates; pzr-specific code (renderer, game plugins, rules) lives in plugins outside the core. A check (`cargo xtask check-deps`
  rule for `crates1/core` and `crates1/plugins/core`) enforces that the core depends on nothing from the game.

## 19. Spike results (SP)

Role: implementer (Track C), 2026-11-06. Code: `spikes/ecs-core/` (its own Cargo package, throwaway; not under `crates/` or `crates1/`). Every file derived from
el carries the header "Rust port of eldritch engine (C++) by its author, Apache-2.0". Raw outputs: `spikes/ecs-core/results/2026-11-06/` (three runs of each
benchmark, `miri.txt`); the three-run tables are made by `spikes/ecs-core/summarise.py`; `spikes/ecs-core/run-bench.sh` repeats the runs.

**What was built.** (A) `src/store/`, 2,525 lines without tests (rustfmt, tabs, 100 columns): entity ids with generations and reservation, archetypes of paged columns (one allocation per
page, 64 KiB target), an add and remove edge graph, swap-and-pop, typed bundles, `CommandBuffer` (arena and function pointers, `Send`), queries with
`&T`, `&mut T`, `Option`, `Has`, `With`, `Without`, `Or`, `Added`, `Mutated`, `Removed`, runtime column flags, chunks and disjoint batches for parallel work,
two readers of per-row change masks. (B) `src/sched/`, 2,111 lines without tests (2,863 with the zombie scenario and the synthetic schedules): access from parameter types (`Res`, `ResMut`, `Query`, `Commands`,
`Local`, `In`, `InMut`, `InTake`, `Out`), function systems up to 8 parameters, plugins with dependencies registering into named stages, sets,
stage conditions, the single planner and the federated graph (shared final phase), chain fusion by transitive reduction, waves, `Executor` (serial,
rayon), the boundary in order R, plan-time errors (missing producer, two producers, producer in a later stage, ordering cycle, missing resource).
(C) `src/bin/bench_store.rs` (the entity-store spike's own components, kernels and timing harness through `#[path]`, so nothing is written twice) and
`src/bin/bench_sched.rs`. 76 tests: 54 for the store (behaviour of el's storage-facing core cases: entity and component, direct and deferred, queries,
change filters, plus the archetype tests: graph transitions, moves keep values, swap-and-pop, pages), 22 for the scheduler. **The store is a partial port**: the table in 19.0 lists every capability of el's storage interface and backend, what is ported and why the rest is not; every verdict below holds *for the ported subset* only.

**Machine and honesty.** Load average 15.0 to 16.8 throughout (research agents, a desktop session); no stock server or client was running (`pgrep` 0 at the
start and end of every run); so **no number below is from a quiet machine**. Three runs each, medians of the three medians; the spread column of the raw
tables is (max - min) / median. The same-day rerun of the L0 baseline (the entity-store spike's own binary): heavy kernel 266.8 us against 281.7 in the freeze,
deferred toggles at 5% 50.5 against 54.0, `DirtySet` 10.2 against 10.7: within 6%, as the freeze page said the machine drifts. The kernels are the spike's
synthetic ones (light: two multiply-adds; heavy: 54 ns), not `step_zombie`.

### 19.0 Scope of the ported store versus el's backend

The numbers of this section are for a **partial port** and must not be read as a verdict on el's backend as a whole. Status: **ported** (behaviour and tests), **partly** (a simpler form), **not ported**.
Reasons: **TB** time box; **ND** not needed for the decision (the feature is in a layer above the store in this design, or unused by pzr); **K1** needed for the core if the port were ever chosen.

| Capability of el (interface `IWorldStorageBackend` and `backend_archetype`) | Status | Reason |
|---|---|---|
| Entity ids with index and generation, reuse of freed indices, `entity_is_alive`, capacity growth | ported (`contains`, `Entity`, tests: reuse, 2,000 entities, stale handles) | |
| Entity create with no components | partly (an entity with none arises by removing the last one; no public create) | ND |
| Spawn with components, single, direct and deferred (`entity_spawn_*`) | ported (typed bundles up to 10, `CommandBuffer::spawn`, reserved handles) | |
| Spawn of `count` entities from one definition (`spawn` with count) | not ported (a loop of spawns) | ND |
| Spawn with a parent, recursive spawn of children | not ported | ND: relationships belong to the layer above (4.9); K1 if the port were chosen |
| Delete, bulk delete, deferred delete | ported (bulk is a loop); recursive delete of children not ported | as above |
| Clone entity, clone hierarchy | not ported | ND: needs `Clone` on components; no use in pzr yet |
| Find entities by component set (`entity_find_*`) | partly (a query does it; no helper) | ND |
| Parent, children, `is_child_of`, traversal | not ported | K1 if chosen (the relationship benchmark, 11.2 (h), needs it) |
| Secondary index by field value (`entity_indices_get`) | not ported | ND: pzr indexes by square and chunk (2.2) |
| `component_has` single and set, typed get | ported (`has`, `get` with column flag, `get_mut`) | |
| Get a component as of a past tick (`WorldTick` argument), `component_get_raw` by id | not ported | ND (history); raw ids are not needed in Rust |
| Add one component (direct, deferred): move to the next archetype, overwrite when present | ported (`insert`, edge graph, swap-and-pop) | |
| Add several components at once (one move), bulk add to a list of entities | not ported (N moves; a loop) | TB; K1 if chosen (`insert_bundle`) |
| Remove one component, remove several, bulk remove | one ported (`remove` returns the value, `remove_dyn`, deferred); several and bulk not | as above |
| Explicit mutation marking, direct and deferred | ported (`mark_mutated`, deferred op) | |
| Change masks: `Added`, `Mutated`, `Removed`, `Or` of them, two readers (fixed and render), cycle per reader | ported (per-page bit masks; `Removed` as a generation table) | |
| Per-column and per-page last-write ticks (change skipping) | not ported | ND |
| Dependency validation between components (`component_validate_dependencies`) | not ported | ND (unused) |
| Component registry, `component_is_registered`, `construct_raw`, `get_all_raw` (reflection) | partly (dense registry by `TypeId`; no reflection) | ND (8.1: reflection not ported) |
| Queries with access flags: compile, iterate chunks, query info; `With`, `Without`, `Option`, `Or`, `Readonly` | ported (`QueryState`, `QueryBorrow`, `Chunk`, `QueryAccess`, per-column runtime flags; `Readonly` is `&T`) | |
| `Foreign`, `Related`, `ForeignLocal` queries (gather across a relationship or a resource) | not ported | ND (relationships, 4.9) |
| Query prefetch of static queries | not ported (a `QueryState` caches its matches) | ND |
| Archetype graph with compiled edge plans (copy operations by kind of component), composite transitions | partly (add and remove edges with a column copy list; no compiled plan, Rust moves are `memcpy`; no composite cache) | ND |
| Pages sized by target bytes, entity array, swap-and-pop, hot page | ported (64 KiB target, 64 to 4,096 rows, pages kept dense by filling holes from the archetype's last row) | |
| Pages by hierarchical depth and NUMA node, `archetype_change_entity_depth` | not ported | ND |
| Archetype cleanup (empty archetypes removed, pages freed) | partly (empty pages are freed; archetypes are never removed) | TB: matters for long runs with many tag combinations |
| `defrag` | not needed in this layout (no holes) | |
| Entity timeline (location records with start and end ticks) | not ported (one current location per entity) | ND (history) |
| History: shadow history per component with a depth, capture, read at a tick, prune (`history.hpp`, `archetype_historical.hpp`: about 1,300 lines) | not ported | ND: debug tool only (10 item 5) |
| Fused components (presence mask instead of an archetype move) | not ported. **Restricted: zero-sized tags only, declared up front, never data components** (owner rule, 2026-11-06) | TB; K1 only if the port is reconsidered. This is the capability aimed at the tag-toggle group (c) |
| Ghost rows (sparse lifecycle: delete clears a liveness bit, spawn recycles) | not ported; **not covered by the owner's two rules**: in el it is an automatic promotion, so if it were kept it would be declared up front like fusion | ND: spawn and despawn churn measured fine (2% a tick, 19.2 (d)) |
| Automatic churn-driven fusion (el's JIT promotion by heat telemetry, lazy migration of entities, resurrection after a migration) | not ported. **Debug diagnostic only, never a runtime feature** (owner rule, 2026-11-06). In el the backend fuses an archetype by itself when one component's add, remove and change traffic within a second of game ticks passes a threshold and most of it is churn; in production that makes the storage layout, the iteration order and the timing depend on the load history (against determinism and parity) and hides cost cliffs. Release builds never fuse automatically. Debug builds run the same detector as a diagnostic that names the component and the churn rate and tells the developer to tag it by hand (zero-sized tags only) or restructure. Everything is registered and tagged up front; a type nobody declared is an error when the plan is built in release | nothing to port as a feature; the diagnostic and the plan-time check are K2 |
| `archetype.cpp` tests (id hash, find or create, transitions, add and move entity, matching, target after change, cleanup) | the observable behaviour ported as store tests (transitions reused, moves keep values, swap-and-pop, matching by queries, page freeing); the internal functions (hash id, `archetype_add_entity_to` with maps) have no counterpart | |
| `ecs_core_suite.cpp` (the core suite on this backend, with a tiny-capacity factory) | about 45 behaviours of the storage and query cases ported (the list in "What was built"); the scheduler and plugin cases (about 120) are the scheduler's tests here | |

**Rows of the benchmarks that the missing parts change.**
- *Structural changes (c, d) and memory (k):* history capture, relationship bookkeeping (parent and children lists, recursive delete) and the timeline records would add cost to every spawn, despawn, add and remove for the entities that use them, and bytes per entity; the spike measures none of it,
  so its 12 to 32% penalty on inline moves and its 69% memory penalty are lower bounds for a full backend.
- *Fused components* (zero-sized tags only, by the owner's rule) would make the tag-toggle rows (c) faster than the spike's port (el's claim is a bit flip); this is the one omission that could change the storage-bound verdict, and it is the one `hecs` can answer with a hand-written equivalent
  (the `TagBits` row of the entity-store spike: 9.3 us at 5% against 31.8 inline). A fused archetype adds a presence-mask test to iteration of the archetypes that use it (rows (a), (b) are for plain archetypes only). Ghost rows would touch the spawn and despawn rows (d) the same way.
  **No row of the spike depends on fusion, ghost rows or JIT**: the port has none of them, and neither has `hecs`; the dependence is the other way round, group (c) is where a fused tag would show.
- *Handle lookup (e):* el's timeline adds an indirection (head record, then record); the spike's 20 to 26% advantage would shrink.
- *Change reporting (g):* per-column last-write ticks (change skipping) are not built; `DirtySet` is the comparison.
- *Not affected:* iteration and parallel batches (a, b) on plain archetypes, which is where the spike and `hecs` are equal on heavy kernels.

**How el's fused and JIT tests change under the owner's rules** (`fused_archetypes.cpp` 6 cases, `fused_stress.cpp` 1, `jit_resurrection.cpp` 1; none ported here):

| el case | Under the rules |
|---|---|
| fused toggle intercepts the mutation and flips the presence mask without moving the entity's memory (`fused_archetypes`) | **keep as a behaviour test**, for a zero-sized tag only: toggling does not move the row, `Added` and `Removed` still fire, queries see the tag |
| fused toggle preserves the data of non-fused columns (`fused_archetypes`) | **keep** (the other components of the entity are untouched) |
| queries, lifetimes and chunk states equal with and without promotion (`fused_stress`) | **keep as a differential test**: a world whose tags are declared fused up front answers every query exactly as the same world with plain tags, under random spawn, despawn, toggle and structural moves; the "promotion" half goes (nothing is promoted at run time) |
| a fused component is not resurrected by a structural migration (`jit_resurrection`) | **keep the behaviour half** (a tag that was removed stays removed after the entity moves, nothing re-creates it); the half that depends on automatic fusion becomes the release-build test below |
| structural telemetry records heat per add and remove (`fused_archetypes`) | **debug-diagnostic test**: in a debug build the detector counts adds, removes and changes per component per second of ticks, and past the threshold reports the component and the rate (and the advice: tag it by hand or restructure); the release build has no detector |
| automated promotion under heat, lazy migration of entities (`fused_archetypes`) | **dropped as behaviour**; replaced by three tests: (a) debug: a component past the threshold produces the diagnostic and the layout does not change; (b) release: the same traffic changes nothing (the layout and the iteration order are equal before and after); (c) an undeclared component or tag fails the plan build in release (an error naming the system and the type) and panics loudly in debug, with no repair |
| promotion to sparse lifecycle under churn, and ghost rows that avoid swap-and-pop (`fused_archetypes`) | **dropped** with ghost rows (the automatic promotion is the JIT path; ghost rows themselves are not covered by the rules; revisit only if churn is ever measured to matter) |

The spike's own code follows neither rule yet: the registering constructor of a query state, `insert` and the bundles register a type on first use, and nothing detects churn. K1 (core, with `hecs`) follows the rules from the start: plugins declare
their components and tags in `build`, and a system parameter, a command or a bundle that names a type nobody declared is an error when the plan is built in release and a loud panic in debug; the churn detector is a debug-only
diagnostic that never changes the layout. That is a registry check and a counter in K2's plan build and boundary, whichever store is underneath.

**What K1 must benchmark again if the port is ever to be reconsidered** (complete-feature comparison, the same workloads and the same day): the full backend against `hecs` plus the equivalents hand-written on `hecs` in the layers the design already has: change tracking (`DirtySet` and cursors, 4.8, the (g) row),
relationships (parents and children as components with a despawn hook, 4.9; row (h): children of 10,000 parents, passengers), history (a debug ring of snapshots, 10 item 5, with history on and off), hot tags as bits in one component (the `TagBits` row) against fused zero-sized tags, spawn and despawn churn against ghost rows if they are ever kept, memory per entity with
timeline, history and masks, handle lookup through the timeline, and the determinism check at 1, 2 and 8 threads with every feature on (11.2 (j)). Until then 19.2 is the verdict for the ported subset, not for el's backend.

### 19.1 Safety: Miri and the unsafe surface

| Check | Result |
|---|---|
| `cargo test` in the spike | 76 passed, 0 failed |
| Miri, default (stacked borrows), the 54 store tests | **54 passed**, no undefined behaviour (`results/2026-11-06/miri.txt`) |
| Miri, `-Zmiri-tree-borrows`, the same tests | **54 passed** |
| `unsafe` outside the store | none: `#![deny(unsafe_code)]` on the crate, `#![allow(unsafe_code)]` on `store` only; the scheduler is safe Rust (resources and slots are `RwLock`s, systems `Mutex`es, queries use the store's checked flags) |
| `unsafe` inside the store | 72 mentions in 5 files of a 2,525-line module; each block has a comment; the module comment holds the five-point argument that the safe API cannot cause undefined behaviour (checked flags per column, lifetimes tied to `&Store`, disjoint chunks, one move per value, `Send` and `Sync` proved once on `Page`) |
| Model check | a 20,000-step random sequence of spawn, despawn, insert, remove and overwrite against a plain model (400 steps under Miri), plus drop counting (every value dropped exactly once) |

### 19.2 Storage: the port against `hecs` (median of three runs, microseconds per tick unless noted)

| Group | hecs | port | port / hecs |
|---|---:|---:|---:|
| (a) light kernel, 5k, `iter()` | 2.50 | 2.85 | 1.14 |
| (a) light, 5k with tag combinations, `iter()` | 2.54 | 3.26 | 1.28 |
| (a) light, 50k, `iter()` | 23.83 | 26.50 | 1.11 |
| (a) light, 5k / 50k, chunk loops (`for chunk in q.chunks()`, or `for_each`) | 2.50 / 23.83 | 1.82 / 16.91 | **0.73 / 0.71** |
| (a) light, shared query with column flags, 5k | 2.53 | 3.25 | 1.28 |
| (a) heavy kernel (54 ns), 5k / 5k tags / 50k | 268.8 / 268.1 / 2,704.9 | 267.3 / 271.7 / 2,771.1 | 0.99 / 1.01 / 1.02 |
| (b) parallel heavy, 5k, 1 / 2 / 4 / 8 threads | 287.0 / 157.3 / 91.3 / 65.9 | 292.3 / 157.4 / 89.5 / 64.3 | 1.02 / 1.00 / 0.98 / 0.98 |
| (b) parallel heavy, 50k, 1 / 2 / 4 / 8 threads | 2,909 / 1,574 / 792 / 447 | 2,879 / 1,573 / 797 / 465 | 0.99 / 1.00 / 1.01 / 1.04 |
| (b) parallel light, 5k, 1 / 2 / 4 / 8 threads | 4.8 / 5.1 / 4.7 / 8.2 | 5.0 / 5.3 / 7.5 / 9.4 | 1.05 / 1.06 / 1.61 / 1.15 |
| (b) cold pool, heavy 5k, 8 threads, one tick per 20 ms | 137.7 | 140.3 | 1.02 |
| (c) tag toggling 5% (about 250 a tick), deferred buffer / inline | 58.1 / 30.7 | 38.3 / 36.9 | **0.66** / 1.20 |
| (c) tag toggling 20%, deferred buffer / inline | 186.9 / 100.1 | 138.0 / 132.2 | 0.74 / 1.32 |
| (d) spawn and despawn 2% of 5,000, deferred buffer / inline | 18.8 / 13.0 | 15.1 / 14.5 | 0.80 / 1.12 |
| (e) `get_mut` by handle, ns, 5.3k / 50k world | 5.65 / 6.98 | 4.43 / 5.19 | 0.78 / 0.74 |
| (g) change reporting at 5%: cost above the bare change step | `DirtySet` +1.65 | marks + `Mutated` query + cycle +4.45 | 2.7 |
| (g) idle cost of a change query and a cycle with nothing changed | | +0.65 (+8%) | |
| (k) memory of the 5.3k world, bytes per entity | 79 | 134 | 1.69 |

Spreads: the sequential and the heavy rows 0 to 4%; the light parallel rows 9 to 76% (a pool wake of 3 to 30 us is as large as the work), so those
ratios say little. The deferred rows compare against `hecs::CommandBuffer`, which is slow for single-component changes; the inline rows are the
storage cost itself, and an own command list over `hecs` (a `Vec` of decisions applied inline) costs about the inline row: 30.7 us at 5%.

**Rule 7.6, applied (for the ported subset, 19.0).**
1. Iteration and parallel batches within 10% of `hecs` or better: **met for the work that matters** (every heavy row 0.98 to 1.04) **and for chunk loops** (0.71 to 0.73);
   **not met by the flat `iter()` on the lightest kernel** (1.11 to 1.28; the first version was 1.5 to 1.8 until a codegen trap was found, 19.5 item 2). No quiet run exists.
2. A storage-bound group at least 1.5 times faster, or a needed feature at no more than 10% iteration cost: **not met.** The one cell at 1.5 (deferred toggles at 5%: 1.52;
   at 20%: 1.35, spawn and despawn 1.25) is the command buffer, not the storage, and an own list over `hecs` matches it; the storage-bound inline moves are 12 to 32% *slower*
   (the change masks are copied on every move). Native change cursors cost nothing when unused and 8% when cycled idle, but reporting 5% of the entities through them is 2.7
   times the cost of today's `DirtySet`. The handle lookup is 20 to 26% faster, which is not a group of the rule.
3. Core under about 3,000 lines: **met** (2,525). `unsafe` in one module under about 1,500 lines: **not met** (the module holding it is 2,525 lines; the blocks themselves are
   about 110 lines). Miri and the ported cases: met (19.1, 54 tests; the cases not ported are the features not built).
4. Hash equal at 1, 2 and 8 threads on the zombie scenario: **met** (19.4).

**Decision (storage, for the ported subset): `hecs` stays the store behind the `Store` seam (route A).** The port is a working, Miri-clean store with the same speed on heavy kernels and a faster chunk loop and
handle lookup, but it does not beat `hecs` by the stated margin, is slower where the storage is the cost, uses 69% more memory at pzr's size, and adds 2,525 lines of `unsafe`-bearing code to own.
Nothing in the measurements says `hecs` is a bottleneck: at the weight of a real zombie step (54 ns and up) the two stores are equal. The port stays in `spikes/ecs-core/src/store/` for reference and
for a later swap; the seam and the ported cases are what a swap needs (7.5). The decision is conditional on 19.0: a full backend (fused components above all) is not measured, and K1 re-measures it only if the owner asks.

### 19.3 Scheduler: the single planner against the federated graph (median of three runs)

Synthetic schedules (seeded, acyclic by construction): 13 stages, 25 plugins, 500 systems (1,218 edges, 466 tasks, 111 waves) and 50 stages, 100 plugins, 2,000 systems (3,302 edges,
1,870 tasks, 296 waves); each system reads one to three components, 40% write one or two, half carry a kind, a third touch shared or own channels, a few sets, handoffs across plugins.

| Go or no-go condition (5.7) | Real size | Stress size | Verdict |
|---|---|---|---|
| (1) stitch plus all local compiles at most 50 ms | 0.35 ms (compiles 0.12, stitch 0.22); single planner 0.32 | 1.96 ms; single 1.39 | met |
| (1) one plugin's recompile at most 5 ms | 0.01 ms local; with the re-stitch of its stages 0.15 (single: re-plan 0.24) | 0.01 local; 0.41 (single 0.43) | met |
| (2) per-tick overhead, empty systems, at most 100 us at one thread, 200 us at eight | 4.4 us at 1, 2 and 8 threads, both modes | 18.5 to 18.8 us | met |
| (2) not above single by more than 20% or 15 us | 4.37 against 4.46 (1 thread) | 18.48 against 18.70 | met |
| (3) 20 inactive plugin schedules at most 5 us | 0.76 us (1.74 against 0.98 with the plugins absent) | 1.2 to 1.4 us | met |
| (4) R, edges, fused tasks and waves equal to the single planner's | equal on 5 seeds here, 2 at stress, 25 small seeds, 3 hand-made cases in the tests | equal | met |
| (4) state hash equal at 1, 2 and 8 threads (100 ticks, both modes, order-sensitive bodies) | equal, three runs | equal | met |
| (4) the zombie chain of 17.7 equal | merged, chained and batched forms give the same hash at 1, 2 and 8 threads (19.4) | | met |

Other numbers: 500 function systems with `Res`, `ResMut` and `Query` parameters cost 20.4 us a tick (41 ns a system), in both modes and at 1 and 8 threads; 13 stages with nothing in them 0.05 us (4 ns a boundary,
gate 0.2 us). **The gates hold because of the serial fast path** (6.4 item 5, built as an exponential average of the stage's measured serial time against 50 us): with every stage forced onto the pool the real size costs
184 to 192 us at 2 threads and 377 to 429 us at 8 (124 barriers, 1.5 to 3.5 us each when hot), the stress size 553 us and 984 to 1,387 us. A pool wake: 2.2 to 4.7 us hot, 20 to 40 us median cold (p95 50 to 190).

**Decision (scheduler): the federated graph is accepted** (all four conditions hold at the real size and at the stress size). It is not faster than the single planner at any measured point (startup is 9 to 41% higher,
both a fraction of a millisecond; per tick it is equal); what it gives is the plugin-local compile and the plugin-owned data the owner wants, at no measurable cost, and the equality test makes the single planner the
oracle. K2 should build the shared final phase once (as the spike does) and keep the equality test in CI.

### 19.4 Typed handoff and fusion

| Case (5,000 zombies, microseconds per tick) | 1 thread | 2 threads | 8 threads |
|---|---:|---:|---:|
| one merged loop | 150.8 | 150.1 | 151.7 |
| four single-purpose systems, records through slots, whole-set passes (decide and apply fuse into one task) | 120.3 | 94.0 | 98.6 |
| batched pipeline: the four steps per batch of 256 rows over an L1 scratch | 91.4 | 50.1 | 21.7 |

All three give the identical state hash after 12 ticks at 1, 2 and 8 threads, with either planner. **Target (fused within 10% of merged): met by a wide margin (0.80 and 0.61), but for a reason that does not carry over:** the merged
loop is latency-bound (a dependent square-root chain per zombie), and splitting it into independent passes lets the compiler pipeline and vectorise them. The real `step_zombie` is branchy; only it can say.
Many tiny systems (11.5): a chain of k systems passing a record vector costs 10 to 24 ns per system over the merged function when the vector is empty or 100 records, 30 to 34 ns for 5,000 records (k of 4 or more); gate 50 ns met
(k = 1 with 5,000 records shows 90 ns because the first link allocates the vector the merged form keeps). 500 empty single-purpose systems cost 4.4 us a tick (gate 100). A dead chain of 11 systems with `skip_if_empty` costs 0.28 us
(10 skipped systems, 24 ns each; gate 0.5; a first trial run of the same code measured 0.57 us on the same machine, so this one has weather in it). **Fusion removes the barriers:** two independent chains of 11 systems on the pool (forced):
19 us (2 threads) and 70 us (8 threads) without fusion (11 waves, 11 wakes), 2.3 and 3.3 us with it (one wave).

### 19.5 What the spike found, and what K1 to K3 should do differently

1. **Conflicts are oriented by R, not by (plugin, local index)** (corrects 5.7 item 3(b)). When another plugin's sets force `a2` before `b` before `a1`, orienting the conflict of `a1` and `a2` by registration order makes a cycle. The
   proof that adding the conflict edges oriented by R does not change R is in 5.2's property and is tested (`conflicts_are_ordered_by_r_...`). 5.7 is edited accordingly.
2. **A flat `Iterator` over a query can lose 50% to a codegen trap, whatever the store.** A helper taking `&mut self` that is called from `next` pins the iterator in memory, so the row counter is reloaded after every write the kernel makes (alias analysis cannot
   separate it from the component writes). Passing the cursor by value fixed it (4.4 and 3.8 us in the first two versions, 2.85 us). K1: `Query` offers `for_each`, chunk loops and `par_chunks` as the primary forms (0.71 to 0.73 of `hecs`), `iter()` as the convenience form, and a
   benchmark row for each in the sequential group so a regression shows.
3. **`Commands` must be our own, also on `hecs`.** `hecs::CommandBuffer` costs 1.9 times the inline change for single components (58 against 31 us); an arena of payloads with function-pointer operations (the spike's `store/commands.rs`, 150 lines, `Send`, drops
   unapplied payloads once, reserved handles for spawns) costs about the inline change and needs no storage support. Port that design in K1 onto `hecs::World`.
4. **Change cursors live in the layer above.** `Added` and `Removed` from the boundary, `Mutated` explicit, a `DirtySet` per consumer, as 4.8 says: 1.65 us against 4.45 for native marks at 5%. The native masks are not worth their memory (69% at pzr's size: the masks, and a 64 KiB page for an archetype of 20 entities).
5. **Systems from functions work in Rust as planned.** The `FnMut(P0..)` and `FnMut(Item<P0>..)` double bound with a GAT `Item<'a>` gives inference for 8 parameters; the blanket `SystemOutput` for `T: Handoff`, `()` and `Option<T>` is coherent; per-system `Mutex<Box<dyn ErasedSystem>>`
   (uncontended) and `Arc<RwLock<T>>` per resource and slot in the system state cost 41 ns a system with three parameters. No `unsafe` outside the store was needed. `Query` holds its column flags for the whole run, so a plan error shows as a panic that names the component (`try_borrow` also returns it; naming the two systems is still to build).
6. **Fusion needs the transitive reduction.** With real conflict density (2.4 edges a system) a node rarely has one successor, so only deliberate chains fuse (34 of 500 here); the planner reduces the edge set before it looks for chains. The batched pipeline of 17.4 was built as one system that runs kernels per batch;
   the planner does not yet find kernel groups by itself, and the per-entity records are aligned by iteration order (17.9 item 5), which is fragile: K3 should key them by a checked row index.
7. **The break-even rule is not optional.** Without it the gate (2) fails at 8 threads by a factor of two to seven; the decision to use the pool is made from the stage's measured serial time and is re-measured every 64 ticks, and it never changes a result.
8. **Not built, still to design:** the atomic empty flag per slot (the dead chain pays an `RwLock` read per skipped system), a per-plugin group skip (the per-node flag check costs 0.8 to 1.4 us for 20 plugins, within the gate), dependency counters instead of waves, the chaos executor, spans, `Local` reset rules,
   states, relationships, `InAll`, ports for two producers, hot reload of one plugin's graph.
9. **Fusion and JIT follow the owner's two rules (19.0).** K1 builds neither on `hecs`. Hot tags that churn are handled by hand: a bits-in-one-component design where a tag must be cheap (the `TagBits` row, 9.3 us at 5%), or, if a store with fusion is ever chosen, fused zero-sized tags
   declared up front. The churn detector and the undeclared-type check are K2 diagnostics (debug) and plan errors (release); no run-time layout change exists in the core.

## 20. Owner decisions after the spike (2026-11-06)

The spike (section 19) said that by the decision rule of 7.6 `hecs` stays as the store, and accepted the federated scheduler graph. The owner
decided as follows. This section supersedes 7.6 and the store line of 19.

1. **The store is a whole port of el's backend, not a subset and not `hecs`.** Every feature of the backend is ported: entities and
   generations, archetypes and paged columns, structural changes (direct and deferred), bulk and multi-component operations, parent and
   child hierarchy and clone-hierarchy, history and undo (the historical archetype operations), change masks and reactivity, tick-aware
   component reads, find by component set, secondary indices, fused archetypes for zero-sized tags only, and the churn-driven jit path as a
   debug-build diagnostic only (agent-queue rules of 2026-11-06). The reason is the feature set and the API design: the engine is meant to be
   used as it was designed, and the owner prefers the whole design to a partial one on a library.
2. **Faithful first, tuned later.** The port is faithful to el's behaviour, with el's tests ported with it (the 1,225 lines under
   `backend_archetype/tests` and the core suite, adapted where the debug-only and zero-size rules of 2026-11-06 change a test). Memory
   overhead (134 against 79 bytes per entity in the spike) and speed are optimised after the faithful port passes its tests, by the owner;
   the SP numbers are the starting baseline, not a gate. The 1,500-line `unsafe` limit of section 8 is waived for the store module; the rules
   stay: `unsafe` lives only in the store crate (`pz-store` or the module named in K1), every use has a written safety argument, and Miri runs
   in the gates (both stacked borrows and tree borrows).
3. **`hecs` becomes a benchmark baseline only.** It stays a dependency of the spike and of the benchmark harness for comparison, not of the
   core. The `Store` seam stays as the trait the rest of the core uses, so a faster backend can replace the port later.
4. **The federated scheduler graph is accepted** (19: all four gates hold; the serial fast path (6.4 item 5) is mandatory). K1 to K3 apply the
   surprises of 19.5: conflict edges oriented by the reference order; `for_each`, chunk loops and `par_chunks` are the primary query forms and
   `iter()` the convenience form; `Commands` is our own type; fusion needs a transitive reduction; per-handoff atomic empty flags and dependency
   counters instead of waves; the chaos executor; planner-level discovery of kernel groups; per-entity records keyed by a checked row index.
5. **Change tracking in the layer.** The SP finding that the native masks are not worth their memory (2.7 times the `DirtySet` cost) is now a
   tuning item for the owner after the faithful port, not a reason to drop the feature: the port keeps el's change masks and reactivity.
6. **Registry rule.** The spike registered types on first use; K2 enforces the owner's rules: an undeclared component, tag or type fails the plan
   build in release and panics loudly in debug.
7. **Timing.** No ECS work runs for about a day (the owner's usage window resets tomorrow). The next step after the pause is K1: the core in
   `crates1/core` with the whole backend port, the attribution headers and notices of section 18, and the `UPSTREAM.md` notes file. The owner
   reviews the API before callers are written.

### 20.1 Plugin-natured crates are rewritten from el's plugins, not just wrapped (owner, 2026-11-06)

Section 12.3a said the plugin-natured crates (`pz-net`, `pz-audio`, `pz-render-*`, `pz-platform`, `pz-client`, `pz-content`, `pz-settings`,
`pz-assets`: about 46,000 lines) are wrapped as plugins. The owner corrected this: a good part of them should be rewritten from el's own plugins.
El's plugin set (as listed on disk, 2026-11-06): `core/{assets, core, input, scene, window}`, `simulation/{animation, audio, networking, physics,
renderer}`, `tools/{edict, editor, gizmos}`. The mapping to decide in each plugin's step (the plugin's status section records the final split after
the el plugin and the old crate are both read):

| pzr crate | el plugin(s) | Direction |
|---|---|---|
| `pz-platform`, input parts of `pz-client` | `core/window`, `core/input` | rewrite from el (already decided: window and input ported in full); pzr's `LocalPlayerId`, original key names and settings files stay as a thin pz layer above |
| `pz-assets` | `core/assets` | rewrite the asset plugin from el; the pack readers and texture-pack formats stay pz-specific libraries below it |
| `pz-client` (loop, scenes, options) | `core/core`, `core/scene` | rewrite the app loop, scene handling and loop control from el; client options stay pz-specific |
| `pz-net` | `simulation/networking` (lightyear-based) | rewrite as a port of el's net plugin; the existing RakNet-compatible transport and the vanilla message semantics become the vanilla-compatible mode (section 16) |
| `pz-audio` | `simulation/audio` | rewrite the plugin structure from el; the run-time FMOD loading and the original's bank and event handling stay a pz-specific backend (silent default) |
| `pz-render-*` | `simulation/renderer`, `simulation/animation` | the renderer stays pz-specific (owner decision); the animation plugin of el is the candidate base for character animation (bones, blending) and the scene plugin for the render world; decide when the renderer plugin step reads them |
| physics (not yet a crate) | `simulation/physics` | the physics options study (docs/design/physics.md) must include el's physics plugin as an option beside Rapier, a custom solver and Bullet |
| `pz-settings`, `pz-content` | el's config and database pieces (`vendor/database`, `config.hpp`) if they fit | decide per plugin; content loading becomes a startup plugin |
| tools: debug console, editor, world builder (W0 to W11), gizmos | `tools/{edict, editor, gizmos}` | candidates for pzr's debug console, entity inspector and map/world editor; read them in the tools step |

Effect on the estimate: group "plugin-natured" in 12.3a moves from "wrapped" to "rewritten from el, with pz-specific libraries below". Sessions
rise (the doc's 57 to 81 estimate assumed wrapping for these); re-estimate when each plugin's el source has been read. The order of 12.4 holds: core
first, then the plugins in dependency order, window and input right after the core.

### 20.2 Correction to 20.1: which el plugins are real (owner, 2026-11-06)

The owner corrected the table of 20.1: some of el's plugins are placeholders, and `core/core` is not the app loop. Measured by line count on disk (headers and sources,
2026-11-06) so the plan does not lean on empty directories:

| el plugin | Lines | Status |
|---|---:|---|
| `simulation/networking` | 21,944 | real (lightyear-based; section 16) |
| `simulation/physics` | 16,386 | real: a candidate for pzr's physics (the options study must weigh it seriously) |
| `simulation/renderer` | 12,582 | real, but the owner decided not to port it (the renderer stays pzr-specific) |
| `tools/edict` | 11,288 | real (read it in the tools step: what it is and whether it gives pzr its debug console or command layer) |
| `core/input` | 4,958 | real: ported in full |
| `tools/gizmos` | 1,395 | real: candidate for debug drawing |
| `core/window` | 694 | real: ported |
| `core/core` | 581 | shared components and systems only; NOT the app loop |
| `core/assets` | 312 | small but real: ported |
| `simulation/animation` | 28 | placeholder |
| `tools/editor` | 0 | placeholder |
| `simulation/audio` | 0 | placeholder |
| `core/scene` | 0 | placeholder |

Consequences for 20.1:

- **The app loop and loop control live in the ECS core and `backend_archetype` (under `engine/core` and `engine/backend_archetype`), not in `core/core`.** The new
  core's loop, scheduler and plugin runner come from there; `core/core` supplies shared components and systems that become the engine-level plugin set.
- **Audio, animation, the editor and scene have no el source to port.** `pz-audio` stays pzr's own design (the audio spec, FMOD loaded at run time, silent default)
  organised as a plugin in the new layout. Character animation and the render world are pzr's own design too (the pzr renderer is pzr-specific). The world builder and
  debug tooling are pzr's own plugins; `tools/edict` and `tools/gizmos` are the el references for the command layer and debug drawing, if they fit.
- **The physics decision is now real:** el has a 16,386-line physics plugin. The physics options study (docs/design/physics.md) gets a fourth option beside Rapier,
  a custom solver and Bullet: port el's physics plugin. It is judged by the same fidelity classes (numbers within tolerance, qualitative outcomes in the edge-case
  catalogue, visual jitter free) and its tests; the owner decides after a spike that runs the measured vehicle cases (acceleration, braking, kerb pin, overlap spawn,
  rollover) through it.
- The estimate in 20.1 changes direction again: fewer rewrites from el than 20.1 suggested (audio, animation, scene, editor are pzr-specific work), more
  attention to physics (a real plugin to evaluate) and to `edict` (unknown role).

### 20.3 Maturity and port order (owner, 2026-11-06)

The owner: of all el's plugins, the **physics solver and the networking stack are the furthest along**. The measured sizes agree (networking 21,944 lines, physics 16,386;
20.2). Consequences for the order of 12.4:

- Both are the best candidates for **early plugin ports** after the core (K1 to K3) and the window and input plugins: the most el code and the most el tests exist for
  them, so the port is the most mechanical and the least design risk, and each unlocks a gameplay area that is otherwise blocked (vehicles and ragdolls need physics;
  vanilla interop and native multiplayer need networking).
- **Physics:** run the physics spike (20.2: el's plugin against the measured vehicle cases: acceleration, braking, kerb pin, overlap spawn, rollover, the edge-case
  catalogue of spec/sim/physics.md) as soon as the core stands; if it clears the fidelity classes it replaces the Rapier recommendation of docs/design/physics.md. The
  vehicle model itself (raycast vehicle, gears, steering law, the measured numbers of spec/sim/physics.md) is pzr-specific code on top of the plugin.
- **Networking:** port the native stack with its tests first (section 16); the vanilla-compatible mode (the RakNet-compatible transport and the vanilla message
  semantics) is the pz-specific layer on top, gated by the existing net harnesses and the stock client's 60-second join.
- Both stay behind the same rules as every other plugin: a status section, attribution headers (section 18), tests ported from el first, and parity harnesses retargeted
  with `--tree`.

### 20.4 The physics plugin: feature-complete, slower, AVBD-based (owner, 2026-11-06)

The owner: el's physics solver is very feature complete but slow as it stands, and it is AVBD-based (augmented vertex block descent: an iterative solver with
augmented-Lagrangian constraints, strong on stacking, stiff joints and high mass ratios). It needs optimisation before it can be used. What this means for the physics
decision, to be settled by the spike of 20.3 and not in advance:

- **The load is small.** What pzr measured needs from physics (spec/sim/physics.md): a few vehicles (rigid bodies on a raycast-vehicle model with measured force laws) and
  ragdolls (the client option defaults to 20 at once; 11 parts and 10 joints each: 4 hinges, 6 cone twists, so about 220 bodies at the stock maximum). Zombies themselves are
  not physics bodies. The server does not simulate driven vehicles (the driver's client is authoritative: W2 of spec/sim/vehicles.md), so the speed question is a client
  question. A slow solver can be enough for this load; it must be measured on these scenes, not on a general stress test.
- **Speed budget for the spike** (a starting proposal, the owner may change it): the worst measured scene (a vehicle plus the stock ragdoll maximum) at most 1 ms of solver
  time per 60 Hz step on one core, and the idle cost (no moving bodies) near zero (sleeping bodies skipped).
- **Fidelity is calibration, not solver identity.** The measured numbers (acceleration per gear, braking, steering ceiling, plastic vehicle impacts, the edge cases) are met by
  the vehicle model and its parameters on top of the solver; an AVBD solver gives different contact softness than the original's, so contact outcomes (rest after impact,
  rollover, kerb pin, overlapping spawn separating without launch) are the cases that decide fit.
- **Determinism to check:** whether the solver's parallel parts (if any) give the same result at any thread count; pzr's determinism rule needs that, or a serial solve for
  anything that affects replicated state.
- **Optimisation is the owner's job after the faithful port**, as for the store: the port is faithful first (with el's physics tests), then tuned (broad phase, warm
  starting, sleeping, block sizes, SIMD). The scene and vehicle benchmarks of the spike give the baseline.
- **The decision rule stays the fidelity classes of docs/design/physics.md** (numbers within tolerance, same qualitative outcomes in the edge-case catalogue, free visual
  jitter) plus the speed budget above; Rapier remains the fallback if the plugin fails the classes or the budget after reasonable tuning.

### 20.5 Other solvers are benchmarked too; ECS-native is the main difference (owner, 2026-11-06)

The owner: the AVBD solver is mostly deterministic; other physics solvers can be benchmarked beside it; the major difference is that the owner's is **ECS native** and Rapier is not.

- **What "ECS native" means for pzr.** Bodies, colliders, joints and contacts are components and resources in the same world as the game state; the solver is a system (or a chain of
  single-purpose systems with typed handoffs: broad phase, contacts, solve, write-back). There is one source of truth for position and velocity: no copy of transforms into a
  separate physics world and back each step, no handle map between the two worlds, change tracking and the scheduler's access checks apply to physics data, and replay,
  save and rollback (the history feature) see physics state like any other state. A foreign solver (Rapier, Bullet, others) needs a sync layer: copy in, step, copy out, a
  handle map, and care that edits in either world are mirrored.
- **What it costs or saves, to measure and not assume.** At pzr's load (a few vehicles, about 220 ragdoll bodies at most) the copy cost of a sync layer is small in time; the
  ECS-native gain is mostly correctness and simplicity (one world, replay and saves for free, determinism through the scheduler) and then speed for the larger scenes. The spike
  therefore measures both: the solver alone, and the whole step including any sync layer.
- **Benchmark set** (extends 20.3 and 20.4): the same scenes for every candidate: the measured vehicle cases (acceleration, braking, kerb pin, overlap spawn, rollover, plastic
  impacts), a ragdoll drop (1, 8, 20 and 30 ragdolls: the stock maximum and above), a ragdoll pile on a vehicle, and a many-contact stress scene. Candidates: el's AVBD plugin
  (faithful port first), Rapier (with its sync layer), a custom purpose-built solver for the vehicle, and any other maintained Rust solver the study finds worth a spike. Each is
  scored on the fidelity classes, the speed budget, determinism at 1, 2 and 8 threads, the sync cost, and the size and `unsafe` of the code we would own.
- **Determinism ("mostly").** Where the solver is not deterministic (the owner says it mostly is), the spike lists the exact cases: for example parallel reductions, iteration order
  of contacts, uninitialised or warm-start state. Replicated and saved state needs exact determinism or a serial solve for those parts; a purely visual ragdoll may use the
  parallel path.

### 20.6 Performance is a goal of its own, not only parity (owner, 2026-11-06)

The owner corrected the framing of 20.4: that the physics load is small is a statement about what parity needs, not a reason to stop optimising. The project is meant to be
heavily used for **server hosting**, and the reason to choose it over the original is that it is much faster and uses far less RAM. So:

- Every budget in these documents is an **upper bound that must be beaten**, not a target to settle at. The 1 ms physics budget of 20.4 is the line the plugin must stay under on the
  worst measured scene; the goal is a large multiple below it, and an idle world costs nearly nothing.
- Physics is optimised where it can be (broad phase, sleeping, warm starting, SIMD, data layout of the components, no allocation in the step), after the faithful port passes its
  tests, by the owner and by the benchmarks. The same holds for the store (memory per entity, 134 against 79 bytes in the spike), the scheduler (the serial fast path, fusion), the
  path finder (110 ns per settled square), population, the net stack and the renderer.
- Server hosting metrics become gates with the stock server as the baseline (measured on the same machine, same save, same player and zombie counts): resident memory (the stock
  dedicated server uses about 2 to 3 GB of heap), tick cost with N zombies and M players, the largest zombie count that holds the tick rate, startup time to the first accepted
  player, and the cost of an idle world. They go into docs/performance/ (parity-cost.md rows and approach.md) as measured rows, with a benchmark harness that runs the same
  scenario on both servers.
- Memory is a design input from the start: components stay compact (no padding-heavy structs), the store's per-entity overhead is a tracked number, chunk data is shared or
  streamed where the spec allows, and a leak or growth over a long run is a failing test (a soak run of many game days).

### 20.7 The client is the product; servers are a benefit (owner, 2026-11-06)

The owner corrected the emphasis of 20.6: pzr is the whole game, the **client** first; dedicated servers are one benefit of it. The performance and memory goals apply to the client at
least as much:

- **Client gates, measured against the stock client on the same machine, save and scene:** frame time (median, 1 percent and 0.1 percent lows, uncapped and at the cap), idle frame
  cost, time from launch to the main menu and to the first playable frame in a loaded save, resident memory (the stock client uses about 5 to 8 GB with its JVM), load hitches when
  streaming chunks (frame-time spikes while walking, driving fast or running), the cost of many zombies on screen, mod load time and the Lua cost per frame, and the stutter pattern
  over a long session (a soak run).
- **Baselines already measured:** the stock client idle at the default start runs 0.52 to 0.54 ms per frame uncapped (1.86 to 1.92 thousand fps, recorded run
  `.local/rates/client-20261104T033757Z-3c7bbf`, load 19); a moving-camera and lighting-off run does not exist yet; docs/performance/client-frame.md has our measured numbers (new exact
  picture 1.0 ms median at 1920x1080 for the check, 4 to 6 ms of CPU for a canvas update, first picture 1.1 s, debug 1.9 s). They are the starting rows of the client gate.
- **What the ECS rewrite must serve for the client:** the renderer extract stage (a copy of what drawing needs, so drawing never blocks the simulation), the render world on its own
  thread, chunk streaming off the main thread with no hitches, input latency (a tick-rate setting and delta time, section "Delta time and configurable tick rates"), and
  frame pacing independent of the tick rate.
- **Memory on the client:** compact components, chunk and sprite data shared or streamed, atlas size chosen from the adapter (the canvas budget of 2026-11-06), and a memory
  ceiling that is a measured row (the stock's 5 to 8 GB is the number to beat).
- The server gates of 20.6 stay; both sets go into docs/performance/ as measured rows with a harness that runs the same scenario on the stock game and on pzr.

### 20.8 Moddability is a benefit of the architecture, like servers (owner, 2026-11-06)

The owner: the same holds for moddability, if it is done right with this architecture. It is not a side effect to leave for later; it is one of the reasons for the rewrite, next to client
and server performance (20.6, 20.7). What "done right" asks of the design from the first step:

- **One path for everyone.** First-party gameplay crates are plugins registered through the same API a mod uses (the API is versioned from the first commit; section 13). No privileged
  hardcoded update list, no private hooks: if the game cannot do something through the plugin API, a mod cannot either, so the gap is fixed in the API.
- **Stable names.** Stages, system sets, handoff types, events, resources and components that mods may touch have stable, documented names; a mod orders itself relative to them. A
  change to one is a plugin API version change with a migration note.
- **Lua mods stay supported and unchanged** (the original's Lua API surface and the load rules: spec/mods/load-rules.md, docs/design/mods.md). The Lua host is a plugin with hooks
  between stages; Lua mods written for the original must run, and a Rust plugin may add or override behaviour a Lua mod then sees through the same hooks.
- **Data-driven first.** Items, recipes, tiles, vehicles and the like stay data (scripts and Lua tables); the new engine does not make mods harder than before. Rust plugins are for
  behaviour the original's data could not express (new systems, new components, new rules).
- **Dev loop.** Hot reload of plugins in debug builds (el's dynamic plugin loading is the reference; section 13 on ABI and sandboxing), a plugin inspector in the tools plugin set, and a
  mod test harness (run a plugin against a scenario and compare state hashes) so mod authors get the same determinism checks the engine has.
- **Safety and trust.** Server-side plugins run with full trust (section 13): the server owner chooses them; vanilla clients are protected by the vanilla-compatible mode (a plugin that
  changes what a vanilla client sees is an opt-in extension). Plugin data in saves and on the wire is namespaced, versioned, and refused clearly when a plugin is missing.
- **Gates for moddability, measured like the others:** a sample Rust plugin (a new system and component, ordered relative to engine stages) built outside the repo against the public
  API; the real Lua mod corpus (the 8,663 Lua files checked earlier) still loads at the same rate as in the stock game; plugin load time; a mod that adds 1,000 systems costs the
  scheduler under its overhead budget (the SP scheduler numbers: 4.4 microseconds per tick at 500 systems).

### 20.9 Also benchmark `bevy_ecs` against the port (owner, 2026-11-06; not now)

The owner wants `bevy_ecs` benchmarked against the port of el's engine, in addition to `hecs`, later. It is the better comparison: `hecs` has no change detection, no relationships,
no history and no scheduler, while `bevy_ecs` has change detection (`Added`, `Changed`), parent and child relationships, a schedule with automatic parallelism and conflict detection,
commands, events and observers, so the feature sets are close to el's and the numbers say more about the storage and the scheduler than the `hecs` rows did.

- **When:** after the core (K1 to K3) is built with the whole backend, as part of the tuning pass the owner described (20.2 to 20.6), and as an extra row set in the head-to-head
  harness of section 11. Not part of the SP spike and not a gate for K1.
- **What:** the same workloads as section 11 and the spike's groups: sequential and parallel iteration (light and heavy kernels, 5,000 and 50,000 zombies), tag toggling and
  structural churn, spawn and despawn, handle lookup, change reporting (`Changed` against the port's change masks, the one row where the spike lost to hand-written code), hierarchy and
  relationship traversal, memory per entity; plus the scheduler tests of 19 (startup planning, per-tick overhead at the real and the stress size, 20 inactive schedules, the many-tiny-
  systems chains with and without fusion, the zombie rule as a merged loop against split systems with handoff, state hash at 1, 2 and 8 threads).
- **How:** a benchmark crate under `spikes/` or `benches/` depending on `bevy_ecs` as a pinned version (standalone crate, MIT or Apache-2.0; add it to
  THIRD_PARTY_NOTICES.md as a development-only dependency; it never enters the game), with equivalent systems written in each; the same machine-quiet rules as the spike (record load,
  three runs, medians and spread).
- **Use of the result:** a regression baseline and a source of optimisation ideas for the port (and upstream notes for el), not a reason to switch: the owner's decision to use the
  port (20.1) stands unless the numbers show a large, feature-equal loss.

### 20.10 The bevy_ecs comparison covers everything and is documented for upstream (owner, 2026-11-07)

The owner asks that the core be benchmarked against `bevy_ecs` in everything (it replaces "later, in the tuning pass" of 20.9 with a planned step right after the core pieces exist), so that we know what to
optimise in the port and so that the findings are documented for upstream (the C++ engine).

**Areas** (each a benchmark group with the same workload written for both, three runs, medians and spread, load recorded, as in section 19):

| Area | What is compared |
|---|---|
| Entities | spawn and despawn (single and bulk), id allocation and reuse, handle validation, `Entities` iteration, the cost of generations |
| Components | add and remove of one and several components, bundle spawn, component lookup by handle (`get`, `get_mut`), required components and their cost |
| Storage kinds | table (archetype) storage against sparse-set storage in `bevy_ecs`, against our sparse mechanisms (fused zero-sized tags, ghost rows, sparse archetypes, secondary indices): add, remove, iterate, memory, for tags toggled every tick and for rare components |
| Queries | sequential iteration (light and heavy kernels, 5,000 and 50,000 entities), parallel iteration, filters (`With`, `Without`, `Added`, `Changed`/`Mutated`, `Or`), query construction and cache cost, access conflict checks |
| Change detection | `Changed`/`Added` against our change masks and readers (the row where the spike lost to hand-written code), removal detection |
| Hierarchy and relationships | parent and child traversal, spawn with children, despawn with children, clone and clone-hierarchy |
| Commands | deferred spawn, insert, remove and despawn: apply cost, allocation, ordering guarantees |
| Events and observers | send and read, per-tick cost with no events, many readers |
| Scheduler | startup planning, per-tick overhead at the real and the stress size (500 and 2,000 systems), parallel executor wake-up cost, run conditions and empty schedules, system sets and ordering, handoff chains against `bevy_ecs` system piping, the zombie rule as a merged loop against split systems |
| Memory | bytes per entity (empty and with typical components), per archetype and per table, per component column, sparse structures, command buffer and event queues at rest, resident memory of a 50,000-entity world, growth over a long run |
| Execution overhead | per-system dispatch cost, empty-system cost, idle-world tick cost, startup time of the world and the app |

**How and when.** A benchmark crate `crates1/core/benches/` (or `spikes/bevy-compare/` until the core stabilises) with `bevy_ecs` as a pinned, development-only dependency (MIT or Apache-2.0; listed in
THIRD_PARTY_NOTICES.md as a development dependency; it never enters the game). The store groups (entities, components, storage kinds, queries, change detection, hierarchy, commands, memory) run as
soon as K1a/K1b exist; the scheduler, events and execution-overhead groups run after K2/K3. The existing `hecs` rows stay as a regression baseline.

**Output.** Raw runs under `results/<date>/` (not committed if large), three-run tables by a summarise script, a section in docs/performance/ (one measured row per group), and for each finding an entry in
the core's `UPSTREAM.md`: where `bevy_ecs` is faster or smaller and why (layout, caching, allocation, unsafe use), where the port is, and what the C++ engine could take from it. Optimisation items found go to the
owner's tuning list (the owner tunes after the faithful port; findings are not gates).

**Status of 20.9 and 20.10 (2026-11-12): partly done, by the owner's narrowing.** The owner restricted the comparison to the scheduler (the only ported part). Done: scheduler, execution overhead, commands at boundaries, startup and
plugin-add cost, parameter cost, parallel execution at 1, 2 and 8 workers, on the same generated schedules, with three runs and the load recorded; written up in [docs/performance/ecs-benchmarks.md](../performance/ecs-benchmarks.md) with findings in `crates/core/UPSTREAM.md`
and the ranked optimisation list. Dropped on purpose (nothing ported to measure): entities, components, storage kinds, queries and filters, change detection, hierarchy, memory per entity, events and observers.
Events and change detection are also not in the crate (11.2 (i) has no counterpart). See 11.6 and 11.7.

## 21. K1a built: the store layer (2026-11-07)

Role: implementer. Code: `crates1/core/` (package `pz-entities`; README, NOTES and UPSTREAM beside it). The whole backend of el is ported, layered as el is (`ecs/`, `operations/`, `types/`, `store/` with `ecs/{resources,systems,events}` and `operations/{archetype,component,entity,query}`); `unsafe` only under `src/store/` (module header holds the safety argument; `tests/unsafe_confined.rs` checks it); the `Store` trait is the seam and `ArchetypeStore` the first implementation; `hecs` is a dev-dependency used only by `benches/store_vs_hecs.rs`. Owner rules applied: fused tags are zero-sized only and declared up front (compile-time check); the churn path is a debug-build diagnostic that names the component and rate and says to tag and fuse by hand (a release build counts and reports nothing, and no layout ever changes by itself); an undeclared type panics with its name in debug and returns an error in release; ghost rows exist as a declared switch (`set_sparse`), never automatic. Formatting follows the owner's request (`crates1/rustfmt.toml`).

**Tests.** 281 cases of the original were counted (252 in the core suite, 29 in the backend's own tests); 166 are ported (all 29 backend cases, adapted where the zero-size and debug-only rules change them, and 137 of the core suite); the 115 left are the scheduler, plugin, system, state, resource, event and reflection cases, the `Related`, `Foreign` and `SharedFrom` query cases, the world object and one `at_tick` query case. Added: a seeded model check with drop counting, a differential test of fused against plain tags, the registration rule in both build modes, query-form and borrow-conflict tests. Gates and Miri results are in the roadmap entry of 2026-11-07.

**Findings** (details in `crates1/core/UPSTREAM.md`): the entity timeline keeps one record per entity; collars have components and tests but no code in the original (new maintenance written); add and remove check the index and not the generation in the original; a removal flag outlives a re-add in the same tick; hierarchy cycles are accepted by the original's tests (4.9 said rejected: the port follows the tests); `Query<Removed<T>>` cannot yield deleted entities with data in a typed API (`removed_entities` does); a first bug of the port, found by the ported tests: moving an entity between depth pages freed the emptied page and the swap-remove moved the new page (fixed, covered by the relationship tests).

**Baseline numbers (first, faithful, unoptimised; release; loaded machine; `cargo bench`).** Against `hecs`, port divided by `hecs`: light kernel through `for_each` 0.31 to 0.33, through `iter()` 1.7 to 1.8; spawn 13; plain tag toggle 7.4, fused tag toggle 3.4; spawn and despawn churn 13; `get_mut` by handle 4.0. These are the starting rows of the owner's tuning pass.

**Quality pass (2026-11-07, after K1a).** No feature or behaviour was removed; the aim was to remove wasteful implementation. Causes found with `perf` and fixed (details and the C++ lessons in `crates1/core/UPSTREAM.md` items 1 and 17 to 29): the staging buffer (the archetype is now found from the bundle's types before any value moves, a plan per bundle type, and each field is written straight into its cell); hashing and sorting the id set on every change, the default hasher on the type lookup, a remove and an insert in a hash map per move; five parallel location tables and a record that repeated the location; a per-component index of holder entities kept up to date on every change (now derived by scanning archetypes); allocations in every structural operation and in despawn; the iterator keeping masked-chunk state in its dense loop. Port divided by `hecs` (release, nanoseconds per operation, median of three passes, load average 2.4; the K1a figure in brackets):

| Workload | port ns | `hecs` ns | port / `hecs` |
|---|---:|---:|---:|
| spawn, 2 components | 25.4 (146.0) | 11.1 | 2.3 (13.2) |
| spawn, 5 components | 33.2 (295.5) | 29.3 | 1.1 (10.0) |
| insert, overwrite a held component | 19.3 (93.8) | 9.8 | 2.0 (9.2) |
| insert / remove a plain tag (moves) | 53.4 / 52.3 (176.9 / 144.9) | 24.4 / 21.2 | 2.2 / 2.5 (7.3 / 6.9) |
| toggle a fused tag | 19.4 (76.7) | 22.6 | 0.9 (3.4) |
| despawn | 40.0 (89.4) | 7.5 | 5.4 (11.8) |
| `get` / `get_mut` / `has` | 8.6 / 3.7 / 3.5 (13.3 / 10.0 / 10.0) | 8.7 / 2.6 / 2.2 | 1.0 / 1.4 / 1.6 (1.5 / 3.9 / 4.5) |
| light kernel: `for_each` / chunks / `iter()` | 0.16 / 0.16 / 0.57 | 0.40 | 0.4 / 0.4 / 1.4 (0.3 / 0.3 / 1.5 to 1.8) |
| deferred spawn, apply only | 27.4 (150.2) | 22.4 | 1.2 (6.7) |
| memory per entity, 2 / 5 components, bytes | 65.4 / 95.1 (90.3 / 120.6) | 42.0 / 78.7 | 1.56 / 1.21 |

Against the owner's bar (faster than `hecs` or within 1.1): met by `get` (0.99), fused toggle (0.86), deferred spawn record-and-apply (0.96) and tag toggle (1.02), spawn of five components (1.10) and the chunk loops (0.4); close are `iter()` with the entity (1.22) and deferred apply only (1.23); not met: spawn of two components 2.3, moves 2.0 to 2.45, despawn 5.3, `get_mut` 1.43, `has` 1.54, light-kernel `iter()` 1.44, memory 1.56 for two components. A throwaway build without the always-on reactivity bookkeeping (change bits, dirty sets, removal flags, last-write stamps) measured its share: moves 2.2 to 1.77, despawn 5.3 to 3.35, churn 3.4 to 2.5, five-component spawn 1.10 to 0.92, two-component spawn unchanged (the fixed cost of a row: id allocator, location table and record, row claim). Making reactivity opt-in per component is the owner's call (it changes the behaviour of `Added`/`Mutated`/`Removed` on undeclared components); the full accounting is in `crates1/core/UPSTREAM.md`, "Benchmarks". Miri passes under both borrow models; a first Miri run found a real aliasing error in the new plan cache (a `Box` in a map invalidated the reference made from it), fixed by owning the plans through raw pointers and covered by the safety argument (item 10).

**For K1b:** the world owns the tick (`store.set_world_tick`), the event resources (the store records its lifecycle events when its event recording setting is on), `CommandBuffer` per system and the boundary calls (`apply`, `maintain_relationships`, `maintain_collars`, `flush_tick`); `Related` and `Foreign` queries and `SharedFrom`; `at_tick` queries; the access declaration over the access report of a compiled query; wrappers for the systems in `store/ecs/systems`.

### 22. Public API: the same as el's (owner, 2026-11-07)

The owner corrected the naming decision of 12.2 and 20: the port must have **the same public API as el where applicable**, in the world and in everything public: el's function names (for example `entity_spawn_direct`,
`entity_spawn_defer`, `component_add_direct`, `component_get_raw`), argument order and meaning, return meaning, and type names, translated mechanically and only as far as Rust forces it (templates become generics,
untyped data pointers become typed generics, pointers become references or `Option`, failure returns become `Result` or `Option` only where el returns a failure value, namespaces become modules). Rust-style
renames, merged functions and invented helper APIs are not wanted on the public surface; internals are free. This supersedes the "Rust idioms with el's concepts" answer (names, `_direct`/`_defer` suffixes, role
prefixes) for everything public; the folder layout and concepts stay as decided.

- **K1a's store** was named in the Rust-idiom style (`spawn`, `insert`, `get_mut`, ...). After the store quality pass, a mechanical rename pass (K1c) renames every public K1a item to el's name, driven by the table in
  `crates1/core/API.md` (el public name, Rust name, signature mapping, the places where Rust forces a difference and why).
- **K1b's world** is built with el's public names from the start; its tests call the API by el's names (as el's tests do), which also proves the surface.
- The old names stay `pub(crate)` until the rename is done; no new public item with a Rust-style name is added.
- **Where applicable** (owner, 2026-11-07): an el public item that does not apply in Rust or in this design is dropped or adapted, not ported for sameness: C++ mechanics such as size and alignment queries for
  dynamically loaded plugins, mangled type names, untyped data-pointer add and get pairs that typed generics replace, virtual interface plumbing where a Rust trait or struct is the natural form, and header
  and precompiled-header files. `crates1/core/API.md` lists each such item as 'not applicable' or 'adapted' with the reason; when in doubt the el name is kept and the doubt noted.

## 23. The store is `hecs`, plain; the licensed part is the scheduler (owner, 2026-11-07)

After the store quality pass (section 21: iteration and lookups meet the bar, single-entity structural operations were still 1.4 to 5.3 times `hecs`, memory 1.2 to 1.56 times) the owner decided:

1. **The store is `hecs`, plain.** The new core stores entities and components in `hecs` and drops the extra store features of el's backend: hierarchy and clone-hierarchy, history and undo, change masks and
   reactivity, secondary indices, relationship and collar maintenance, fused tags, the registration rule (hecs registers by use). Relationships can be ordinary components; change detection, if the game needs
   it, is a layer above (explicit marks). This supersedes 7.6, 20.1 item 1 and the storage lines of 20 to 21.
2. **What stays from el is the layer above the store**: the world with el's public API where applicable (section 22), resources, events, states, the world tick, the boundary and command buffers, and then
   (K2, K3) stages, plugins, systems with declared access, the planner (federated graph, section 19), typed handoff with fusion, and the executors. That is the engine the rewrite needs.
3. **The licence is on the scheduler and the layer above the store** (BUSL-1.1 with the production-use grant; docs/legal-notes.md): `crates1/core` (pz-entities) carries it; `hecs` is a dependency under its own
   licence (MIT or Apache-2.0; notice in THIRD_PARTY_NOTICES.md). The licensed work description in the LICENSE files names the scheduler, plugin model and world layer.
4. **The port of el's store is archived, not deleted.** It moves to `spikes/el-store-port/` as its own Cargo package (`pz-store-el`; BUSL, the same licence by directory), keeps its 250 or so tests and its
   benchmark, is not a dependency of anything, and is a reference for the owner's own engine and for upstream notes (UPSTREAM.md moves with it). It can be revived behind the same seam if the owner wants it.
5. **Naming.** The public API of the world and the scheduler layer follows el where applicable (section 22); the store API is `hecs`'s own and is not renamed (it is not ours).

## 24. Only plugins, systems and the scheduler (owner, 2026-11-07)

Owner decision, replacing the world layer of section 23 item 2: scrap everything in `crates1/core` and implement only plugins, systems and the scheduler. No events, no networking plugins, no history, nothing else of the old core, and no world struct.

1. **Scrapped.** The half-built world layer of K1b (`World`, resources as world objects, events, states, time, the boundary object, query access wrappers), the store-port remnants and the ported world, event, resource, state, query, share and history tests, and their notes (README, UPSTREAM, NOTES) are deleted from `crates1/core`. The port of el's store stays archived and unchanged in `spikes/el-store-port` (it builds; it is not a dependency of anything).
2. **`hecs::World` is used directly.** The app owns a `hecs::World` and a plain type map of resources next to it. Systems receive the world only through their parameters (`Query<Q>` wraps `hecs::QueryBorrow` and keeps hecs's own names; `Commands` wraps `hecs::CommandBuffer`). There is no world type of our own, no registration rule, no change tracking, hierarchy or relationships.
3. **What `crates1/core` (pz-entities) is now.** Systems whose access is declared by their parameter types (`Res`, `ResMut`, `Query`, `Commands`, `In`, `Out`, tuples up to eight); plugins with dependencies and their own per-stage graphs (federated, section 19); named stages; the planner (conflict is write against write or read on one component type or resource, ordering sets, handoff edges, the reference order R, waves); the serial fast path (mandatory, section 6.4 item 5) and a wave-order run on one thread that proves the plan; commands applied at the boundary in R; typed handoff without fusion. The public surface is listed in `crates1/core/API.md`; the owner reviews it before game code is written against it.
4. **Left for K3.** The parallel executor, handoff fusion and per-handoff counters, disjointness by filter, an exclusive-system form, stage conditions and `Local` state. Their absence is marked in the crate README.
5. **Measured (release, `cargo bench -p pz-entities`, load average about 2.4; the spike ran at 15 to 17, so the comparison favours the new crate).** Empty systems, 13 stages, 25 plugins, 500 systems: 1.03 microseconds per tick against 4.3 in the spike (stress, 2,000 systems: 4.1 against 18.5 to 19.1); 325 function systems with `Res`, `ResMut` and `Query` parameters (the spike's formula gives 325 from 500 requested): 16.1 against 20.4; federated planning of all stages 0.21 ms against 0.35 (stress 1.47 against 1.95). All better than the spike, so the thresholds stay and only tighten. The serial path here holds the systems as plain boxes run through `&mut`, with no lock or atomic around a system (the spike locked each one); that is the likely cause, not isolated by a separate measurement.
6. **Sections 20 to 23 where they conflict.** The world layer, events, states, time and the boundary object of 23 item 2, the el-name rename of 22 for a world API, and K1b as described in the roadmap no longer apply. Section 22 (el's names for the scheduler and plugin layer) still does.


## 25. K3 built: executors, fusion, exclusive systems, conditions and time (2026-11-07)

Role: engine port. Code: `crates1/core` (package `pz-entities`), new files `src/stage.rs` (the stage runtime and its executors), `src/stage/chaos.rs` (test-only chaos executor), `src/time.rs`; changed `graph.rs`, `app.rs`, `param.rs`, `system.rs`, `plugin.rs`, `access.rs`, `resources.rs`. The public surface is in `crates1/core/API.md`. The crate is still `#![forbid(unsafe_code)]`; no lint wiring changed.

1. **Typed handoff with chain fusion.** `In<T>`/`Out<T>`/returned values were already there (K2); the planner now takes the transitive reduction of the stage's edges (explicit, handoff and conflict edges, oriented by R) and fuses every chain, a system whose only remaining successor is the next and the next having no other predecessor, into one task (the `tasks` field of the plan: `chains` and their waves). Tasks run as consecutive calls on one thread, so a chain costs no wave boundary; exclusive systems are never fused. Per-handoff counters: `Runner::handoff_stats` gives, per handoff type, the producer's runs and the consumer runs that sat in the producer's chain (`taken_fused`) or elsewhere (`taken_split`); they come from a run counter per system, so they cost one increment per run. All planning errors of K2 are kept (missing producer, two producers, producer in a later stage, cycles). The handoff-split zombie rule of the spike stays split: the planner never merges loops, it only removes the barriers between them.
2. **Parallel executor.** `Executor::{Serial, Pool, Auto}` chosen with `Runner::set_executor`, `set_threads`, `set_fusion`. The pool is `rayon` 1.12.0 (pinned; MIT OR Apache-2.0; notice in `THIRD_PARTY_NOTICES.md`), added because it runs closures that borrow the stage safely: writing the same on `std` threads needs an `unsafe` lifetime erasure or a new `'static` ownership scheme for the world, and the spike measured rayon's wake-up (2 to 3 us hot, 20 us cold). Systems sit behind one uncontended `Mutex` each; the serial path bypasses it with `get_mut`. The world is shared as `&hecs::World` (its borrow flags are atomic, and the plan keeps conflicting systems out of one wave); resources and handoff slots were already behind locks. A wave of one chain runs on the calling thread; a wider wave runs its first chain on the caller and spawns the rest into the pool; commands are applied at the stage boundary in R as before. `Auto` keeps a stage serial until its measured serial time (taken on the first tick and again every 64) passes 40 us and the stage has a wave of two or more chains: the break-even rule of 19.5 item 7, which never changes a result. State equality: the order-sensitive hash of the generated schedules (5 real seeds at 50 ticks, 2 stress seeds at 20) is equal on the serial path, `tick_by_waves`, the pool with and without fusion at 4 threads, and `Auto`.
3. **Chaos executor.** Test-only (`#[cfg(test)]`, no public API): a seeded generator picks a random topological order of the plan's edges, or runs the plan's waves with each wave shuffled; the hash equals the serial one on 3 seeds at 30 ticks in both modes, and a second test checks that the random orders do differ from R.
4. **Exclusive systems, `Local`, conditions.** `add_exclusive` on the plugin context takes `FnMut(&mut hecs::World, &Resources)`; its access conflicts with every system (an `exclusive` flag in `Access`), so it sits alone in a wave and runs on the calling thread with `&mut World` on every executor. `Local<T: Default>` is a parameter with no access whose state belongs to one system. `run_if` on the system builder and `run_stage_if` on the app take `Fn(&Resources) -> bool`, evaluated once at the start of the stage (so the answer cannot depend on which system ran first); a skipped system leaves its handoff empty and its commands unrecorded. Choice recorded: conditions read resources only, with no access declaration, and are not part of the plan.
5. **Time and the run loop.** `Time` is a resource every app has (`delta`, `elapsed`, `ticks`, `tick_rate`, `game_seconds`, `game_scale`), advanced when a tick ends. The three clocks of time-and-determinism.md: the wall clock enters only as the `Duration` given to `Runner::run_frame` (no system reads it); simulation time is `Time`'s tick index and `dt`; game time is simulation time times a scale (a one-minute day is a scale, not a faster tick); the calendar, the timer plugin and the network rate are not here. `Stepping::Fixed { tick_rate, max_catch_up }` is the accumulator of the doc with the catch-up cap (the excess is dropped, not caught up later, which agrees with section 3's "no catch-up of lost ticks"); `Stepping::Variable { max_delta }` runs one tick per frame of the frame's time. `Frame` returns the ticks run, the leftover fraction for interpolation and the dropped time. Of the five rule tags in the doc only the three that are conversions have a helper, on `Time`: `scale_rate`, `scale_hazard` (`1 - (1 - p)^(dt/dt_ref)`) and `scale_count` (`n * dt_ref` rounded up to whole ticks); the first-update special and the fixed-rate tag are rules of the plugins that own them, so no category type exists.
6. **Disjointness by filter: not done, on purpose.** hecs's `With` and `Without` are query types whose borrow listing reports only the fetched types (the filter is visible only through the per-archetype access check), and `QueryBorrow::with/without` are run-time calls. Reading the filter from the type would need our own filter types or probing archetypes, neither cheap. Recorded in `API.md`: two writers of one component type always conflict.

**Tests.** 13 added (29 in the crate: 9 unit, 19 integration, 1 doctest): the time driver (3) and the rate helpers (1), chaos (2), the pool against the serial hash with and without fusion and `Auto`, the fused handoff chain with its counters in both fusion settings, exclusive systems on both executors, `Local`, conditions (system and stage) on both executors, and the fixed and variable run loops through `Runner`.

**Numbers** (release, `cargo bench -p pz-entities`, 32 hardware threads, load average about 1; raw table `crates1/core/benches/results-2026-11-07-k3.txt`; K2 and spike in brackets, microseconds per tick unless noted):

| Case | K3 | K2 | spike |
|---|---:|---:|---:|
| serial tick, empty systems, 500 systems | 1.12 | 1.02 | 4.3 |
| serial tick, empty systems, 2,000 systems | 4.46 | 4.01 | 18.5 |
| 325 function systems with parameters | 15.97 | 16.1 | 20.4 |
| federated plan, all stages, 500 / 2,000 systems (ms) | 0.30 / 1.79 | 0.21 / 1.48 | 0.35 / 1.95 |
| 13 empty stages | 0.04 | 0.02 | |
| two chains of 11 empty systems, 2 threads, no fusion / fused | 18.5 / 2.04 | | 18.65 / 2.27 |
| the same, 8 threads, no fusion / fused | 31.5 / 3.71 | | 75.5 / 3.29 |
| 8 chains of 4 systems of about 20 us: serial / 2 threads fused / 8 threads fused | 469 / 240 / 64.7 | | |
| 2 chains of 11 systems of about 2 us: serial / 8 threads fused | 32.2 / 21.0 | | |
| 500 empty systems on the pool, forced, 2 / 8 threads | 294 / 332 | | 184 to 429 (124 barriers) |
| the same under `Auto`, 8 threads | 1.22 | | |

All gates of the spike (the thresholds) hold. Against the K2 figures the serial path is 5 to 15 percent slower and planning 40 percent slower (chain fusion's reduction); the causes are the condition flag and the run counter per system, the mutex poison check, the clock advance at the end of the tick (about 20 ns), and the reduction. These are not tightened thresholds; they are the new baseline and the first tuning candidates. The break-even rule is confirmed: forcing the pool on light stages costs 300 us and more, and `Auto` removes it. Unfused chains reproduce the spike's wake-up cost, and fusion removes it.

**Left.** Dependency counters instead of waves, `skip_if_empty` with the atomic empty flag, `InMut`/`InTake`/`InAll` and ports, batched kernel fusion over one entity set, a persistent per-thread scratch, the timer plugin and the game calendar, disjointness by filter (needs our own filter types), conditions with declared access, the determinism harness at 1, 2 and 8 threads on real systems (only the generated schedules are covered), and the owner's review of the surface.


## 26. First slice built: nav and zombies on the scheduler (2026-11-07)

Role: engine port (the one allowed exception to the engine freeze, 12.7); Track P/C as the old crates are (our own code was ported; no decompiled source or shipped Lua behaviour read). Code: `crates1/libs/stages` (`pz-stages`), `crates1/plugins/simulation/nav` (`pz-nav`), `crates1/plugins/simulation/zombies` (`pz-zombies`), `crates1/apps/tick-compare` (`pz-tick-compare`); layout in `crates1/DIRECTORIES.md`, each plugin's status section below names its sources. The old tree is untouched apart from the scenario files (`[runner.new]` tables for `zombie_senses` and `world_doors`).

**Choices recorded.**

1. **Libraries (12.3a).** `pz-core` is shared by path (group A). The pure files of `pz-nav` and `pz-zombies` (and `collision.rs`, `noise.rs`, the probes and the old tests) are group B: copied into the plugins' `logic/` with edits and listed in `crates1/TAKEN_OVER.tsv` (67 rows; `cargo xtask check-shared` passes). The world, the actors' placement types and the sight law (`pz-world`, `pz-actors`, `pz-vision`) are not ported yet, so the plugins read them by path from the old tree, an interim exception to group A recorded here. Because those crates depend on the old `pz-entities`, a lockfile cannot hold two packages of one name and version, so the workspace version of `crates1` is now 0.1.0 (the old tree is 0.0.0); `-p pz-nav@0.1.0` names the new package when both are in the graph. The old entity store is reached as `pz-old-entities` (a renamed dependency) only by the probes and tests that edit a world.
2. **Stages.** `pz-stages` holds `SimStage` and the stage names in the order of the old tree's phases, the phase-seed function of `WorldSeedNumber` (the old derivation, so every random stream is the old one) and `WorldAgeHours`; it moves into `pz-core` at the cutover.
3. **Nav.** `PathService` is a resource (the request is a method, 9.2); `deliver_path_answers` is its one system, in the Nav stage; `Terrain` is a stand-in resource for the world plugin's terrain. The collision queries (`can_step`, `can_hop`, `can_climb_through`) live in the nav plugin, not in a world plugin that does not exist yet, as the old nav phase was "pathfinding and collision queries". The cache of the view uses a cheap three-integer hash instead of the standard hasher (about 4 percent of the tick; it decides no answer).
4. **Zombies.** Zombies are `hecs` entities with `Position`, `Facing`, `ZombieStats` and `Mind` (and the population's `ZombieLook`, `ZombieHealth`, `SitsAgainstWall`); a target is an `Entity`. The chain of 17.7 is built (below). The population is `logic::population` plus four systems in the World stage, registered only when the app has a `Population` resource when the plugin is built, so that the zombies it makes and removes are in place (applied at the stage boundary) when the Zombies stage runs, as the original updates the population first with nothing between.
5. **Door and object state.** The rules (`object_state`) are part of the `pz-world` object pipeline, which is the PWo step; no plugin was made for them. The harness `world_doors` passes through the new tree with the collision queries, the nav piece and the shared world rules.

**The Zombies stage**, 16 systems, in this order (the eleven of 17.7 and five the order of the original rules needs): `collect_players` (`Players`), `take_sounds` (`Sounds`), `collect_route_answers` (service to `RouteAnswers`), `receive_route_answers`, `drop_lost_targets`, `perceive_sight` (`SightNotices`), `perceive_hearing` (`HearingResponses`, the only system that draws), `decide_goal` (`GoalChanges`), `apply_goal_changes`, `choose_actions` (`Actions`: what each zombie is doing as its turn begins, and whether it follows a route, so that each acts once), `plan_routes` (`PlannedRequests`), `follow_routes` (`FollowOutcome`: moves, requests, sounds), `apply_moves`, `submit_route_requests` (`RouteTickets`; the requests of the two producers are merged in the order of the actions, so ticket numbers are the old ones), `store_route_tickets`, `post_zombie_sounds`. The rules are `logic/{answers,target,perceive,plan,follow,crossing,hearing,sight,reaction,route}.rs`, one function per rule; the old `step_zombie` (one function) and `ZombieSystem::update` (four passes) are gone. The follow rule N35 and the per-zombie streams (`for_stream(phase_seed, entity)`, drawn in the same order) are unchanged. The plan of the stage: 12 waves, 8 fused chains of 1, 1, 2, 2, 6, 1, 2 and 1 systems.

**Proof.** (1) The state hash (the state-hash method of the headless host: every entity with a place, its facing, goal, phase, route and pending request, and the sounds waiting) of seven harness scenes (a crowd round a wall, a moving target, sounds and reactions, sight of a walking player, a window, a fence, a door and a wall piece, no route, a target walking away) was recorded from the one-function version, then the 16-system chain reproduced it bit for bit on the serial path, on the pool with fusion off and with fusion on (4 threads); the first values are in `tests/state_hash.rs`, which now holds the same states hashed in the final form. (2) The five harnesses, `python3 tools/parity.py run NAME --tree new` against `--tree old`, give the same counts and byte-identical output files: `nav_paths` 8,384 rows, 8,273 lengths and 7,573 corner lists agree, 53 known routes differ; `nav_map_paths` 168 rows, 154 lengths and 154 corner lists; `zombie_senses` 35 checks hold, 0 fail, 2 known cases not modelled; `zombie_population` 59 checks hold, 0 fail; `world_doors` 956 of 956 agree. (3) Tests: nav 11 unit + the old integration tests + 3 on the scheduler; zombies 60 unit + 5 behaviour + 3 hash.

**Numbers** (release, one process, the same scene on both sides, median of 7 rounds, microseconds per tick, load average 2 to 3; raw file `crates1/apps/tick-compare/results-2026-11-07.txt`; the scene is a wall with zombies within reach of a player on the other side, so ticks hold route requests to the finder and the follow steps):

| Scene | old tree | new, one function | new, 16 systems (serial) |
|---|---:|---:|---:|
| 300 zombies, 600 ticks from the start (the burst of requests included) | 580.7 to 583.2 | 568.3 | 566.8 |
| 1,000 zombies, the same | 1,040.6 to 1,045.2 | 1,013.1 | 1,009.7 |
| 1,000 zombies, 1,200 ticks after 60 of warm-up (steady walking) | 868.7 to 869.6 | 846.9 | 854.9 |
| 5,000 zombies, 300 ticks | 5,170 to 5,189 | 5,117 | 5,091 |
| 5,000 idle zombies (player out of reach) | 107.0 | 107.0 (earlier scene, same shape) | 85.2 |
| 300 idle zombies | 6.8 | 7.0 | 6.0 |

The 16-system chain is not slower than the one function (the steady-walking row is 0.9 percent over, inside the 1.5 percent spread of the rounds; the others are equal or better) and is 2 to 3 percent faster than the old tree; idle crowds are 12 to 20 percent faster because the passes skip idle zombies. On the pool with four threads (1,000 zombies): old 1,051 and 1,046, new fused 1,061, new unfused 1,058 (1 percent over the old tree: the stage is one long dependency chain, so there is nothing to run side by side and the pool adds only its wake-up). Before the cache hash was changed the new tree was 8 to 10 percent slower on these scenes; the cause was not the scheduler but the standard hasher inside the finder's chunk cache (it was inlined in the old build and not in the new one, shown by `perf`), and the per-tick cost of the scheduler and the handoffs is not measurable in the idle scene.

**API friction found in `crates1/core`** (nothing changed in the public surface): (a) at most eight parameters per system, so one system needed a clippy allowance and two had to drop a resource (the tick rate is derived from `Time`); (b) a missing resource is a plan error with no optional parameter, so the population systems are registered conditionally at build; (c) no ports or `InAll`: two systems that produce route requests need two handoff types and a merge by order in the consumer; (d) an exclusive system cannot take a handoff, so there is no immediate-apply form after a normal system and the population is applied at a stage boundary in an earlier stage; (e) no liveness helper (a `Query<Entity>` and `view().contains` is used); (f) hecs query types are long and trip `clippy::type_complexity`, needing a type alias; (g) the lockfile identity of a package is its name and version, which forced the version split above. The one change in `crates1/core` was a compile repair: `src/lib.rs` declared `synthetic` and included the crate's `README.md`, both removed with the licence files, so the crate did not build; the two lines are gone (see `core/API.md`). The unit tests, `tests/scheduler.rs` and the `tick` bench of the core still depend on the removed files and do not build.

**Left.** The world, actors and vision plugins (the three old crates still read by path); door and object state as a plugin (inside the PWo step); `store_route_tickets` and the other bookkeeping systems could be folded into the planner's commands when the core has ports; the 5,000-zombie determinism run at 1, 2 and 8 threads on the real map; the batched fusion of 17.4 for the per-zombie systems (each of `perceive_*`, `plan_routes`, `follow_routes` walks the whole list of zombies; fusing them over one entity set is the performance step); the Lua, render and net users of the path service.


## 27. Names come from types (owner, 2026-11-07)

Owner decision: in el neither plugin nor system names are strings. A plugin's dependencies are type indices and its name is the type name; the port follows. Built in `crates1/core` the same day; the whole surface and the before and after of registration are in `crates1/core/API.md`.

1. **Plugins.** `Plugin::name()` is gone. A plugin is identified by its type (`PluginKey::of::<P>()`, a `TypeId`), shown as the type name trimmed to its last two path segments (`movement::MovementPlugin`; generic arguments are not part of the name). `dependencies()` returns `Vec<PluginKey>`, written `deps![InputPlugin]`, so a misspelt dependency does not compile. A plugin type added twice, a dependency that was not added and a dependency cycle stay plan errors. Generated plugins (the synthetic schedules of the tests and benchmarks build 25 to 100 plugins from one struct) use a numbered key (the `numbered` constructor of the key, with an overridden `key()`); game plugins never do.
2. **Systems.** `add_system(stage, f)` and `add_exclusive(stage, f)` take no name: the default is the last path segment of the function's type (`fall`), shown with the plugin's scope in front (`movement::fall`; the scope is the plugin's type name without module and without a trailing `Plugin`, in snake case). `.named("x")` overrides it, which a closure and a function registered twice need. Two systems with one shown name in one plugin, in any stage, are a plan error. The names are for plans, errors and counters; no ordering or hash depends on them, and the order of systems in the zombies stage is unchanged (checked by the order test and the recorded state hashes).
3. **Left as strings for now**, until the owner approves: stage names and the labels of `in_set`, `before_set` and `after_set`. el uses a `ScheduleId` constant for the stage and marker types for sets, and orders a system after another system's type. The audit of every other stringly-typed leftover of the public API, with a recommendation for each, is in `crates1/core/API.md`, "Audit: stringly-typed leftovers".
4. **Friction from the first slice, resolved in the same change.** `Option<Res<T>>` and `Option<ResMut<T>>` are system parameters (no access declared while the resource is missing), so the four population systems of the zombies plugin are always registered and do nothing in a world with no population. An exclusive system can take a handoff (`.takes::<T>()` on its builder, `Resources::handoff::<T>()` in its body). The limit of eight parameters stays. The test-only chaos executor and the synthetic schedules were rebuilt from the text the licence clean-up had left under `benches/` (the module sits behind the cargo feature `synthetic`, on for the crate's own tests and benches), and the crate README is back as a short page whose example is a doctest.

## 28. Typed stages, sets and errors; replacing a system (owner, 2026-11-07)

The owner approved the audit of the stringly-typed leftovers recorded in section 27 (item 3) ("whatever you think is next, I just want the port done and at parity"), then asked for el's system usurpation as well. Built in `crates1/core` the same day; the surface is in `crates1/core/API.md`, "Typed names".

1. **Stages are values.** A stage is a `Copy + Debug` value implementing `Stage` (`index(self) -> usize`); `App::new(&[SimStage::Clock, ...])` takes the ordered list, and `add_system`, `add_exclusive`, `add_boxed`, `run_stage_if`, `Runner::plan`, `order` and `system_name` take the values. The run order is the order of the list; the number only tells stages apart, so a stage defined by another crate needs no registry. `pz-stages::SimStage` implements the trait (the crate now depends on `pz-entities`; `STAGE_NAMES` and `SimStage::name` are gone). `StageId(usize)` is the numbered form for tests, benchmarks and the generated schedules, which no longer leak strings. An unknown stage, a stage listed twice and a condition on a stage the app lacks are plan errors.
2. **Sets are marker types.** `in_set::<L>()`, `before_set::<L>()`, `after_set::<L>()` key the set by `TypeId`; a typo does not compile. Not done: a warning for a set with users on one side only (a legal case with an optional plugin).
3. **Ordering against one system.** `after(f)` and `before(f)` take a function item. Every system made from a function joins an implicit set keyed by the function's type, and these two order against that set, so the planner has nothing new to learn. Nothing is ordered if no system was registered from `f` (same optional-plugin reasoning as for sets).
4. **`PlanError` is an enum** with one variant per case and the same `Display` sentences; tests match variants.
5. **Handoff statistics by type**: `Runner::handoff_stats_of::<T>()`; the name stays for display.
6. **Replacing a system (el's usurpation, ported with its five traps fixed).** `ctx.add_system(stage, new_fn).replaces(old_fn)` removes every system registered from `old_fn`, wherever it was registered (a plugin built later too), when the app is finished; el's rule that a replacement is global and by type is kept on purpose, so the rule of thumb stays: replace a strategy with one instance, not a phase over many entities. The five traps of el, and what the port does:
   - global and by type: kept (it is the feature), documented; every instance of the function is evicted;
   - set membership did not transfer, so a replacement escaped the run condition of the original: the evicted system's sets pass to the replacement, and so does its run condition (both must hold with the replacement's own). Ordering that named the evicted function (`after(old)`, `before(old)`, or a set it was in) therefore points at the replacement. The evicted system's own `before_set` and `after_set` do not pass; the replacement states its own;
   - two replacements of one function were a race on a hash map: `PlanError::TwoReplacements`;
   - not undoable: replacement is resolved once in `finish`, from the registrations, so there is nothing to undo; removing the replacing plugin from the app restores the original;
   - lambdas as targets: only a function item can be named; a closure cannot be replaced (documented on the method).
   Also guarded: a function nobody registered (`ReplacesNothing`, typo-proof), chains (`A` replaces `B`, `B` replaces `C` collapse onto `A`), a ring (`ReplacementCycle`) and a replacement in another stage than the replaced system (`ReplacementInOtherStage`, since the ordering that named it only exists inside its stage). The test of el's `replacement.hpp` (old, new and a dependent of old; new and the dependent run, old does not, new runs first) is `a_replacement_takes_the_place_of_a_system_and_the_ordering_that_named_it`, in both registration orders; no existing system uses `replaces`, so the state hashes and the parity harnesses are unchanged.
7. **Header lines.** The first line of every file under `crates1` now reads "Partial Rust port of the author's own engine (C++)." (the owner removed the BUSL licensing); licence text in the docs is left as it was.

Result: the workspace tests (core 9 unit, 32 integration and 1 doctest; zombies state hashes serial and pool with fusion off and on unchanged), `zombie_senses` and `nav_paths` through `--tree new` unchanged, and the tick benchmark within noise of the names pass (`crates1/core/benches/results-2026-11-07-typed.txt`; planning 0.31 ms and 1.80 ms, serial tick 1.10 us and 4.38 us).


## 29. Steps PT and PWo built: time, settings, climate, world, vision logic (2026-11-07)

Role: engine port (the one allowed exception to the engine freeze); our own old crates ported, no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/core/{settings,time}`, `crates1/plugins/simulation/{climate,world,vision}`; nav, zombies and `apps/tick-compare` rewired.

**Status.** PT: done for what the old tree has (below). PWo: done, gates held. Vision: only the logic of the old crate, as far as the zombie sight rule needed it (the plugin itself is step PM).

**PT.**

1. `settings` (`pz-settings`): all 11 files of the old crate are pure and sit in `logic/` (tests, probe `settings_probe` taken over; 50 old tests, 52 new). `Settings` is a resource; the file is read when the plugin value is made (two constructors, one from text and one from a file, which return a `Result`), because a plugin has no startup stage. No system: nothing writes settings during a run.
2. `time` (`pz-time`): core `Time` already had tick, delta, game scale; what the old tree had beyond it is the update pacing (mode and the frame-time multiplier of `crates/sim/src/{mode,multiplier}.rs`), which the clock and the body-rate rules read. It is its own plugin with a `UpdatePacing` resource and one system, `pace_update`, first in the Clock stage; `Time` got nothing added.
3. `climate` (`pz-climate`): `WorldClock` (old `crates/sim/src/clock.rs`, 10 tests) is a resource; two Clock-stage systems, `advance_clock` and `derive_world_age` (writes `pz_stages::WorldAgeHours`). The start options are read through a one-method trait because the old option set depends on the actors and items crates. Seasons, weather and temperature are unspecified in the old tree too, so there is nothing to port.
4. No harness covers settings, climate or time on either tree (`sim_time_lua` needs the Lua plugin); the gate is the ported tests: 75 pass across the three packages, 7 of them new (2 on the settings plugin, 5 on the clock stage).

**PWo.**

5. **Layout.** The old `crates/world/src` sits in `src/logic/` file for file (103 rows with vision in `TAKEN_OVER.tsv`); `lib.rs` re-exports each module under its old name, so `pz_world::view::SquarePos` and the like are unchanged in every reader. Only the files that touched the old entity store were edited (the handle of a promoted object is `hecs::Entity`, the store is the app's `hecs::World`, `types::Entities`).
6. **Plugin.** `Terrain` (resource: a boxed read, load and edit world; the map and the flat test world both fit), `ChunkDemand`, `StateRequests`, `RefusedEdits`; components `WorldObject`, `PlacedAt`, `CurrentState`; four World-stage systems, one rule each: `make_demanded_chunks`, `release_unneeded_chunks`, `record_state_changes`, `apply_world_edits` (exclusive: the boundary step). Each has a run condition, so an idle tick costs the conditions. The builder is the startup step: the plugin's recipe constructor builds the world before the app is made and hands it over in `build`. Door, window, curtain and switch state needs no further system: its rules stay pure (`logic/object_state`) and run inside the editor when an edit is applied.
7. **Nav and zombies.** The `Terrain` stand-in of nav is gone; both plugins use `pz_world::Terrain`, `NavPlugin` depends on `WorldPlugin`, and neither has a path dependency on the old `pz-world` any more. Doing so needed the sight law on the new world view, so `pz-vision`'s logic is taken over whole (`crates1/plugins/simulation/vision`, 73 tests, no systems yet). One interim exception remains: `pz-actors` (its `Position` and `Facing` only, which hold no world type) is still read by path from the old tree; it brings the old `pz-world` 0.0.0 into the lock file but no type of it crosses.
8. **Recorded choices.** (a) The old tree applied recorded edits after every phase; here once per tick, in the World stage after the requests are recorded in it. Nothing records edits yet; whoever does (Lua, characters) revisits the stage. (b) A run condition is read once at the start of the stage, so `apply_world_edits` runs when an edit is recorded or a request is waiting. (c) the edit error for a lost entity now carries the entity id (an hecs component error is not `Copy`). (d) The old crate listed `pz-items` as a dependency without using it; dropped. (e) Five map harnesses (`map_files`, `map_basements`, `map_noise`, `spawn_draw`, `map_extras`) are now `tree_aware`: their probes take `--out {engine_out}/...` and their compare scripts read `engine_out`.

**Evidence.** `python3 tools/parity.py run map_files map_basements map_noise spawn_draw map_extras world_doors nav_paths nav_map_paths zombie_senses zombie_population --tree both --fresh`: 10 of 10 pass on both trees with byte-identical output files (map_files 1, map_basements 3, map_noise 1, spawn_draw 1, map_extras 2, world_doors 2, nav_paths 28, nav_map_paths 3, zombie_senses 2, zombie_population 691 files). The counts are the old ones: `nav_paths` 8,384 rows, 8,273 lengths and 7,573 corner lists, 53 known differences; `nav_map_paths` 168 rows, 154 and 154; `zombie_senses` 35 checks hold, 2 known cases not modelled; `zombie_population` 59 checks hold; `world_doors` agrees on all cases. Tests: world 145 unit + 28 integration (the old 173, same) + 4 on the stage; vision 73 (same as old); nav and zombies suites pass with the zombies state hashes unchanged. Build and tick cost: `world_map_probe maps` and `map-noise` in release take 1.04 to 1.05 s on both trees for the same output; the tick benchmark with the world plugin in the headless host (`crates1/apps/tick-compare/results-2026-11-07-world.txt`): 1,000 zombies 1,017 us against 1,044 old (0.974), steady walking 860 against 867 (0.992; the typed pass measured 0.974, a 1.5 percent rise inside the round spread, the cost of four run conditions), 300 zombies 569 against 581 (0.979). Thresholds are unchanged.

**Left.** (1) The `vision` plugin proper (step PM): resources for the seen memory, systems, and the `vision` harness on the new tree. (2) `pz-actors` placement types (step PA), then the last path dependency on the old `pz-world` disappears from the lock file. (3) A system that records edits (the Lua and character plugins) and the stage question of 8(a). (4) `cargo xtask --tree new check-deps` fails on `pz-input`, which is the window and input agent's crate, not on anything here. (5) Settings, time and climate have no harness of their own; the world gate (342 shots) belongs to step PR.

**Decisions kept from the plugins' retired reference notes (settings, time, climate, world).** (a) Settings: the owners' switch declarations are not in the settings plugin; each domain plugin declares its own and passes them to `Registry::new`, and the client users of the settings are ported with the renderer. `lib.rs` re-exports the old module paths, so `pz_settings::load` and `pz_settings::Registry` still work. (b) Time: the calendar and the timer plugin of the core's `Time` notes are not ported, because no harness needs them; a stall is a host feeding `UpdatePacing::observe_interval` a longer interval before the tick; `sim_time_lua` waits for the Lua plugin. (c) Climate: the three edits to the clock file are that the day-length error is the clock's own `ClockError` (the old error type also held entity and item errors), the start options come through the one-method `StartOptions` trait, and the item-age conversion is `item_age_hours() -> f32` (the old return type belonged to the items crate); `world_age_in_hours` and `clock_reading_at_age` are the part of the old food-ageing file that the clock shares. The writable parts (`set_clock_time` outside a tick, fixing the raw multiplier) stay as methods; the hooks around them belong to the Lua plugin. (d) World: `lib.rs` keeps each module under its old name so no reader changes a path, and the only edited files are those that touched the entity store.

## 30. Steps PW and PI built: the window and input plugins and a client skeleton (2026-11-07)

**Built (role: implementer; Track P for the plugin structure, which follows the owner's engine; the old tree's platform code is taken over).** Two plugins and one app in the new tree, all on the scheduler of `pz-entities`, with a new `FrameStage { Pump, Input, Update, Last }` in `pz-stages` (`libs/stages/src/frame.rs`, next to `SimStage`).

- **`plugins/core/input` (`pz-input`, no window library in it).** A port of el's input core: `RawInputEvent`, all 150 `PhysicalKey`s, `DeviceId`, `Action` (an enum value resolved to a 64-bit number, so two enums with equal numbers never collide), `ActionData`, the five resources, the `input_map_*` and `action_state_*` functions, the nine systems in el's order (`input_cleanup` to `input_post_update`), and the binding and query surface as three views (`InputBindings`, `ActionQuery`, `ActionConsumer`). Chords (order-independent hash, one key degrades to a button), axis pairs, tap, hold and double tap with the global timing and per-mapping overrides, just-released after a release frame, relative reset, latched flags and consumable counters are all there. Choices: ordered maps instead of hash maps (the same answer on every run), the clock is a resource (`ResourceInputClock`, so the tests never sleep), `Option<Entity>` for windows. Added because the client needs them and they are generic: `ResourceMouseState` (pointer, buttons down, where each button last went down, every wheel step of the frame in order) and `ResourceTextInput`. 21 tests: el's 16 cases ported (8 mapping, 8 processing) plus 5 new.
- **`plugins/core/window` (`pz-platform`, the SDL3 backend).** A window is an entity with a `Window` component, a `PrimaryWindow` marker and a `WindowHandle`; `event_pump` and `event_flush` (Pump stage), `window_create` and `window_update` (Update), `window_cleanup` (Last). The pump polls, or waits when the loop allows (`ResourcePumpMode`, so an idle window rests instead of spinning); the flush turns the old crate's typed events into raw input (scancode table, mouse, wheel, gamepad with a deadzone), typed text, `WindowEvents`, and writes resize and focus into the component. The old crate's `event`, `keys`, `player`, `convert` and `tick` files are taken over (`TAKEN_OVER.tsv`, 5 rows) with their 20 tests. The library's handles may only be used on the thread that started it, so they sit in `MainThread<T>` (a checked cell, one of the two small `unsafe` files, the other is `WindowSurface`) and every system that touches them is exclusive. 37 unit tests plus 6 flush tests that need no window.
- **`apps/client` (`pz-client`, binary `pz-client`; named client-skeleton until section 45).** The old client's loop on the new plugins: `ClientControlsPlugin` binds the keys (WASD and arrows, plus and minus, R and Home, Escape) and runs five single-purpose systems (quit, reset, zoom, drag, pan); the camera rules are the old `ViewState` without its event handling. The renderer is not ported yet (step PR), so the scene thread, the swapchain, the sound start-up and the options are the old `pz-client`'s, used by path; `crates/client` got visibility changes only (the loop's helpers are `pub`, `open_for_window` is generic over the window handle traits) and still passes. 8 camera tests, 10 control tests through the whole input path.

**Gates.** `python3 tools/parity.py run client_window --tree new` (the scenario now declares `tree_aware = true` and a `[runner.new]`; `run_client.py` and `compare.py` read `PZR_TREE` and `PZR_ENGINE_OUT`): 5 of 5 cases pass on both trees. The pictures agree: the captured RGBA hashes of `start`, `drag`, `resize` and `term` are equal on the two trees (same camera, zoom and window size); `keys` differs by 0.3 tile of camera because the key hold times of `xdotool` are real time (the old tree differs from itself in the same way); every case equals its offscreen picture pixel for pixel. Timing: first picture 1076 ms against 1141 ms (limit 4000), idle pass 95th percentile 0.002 ms against 0.001 (limit 0.5). Bench (`apps/client/results-2026-11-07.txt`): event handling per frame 572 ns idle, 856 ns with three mouse moves, 1,550 ns with twenty, against 0 to 45 ns for the old `ViewState`; 0.003 to 0.009 percent of a frame; thresholds 1,200, 1,700 and 3,100 ns, only to be lowered.

**Skipped on purpose.** The SDL event watch for redraw during the OS's live resize (sdl3 0.22 has `add_event_watch`; the harness and the old client do not need it); `transparent` and `always_on_top` (no builder call in sdl3 0.22; the component keeps the fields); gamepad added and removed as window events; several windows and one input map per local player (the structure allows both; one window is made); input recording and replay, contexts of bindings, rebinding (not in el either); the Lua key table and the key binding file (waiting for a spec, 15.2).

**Left.** (1) The renderer plugin (PR) replaces the old client glue; the skeleton then drops its dependency on `pz-client`. (2) The scripted input file (`pzr-input/1`) as a raw-event source and a recorder (15.2). (3) The pz game actions with their bindings read from the options file, once the key-binding spec exists. (4) The event watch, if live-resize redraw is wanted. (5) `moving_exact.py`, `cadence.py` and `profiles_agree.py` still drive the old `pz-client`; they are not in the runner.

**Decisions kept from the retired reference notes (window, input, client skeleton).**

- Input is typed instead of sentinel: a window is an `Option<Entity>`, an action number is an `Action`, and the actions of an enum come through the `ActionEnum` trait (`action_enum!(MyEnum)`). Chords of equal length are tried in the order of their hash. There is one Input stage run once per frame, not el's two schedules; subtick offsets inside a frame are kept in `ActionData`. Not ported, nothing uses them: el's null checks on missing resources (a resource missing at registration is a `PlanError` here), the Subtick copies of the chain, the window handle's history configuration. Not found in el and not added: bindings by context or layer, rebinding persistence, recording and replay of input (15.2).
- The mouse state exists because the action state keeps only the newest value of an input per frame, which would lose where a drag began and how many notches the wheel turned. Nothing pz-specific is in the input plugin: the key table, the pan speed and the diagonal rule, the zoom steps and wheel notches, and the drag rule (the world follows the mouse; the anchor is where the button went down) are in the client skeleton.
- Window: the backend is started by the program on its main thread before the plugin is built, and without it the systems do nothing, which is how the flush is tested without a window. `window_update` applies only the difference between the component and the configuration last applied (kept in `WindowHandle`), where el re-applies every setting whenever the component is marked mutated; events from the real window write into both, so the update does not send them back. A close request stops the loop and is also reported as a `WindowEvent` (el deletes the window's entity and stops only on a quit event; the old client quit on both, and the harness relies on `term` and Escape). A window that loses focus gets release events for every key and button still held (the old client's focus loss let go of its keys and drag). A button event is preceded by the pointer position, so a press with no motion before it still knows where it happened. `WindowEvents` is a resource valid for the frame. Gamepads are opened and kept open as in the old crate; their events become raw input on the pad's own device with a deadzone of 0.1 as in el.
- Client skeleton, known differences from the old loop (the harness cannot tell them apart): two zoom-key presses inside one frame count as one (the action state keeps the newest state of a key per frame); the order inside one frame is reset, zoom, drag, pan (the old loop applied events in the order they came, then the pan); the time the pump waits is inside the tick, so the `wait for events` lap of the timing log also holds the input work (about 2 microseconds). The crate no longer depends on the old `pz-client`; only the pump benchmark does, as a dev dependency.

## 31. Step PA built: the items and actors plugins (2026-11-07)

Role: engine port (the one allowed exception to the engine freeze); our own old crates ported, no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/simulation/{items,actors}`, `crates1/plugins/simulation/zombies` (rewired), `crates1/apps/tick-compare` (character scene). Sources: `crates/items`, `crates/actors`, `crates/sim/src/{options,tunables,fluids}.rs`, `crates/sim/src/character/`, `crates/sim/src/world/{characters,movement,combat,items}.rs`, `crates/sim/tests/{scenario,sim_*_cases}`.

**Status.** PA: done for what the old tree has, gates held (below). The old `pz-actors`, `pz-items` and `pz-world` are no longer read by any plugin of the new tree.

**Choices recorded.**

1. **Items stay an arena.** `ItemStore` (items and containers by `ItemId` and `ContainerId`), `FluidTanks`, `ItemData` and `AcceptRule` are resources of `ItemsPlugin`; the Items stage has no system, as in the old tree (its phase was empty: an item changes when it is called, not per tick). Items are not `hecs` entities: every rule walks a container as one value and 1,199 oracle cases compare those walks; a rule that must tick over all items (rot, fuel) is the first reason to give an item components, and then that rule changes, not the store.
2. **Characters are entities.** A character is a `hecs` entity with `PlayerKind`, `BodyStats`, `Moodles`, `TraitSet`, `Skills`, `CarryState`, `Surroundings`, `Inventory` (a container id), `Injuries` and `Movement`, from `new_character`. `PlayerKind` moved here from the zombies plugin; `Position` and `Facing` are the actors plugin's too (a zombie has them and a player may), so nav, zombies and the benchmark now read them from `pz-actors` of this tree.
3. **Eight systems, one rule each, in the old stage order.** Characters stage: `set_carry_limit`, `refresh_moodles`, `set_heavy_load_level`, `remember_moodle_weight_reduction`, `update_body_stats`; Movement stage: `raise_short_deep_wounds`, `set_speed_variables`, `decay_added_pain`; chained with `.after`. The old `characters_phase` and `movement_phase` ran all the rules for one character, then the next; no rule reads another character, so the state per character is the old one (checked: 64 characters on the serial executor and on the pool with and without fusion give one state). The pure rules were already functions in `logic/` (taken over); the systems only read the components and the resources and call them.
4. **Random streams.** Neither stage draws, so no stream key changes. The one draw (the jam check) is a call that used the world's own stream, kept by the host with the same seed; a system that draws later derives one stream per entity from the stage's phase seed and the entity index, like the zombies chain.
5. **Options and gameplay numbers** (`SimOptions`, `SimTunables`) are resources of the actors plugin: they are made of the actors and items rule types, which is why the climate plugin reads the start options through a trait. The clock and the pacing the rules read come from the climate and time plugins (`WorldClock`, `UpdatePacing`); the plugin does not depend on them as plugins, so a host without a clock (the engine harnesses move it themselves) is possible.
6. **The calls of the Lua API** (weapon level, critical chance, jam check, base speed) are plain functions over the parts of a character in `ecs/calls/`; the headless `CharacterHost` and, later, the Lua plugin call them. A one-character update (`player:update()`) is the Lua plugin's question: the host updates every character; the likely answer is a marker component the systems filter on.
7. **Replication marks are gone for now.** The old update compared the body, moodles and carry state before and after and marked a changed character; the new tree has no replication, so nothing is marked (the net plugin decides: change cursors).
8. **The engine harnesses run on the new tree** through a test of the actors plugin: the old scenario runner (`crates/sim/tests/scenario`, four `sim_*_cases` mains) with `CharacterHost` in place of the old `World`; the scenario files of the four engine harnesses and of `sim_items` and `sim_body` are `tree_aware` (`{engine_out}`; `sim_report.py` reads `engine_out`), the four engine ones with a `[runner.new]` table naming `pz-actors`.

**Evidence.** `python3 tools/parity.py run sim_items_engine sim_body_engine sim_combat_engine sim_move_engine sim_items sim_body --tree both --fresh`: 6 of 6 pass on both trees with byte-identical output files (items 1,199 cases in 11 files, body 670 in 4, combat 179 in 3 with the 49 jam cases at 5 sigma, movement 374 in 10). The earlier ten (`map_files map_basements map_noise spawn_draw map_extras world_doors nav_paths nav_map_paths zombie_senses zombie_population`) again 10 of 10 identical (nav_paths 8,384 rows; zombie_senses 35 checks; zombie_population 59 checks; world_doors all cases). Tests: items 61 unit + 1 case runner; actors 85 unit, 22 spec rules, 5 tunables, 4 `sim_cases`, 28 engine case tests, 17 character and movement tests on the host (the old simulation's), 4 on the scheduler; zombies suites and state hashes unchanged. Bench (`crates1/apps/tick-compare/results-2026-11-07-actors.txt`, `TICK_COMPARE_SCENE=characters`): 1,000 characters 63.5 us per tick against 121.8 old (0.52), 10,000 characters 633 against 1,237 (0.51); the zombie scene after the rewiring 0.978 to 0.999 of the old tree. The characters row is not like for like: the old update also compared the body before and after for replication marks (the new tree does not mark yet), so the real cost of the scheduler cannot be read from it; it shows that eight single-purpose systems over components are not slower. The thresholds stay the zombie ones (within 5 percent, only to be tightened) and the character row is 1.0 or less.

**Gates.** `cargo xtask --tree new check-deps` ok (two rows added: `pz-items`, `pz-actors`), `--tree old check-deps`, `check-tree`, `check-silence`, `check-shared` (both trees; 116 new rows) and `tools/spec_names.py --check` pass; clippy `-D warnings` and rustfmt clean on `pz-items`, `pz-actors`, `pz-zombies`, `pz-tick-compare`.

**Lock file.** The old `pz-world` 0.0.0 (and the old `pz-actors`, `pz-items`, `pz-sim`) is still in `crates1/Cargo.lock`, but only through `apps/tick-compare`, which keeps the old simulation under `*-old` names as the thing it compares with; no plugin reaches it. It leaves the lock file when the benchmark is removed at the cutover.

**Left.** (1) The probes `items_probe` and `actors_probe` (harnesses `data_items`, `data_appearance`, `data_scripts`) stay on the old tree with those harnesses; the files they run are in `logic/`. (2) The old `crates/sim/tests/{ticks,paths,zombies,population,collision_real_world,door_states,world_edits}.rs` belong to other plugins and are covered by their suites. (3) `crates/sim/src/shutoff.rs` (the day the water, electricity and alarm batteries stop) and the world options are not character code and were not moved; the Lua and world steps decide. (4) Items as entities, replication marks and the one-character update, as above. (5) The Lua plugin's users of the calls in `ecs/calls/` (PL).

## 32. Nav split into single-purpose systems; the searches of a tick run side by side (2026-11-07)

Role: implementer on our own code (engine port, the one allowed exception to the engine freeze); no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/simulation/nav` (new `logic/searcher.rs`, `ecs/handoffs.rs`, `ecs/resources/search_workers.rs`, `ecs/systems/{accept_path_requests,run_path_searches}.rs`, `types/path_ask.rs`, `tests/path_batches.rs`, `tests/support/`), `crates1/plugins/simulation/zombies` (`submit_route_requests`, `store_route_tickets`, `RouteDesk`), `crates1/plugins/simulation/world` (the terrain's `view` returns `&(dyn WorldView + Sync)`, one line), `crates1/apps/tick-compare` (burst scene, `TICK_COMPARE_WORKERS`). Section 9.2 says `request` stays `ResMut<PathService>` and runs the finder at once; that was the first slice, this section replaces it.

**What changed.** `PathService::request` ran the whole search at once, serially, inside the asking system. Now three systems, one thing each:

1. `nav::accept_path_requests` (Zombies stage): `In<PathRequests>` to `Out<PathTickets>`. Gives each request its ticket in the order handed over and records the tick it was asked in. Nothing is searched.
2. `nav::run_path_searches` (Zombies stage, `.after(accept_path_requests)`): answers all requests accepted in the tick as one batch over the terrain as it is now and parks the answers in the `AnswerQueue` in ticket order. The searches are pure queries over the read-only view, so a batch of two or more is spread over worker threads.
3. `nav::deliver_path_answers` (Nav stage): unchanged, three updates after a lone request.

The asking plugin has one system that returns `PathRequests`: `zombies::submit_route_requests` no longer holds `ResMut<PathService>`; it sorts the planned and the followed requests by the order of the actions and returns them. `zombies::store_route_tickets` takes `In<PathTickets>` instead of the zombies' own `RouteTickets` (gone, with `RouteDesk::ask`, which nothing called any more). In the plan of the Zombies stage the two nav systems sit between `submit_route_requests` and `store_route_tickets` (the stage has 18 systems). `PathService::request` stays for callers outside the scheduler (tests, probes): it is `accept` and one search in one call.

**The search algorithm stays in `logic/`**: `PathFinder` is unchanged. New is `Searcher` (a finder and the `NavCache` of squares it read, the state one thread needs). `SearchWorkers` keeps a rayon pool of its own (`pz-nav-N`, started when the first batch that needs it comes; not the scheduler's pool, so the nav plugin does not depend on the executor chosen) and a stock of searchers behind a mutex: each worker takes one, answers a run of consecutive requests, puts it back with what it read, so caches stay warm from tick to tick. The batch is cut into runs of consecutive requests (four per worker), and the runs are joined in order. `SearchPolicy { workers, parallel_from }`; default: the cores up to 8, from 2 requests; `serial()` on the policy is one worker. `PathService::set_search_policy` changes it.

**Why the answers cannot change.** A search reads only the world (read-only through `&(dyn WorldView + Sync)`) and the finder's own buffers; the chunk cache is a memo keyed by chunk revision, so a cold or a different searcher gives the same square. Tickets are given before the search, in the order handed over; the queue is fed in ticket order after the search. Nothing between the end of `submit_route_requests` and `run_path_searches` edits the terrain (a chunk edit has a revision the cache checks anyway). The 3-update delay and the delivery order are the `AnswerQueue`'s and are untouched.

**Choices recorded.**

1. **Typed handoff, not components.** The requests are a handoff; the tickets come back in a second one, so no `Mind` component carries a request. Limit found: a handoff has one producer, so a second asking plugin (players' routes, Lua) needs ports or has to hand its requests to the same system (the friction item c of section 26); and `NavPlugin` alone does not plan (`NoProducer`), an app needs an asking plugin.
2. **A pool of its own for the batch.** The scheduler's pool is not visible to a system, and `Executor::Auto` decides per stage, not per batch. The batch decides by its size (the break-even rule of 19.5 item 7, applied inside the system): measured, a lone request is 181 microseconds serial and 188 with the pool (hot), two requests 358 against 209, so the threshold is 2.
3. **The terrain's view is `Sync`.** `EditableWorld` already required `Sync`; the method now says so in its type.

**Proof.** (1) `python3 tools/parity.py run nav_paths nav_map_paths zombie_senses zombie_population world_doors --tree both --fresh`: 5 of 5 pass on both trees and the output files are equal (28, 3, 2, 691 and 2 files; nav_paths 8,384 rows, 8,273 lengths and 7,573 corner lists, 53 known routes differ; zombie_senses 35 checks hold; zombie_population 59; world_doors all). (2) The recorded state hashes of the seven zombie scenes are unchanged on the serial path and on the pool with and without fusion (4 threads), and a fourth test runs them with the serial executor and four search workers from one request (`ParallelSearches`). (3) New tests (`nav/tests/path_batches.rs`): batches of 1, 8, 64 and 256 requests (a walled world with routes and failures, zombies and players) through the systems give the same answers, the same delivery order and the same tickets on 1, 2 and 8 workers; the workers' answers equal a lone searcher's, the second round with warm caches; the threshold leaves small batches to the caller; ticket numbering. The zombies order test lists the two nav systems. Tests: nav 11 unit + 5 batches + 3 service + the old integration tests; zombies 60 unit + 5 chain + 4 state hashes.

**Numbers** (release, one process, median of 7 rounds, load average 2 to 3, 32 hardware threads; raw file `crates1/apps/tick-compare/results-2026-11-07-nav-batch.txt`). Burst scene, microseconds per burst of N requests (accepted and searched):

| Requests | old tree | new, serial | new, 8 workers | parallel/serial |
|---:|---:|---:|---:|---:|
| 1 | 186.5 | 181.4 | 188.4 | 1.04 |
| 8 | 1,341 | 1,306 | 314 | 0.24 |
| 64 | 10,431 | 10,143 | 1,516 | 0.15 |
| 256 | 44,690 | 43,401 | 6,867 | 0.16 |

The parallel batch is faster from two requests (358 against 209 microseconds), so it is the default; below two it stays serial. Zombie scenes (microseconds per tick, old tree, new serial with `TICK_COMPARE_WORKERS=1`, new with the default policy): 300 zombies 582.2, 567.8, 91.0; 1,000 zombies 849.5, 831.5, 343.0; 1,000 steady walking 938.6, 921.6, 515.9; 5,000 zombies 1,855, 1,821, 1,291; idle crowds 107.0 against 86.0 (5,000) and 6.9 against 6.2 (300). The serial rows are 1.8 to 2.5 percent under the old tree (the existing rows are not slower; the earlier tables of section 26 and 31 were taken on other days and the old tree's own rows moved between them, so only the same-run ratios mean anything). The large gains of the default rows are the searches: in these scenes the finder is most of the tick (a crowd that routes round a wall asks again at corners), and the eight workers take it down to a sixth of the serial time. The burst rows measure the service (accept, search, park), not a whole tick: the scheduler adds the two calls of the systems, a few hundred nanoseconds, which the zombie rows include.

**Left.** (1) Ports or `InAll` in the core, so that a second asking plugin does not share a system. (2) The pool's cold wake-up after a long idle (the burst rows run back to back, so the pool is hot; the zombie rows have ticks between bursts and still gain). (3) The 1-core case is only reasoned (`available_parallelism` is 1, so workers is 1 and every batch is serial); not run. (4) The 8-worker figure is for this machine; the policy is data, the owner may set it in the engine settings.


**Decision kept from the retired reference notes (nav).** `chunk_hash.rs` is a cheap hash for the cache key, which made the cache lookup about 4 percent cheaper than the old tree's; it decides no answer. The probes and tests that edit a world use the app's hecs world (`pz_world::types::Entities`).

## 33. Step PM built, except audio: vision, vehicles, light and animals (2026-11-07)

Role: engine port (the one allowed exception to the engine freeze); our own old crates ported, no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/simulation/{vision,vehicles,animals}` and `crates1/plugins/runtime/light`, `crates1/libs/stages` (one stage), `crates1/apps/tick-compare` (a vision scene). Sources: `crates/vision`, `crates/vehicles`, `crates/light`, `crates/animals`, `crates/climate`.

**Status.** PM: done for vision, vehicles, light, animals and the climate extras (none exist); audio is a separate task. Gates held (below).

**What the old tree had.** Vision: the rules, and two methods that were the "per tick" work but that nothing in the old simulation called (the probe and the renderer's cut-away flags did): `ClientVision::update` (cone, shape, flags, seen memory for one viewer) and `ServerSight::update` (the server's block for one player). Vehicles: one pure rule (the crawl-in positions of a vehicle script), used at script load. Light, animals and climate: empty shells with one doc line each. So only vision has anything to run per tick.

**Choices recorded.**

1. **A Vision stage.** `SimStage::Vision` is added last (`STAGE_COUNT` 12), because the old tree had no phase for vision; last keeps every earlier stream key. It reads the world and the characters after everything has moved.
2. **The client chain is four systems, the server's block one**, in `vision`'s `ecs/systems`: `move_view_cone`, `shape_view`, `work_out_sight`, `remember_seen_squares` (chained) and `update_server_sight`. The old `ClientVision` struct (four jobs in one `update`) is gone; its one pure middle step is the function `view_field`. A viewer is an entity (`Viewer`, `ViewRadius`, `ConeState`, `ViewShape`, `SightField`); a connected player has `PlayerSquare` and `ServerSight`; the seen memory, the constants and `MapLoading` are resources. `ViewFrame` is replaced by the viewer's own components, which render reads.
3. **Per-viewer loop order.** The old code ran all four steps for one viewer and then the next; the systems run each step over all viewers. No step reads another viewer and the memory is keyed by player, so the state is the same; the harness output files prove it.
4. **Who fills `Viewer`.** Whoever owns the character writes the `ViewerState` before the stage (host, probe, later the actors and light glue and the Lua plugin). The brightness inputs stay fields of the state, because the light plugin has no rule.
5. **Vehicles, light and animals have no plugin value.** A plugin with no system and no resource is empty code. `pz-vehicles` holds the crawl rule as logic and the probe (the physics plugin, 20.4, adds the plugin); `pz-light` and `pz-animals` are empty packages with the old crates' names, so a later crate repoints with one path and the cutover keeps the package set. The old vehicles crate's unused dependencies (actors, items, world, nav) are dropped.
6. **Nothing reads these by path from the old tree** in the new one (nav and zombies already used the new `pz-vision`); `apps/tick-compare` names the old vision as `pz-vision-old`.

**Evidence.** `python3 tools/parity.py run vision --tree both --fresh`: passes on both trees with the same numbers as before (36 scenes could-see 98.20, can-see 97.82; doors 97.89/97.87; fences 99.26/99.87; state 99.41/99.83; levels 98.99/99.33; diagonals 96.45/98.41; server rule 27 differing squares) and `SAME vision (281 files)`. The probe's client branch now drives the plugin, one `VisionHost` per scene; its server branch calls the field rule over the listing's area (the probe's area is not the server's 96 by 96 block). `data_scripts`, the harness of the crawl rule, is not `tree_aware` (its content and trait probes write fixed paths under `.local/engine` and `actors_probe` is not in the new tree, section 31 "Left"); the new crawl probe was run beside the old one with `--out` into a scratch folder: 241 vehicles, byte-identical. Tests: vision 53 unit (the old 57 minus the 4 client tests that moved), 16 integration (the old ones) and 6 on the scheduler (the 4 moved, the system order, the server block following the player and waiting while the map loads); vehicles 1 (the old). Bench (`crates1/apps/tick-compare/results-2026-11-07-vision.txt`, `TICK_COMPARE_SCENE=vision`, release, 200 ticks, 7 rounds, microseconds per tick of the four client systems against the old `ClientVision::update` for the same viewers, radius 14, settled cones): 1 viewer 154.1 against 154.6 (0.997), 24 viewers 4,841 against 4,856 (0.997). Threshold: new within 5 percent of old, only to be tightened.

**Gates.** `cargo xtask --tree new check-deps` (rows added: `pz-vehicles`, `pz-light`, `pz-animals`; `pz-vision` gains the scheduler and stages; `pz-tick-compare` gains `pz-vision`), `check-tree`, `check-silence`, `check-shared` (both trees, 3 rows added, the `client.rs` row reworded), `--tree old check-deps`, `tools/spec_names.py --check`, clippy `-D warnings` and rustfmt on `pz-vision`, `pz-vehicles`, `pz-light`, `pz-animals`, `pz-stages`. The benchmark app's clippy shows two `unused mut` in the burst scene another agent was adding to the same file; not from this step.

**Left.** (1) The glue that fills `Viewer` from a character, the light plugin's brightness, saving the seen memory (`pz-save`), the level-step rule (written, not connected), and the Short Sighted trait, room marks (unspecified in the old tree). (2) A `tree_aware` `data_scripts` (needs the content and actors probes in the new tree, or a probe-kit that reads `PZR_ENGINE_OUT`). (3) The vision plugin's per-system bench is the chain only; the old tree has no per-step cost to compare. (4) Audio (separate task).

## 34. Step PM built: the audio plugin (2026-11-07)

Role: implementer, engine port (the one allowed exception to the engine freeze); our own old crate ported, no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/runtime/audio`, `crates1/libs/stages` (one stage), `crates1/apps/tick-compare` (an audio scene). Sources: `crates/audio`, `crates/client/src/audio.rs`.

**Status.** PM: done, audio included. The Lua-visible sound surface is the Lua plugin's (PL). Gates held (below).

**What the old tree had.** The audio crate was never called by the simulation: the client picked the backend from the settings and `PZR_AUDIO`, then once per frame set the listener to the followed position and stepped the backend; the Lua sound API called the backend directly. The crate holds the backend trait (a request interface: every call returns at once), three backends (silent, recording, the user's FMOD loaded at run time on its own audio thread), the sound script table, the emitter model, the event catalogue and the paths of the banks. There is no music or ambient logic in it; that is in the Lua sound surface.

**Choices recorded.**

1. **An Audio stage.** `SimStage::Audio` is added last (`STAGE_COUNT` 13), after Vision, because the old tree had no phase for audio; last keeps every earlier stream key and means a sound posted by any stage of the tick is played in the same tick.
2. **The sim posts, a system plays.** `SoundRequests` and `MixChanges` are mailbox resources (plain data from `types/`); anything before the Audio stage posts. No sound id comes back from a post; a caller that needs one (the Lua sound API) uses `AudioDevice::backend()`. Events and handoffs were not used: a handoff lives for one tick and has one producer, and a mailbox taken by one system fits sounds from many plugins.
3. **Four systems, one job each**, chained: `change_mix`, `play_sound_requests`, `move_listeners`, `step_backend`. The order is the old client's (the game's calls, then the listener, then the frame update). A listener is the actors plugin's `Position` of a character with `LocalListener`; the old client passed the followed camera position, which the client skeleton sets on that character.
4. **The platform layer is taken over, not rewritten.** The FMOD loader, the silent and recording backends and the audio mode go to `src/backend/`, the trait and the model to `src/logic/`; the trait is unchanged, so a call trace from the new tree is the old one. `AudioDevice` is the old `ClientAudio` as a resource (the backend sits behind a lock because resources are shared between threads and a backend is only `Send`). `unsafe` stays in `backend/fmod/sys` only.
5. **Silence.** The plugin inserts a silent device unless the host inserted another; opening a library takes `AudioDevice::start` with a mode other than `off`, and every tool still sets `PZR_AUDIO=nosound`. No test or probe of this step opens a sound device; the one that loads FMOD (`banks_probe`) asks for the no-sound output itself and runs under `silent_environment`.
6. **One change to old code, mirrored.** The summary line of `banks_probe` held the bank load time, so no two runs wrote equal files. The time goes to stderr in both trees and the compare script stopped printing it; the frozen file of the L0 freeze listed `audio_banks.jsonl` as unstable and now it is stable (the freeze should be refreshed at the next L0 step).

**Evidence.** `python3 tools/parity.py run audio_banks --tree both --fresh`: passes on both trees (5 banks, 4,620 events, 214 buses, 17 VCAs, 43 global parameters, 3,403 of 3,439 script events resolve, library 2.03.09) and `SAME audio_banks (1 files)` (4,883 lines, byte-identical). `lua_audio_surface` needs the Lua host and stays on the old tree until PL. Tests: audio 72 unit (the old 61, 5 of the client's choice tests, 5 of its device tests, 1 for the millisecond conversion) and 6 on the scheduler (idle tick, requests in order, mix before sounds before the listener before the step, the listener following its character, one pause for focus, a plugin without a host device runs silent). Bench (`crates1/apps/tick-compare/results-2026-11-07-audio.txt`, `TICK_COMPARE_SCENE=audio`, release, 20,000 ticks, 7 rounds, microseconds per tick; the same calls on the silent backend, the old side direct, the new side as posted requests plus the four systems): 0 sounds 0.1 against about 0.0, 1 sound 0.4 against 0.3, 16 sounds 5.4 against 4.9 (1.09), 64 sounds 23.8 against 22.7 (1.05), 256 sounds 110.7 against 105.3 (1.05). The fixed cost of the stage is about 0.1 us per tick; the rest is the request itself. Threshold: new within 5 percent of old from 64 sounds a tick, within 10 percent at 16, plus at most 0.15 us a tick fixed; only to be tightened.

**Gates.** `cargo xtask --tree new check-deps` (rows added: `pz-audio`; `pz-tick-compare` gains `pz-audio` and `pz-stages`), `--tree old check-deps`, `check-tree`, `check-silence`, `check-shared` (21 rows added), `tools/spec_names.py --check`, clippy `-D warnings` and rustfmt on `pz-audio`, `pz-stages` and `pz-tick-compare`.

**Left.** (1) The Lua-visible sound surface and its harness `lua_audio_surface` (PL): the sound manager, ambient and music state, the bank loader and the emitter objects call the logic and `AudioDevice::backend()`; music and ambient have no system until then. (2) Reading focus events into `MixChange::PauseForFocus` and building the choice from the command line, in the client skeleton. (3) Emitters as components (an emitter that follows its owner each tick) once the Lua plugin shows what it needs; today the emitter is the old value with `&mut dyn SoundBackend` arguments. (4) The fallback mixer (never built).


**Decisions kept from the retired reference notes (audio, vehicles, light, animals).** Audio request names are `Cow<'static, str>`, so a fixed name costs no allocation. `choice.rs` is the old client's reading of the settings text, the command-line pairs and the variable into a mode, over the settings plugin's `load_audio`. A posted `Play` hands no id back, because the post is a mailbox and the sound starts in the Audio stage. The fallback mixer (`audio.mode=fallback`) was never built and still runs silent. The old vehicles crate's parts and seating were never used and are dropped. Light and animals are empty packages because there is no rule to port; the brightness of the viewer's square is an input of `ViewerState` until a light rule exists.

## 35. Step PL built: the Lua host (2026-11-07)

Role: implementer, engine port (the one allowed exception to the engine freeze); our own old crates ported (`crates/lua-api`, `crates/lua-ports`), no decompiled source or shipped Lua behaviour read beyond what the existing harnesses run. Code: `crates1/plugins/runtime/lua` (package `pz-lua-api`), `crates1/plugins/runtime/lua_ports` (`pz-lua-ports`), `crates1/apps/tick-compare` (a Lua scene). The owner's layout decision of this day applies: Lua is not a simulation plugin, so both packages sit under the third namespace `plugins/runtime/`.

**Status.** PL: done for what the old tree has; gates held (below). Hooks are the mechanism with nothing posting yet; the one thing left for them is lending the scheduler's world to the VM inside a tick (Left, 1).

**What the old tree had.** `pz-lua` (the patched LuaJIT, bridge, handles, compat tests, 6,182 lines, no world coupling) and `pz-lua-api` (about 8,550 lines: 6,460 pure surface, boot, event and probe code; about 2,090 coupled to `pz_sim::World`, the entity store and the other simulation crates: the sim API classes and the stale-handle check). `pz-lua-ports` is a doc comment. The old hook points (`HookPoint`) ran Rust closures only ("there is no Lua here yet"): nothing in the old tree posted an event to Lua, asked for a route from Lua or made a world edit from Lua.

**Choices recorded.**

1. **The runtime stays shared.** `pz-lua` has no world coupling (it depends on `pz-core` only): group A, used by path from `crates/lua`, moved into `crates1/libs/` at the cutover. Nothing of it was re-derived.
2. **Layout.** `src/logic/` holds the pure part taken over file for file (`surface/`, `install`, `packages`, `stubs`, `oddities`, `boot/`, `host/` with the event registry, `probe/`); `src/ecs/sim_api/` the coupled classes, edited; `src/ecs/` the handle check, `WorldCalls`, the one-character update, the plugin, resources, system and thread-local; `src/types/` the plain event. `lib.rs` re-exports under the old names (`pz_lua_api::SurfaceList`, `::probe`, `::sim_api`), so the old tests and probes needed only the world swapped. 71 files are listed in `TAKEN_OVER.tsv` (13 identical: the Lua shims and files with no change; the rest edited, each with its reason).
3. **The world the classes borrow is the actors plugin's `CharacterHost`** (`SharedWorld = Rc<RefCell<CharacterHost>>`): it owns the scheduler's world and resources, so a class reads and writes the same `ItemStore`, `FluidTanks`, `WorldClock`, `UpdatePacing`, `SimOptions`, `CombatConfig` and character parts the systems run on. The methods the old `World` had and the host lacks are the trait `WorldCalls` (`clock_mut`, `options_mut`, `raw_multiplier`, `set_day_length_minutes`, `update_clock`, `injuries_mut`, `update_one`), each a line or two over a resource or component. `OptionStore` implements the climate plugin's `StartOptions` beside the actors plugin's `OptionSource`.
4. **Handles.** A character is a `hecs::Entity`; Lua names it with `Entity::to_bits` and kind code `CHARACTER_KIND`; `Target::Player(Entity)`. The stale-handle check asks `World::contains` (the generation is in the bits, so a reused slot is not the old character); a live entity under another kind code is `WrongKind`, as before. The old `EntityHandleResolver` and `SharedEntities` are gone (the old entity store is gone); `tests/handles.rs` is rewritten for hecs and keeps the six cases.
5. **`player:update()` for one character.** The actors systems run over every character. `update_one_character`: when the character is the only one, the host's plain update runs (no extra cost); otherwise the character is moved with its id into the runner's world alone, the stages run, and it is moved back (the others wait in a spare world). No system of the actors plugin changed; the alternative, an `UpdateScope` resource read by eight systems, was left out for a call that scenarios and mods make rarely. Tests: three (others untouched, ids and inventory kept, a missing character is an error).
6. **Hooks are boundary steps.** `LuaPlugin` inserts the `LuaEvents` mailbox and the `LuaEventErrors` list and registers the exclusive system `deliver_lua_events` in the Clock stage ("tick start") and the Audio stage ("tick end"); the plugin can be built for other stages. Rust code posts a `LuaEvent` (a name and plain arguments) from any stage; the next boundary hands it to the `Events.<name>` handlers in the order posted; a failing handler does not stop the others and is recorded; an event with no host is dropped and recorded. A Lua VM is `!Send` and a resource must be `Send + Sync`, so the VM is not a resource: the host that owns the simulation thread installs the booted VM's event registry in a thread-local (`install_registry`), and the delivery steps, being exclusive, run on the calling thread on every executor. Lua never runs inside a parallel wave. An exclusive system keeps the order of registration, so `LuaPlugin` is added after the plugins of its boundary stages. Four tests on the scheduler (order of delivery, failing handler, no host, the steps' places).
7. **World edits (the question of the world plugin's note 2).** The old Lua surface made none (squares and the cell are read-only stand-ins), so no recorder was ported. The decision: a handler that must change the world posts a `StateRequest` into the world plugin's `StateRequests`; since Lua delivery happens at the start of the tick (before the World stage), the World stage of the same tick records and applies it and the edit is in force for the rest of the tick; a request made at the end of a tick takes effect in the next tick's World stage. `apply_world_edits` stays where it is.
8. **Paths (the asking side).** The old surface asked for no route. A handler that does calls `PathService::request` through the resources from an exclusive step (the nav plugin's way in for callers outside the scheduler) and reads the answer with `take_answer` three updates later. It needs no second `PathRequests` producer, so the friction item of section 26 does not bite. No code added: nothing calls it.
9. **Sound.** The Lua sound calls hand a sound id back, so they cannot use the audio plugin's mailbox (a posted request has no answer until the Audio stage); they call the backend itself, as the audio plugin's note said. `SharedSoundBackend` puts one backend behind `Arc<Mutex<..>>` and passes every call of the backend trait through: `audio_device(report)` gives the audio plugin's `AudioDevice` over one clone, and `SoundHost::over` takes another. The Audio stage still steps the backend and plays what Rust posts; a `Stop` posted for an id Lua started stops that sound (test). No change in the audio plugin. The probes and tests use the recording backend; every tool sets `PZR_AUDIO=nosound`.
10. **The probes** write to `$PZR_ENGINE_OUT` by default (the runner sets it), else `.local/engine`; the scenario files pass `--out {engine_out}/...`. The compare scripts of `lua_api_surface`, `lua_boot_globals` and `lua_audio_surface` read `engine_out`; the five `sim_*_lua` compare scripts already did (`sim_report.py`). All eight scenario files are `tree_aware`; `sim_time_lua` has `[runner.new]` (no `pz-sim` in the new tree).
11. **`pz-lua-ports`** is an empty package with the old crate's name and one dependency, the Lua plugin.

**Evidence.** `python3 tools/parity.py run lua_api_surface lua_boot_globals lua_audio_surface sim_time_lua sim_body_lua sim_combat_lua sim_items_lua sim_move_lua --tree both --fresh`: 8 of 8 pass on both trees and `trees: 8 of 8 compared harnesses have equal output files` (surface 1 file; boot globals 1; audio surface 1 with 21 classes, 23 globals, 6 events, 150 of 284 signatures implemented, 0 differences; time 466 of 466 cases in 7 files; body 670 of 670 in 4; combat 130 of 130 in 2; items 1,199 of 1,199 in 11; movement 374 of 374 in 10). Tests of the new crate: 123 pass (the old crate's tests with the world swapped, plus 9 new). Old tree: `pz-lua` unchanged, its own tests stay there.

**Bench** (`crates1/apps/tick-compare/results-2026-11-07-lua.txt`, `TICK_COMPARE_SCENE=lua`, release, 20,000 ticks, 7 rounds, microseconds per tick; each side updates one character and runs the same script, which reads the character's hunger N times; the old side through the old `pz-lua-api`, the new through the Lua plugin's classes): 0 calls 0.3 against 0.6 (the new tick is the scheduler's 13 empty stages, the old two direct phases), 10 calls 2.4 against 2.7 (1.12), 100 calls 20.5 against 20.2 (0.98), 1,000 calls 201.6 against 194.1 (0.96). The Lua call itself is as fast as before or faster. Threshold: new within 5 percent of old from 100 calls a tick, plus at most 0.4 us a tick fixed; only to be tightened. The two empty delivery steps of `LuaPlugin` were not timed separately.

**Gates.** `cargo xtask --tree new check-deps` (rows added: `pz-lua-api`, `pz-lua-ports`; `pz-tick-compare` gains `pz-lua` and `pz-lua-api`), `--tree old check-deps`, `check-tree`, `check-silence`, `check-shared` (both trees, 71 rows added) and `tools/spec_names.py --check` pass; clippy `-D warnings` on `pz-lua-api`, `pz-lua-ports` and `pz-tick-compare` (all targets) is clean; rustfmt clean on the three packages. `cargo fmt` of the allowed-dependencies file reports differences at two places that are not from this step.

**Paths changed after the owner's namespace decision:** the Lua packages were first made under `plugins/core/` and moved to `crates1/plugins/runtime/lua` and `crates1/plugins/runtime/lua_ports` before any gate was recorded; the workspace members, the path dependencies (`pz-time` at `../../core/time`), `xtask/src/allowed_new.rs`, `TAKEN_OVER.tsv`, `DIRECTORIES.md`, the 12.3 table row and the tick-compare manifest name the new paths.

**Left.** (1) Lending the scheduler's world to the VM inside a tick: a Lua call made while the host steps finds the `CharacterHost` busy and raises an exception, as the old `World` did, so a handler delivered by the boundary steps can post and read events but not read the world; the likely design is a scoped lend of the hecs world and the resources into the `Host` for the length of the delivery step (the world moved into the host's cell and back, as `update_one_character` moves a character). (2) Nothing posts a Lua event yet (the tick, a new game, a character created) and nothing from Lua posts a world edit or a route request; the decisions are above, the first caller writes the code. (3) The sound host's emitters are still the old values, not components that follow their owner each tick (audio note, left 3). (4) The mod loader (`mods_load_baseline`, `data_mods`) is not Lua-host work in either tree and is untouched. (5) The two empty delivery steps' cost per tick is not measured on its own.

## 36. Step PR, first run: the assets plugin and the renderer's app (2026-11-07)

Role: implementer, engine port (the one allowed exception to the engine freeze); our own old crates `assets`, `render-shared`, `render-vanilla`, `render-enhanced` and the render parts of `client` ported, no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/runtime/assets` (`pz-assets`) and `crates1/plugins/runtime/renderer/{shared,vanilla,enhanced}` (`pz-render-shared`, `pz-render-vanilla`, `pz-render-enhanced`). The owner's namespace decision of the same day put both under `plugins/runtime/` (not `simulation/`); the lead moves the older plugins later.

**Status.** PR: first run done for steps 1, 2 and 4 of the order of work (assets, Extract/Plan/Check, the vanilla pipeline and the world gate), step 3 for the CPU half of Canvas (atlas packing, the draws) and the offscreen pixels; the GPU painting of a canvas and Compose are still the vanilla crate's plain code outside the app, and step 5 (the client skeleton on the new renderer) is not started. The "Left" list below is the next run's work.

**The layout.** Rule kept from the owner's decision: `logic/` holds functions (and the constants and test data of those functions), `types/` the data a picture is made of, `ecs/` the plugin, the stages, the resources, the handoffs and the systems.

1. **`pz-assets`** (`plugins/runtime/assets`). `logic/` has the pack reader, the PNG pages and the depth pictures (taken over, 11 tests); `TexturePacks` is a resource (the old `PackStore`: pages, the index from sprite name to sub-texture, the problems of unreadable packs; a cheap clone shares the pages); `AssetsPlugin::open(install)` reads the packs when the plugin value is made (as the settings plugin reads its file: the app has no start-up stage) and `build` inserts the resource. No system: nothing changes the packs during a run. Probe `assets_probe`; the harness `data_texturepacks` is `tree_aware`.
2. **`pz-render-shared`** is the whole old crate taken over with its tests (the old 123 unit tests and 8 integration tests, all passing, plus 6 for the canvas rules and 4 for the stage order) and the following changes. The pure modules sit under `logic/` and the old module names are re-exported at the crate root (`pz_render_shared::frame::Frame`, `::world::RenderWorld`), so the views, the probes and the client read the same way. `RenderRules` is in `types/`. The sprite library takes the assets plugin's packs (`SpriteLibrary::with_packs`).
3. **The renderer is an `App` of its own** (`RenderStage { Extract, Plan, Check, Canvas, Compose }`, `ecs/stages.rs`) made by `RendererPlugin` (depends on `AssetsPlugin`) and run once per picture asked for. A host (today `FrameMaker`, the handle the views and the harness already used, now a thin owner of the `Runner`) puts a `RenderRequest` and a `Snapshot` into the resources, ticks, and takes the `PictureOutput`. Resources: `RenderContext` (client-file tables, the squares kept from picture to picture, the rules), `SpriteLibrary`, `CanvasAtlas` (the persistent atlas), `PhaseTimes`, `Snapshot`, `RenderRequest`, `PictureOutput`. 19 systems, one job each, typed handoffs between them (`ecs/handoffs.rs`; the order of each stage is a test, `tests/stages.rs`):
   - **Extract:** `read_request` (the window, the world picture's camera, the player), `find_window_area`, `read_square_facts` (what the cut-away rules need to know of each square, read from the snapshot).
   - **Plan:** `select_cuts`, `keep_cuts_in_reach` (the cut-away plan), `find_visible_squares`, `keep_plain_lists` (the plain lists kept per chunk, made for the chunks that changed), `choose_squares` (the kept list or the contents for each square), `make_square_lists` (the sprites of every square, images found, west doors repainted, cut walls cut down), `count_squares`, `place_window_sprites`, `order_sprites`, `map_sprites` (the picture map, with the depth references of the canvas when one is matched).
   - **Check:** `compare_with_canvas` (only for a canvas change: unchanged, redraw this part, or draw whole).
   - **Canvas:** `choose_sprites_to_draw`, `pack_atlas`, `make_frame_draws`, `make_frame_stats`, `publish_picture`. The atlas packing, the draws and the publishing are skipped by run conditions when the kind of picture draws nothing (a map alone, an unchanged canvas).
   - **Compose:** no system in the shared crate yet.
   The four kinds of picture the old `FrameMaker` made (a frame with an atlas of its own, the map alone, a frame for the persistent atlas with its map, a canvas change) are four values of `PictureKind`; the composed functions `build_frame`, `build_mapped_frame`, `change_mapped_frame`, `map_picture` and `plan_cutaway` are gone: their steps are the public functions the systems call in turn.
4. **The snapshot** (choice, to be replaced): `Snapshot` holds `Arc<RwLock<dyn WorldView + Send + Sync>>` and the Extract and Plan systems read it in full. The change cursor of ecs.md 9.5 is, for now, what the old renderer already used: the world's revision and the per-chunk revisions the kept squares and plain lists are checked against. The double-buffered copy built at the end of a tick by an exclusive system replaces it when the client talks to an in-process server; the systems read it only through the resource's `handle` method, so that change touches one resource. A host that edits the world between pictures keeps its own `Arc<RwLock<WorldMap>>` and gives the snapshot a clone.
5. **Thread safety** was the price of a scheduler app: the kept squares, the plain lists and the sight cache moved from `RefCell` to `Mutex`, and the on-demand sight (`Rc<dyn SightAnswers>`, cells inside the vision rules) is behind a `LockedSight` that answers one question at a time. The check_bench numbers below show no cost.
6. **A handoff cannot be moved out of** (the core has no take-mode input, `API.md`). The values that are moved on exactly once (the atlas packing, the draws, the picture map) are handoffs with a cell (`AtlasPlaced`, `DrawnFrame`, `SpriteMap`: `put`, `with`, `take`); everything else is read by reference and the cut-away plan is shared (`Arc`). If the core gets `InTake`, these three become plain `Out`/`InTake`.
7. **Moved out of the client for the canvas rules:** `canvas_area` and `region_in_canvas` with their six tests (`logic/frame/canvas_area.rs`), `screen_units_to_world` (`logic/projection.rs`), `CanvasMemory` (`gpu/canvas_memory.rs`). `FrameMaker::change_canvas` takes the held map as an `Arc<PictureMap>`, so asking about a canvas copies nothing.
8. **Harnesses.** `render_projection` and `render_scene` are `tree_aware` (`{engine_out}` in the probes, `engine_out(ROOT)` in the compare scripts and `door_states.py`), `data_texturepacks` too. `world_gate.py` reads `PZR_TREE` (`new` builds the new tree's example and captures under `.local/engine/new/world_gate`; `{engine_out}` in the probes is substituted). The offscreen example and `canvas_probe` are taken over; `check_bench` is taken over as an example of `pz-render-shared`.

**Evidence.** `python3 tools/parity.py run render_projection --tree both --fresh`: PASS on both, `SAME render_projection (119 files)`. `python3 tools/parity.py run render_scene data_texturepacks --tree both --fresh`: PASS on both (old 235 s, new 256 s), `SAME render_scene (342 files)`, `SAME data_texturepacks (1 files)`: every picture of the 342 shots is byte for byte the old tree's. The world gate (`world_gate.py capture`, software adapter unavailable on this machine so the automatic one, old tree as `pr-old`, new tree with `PZR_TREE=new` as `pr-new`, then `compare`): `IDENTICAL: 342 shots compared, 0 differ` (picture hashes and the squares files). `canvas_probe` (default path and `--pairs 60 --seed 7`, offscreen, `PZR_AUDIO=nosound`): the same output on both trees, 40 steps with 9 scrolled, 28 redrawn in part and 3 drawn whole, 0 differ; 60 pairs, 0 pixels differ. Timing (`check_bench`, release, the check is `map_of` which runs Extract and Plan, the answer adds the canvas when the check failed; same machine and load, two rounds alternating, old then new): 1280x720 check median 0.81, 0.80 ms old against 0.80, 0.81 new, answer median 0.81, 0.85 against 0.81, 0.83, answer p95 3.33, 3.20 against 3.23, 3.22; 1920x1080 check median 1.12, 1.11 against 1.05, 1.05, answer median 1.12, 1.12 against 1.06, 1.07, answer p95 4.66, 4.68 against 4.67, 4.69; canvases CPU part median 2.0 and 3.1 ms on both. Every metric is within the +10% of 12.10 (the new side is up to 6% faster at 1080p). The numbers were repeated after `gather_squares` became four systems (same pictures: `SAME render_scene (342 files)` and the world gate again `IDENTICAL: 342`; check medians 0.80 to 0.81 ms at 720p and 1.04 to 1.06 ms at 1080p against 0.79 to 0.80 and 1.07 to 1.09 old). Tests: assets 11, shared 129 + 4 stage-order + 8 integration, vanilla 3 + 17 draw-order. Not run (needs the window client, which this run did not change): `client_window`, `moving_exact.py`.

**Left (the next run continues here).**
1. **Compose and the GPU half of Canvas as systems.** `RenderView::draw_frame`, `WorldPainter::{paint, repaint, show}` and the final pass are plain code of `pz-render-vanilla` called by the caller. They become systems of the vanilla plugin (resources: the `GpuContext`, the held canvas texture and map; systems: `paint_canvas`, `repaint_canvas`, `show_canvas`) in the Canvas and Compose stages, behind the swapchain of the window plugin's surface.
2. **The scene thread's `serve` as Check systems.** `crates/client/src/scene.rs` (`serve`, `redraw_canvas`, `draw_canvas`, `check_against_exact`, the mailbox of newest requests, the messages to the main thread) is not ported. It is the Check stage proper: `canvas_is_exact` (`same_in_window`), then redraw in part (`region_in_canvas`, 40 percent), then a larger canvas with the fall back to the window's own. A new `PictureKind::Scene` carries the held canvas.
3. **Step 5, the skeleton on the new renderer.** `pz-client` still depends on the old `pz-client` and `pz-render-shared` by path (the old scene thread, swapchain `display.rs`, `gpu.rs`, options, timing log, the sound start-up). The scene thread, `display` and `gpu` move into the vanilla or a client plugin; then `client_window` (picture equality), `moving_exact.py`, `cadence.py` and `profiles_agree.py` run on the new tree and the first-picture, idle and cadence thresholds of 12.10 are measured (this run measured only the CPU side).
4. **Splitting `make_square_lists` and `keep_plain_lists` further.** `gather_squares` is already four systems (visible squares, kept lists, the entry of each square, the lists); inside `make_square_lists` the steps `finish_made` (raw lists under the plan), `finish_raws` (load the sprites, `repaint_west_doors`, `cut_walls_down`, find the images) and `assemble` are rules with their own spec and should be systems with a handoff of raw squares between them; `keep_plain_lists` holds `keep_missing_lists` in the same way.
5. **The double-buffered snapshot** (4 above) built by an exclusive system at the end of a simulation tick, and the render change cursor, once the in-process server feeds the client.
6. **`partition_probe`** (`crates/client/examples`) is not taken over: it needs the composed cut-away plan, which no longer exists as a function; it should ask the app for the plan of a picture (a `PictureKind::Plan`) instead of repeating the steps.
7. **`InTake` in the core** for the three moved handoffs (6 above), and one `FrameStats` per picture is still cloned for the manifest; both are small.
8. **`outputs` of `render_scene`** names the pictures only; the sidecars hold run times, so they are not compared byte for byte. A comparison of the sidecars without the time fields would catch a changed check or count the pictures do not show.

**Second run (2026-11-07; role: implementer, engine port; our own old code ported, no decompiled source or shipped Lua behaviour read; nothing committed).** Items 1 to 3, 4 (in part), 6 and 8 of the "Left" list above are done; what remains is the list at the end of this run.

- **The GPU half of Canvas as systems.** `paint_canvas` and `repaint_canvas` (Canvas stage, `run_if` the app has a GPU and the picture draws sprites) draw the frame into a new canvas texture through the `WorldPainter` seam and replace the held canvas (`HeldSlot`: texture, area, number, and the map of its sprites). The GPU is a resource (`Gpu`: the `GpuContext` and the painter), given by the program that opened it (`FrameMaker::give_gpu`); without it the app makes frames and maps as before, which is how the CPU harnesses and `check_bench` still run. `show_canvas` is the Compose stage's system, in `ComposePlugin`: the window client makes an app of that one stage on the thread that owns the swapchain, puts a `ShowRequest` in and ticks it when `picture_to_show` finds a canvas that is exact and not yet shown. The shader passes inside `TileRenderer::{paint, repaint, show}` (world pass, clear, final pass) are still methods of the vanilla pipeline, not systems of their own.
- **The scene thread's questions as Check systems.** New picture kinds: `Scene { window }` (is the held canvas exact for this camera: `canvas_is_exact`, answer `PictureResult::Scene { exact, holds }`, the exact picture comes with it as `Arc<ExactPicture>`) and `Plan` (the cut-away plan alone, `publish_plan`). `Canvas` and `Change` carry `must_match: Option<Arc<ExactPicture>>`: `compare_with_canvas` (Check) then also decides, before anything is packed or drawn, that a larger canvas disagrees with the exact picture of the window (verdict `Disagrees`, answer `Disagrees`), that a changed part is more than the 40 percent worth redrawing, and that drawing only the part would not give the exact picture (`DrawWhole`). The old code found these out after packing the atlas and had to `restart_atlas`; now nothing is packed for them, so that call is needed only when the painter itself fails. `SceneThread` (client skeleton) keeps what is not a decision: the mailbox of newest requests, the order of the three questions in `serve` (check, then redraw in part, then a larger canvas with the fall back to the window's own) and the messages. `canvas_probe` walks its camera path through the same calls (`check_canvas`, `repaint_canvas`, `paint_canvas`).
- **Step 5.** `pz-client` no longer depends on the old `pz-client` or `pz-render-shared` (only the pump benchmark does, as a dev dependency, until the cutover). Taken over by file (rows in `TAKEN_OVER.tsv`): `options`, `timing`, `zoom`, `credits`, `display` with `blit.wgsl`, `window_gpu`. Written new from the old `scene.rs`, `app.rs`, `views.rs`: `scene_thread`, `scene_state`, `logic/summary`, `logic/renderer_kind`, `renderer_choice`, `client_world`; the sound start-up is a function over the audio plugin's `AudioDevice` (the old `ClientAudio` is not copied). `run_client.py` has `build_client`, and `moving_exact.py`, `cadence.py` and `profiles_agree.py` use it, so `PZR_TREE=new` drives the skeleton.
- **Item 4 (in part).** `make_square_lists` is three systems (`raw_square_lists`, `finish_square_lists`, `assemble_square_lists`) with the handoffs `RawSquares` and `FinishedSquares`; `keep_plain_lists` is two (`find_kept_lists`, `keep_missing_lists`) with `WantedLists`. The rules inside `finish_square_lists` (load the sprites, repaint west doors, cut walls down, find images) are still one function; they are not yet systems of their own.
- **Item 6.** `partition_probe` is taken over as an example of `pz-render-vanilla` and asks the app for the plan of a picture (`FrameMaker::plan_of`, `plan_of_from_scratch`).
- **Item 8.** The runner has `ignore_json_keys` in `[runner]` (`tools/parity_runner/model.py`, `compare_trees.py`, 2 tests): `--tree both` compares the JSON outputs without those top-level keys. `render_scene` lists its sidecars, squares and sight files with `ignore_json_keys = ["grab_ms", "run_id"]`. `client_window` compares the four shown pictures of the cases with a fixed camera.

**Evidence of the second run.** Pixels, old tree against new: `python3 tools/parity.py run render_projection render_scene client_window --tree both --fresh`: all pass on both; `SAME render_projection (119 files)`, `SAME render_scene (1032 files)` (342 pictures and, now, their sidecars, squares and sight files), `SAME client_window (4 files)` (the shown pictures of `start`, `drag`, `resize`, `term`). The world gate (`PZR_TREE=new world_gate.py capture`, then `compare` with the old capture): `IDENTICAL: 342 shots compared, 0 differ`. `canvas_probe` (new tree, through the systems): 40 steps, 9 scrolled, 28 redrawn in part, 3 drawn whole, 0 differ (the counts of the first run); `--pairs 60 --seed 7`: 0 differ, 0 pixels. `partition_probe --paths 5 --steps 30`: the same two lines on both trees (150 cameras each, 0 differ, 1,126,597 and 1,159,272 squares compared for sight). Client scripts on the new tree: `moving_exact.py` 4 of 4 cases with 0 inexact (344, 345, 188 and 191 pictures checked); `profiles_agree.py` both scenes agree between the debug and the release build; `cadence.py` 1280x720 at 600 px/s: pictures every 16.7 ms median, answer median 1.4 ms, 81 canvases, 283 confirmed. Tests: shared 129 unit, 4 stage-order, 1 scene question, the old integration tests; vanilla 3 and 17 draw-order; skeleton 25 unit and 10 controls. clippy `-D warnings` clean on the three packages; `cargo xtask check-deps` (both trees), `check-tree`, `check-silence`, `check-shared` (both trees) and `spec_names.py --check` pass.

**Thresholds of 12.10 (same session and load, old and new alternating, 4 rounds each, release builds, `r_ero_c` at 1280x720, 600 px/s for 6 s).** First picture, median: 1,106 ms old, 1,134 ms new (+2.5 percent; limit +10 percent); single runs of both trees went to 1.5 s and above while other agents' builds ran (old 1,530, 1,282; new 1,662, 1,629), the quiet runs are 1.09 to 1.16 s on both. Idle: no thread above 0.0 percent over 5 s on either tree (limit 1 percent); idle pass 95th percentile 0.003 ms against 0.001 (limit 0.5). CPU per new picture of the moving camera (all threads, hold of the pan keys divided by the pictures shown): 24.1 ms new against 25.6 ms old (-6 percent; limit +10 percent). Scene-thread answer median: 1.45 ms new against 1.43 ms old (limit +10 percent; the spread between runs of one tree is 1.3 to 2.2 ms). Nothing was over a threshold on two consecutive runs once the load of the other agents was told apart.

**Left (the next run continues here).**
1. **The shader passes as systems.** `TileRenderer::{paint, repaint, show}` still record the world pass, the region clear and the final pass inside one method each; they become systems (`world_pass`, `clear_region`, `final_pass`) only if a second view wants to replace one pass.
2. **`serve`'s order of questions** (check, redraw, larger canvas, window canvas) is still host code in `scene_thread.rs`, because each question is a picture with its own camera and one tick has one plan. A request kind that carries the whole ladder would need the Plan stage to run more than once per tick.
3. **The main loop of `run.rs`** is still one function around a tick of the frame app and the compose app; `ask the scene thread`, `take scene messages` and `present` are not yet systems of the frame app (the swapchain `Display` needs to be a resource first).
4. **`finish_square_lists` and `keep_missing_lists`** still hold several rules each (load sprites, repaint west doors, cut walls down, find images).
5. **The double-buffered snapshot** (item 5 above) and the render change cursor, once the in-process server feeds the client.
6. **`InTake` in the core** (item 7 above): `RawSquares`, `FinishedSquares`, `WantedLists`, `SquareEntries`, `AtlasPlaced`, `DrawnFrame` and `SpriteMap` are moved-once handoffs in cells; the core API change is not made (it needs the owner's review of `core/API.md`). One `FrameStats` per picture is still cloned.
7. **`enhanced`** has no painter; `--renderer enhanced` is an error when the window opens.
8. **Pump benchmark** keeps the old `pz-client` and `pz-render-shared` as dev dependencies until the cutover.

**Third run (2026-11-07; role: implementer, engine port; our own old code ported, no decompiled source or shipped Lua behaviour read; nothing committed).** The second run's "Left" items 1 to 4 (the shader passes, the order of `serve`, the main loop, the two multi-rule systems) are done; 5 (the snapshot) and 6 (`InTake`) are notes for the owner's review below; 7 and 8 stay. The items below follow the order of this run's work.

- **The shader passes are systems (item 1).** `TileRenderer` is split into the pieces its passes keep between pictures: `WorldPipelines` and `GpuAtlasSlot` (`world_pass.rs`), `WindowPart` with the final pass and the `GpuTimer` (`window_part.rs`, `gpu_timer.rs`). `TileRenderer` still owns one of each behind locks and keeps the painter trait (`render`, `render_into`, `WorldPainter`) for the programs that draw without the app (`vanilla_offscreen`, `canvas_probe`'s pair mode, the `--check-exact` option); the same functions are what the systems call, so there is one implementation. In the shared crate the Canvas stage's job is cut into `make_canvas` (the texture, whole or a copy of the held canvas with a region), a draw step and `hold_canvas` (hold, publish), with the handoffs `CanvasToDraw` and `CanvasDrawn`; the default draw step `draw_with_painter` calls a `WorldPainter` (a view that draws in one piece, as the enhanced view will). The vanilla crate's `VanillaScenePlugin` replaces it (`replaces(draw_with_painter)`) with one system, `world_pass` (copy of the held canvas and its depth for a part, clear of the region and the sprites in render passes), with the resource `WorldGpu` (pipelines, built when the first canvas is drawn, and the persistent atlas). Since FS1-IMPL (2026-11-12) every canvas owns its depth and stencil texture (`CanvasDepth` in the shared crate: the texture and the depth key it is counted from, made by `make_canvas`, kept in the `Canvas`), so the window's pass can test a body against the depth of the canvas it shows; the old `keep_canvas_depth` system and the `CanvasDepthSlot` resource are gone `VanillaComposePlugin` replaces `show_canvas` with `final_pass` (resource `FinalGpu`: the final pass, the copy of the window's part, the timer). A program that opens the app with `create_frame_maker` gives the GPU with no painter. `publish_picture` is ordered after `hold_canvas` explicitly: a view's own systems may stand later in the stage than the shared ones and the frame is moved once. `ShowRequest` has a lock inside, so `final_pass` and a future second compose system read it by reference. Region clear and sprites stay in one render pass (a separate pass would add a load/store of the canvas); `tests/passes.rs` of the vanilla crate holds the order.
- **The client's main loop and the scene thread's questions are systems (item 2).** `Display` has no lifetime and is a resource. A `PresentPlugin` adds nine systems to the frame app's Last stage, in the order a pass takes them: `end_wait_lap`, `read_window_outcome`, `resize_display`, `ask_scene`, `take_scene_messages`, `compose_picture` (ticks the compose app, a resource), `decide_exit`, `present_loading`, `present_picture`. Everything the program makes after the window and the GPU are open sits in a `Late<T>` slot the plugin inserts empty; the systems run once `Late<ClientSetup>` is filled. `run.rs` is the start-up (window, GPU, slots), the wait time, the tick, the sound and the frame rate hold, and `finish_run`. The scene thread's `serve` is an app of its own (`SceneStage { Check, Redraw, Larger, Window, Answer }`, `ecs/scene/`) ticked once per request; the ladder is the order of the stages with a run condition on each (`can_redraw`, `can_draw_larger`, `must_draw_window`) that reads the handoffs of the stages before it, which is how one tick has one plan per question: `load_window_chunks`, `check_canvas`, `redraw_canvas`, `draw_larger_canvas`, `draw_window_canvas`, `answer_request`. The thread keeps the mailbox, the messages and the `--check-exact` comparison (a reference view is not `Send`, so it is not a resource).
- **Item 3** (done by splitting inside the shared crate): `finish_square_lists` is four Plan systems, `load_sprites`, `repaint_west_doors`, `cut_walls_down` and `find_images`, and `keep_missing_lists` is five: `split_missing_lists`, `load_missing_sprites`, `repaint_missing_west_doors`, `find_missing_images` and `keep_missing_lists`, which keeps the finished plain lists in the world's kept lists and in the grids. Each rule is a pure function in `logic/frame/gather.rs`. Each system takes the list of the one before as its own handoff type (`RawSquares`, `SquaresLoaded`, `DoorsRepainted`, `WallsCut`, `FinishedSquares`; `MissingRaws`, `MissingLoaded`, `MissingDoorsRepainted`, `MissingFinished`, `MissingChunks`) and puts the changed list in the next. The two paths have their own types because a handoff type has one producer, and the kept-list path has no cut-walls rule. The timing log's two old laps ("load sprites", "doors and cut walls") became one lap per system.
- **Item 4: the `InTake` the core would need (for the owner's API review; core is not edited).** Sixteen handoffs of the renderer are moved on exactly once and sit in cells today (`RawSquares`, `SquaresLoaded`, `DoorsRepainted`, `WallsCut`, `FinishedSquares`, `MissingRaws`, `MissingLoaded`, `MissingDoorsRepainted`, `MissingFinished`, `MissingChunks`, `WantedLists`, `SquareEntries`, `AtlasPlaced`, `DrawnFrame`, `SpriteMap`, `CanvasToDraw`). The API that removes the cells: `InTake<T: Handoff>`, a system parameter that derefs to `&mut T` (the system owns the slot's value for the tick: `Option::take`, `mem::take`, or a move out of a field) and counts as the one taker of `T`. Rules for the planner: (1) a taker runs after the producer, as `In` does; (2) every `In<T>` reader of the same handoff is ordered before the taker (the readers are the systems that today call `with` on the cell: `SpriteMap` is read by `compare_with_canvas`, `place_window_sprites` and others, then moved by `hold_canvas` or `publish_picture`), so the taker sees the slot last; (3) two takers of one handoff are `PlanError::TwoTakers { handoff, first, second }` and a taker in another stage than the producer follows the existing `ProducedLater` rule; (4) fusion: a chain whose consumer is a taker of the producer's value is fusable as today; (5) a skipped producer leaves the slot at `T::default()`, so the taker checks for it as the cell code checks `is_made`. `Handoff::clear` stays as the end-of-tick reset. Nothing else is needed: `Out<T>` already gives the writer `&mut T`. One `FrameStats` per picture is still cloned for the manifest and the held canvas answer; with `InTake` on `Stats` it would be moved.
- **Item 5, design note (no code): the double-buffered snapshot and the render change cursor.** The simulation app owns the world in the ECS world. At the end of a sim tick an exclusive system in the last stage copies what the renderer reads into the back buffer of `Snapshot` (`WorldView` over two `Arc<WorldMap>`-like buffers, one being written by the sim, one being read by the scene thread) and swaps; the copy is by chunk, only for chunks whose revision moved since the last swap (the revision counters the squares and plain lists are already checked against), so a still world costs no copy. The scene app reads the front buffer through the snapshot's `handle` method as today, so only that resource changes. The render change cursor is a `ChangeCursor` per renderer: the sim publishes `(chunk, revision)` pairs to a mailbox when it bumps a chunk's revision; the Extract stage of the scene app drains the mailbox into the set of chunks whose kept squares and plain lists are stale, which is what `find_kept_lists` and `choose_squares` compute from revisions today. It needs, from the core, the same `InTake` (the mailbox is a handoff across the two apps, i.e. a channel, not a handoff) and nothing else. Test to write first: a scripted sim that bumps chunks, and a renderer that must produce the same pictures as one reading the live world (the `render_scene` shots with a changed square between two pictures).

- **Start-up cost.** The pipelines of the world pass and of the final pass used to be made on the main thread while the scene thread loaded the world; made lazily they were on the way of the first picture (+8 percent in quiet runs, 1,190 ms against 1,100). The program now builds both ahead: `warm_scene` makes the world pipelines on the thread that opened the GPU and hands them to the scene app (`WarmedPasses` and its `install`, `FrameMaker::resources`), and `open_composer` opens the final pass (`FinalGpu::open`). The app still builds them on first use when it was not given them (`canvas_probe`, other hosts).

**Evidence of the third run.** Pixels, old tree against new: `python3 tools/parity.py run render_scene render_projection client_window --tree both --fresh`: all pass on both trees; `SAME client_window (4 files)`, `SAME render_projection (119 files)`, `SAME render_scene (1032 files)` (342 pictures, sidecars, squares and sight files). World gate (`world_gate.py capture pr3-old`, `PZR_TREE=new ... capture pr3-new`, `compare`): `IDENTICAL: 342 shots compared, 0 differ` (picture hashes and the squares files). `canvas_probe --scene r_ero_c --canvas-memory full`: 40 steps, 8 scrolled, 30 redrawn in part, 2 drawn whole, 0 differ on both trees (the counts depend on the canvas memory the GPU leaves free, which is why `full` is pinned); `--pairs 60 --seed 7`: 0 differ, 0 pixels on both. `partition_probe --paths 5 --steps 30`: the same two lines on both trees (150 cameras each, 0 differ, 1,126,597 and 1,159,272 squares compared for sight). Client scripts on the new tree: `moving_exact.py` 4 of 4 cases with 0 inexact (316, 305, 162 and 177 pictures checked, through the scene app); `profiles_agree.py` both scenes agree between the debug and the release build; `client_window` 5 of 5 cases pass on both trees (its limits: first picture, idle pass, compose p95). Tests: shared 129 unit, 4 stage-order, 1 scene question, the other integration tests; vanilla 3 unit, 2 in `tests/passes.rs` (the order of the Canvas and Compose stages with the vanilla plugins), 17 draw-order (it passed in this run); skeleton 25 unit and 10 controls. clippy `-D warnings` and `cargo fmt` clean on the three packages; `cargo xtask check-deps` (both trees; `allowed_new.rs`: the vanilla crate may depend on `pz-entities`, and on `pz-assets` as a dev dependency), `check-tree`, `check-silence`, `check-shared` (both trees) and `check_tags.py` (0 problems; nothing here differs from the game, so no new tag) pass; `spec_names.py --check` reports two class B names that are not from this run (`ecs.md` section 41 and a roadmap entry of the same day, `WorldPlugin::drawing_shutoff_days`).

**Thresholds of 12.10 (same session and load, old and new alternating, release builds, `r_ero_c` at 1280x720, 600 px/s; the machine was shared: load average 4 to 23).** Measured with a script that starts the client, waits 3 s, reads the CPU of every thread over 5 s idle, holds `d` and `s` for 3 s each, and reads the process CPU and the timing log. Final code, 3 rounds (old, new): first picture, median 1,115 ms old, 1,112 ms new (runs: 1,115, 1,222, 1,094 old; 1,112, 1,125, 1,098 new; limit +10 percent). Idle, the busiest thread over 5 s: 0.2 percent old, 0.4 new (a tick is 0.2 percent of 5 s; limit 1 percent). CPU per new picture of the moving camera, all threads: 25.4 ms old, 23.8 ms new (-6 percent; limit +10 percent). Scene-thread answer median: 1.40 ms old, 1.38 ms new (limit +10 percent). Before the start-up change (4 rounds): first picture 1,184 old and 1,212 new by median (+2.4 percent; but the quiet runs were 1,100 and 1,136 old against 1,190 and 1,196 new, which is the cost the start-up change took out), answer median 2.27 ms old (outliers under load of 16 to 23) against 1.60 new. Nothing was over a threshold on two consecutive runs.

**Left (the next run continues here).**
1. **Second compose system.** The final pass is one system (`final_pass`); the copy of the window's part into its own texture (the `texture_for` method of `WindowPart`) is a function of it. If a second view wants to keep the texture itself it becomes a system with a handoff.
2. **Audio and the window title in the host.** `run.rs` still updates the sound, pauses it on focus events and sets the title once the first picture is drawn; they are small, but they are the part of the loop that is not a system (`AudioDevice` would need to be a resource).
3. **`serve`'s `--check-exact` comparison** is thread code after the tick (the reference view is not `Send`); it becomes a stage only when the reference is made `Send`.
4. **`InTake` in the core**: the exact API is the item 4 note above; 16 handoffs in cells and one `FrameStats` clone wait for it.
5. **The double-buffered snapshot and the render change cursor**: the design note above, once the in-process server feeds the client.
6. **`enhanced`** still has no painter or passes; `--renderer enhanced` is an error when the window opens (the seam is `draw_with_painter` and `show_canvas`, kept for it).
7. **Pump benchmark** keeps the old `pz-client` and `pz-render-shared` as dev dependencies until the cutover.
8. **`canvas_probe`'s CPU line** times the whole app call in the new tree and the painter call alone in the old one, so the two printed means are not comparable.

## 37. Step PP built: the save plugin (2026-11-07)

Role: implementer, engine port (the one allowed exception to the engine freeze); our own old crate `crates/save` and the world plugin's save overlay ported and extended, no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/runtime/save` (package `pz-persistence`); small additions to the world plugin (below). The owner's layout rule of this day applies: `logic/` holds only the shared pure rule, every job with state or order is its own system, saves sit under `plugins/runtime/`.

**Status.** PP: done for the world's chunk files (dirty collection, read, rewrite, write, mark saved, report, timed trigger), which is everything of persistence the old tree had that touches the simulation. Not done: the player and vehicle rows of the databases and the accounts (Left, 1 and 2). Gates held (below).

**What the old tree had.** `pz-save` is a pure codec crate (13.4 thousand lines: chunk files, items, containers, dead bodies, mannequins, player and vehicle blobs, the dictionary and the small world files), tested by the golden round trip. Nothing in the old tree wrote a world back: `crates/server` is an empty shell, the old world's `mark_chunk_saved` had no caller, and the world plugin's overlay reads only ("writing a chunk back is the step after this"). The accounts live in `crates/net` (`AccountBook`, in memory, step PNet).

**Choices recorded.**

1. **The codec stays shared (group A), the plugin is a new package.** `pz-world` depends on `pz-save` (the overlay reads chunk files) and the save plugin depends on `pz-world` (the dirty bits), so a plugin named `pz-save` that took the codec over would be a cycle. The codec is not copied (no duplicated helper): the plugin is `pz-persistence`, in the folder `save`, as the window plugin is `pz-platform` in `window`. At the cutover `crates/save` moves into `libs/` with the other group A crates. The format is unchanged by construction.
2. **A save starts from the file, not from the world.** The world holds a part of what a chunk file holds (pictures, kinds, attached sprites, the state of doors, windows, curtains and switches); items, names, mod data, bodies, erosion state and the chunk-wide tails live only in the file. So the new bytes of a chunk are the old file with the parts the world holds put in (`logic::rewrite_chunk`); the rest survives byte for byte, and a chunk whose file the world agrees with comes out identical. No decoded record is kept in memory between saves: the file on disk is the record.
3. **What it refuses, and why.** A chunk is left as it was, stays dirty, and is reported in the report's list of skipped chunks with a reason when: its file does not exist (the world made it from the map, so there is no record to start from); a square has another number of saved objects than the world's list, or an object another number of attached sprites (an object came or went: the saved class of a new object, such as a barricade, a floor item or a container, is not known to the world); or the file is unreadable. These are exactly the world edits the editor can make beyond a state change or a picture change; writing them needs the saved class of an object, which is the world plugin's next step ("hold what the file holds"). Not silent: a refusal is a value in the report.
4. **The systems of one save, in order, each one job, handing typed values on** (all in the last stage of the tick by default, the plugin's `in_stage` builder chooses another; none touches an entity): `raise_autosave` (counts ticks towards a timed save, runs only with an interval), `collect_dirty_chunks` (reads `Terrain`: the loaded chunks with the dirty bit, with their revision; the save layer's one reader of what changed, ecs.md 9.5) gives `DirtyChunks`; `read_saved_files` (`In<DirtyChunks>`, the open save) gives `ReadFiles`; `rewrite_chunk_files` (`In<ReadFiles>`, `Terrain`) gives `RewrittenFiles` (changed, unchanged, refused); `write_chunk_files` (`In<RewrittenFiles>`) writes next to the file and renames, so a crash leaves the old file whole, and gives `WrittenFiles`; `mark_chunks_saved` (`ResMut<Terrain>`) clears the dirty bit of what is on disk (the revision stays, so no picture cache is made again); `report_save` fills `SaveReport` and clears the request. Every system after `raise_autosave` has the run condition "a save is asked for", so a tick with no save costs the condition checks only. A save is asked for with the trigger's `request` method (any host or system with `ResMut<SaveTrigger>`) or by the timer, and runs in the next run of the stage.
5. **Load needed no new system.** The world plugin's `make_demanded_chunks` already makes saved chunks from the files through the overlay. The plugin's the plugin's `open` constructor (save folder, install, problems list) is the startup step (the same overlay type, opened over the same folder), like the world plugin's constructor from a recipe.
6. **Additions to the world plugin** (all small, listed in `TAKEN_OVER.tsv`): `mark_chunk_saved` on the editable-world trait and on the terrain resource (the one write the save plugin makes to the terrain; the old world map's own method of that name is kept and the trait calls it), `decode_chunk` on the save overlay (decode bytes with the save's item kinds; `read_chunk` uses it), and `build::column_place` made public (the place in the chunk of the n-th column of a file).

**Evidence.** `python3 tools/parity.py run save_roundtrip --tree both --fresh`: passes on both trees and `trees: 1 of 1 compared harnesses have equal output files` (chunk files 4,416 of 4,416; player rows 10; vehicle rows 71; world dictionaries 110; gos files 460; global mod data 92; id manager files 89; empty list files 181; all byte-identical; the new tree's report file is byte-equal to the old one's). The scenario is `tree_aware`, with `[runner.new]` naming `pz-persistence`; the new tree's probes also run `golden_world_rewrite`: **1,344 chunk files of the golden worlds s1, s2 and s2a are loaded into the world plugin's world and rewritten by the plugin's rule to the bytes of their own files, 0 different** (it is skipped, with a message, where the install or the golden worlds are missing). Tests of the scheduler (`tests/save_stage.rs`, 6): an opened door reaches the file while its health, which the world does not hold, survives and the chunk is clean afterwards; a save with nothing dirty writes nothing; nothing runs until a save is asked for; the timer; a chunk with no file; a chunk whose object lists do not line up. Earlier harnesses (map_files, world_doors, nav_paths, zombie_senses) were run once at the end on both trees (see the roadmap log). Gates: `check-deps` (both trees; row added for `pz-persistence`), `check-tree`, `check-silence`, `check-shared` (both trees), clippy `-D warnings` and rustfmt on `pz-persistence` and `pz-world`; `spec_names.py --check` reports one class B name at section 36's snapshot item (the renderer's section, not this one).

**Bench** (`crates1/plugins/runtime/save/results-2026-11-07-save.txt`, `cargo run --release -p pz-persistence --example save_bench`, 256 chunks each with one changed door, medians of 9 rounds): the old tree has no writer, so the comparison is the plugin's chain against the same steps written as plain loops without the scheduler: save 1,792 us against 1,757 us (ratio 1.020, 7.0 us a chunk); load (read and decode 256 files, the shared codec, which the world plugin's chunk making also runs) 758 us, 3.0 us a file; a tick with no save asked for costs 0.128 us more than without the plugin (0.206 against 0.078). Thresholds, only to be tightened: the chain within 5 percent of the loops from 256 dirty chunks; at most 0.2 us a tick when idle.

**Left.**
1. **Characters and vehicles (the rows of `players.db` and `vehicles.db`).** The codecs exist (`PlayerRecord`, `VehicleRecord`) and are round-tripped by the harness; what is missing is the database file itself. The workspace has no SQLite crate (the test reads blobs with the `sqlite3` command line tool, which is not a dependency to ship), and mapping the actors plugin's components to a `PlayerRecord` (body damage, experience, inventory, the many fields only the file holds) is a task like item 3 of the choices: the actors plugin does not hold what the record holds. Decision for the owner: a SQLite crate (`rusqlite` with `bundled`, MIT) for the two database files, written by `collect_saved_characters`, `encode_player_rows` and `write_player_rows` in the same style, starting from the existing row as the chunk rewrite starts from the file.
2. **Accounts.** The old crate defines none; the only account code is `AccountBook` in `crates/net` (in memory, no file), which is step PNet's. The account table is a table of the server's SQLite database (spec `spec/save/layout.md`); handling it belongs with item 1's database and with PNet's login. No bones were added for it: a system with no data to carry would be an empty shell.
3. **Writing what the world does not hold yet:** a chunk made from the map and then edited (no file to start from) and edits that add or remove an object. They need the world to hold the saved class and body of an object, or a builder from the world's object to a saved record.
4. **Small world files** (`global_mod_data.bin`, `id_manager_data.bin`, `gos_*.bin`, the dictionary): the codecs are round-tripped; nothing in the new tree changes them yet, so no system writes them.
5. **Not timed:** the world plugin's chunk making over a save, which owns the real load cost and was not changed.

## 38. Every difference from vanilla is tagged and registered (owner, 2026-11-07)

Owner request: document everything that is not vanilla Project Zomboid behaviour, in any change, even in implementation (optimizations, fixes), with a tag comment like the LuaJIT patches, so that we can show exactly where and why we differ; the codebase is clean-room, so nothing in it can be derived from the original's code. Parity fixes that need logic specific to one thing (breaking something on purpose) get their own tags too.

1. **The tags.** One comment line, greppable with `grep -rn 'pzr:' crates1`: `pzr:fix Q###` (a fix of an original defect, switch-controlled), `pzr:quirk Q### faithful.x.y` (a deliberate copy of a quirk on top of a correct core, with its switch namespace), `pzr:opt D###` (an optimization with identical results, ending with its proof in brackets), `pzr:dev D###` (a difference with an observable effect, even a small one) and `pzr:ext D###` (an extension, off in `faithful`). The text states behaviour and reason, never the original's code; `tools/spec_names.py` runs over it. Rule and examples: `docs/dev/conventions.md`, "Tags for non-vanilla changes".
2. **The registries.** `Q###` rows stay in `docs/parity/fixes.md`; the other kinds are `D###` rows in the new `docs/parity/deviations.md` (kind, area, what differs, why, proof, switch, status, code tag, paths). It was seeded with 27 rows from the sections above and the plugin reports: the nav batches (section 32), the cheap hasher and idle skipping (sections 26 and 32), the world edits once per tick and the dropped replication marks (sections 29 and 31), the client input differences and the window rules (section 30), the one-producer handoff (section 32), the audio probe time on stderr (section 34), the Lua boundary delivery (section 35), the save refusals (section 37), system replacement and the Rust plugin route (section 28), the known gaps of nav and zombies. Their code tag is `untagged` until the retro-tag pass; the worklist is in the same file and `python3 tools/check_tags.py --todo`.
3. **What a port step does from now on.** A step of this tree that adds an optimization, drops or changes a behaviour, or adds a feature writes the tag and the row in the same change, and lists the new `D###` ids in its section here. `tools/check_tags.py` is one of the gates; nothing else in the port changes.
4. **Kinds, and why five.** `fix` and `quirk` are already split by the fixes policy (a fix is off in `faithful`, a quirk on), so they keep their Q ids and no second row. `opt` is separate from `dev` because an optimization is a promise of equal results with a proof, and the checker insists on the proof; a difference whose effect is observable, even slightly, is a `dev`. `ext` marks what the original does not have at all, so a faithful run can be shown to switch it off. A tag for a kept quirk or a pure structural choice would only add noise and is not asked for.
5. **The retro-tag pass was done on 2026-11-07.** Every active row of the deviations registry has tags in the code (23 rows `tagged` or `partial`, with 14 `opt`, 24 `dev` and 2 `ext` tags written in that pass), the Q rows with code in `crates1` or in the libraries the cutover keeps are tagged (11 render, erosion, spawn, decal and mod-order rows), and the rows that differ only from the earlier implementation sit in their own section of the registry ("Differences from the previous implementation"), so that the registry stays about the original game. The new rows are D033 to D039 (ray-traced sound, the net plugin's recorded content, the build-order hazard for mods, the missing weather, and three differences from the earlier net server and client).

## 39. Step PNet built: the net plugin, vanilla backend (2026-11-07)

Role: implementer, engine port (the one allowed exception to the engine freeze); our own old crates `crates/net` and `crates/protocol` ported (the protocol stays shared by path, group A), no decompiled source or shipped Lua behaviour read. Code: `crates1/plugins/runtime/net` (package `pz-net`), `crates1/libs/stages` (one stage), `crates1/apps/tick-compare/src/net_scene.rs`, `tools/parity/net_tree.py` and `tools/parity/net_pump/`. This is the vanilla backend only: the owner's own networking plugin (section 16's lightyear and replicon plan, `NativeLink`, replication, prediction, QUIC) is not ported and nothing here touches that plan.

**Status.** PNet: done for the vanilla backend (N1 and N2 as far as the old tree had content; the left list below names the rest). Gates held (below).

**What the old tree had.** `pz-net` (9,699 lines with tests): the RakNet-compatible transport (`Connection`, `ClientTransport`, `ServerTransport`), the client's login script (`ClientSession`), a `Server` that tied the transport to one `ServerSession` per client, `ServerContent` (the seam to the world, implemented only by the recorded replay stub), `AccountBook`, the UDP socket adapters, and the replay content loader. `crates/server` is an empty shell. The old net code posts nothing to Lua (the only Lua it touches is the client's `sendClientCommand` packet), so there was no Lua event to wire; `LuaEvents` is untouched.

**Layout** (the owner's rule of the day: `logic/` holds only pure functions and rules; every job with state or order is a system with a typed handoff).

- `logic/`: `transport/` and `client_session/` (the state machines, taken over with edits), `script/` (the server's login script and the first minutes in the world as rules over a session's components: `Talk` borrows one client's components for the length of one packet and writes replies and notices to lists the caller gives), `schedule` (the cadence of the repeating packets), `content_packets` (how bytes are cut into data set parts, chunk pieces, the clock sync), `admission` (the version, name and password checks), `encode`, `changes` (which chunks changed since a cursor). 51 rows in `TAKEN_OVER.tsv`.
- `types/`: time, options, events and counters, the `ServerContent` seam (now `Send + Sync`), `Refusal`, the replies a session wants made, and `AccountBook` (plain data with its checks; a resource).
- `backend/`: the UDP socket handle (the server endpoint is gone: two systems read and write the socket) and the replay content loader.
- `ecs/`: `NetPlugin`, the session components, the resources, the handoffs, the headless `ServerHost` and the systems.

**Sessions are entities.** A client that finishes the connected handshake gets an entity with `ClientAddress`, `LoginPhase`, `PlayerName`, `PlayerSlot`, `PlayerPosition`, `PeriodicSchedule` and `Leaving`; `Sessions` maps an address to its entity. The old `ServerSession` struct is gone: its fields are those components.

**The pump, 18 single-purpose systems in the new last stage `SimStage::Net`** (the old tree's network loop ran beside the simulation, never in a phase, so the stage comes last and no stream key moves; a test holds the order): `read_socket`, `feed_link`, `take_link_events` (gives `LinkEvents`), `open_sessions` (exclusive: the packets of a client that just connected are handled in the same tick, so its entity must exist at once), `collect_changed_chunks`, `decode_packets` (`ClientPackets`), `count_received_packets`, `handle_client_packets` (the script's rules for each packet, in arrival order; gives `Replies`), `raise_periodic` (`PeriodicDue`), `build_content` (`ReadyReplies`: replaces each question for the content by the packets that answer it, in place, so the answers keep the order of the requests), `build_periodic` (`PeriodicReplies`), `encode_packets` (`WirePackets`: the answers first, then the repeating packets), `count_sent_packets`, `send_packets`, `close_sessions` (exclusive: a refused client is disconnected after it has been sent what was queued; the account is freed), `step_link`, `collect_datagrams`, `write_socket`. The host puts datagrams in `DatagramInbox` and takes them from `DatagramOutbox`, or binds a socket (`UdpPort`) and the two socket systems move them; the clock is `NetClock`, set by the host before a tick, so no system reads a wall clock.

**Choices recorded.**

1. **One system handles the script, because the script has an order.** A client's packets in one tick are answered in the order they came in (the old `Server` did the same, one packet at a time). Splitting the rules by message kind would reorder replies, so the rules are one system over the ordered packets; what is split out is everything else: decoding, content, periodic packets, encoding, counting and sending. One content question is not deferred: creating the player decides whether the session moves on, so the rule asks the content itself (`ServerContent::new_player`).
2. **Content is a resource and its builders are systems.** `ContentSource` holds the `ServerContent` (the recorded replay today). The world-backed content is the next piece and plugs in here (Left, 1). The net layer is one reader of what changed in the world (section 9.5): `collect_changed_chunks` reads each loaded chunk's revision from the world plugin's `Terrain` against a cursor of its own (`ChunkCursor`) and hands over the chunks that changed (`ChangedChunks`). It runs only while a client is connected (so a first client sees every chunk as changed) and does nothing when the app has no world plugin; add `WorldPlugin` before `NetPlugin`, because an optional resource is resolved when a system is registered.
3. **`AccountBook` is a resource, in memory.** Its checks (version, name, password) are pure functions in `logic/admission`; the book keeps the accounts and who is online, as before. Persisting accounts is the save plugin's open item.
4. **The link is a resource.** `RakNetLink` holds the `ServerTransport`; the one-to-one `Link` trait of 16.2 is not introduced until a second backend exists. The old `Server`'s two `update` calls around the periodic packets became one `step_link` at the end of the tick; the packets leave in the same millisecond, and the digest of the whole wire (below) is the proof that no byte moved.
5. **Events are a mailbox.** `NetEvents` (a queue and the counters) is written by the systems and read by the host. One order difference from the old `Server`: what the content cannot answer (`Unanswered`) is reported after the tick's other notices, not between them; no run with the recorded content has one.
6. **A stage was added, not a second app.** `SimStage::Net` (`STAGE_COUNT` 14) is the only change outside the plugin.

**Evidence.**

- `python3 tools/parity.py run net_pump net_stub_bot net_session net_stub_client --tree both --fresh` (net_stub_bot's new-tree run was a second run after a fix found by the first; the old tree's run is the first one): all four pass on both trees, and the output files compared are equal (`SAME net_pump (1 files)`, `SAME net_session (1 files)`, `SAME net_stub_client (1 files)`; `net_stub_bot`'s verdict files are byte-equal). The stock client joined the new server and stayed connected for 60 s; the stock dedicated server and both clients in `net_session`: 19 deterministic packet types and 6 data sets equal, 0 decode errors, 169 of 169 chunks on each side. `protocol_codec` (the shared crate) passes on the old tree.
- **New harness `net_pump`, deterministic:** the client session logs into the server through a simulated link (clean, then lossy with duplicates and overtaking), 45 simulated seconds each, and the probe writes every server event with its time, the counters and a digest of every datagram in both directions. The old tree's `Server` and the new tree's plugin write the same file: clean run 922 datagrams, lossy run 2,408, wire digests `6cbfdb43689cb01f` and `eb5f3119137a89f0` equal, 8 events each. This is the proof that the systems send the same bytes at the same times.
- The live harnesses write reports that carry times and packet counts, so `--tree both` compares only a verdict file that holds the outcome of their checks (`tools/parity/net_tree.py`); the scenario files are `tree_aware`.
- Earlier set, once at the end: `map_files world_doors nav_paths zombie_senses zombie_population --tree both --fresh`: 5 of 5 pass on both trees and all output files are equal (1, 2, 28, 2 and 691 files).
- Tests, `cargo test -p pz-net` (new tree): 53 unit (the old 49 with the server session's unit tests moved into `logic/` and 3 new for the change rule), and the old suites on the plugin: handshake 4, lossy link 12, replay session 11, replay transport 6, server transport 13, server link 6 (through `ServerHost`), server session 28 (the plugin's pump with a test plugin standing in for the link), plus 2 for the change reader and 1 for the order of the stage. The old crate passes its own 49 + 80.

**Bench** (`crates1/apps/tick-compare/results-2026-11-07-net.txt`, `TICK_COMPARE_SCENE=net`, release, simulated clients on a clean link, one tick a millisecond, microseconds per tick spent inside the server, median of 7 rounds; the old side is `Server`, the new side `ServerHost`; load average about 5): 1 client steady 0.1 old, 0.8 new; 8 clients 0.6 against 1.0; 32 clients 2.8 against 2.1 (joining 3.7 against 3.0). Packets built per second of server time, steady state: 83,119 against 8,346 at 1 client (idle: mostly the fixed cost), 88,835 against 52,141 at 8, 57,981 against 96,700 at 32; while joining (the chunk streams) 424,423 against 50,360 at 1, 456,632 against 281,160 at 8, 357,499 against 432,672 at 32. The fixed cost of the stage is about 0.7 us a tick (18 systems), the per-client cost is lower than the old loop's, and the break-even is near 20 clients. Thresholds, only to be tightened: at most 0.8 us a tick fixed; from 32 clients the new pump at most the old time; packets built per second from 32 clients at least the old rate.

**Gates.** `cargo xtask --tree new check-deps` (row added for `pz-net`, `pz-tick-compare` gains `pz-net`), `--tree old check-deps`, `check-tree`, `check-silence` pass; `check-shared` passes for the net rows (17 re-marked `edited` after formatting) and reports 7 violations that are all rows of the client skeleton (the old client crate changed under the renderer's work, not this step); `tools/spec_names.py --check` reports 0 names; clippy `-D warnings` and rustfmt are clean on `pz-net` and `pz-stages` in both trees (old tree: the new example only).

**Left.**

1. **World-backed content.** `ContentSource` is still the recorded replay. Building the connection details, chunk streams, object states, the player and the periodic bodies from the world, actors and items plugins' resources needs packet builders that neither tree has (the codecs read these packets; the writers for chunk streams and the details exist only in the Python reference tools). `ChangedChunks` has no consumer yet; its consumer is the system that turns changed chunks into the object-state packets of the clients that hold them.
2. **Ownership.** The `OwnedBy` component and the zombies plugin's `Without<OwnedBy>` filter (16.3, consequence 1) are not added: the stub has no zombies and the old tree's server does not hand any out.
3. **Accounts on disk** (the save plugin's item 2) and the other login rules that need persistence.
4. **The `Link` trait** of 16.2 and everything native (N3 on): not started, by the owner's decision of today.
5. **Many clients on the pool.** The pump runs on the serial path; the per-client part (`raise_periodic`, the encoding) is the natural place for the parallel executor once it is measured with real traffic.
6. **Events from the link's timeouts** are seen one tick later than in the old `Server` (the timeout is raised by `step_link` at the end of a tick and taken at the start of the next).

## 40. The scheduler path proved: audit of the harnesses, determinism on the whole simulation, cost of the whole tick, access checks (2026-11-07)

Role: implementer and verifier on our own new-tree code (`crates1/`); no decompiled source or shipped Lua behaviour read; nothing committed. Owner, same day: "it's not true parity unless the ECS stuff is good too." The harness gates prove the rules equal the old tree's; this section is about the path between the rules and the tick: plugins, systems, stages, handoffs, run conditions, executors.

### 40.1 Audit: which harnesses go through the scheduler

Read from the scenario files (`[runner.new]` where there is one) and the probes' sources. "yes": the new-tree probe builds an `App` from the plugins, finishes it and calls `Runner::tick`. "partly": some of the rules go through ticks, the rest are calls on the host. "no": the probe calls rule functions; marked fine when the harness tests a pure rule or data (nothing a system adds can differ) and GAP when a system does something in the game path that the probe does not run.

Counts over the 31 `tree_aware` harnesses: 3 yes, 10 partly, 18 no (12 fine, 6 gaps). Corrected in 40.6: there are 35 (the four net harnesses were left out), and the counts after the pass of 40.6 are 6 yes, 13 partly, 16 no (13 fine, 3 gaps).

| Harness | New-tree probe | Scheduler | What is bypassed |
|---|---|---|---|
| zombie_senses | `zombies/examples/zombie_probe` over `ZombieWorld` (world, nav and zombies plugins, 16 + 4 systems) | yes | players and sounds are put in by hand (`NoiseQueue`, `Mind`), no clock, vision or audio stage; the `attract` rows call the hearing rule |
| render_scene, render_projection | `renderer/vanilla/examples/offscreen` through `FrameMaker` (the render app, one tick per picture) | yes | the simulation side; sight is the modelled sight, not the vision plugin |
| vision | `vision/examples/vision_probe` over `VisionHost` | partly | one tick, cone settled by hand, light and room flags hand-fed. The `--server` branch called the block rule directly; since this section it runs the server player through `update_server_sight` (GAP fixed, output files byte-identical) |
| client_window | `apps/client` (input, window and controls plugins on the frame stages) | partly | drawing goes through the old client's scene thread, no renderer plugin yet |
| sim_body_engine, sim_move_engine, sim_combat_engine, sim_items_engine | `actors/tests/sim_*_cases` over `CharacterHost::new` | partly | only the update step is a tick (Characters and Movement chains); clock and multiplier are set by hand, so `pace_update`, `advance_clock` and `derive_world_age` are not run; weapon, speed and item calls are host calls (no systems exist for them) |
| sim_body_lua, sim_move_lua, sim_combat_lua, sim_items_lua | `lua/tests/sim_*_lua` (`engine_over`: `CharacterHost::new` and the Lua classes) | partly | the same, and `player:update()` swaps the host's world for a spare and ticks; the Lua plugin's delivery systems are not used (they are tested in `lua/tests/hooks.rs`) |
| zombie_population | `zombies/examples/population_probe` | no, GAP | the rules and `update_population_directly` on a bare `hecs` world, loaded set and age given by the script: not run are `read_loaded_chunks`, `read_zombies_outside`, `update_population`, `apply_population_changes`, their three handoffs and the spawn and despawn at the stage boundary. Covered now by a scheduler-path test (below) | Confirmed in 40.6 (the test passes).
| nav_paths | `nav/examples/nav_probe` | no, GAP | `PathFinder` on an `Arena`; the `ticks` column is the delay formula, not a measured delay; `accept_path_requests`, `run_path_searches`, the ticket queue and `deliver_path_answers` are not run (tested in `nav/tests/path_service.rs`, `path_batches.rs`). The arena is not a `TerrainWorld`, so the probe cannot be moved onto the service as it is | Kept in 40.6: the arena is a `NavView` with abstract edge pieces and vehicle hulls, not a `TerrainWorld`, so it cannot be a terrain cheaply.
| nav_map_paths | `nav/examples/nav_map_probe` | yes (40.6) | the world is built before the app (startup); the asking plugin of `examples/shared/asking.rs` stands for the plugin of characters. Chunks are made by `make_demanded_chunks`, things and door states are edits and requests applied by `apply_world_edits`, each route is asked through `accept_path_requests`, `run_path_searches`, the answer queue and `deliver_path_answers`, and the `ticks` column is the measured delay |
| world_doors | `nav/examples/world_doors_probe` | partly (40.6) | the door and window states are changed by `StateRequests` through `record_state_changes` and `apply_world_edits`, one tick per change; the collision, sight and nav-piece answers are calls of the pure rules on the terrain's view (no system hosts them) |
| sim_time_lua | `lua/tests/sim_time_lua` | no, GAP (low) | `GameTime.update` is a clock call outside any tick (it must not move the characters); the Clock stage is one line over the same function (`climate/tests/clock_stage.rs`) | Decision kept in 40.6.
| save_roundtrip | `save/tests/golden_roundtrip` (codec), `golden_world_rewrite` | partly (40.6) | the codec round trip is pure data (fine); the world rewrite now loads the chunks in the World stage and writes them back by the save plugin's seven systems with their run conditions, in a copy of the golden folder (1,344 chunk files unchanged) |
| sim_body | `actors/tests/sim_cases` | no, fine | rules called directly by design; `ScenarioPlayer::update` composes the five Characters steps by hand, and `sim_body_engine` runs the same oracle through the real chain |
| sim_items | `items/tests/sim_cases` | no, fine | the items plugin has no system |
| lua_api_surface, lua_boot_globals, lua_audio_surface | `lua/examples/lua_api_probe`, `lua_audio_probe` | no, fine | a listing of the VM's surface |
| audio_banks | `audio/examples/banks_probe` | no, fine | the FMOD backend's own calls; the four Audio systems are tested in `audio/tests/audio_stage.rs` |
| data_texturepacks | `assets/examples/probe` | no, fine | a data reader |
| map_files, map_noise, map_basements, map_extras, spawn_draw | `world/examples/world_map_probe` | no, fine | map generation and readers |
| net_stub_bot, net_stub_client | `net/examples/stub_server/main.rs` (the host's `listen` and `step_socket`) | yes (added in 40.6) | the content is the replay stub; the socket systems run on a real UDP socket |
| net_pump | `net/examples/pump_probe/main.rs` (`ServerHost::new`, `update`) | partly (added in 40.6) | datagrams move between the link and the inbox and outbox by hand, so `read_socket` and `write_socket` are not run (they are in `net/tests/loopback_socket.rs`) |
| net_session | `net/examples/probe/main.rs` | no, fine (added in 40.6) | the client session against the stock server; no server plugin is involved |

Other probes and hosts: `save_bench`, `pump_bench`, `canvas_probe` and `apps/tick-compare` run an `App` (benchmarks); `vehicles_probe` and `settings_probe` are rules and data; the headless hosts `ZombieWorld`, `CharacterHost` (`ticking` adds the clock plugins; `new` leaves them out) and `VisionHost` are real apps with a few hand-set resources.

**Fixed in this pass.**

1. The vision probe's `--server` branch now builds a `VisionHost`, adds the server player and runs one tick, then asks `ServerSight` which squares of the scene it marks (`vision_probe`, `server_could_see`). `python3 tools/parity.py run vision --tree both --fresh`: same numbers, `SAME vision (281 files)`.
2. `zombies/tests/population_chain.rs` (new): the population sequence of the harness (five loaded sets and ages on the real map: arrive, stay, move away, come back, move again; 64, 64, 81, 64 and 53 zombies) is run once the harness's way and once through the four World-stage systems (the loaded set of each step handed in by a replacement system, `replaces(read_loaded_chunks)`, so every other system, handoff and the boundary run as in the game); the zombies of every step are equal. The intensity the population owns for this is `IntensityTable` (new, in `pz-world`'s `zombie_map`).
3. Left as they are, with the reason in the table: the other GAP rows. Each needs its probe built on a terrain the world plugin owns (nav), or a host with the clock plugins and a rule for what `GameTime.update` may move (the Lua time harness). They are the next candidates; none changes a rule.

### 40.2 Determinism on the whole simulation

New package `crates1/apps/sim-determinism` (`pz-sim-determinism`, run as `cargo test --release -p pz-sim-determinism`; 21 seconds in release, 94 in debug).

**The scene.** The real map from the oracle install (the same build the nav tests use), the time, climate, items, actors, world, nav, zombies, vision and audio plugins in one app of the 14 `SimStage`s. Three players (characters with bodies, moodles, skills, inventories, a viewer and a server block each) walk legs of 150 ticks that turn clockwise; the world loads and releases the chunks around them as they go (296 loaded at the end); 270 zombies are placed on rings round the players, a third of them have noticed their player (300 route requests in the first ticks); the population makes 67 more at the start and 344 zombies stand at the end, 155 of them walking; the script posts a sound for the zombies every 40 ticks and a sound effect to the audio stage every 25, opens, closes, locks and unlocks four doors of the town through `StateRequests` (the edits promote them to entities), makes a crowd at tick 80, removes ten zombies at 150 and calls a horde at 120. The Lua plugin is not in the app (it needs the shipped Lua; the Lua boundary is tested in `lua/tests`).

**The hash** (`state_hash.rs`): FNV-1a over every entity in entity order with 25 component types (position, facing, mind, stats, looks, body, moodles, skills, carry state, injuries, movement, viewer, cone, shape, sight field, server block, listener, promoted objects and their states and the count of its component types), and the resources that change (time, clock, pacing, world age, seen memory, refused edits, the terrain's revision and loaded chunk count, the population's records and loaded set and last report, the noise queue, the path service's requests in flight, and which sounds the audio backend still plays). It is taken every 10 ticks, 30 values per run. `the_hash_notices_the_smallest_change` flips one bit of one position and sees it; `the_scene_uses_every_plugin` counts that the population, walking, vision, edits, loading and route requests all happened; `the_plans_leave_systems_side_by_side_for_the_pool_to_run` checks that a stage has two chains to run at once.

**Runs compared with the serial run** (all 30 hashes of each equal): serial with 8 search workers; `tick_by_waves`; the chaos run with any valid order of each stage's plan and with shuffled waves (new, below); the pool at 1, 2 and 8 threads with fusion on and with it off (6 runs, each with as many search workers as threads); `Auto` at 8 threads with fusion on and off; the pool at 8 threads fused and unfused two more times each. The serial run itself was repeated three times (equal). 16 variations and 3 repeats, final hash `dbe5faf447e29023`, the same value in every invocation. Any difference would have failed the test with the first tick of difference per variation. None was found.

**What the work found.** (1) A mistake in the scene, not the engine: the first version spawned a character bundle nested in another tuple, which `hecs` takes as one component, so the players were not players, the population saw nobody loaded and recorded all 270 zombies at tick 0, and the 12 variations still agreed. The census test caught it; the lesson is that an equal hash proves nothing about a scene that does nothing, so the scene's test counts the work. (2) There was no chaos run for real systems: the chaos executor of the core was synthetic only (`tests/support/chaos.rs`, its own copies of generated bodies) after the clean-up of `src/stage/chaos.rs`. `Chaos`, `Disorder` and `Runner::tick_in_orders` are now in the core (`API.md`); the generated schedules' chaos test uses them too (one copy of the order code). (3) A bug in the net plugin, reported not fixed (not mine to touch): `read_socket` and `write_socket` take `Option<ResMut<UdpPort>>`, and `ServerHost::bind` inserts `UdpPort` after `finish`; an optional parameter keeps the handle it found at registration, so those systems never see a socket bound later (shown by `core/tests/access_checks.rs`). Fixed in 40.6.

### 40.3 The cost of the whole tick

`TICK_COMPARE_SCENE=integrated` in `pz-tick-compare` (raw file `crates1/apps/tick-compare/results-2026-11-07-integrated.txt`). The scene is the wall arena of the zombie scene with four characters (clock, body and moodle updates), four viewers, eight sounds a tick and the crowd that has noticed player 0. New: one `Runner::tick` over all plugins. Old: `World::run_ticks(1)` (clock, characters, zombies, path finder) followed by what the old client did each frame, one `ClientVision::update` per viewer and the sound backend's calls. Release, serial executor, microseconds per tick, medians of 7 (1,000 zombies) and 5 (5,000) rounds, 60 ticks of warm-up; the machine was shared (load 3 to 5), so single rounds jump and the medians are what to read. In the plain zombie scene (the same crowd, no characters) the positions and phases of all 1,000 zombies after 360 ticks are equal in both trees; the integrated scene was not compared state for state.

| Scene | old | new | new/old |
|---|---:|---:|---:|
| 1,000 zombies, searches on the calling thread | 1,624.6 | 1,592.3 | 0.980 |
| 5,000 zombies, searches on the calling thread | 2,655.6 | 2,634.7 | 0.992 |
| 1,000 zombies, default search workers (up to 8) | 1,630.7 | 1,137.6 | 0.698 |
| 5,000 zombies, default search workers | 2,693.8 | 2,182.8 | 0.810 |

The new tree is not slower anywhere. With the searches on one thread the two are within 2 percent: by part, new Zombies stage 860 against old world 881 (the old part also holds the clock and the characters), new Vision stage 723 against 730 for the four `ClientVision::update` calls, Audio 3.4 against 2.4 (the posting through the mailbox and the four systems, 1 microsecond more; the only part where the new tree is slower, and it is under 0.1 percent of the tick). The gain with workers is the nav plugin's side-by-side searches (section 32), not the scheduler: the zombies of this scene all end in the no-route state behind the wall and ask again, about 4 requests a tick, each a full search, which is the work the workers share.

Per stage, new, 1,000 zombies, serial searches: Zombies 859.8, Vision 722.6, Audio 3.4, and every other stage under 3 microseconds together (Clock 0.1, Climate 0.02, World 0.35, Light 0.02, Nav 0.8, Items 0.02, Characters 0.6, Movement 0.5, Animals, Vehicles and Net 0.02 each).

**The scheduler's own cost.** A tick of the integrated app with no entities and no sounds, 14 stages, all plugins: 1.7 microseconds. Building the plugins and planning every stage (`finish`) for all plugins: 0.11 to 0.16 ms. The core bench (`cargo bench -p pz-entities --bench tick`, `crates1/core/benches/results-2026-11-07-access.txt`, same machine, loaded): 13 empty stages 0.05 microseconds; 500 empty systems on the serial path 1.12 (K3 1.12, last run 1.10); 325 function systems with parameters 16.35 (K3 15.97); federated plan 0.32 ms (0.30, 0.31); stress 2,000 systems 4.52 (4.46, 4.38). The change of this section to the hot path is the debug-only lock check (compiled out in release) and the per-stage dispatch function of `tick`; both are inside the spread of the runs. The thresholds of the spike stay where they were.

### 40.4 Access checks

Before this pass the core had none of the section 10 facilities: no `try_lock` check and no record of what a system fetched. Because a system's access is read from its parameter types, the second would catch nothing the first design does not already make impossible; what can slip past the declarations is the cases below, and each now has a check:

1. A conflict on a component: `hecs` panics on a conflicting borrow (release too); nothing added.
2. A conflict on a resource, or a lock held by something the plan does not know: a debug build takes the lock of every `Res`, `ResMut` and optional form without waiting and panics with the resource's type name instead of blocking (`lock_read`, `lock_write` in `resources.rs`; test `a_system_that_finds_its_resource_locked_by_someone_else_panics_in_a_debug_build`). Release builds wait as before.
3. An optional resource that turns up after a system was registered without it: `finish` returns `PlanError::OptionalResourceInsertedLater` (three tests). A resource inserted after `finish` cannot be reported; the test documents it (the net plugin's socket, above; fixed in 40.6 by an always-present resource).
4. State outside the parameters (statics, captured handles): found only by running (the chaos and pool runs above; nothing in the plugins was found).

The integrated app was run once under `cargo test` in debug (overflow checks, debug assertions, the lock check): all four tests pass, no debug-only panic. `Runner::tick_timed` (per-stage times) is the first part of the profiler of section 10 item 4; per-system spans are not built.

### 40.5 Left

The GAP rows that remain (40.6: `nav_paths`, `sim_time_lua`, `zombie_population`'s harness itself); the engine and Lua harness hosts that set the clock by hand (one case file could run on the character host that has the clock plugins); the Lua plugin in the determinism app; a scene with vehicles, animals and light once those plugins exist; per-system timing spans; the same determinism test on the pool at the core counts of other machines (the thread counts here are 1, 2 and 8 on a 32-thread machine).

### 40.6 Net socket fixed, scheduler-path gaps closed where cheap (2026-11-07)

Role: implementer on our own new-tree code; no decompiled source or shipped Lua behaviour read; nothing committed.

**The net socket.** The audit's finding was right in kind: a system with `Option<ResMut<UdpPort>>` never sees a socket put in after it was registered. The host's `listen` already inserted the port before the plugin was built, so the stub server worked; but a socket attached later (the shape the audit demonstrated) was lost without a sound. The fix is structural: `UdpPort` now holds an `Option<UdpSocketHandle>` and the plugin always inserts it (empty), `read_socket` and `write_socket` take `ResMut<UdpPort>` and do nothing while it is empty, and the host's `attach` puts a bound socket in at any time (`listen` is `new` plus `attach`). New test `net/tests/loopback_socket.rs`: an offline connection request goes from a plain loopback UDP socket through `read_socket` and the link and the reply comes back through `write_socket`, once for a host made with `listen` and once for a socket attached after `finish` (the second would have failed before). The harnesses `net_pump`, `net_session` and `net_stub_bot` were run with `--tree both --fresh`: `net_pump` and `net_stub_bot` equal in the first run; `net_session` failed once on the new tree with `data set 0 bytes: rust 133350 python 143962`, a size of the stock server's own data (the python bot's counts vary from run to run, 836, 1684, 2284 packets), in the client path that this change does not touch; run again with `--tree both --fresh` it passed on both trees and the verdict files are equal.

**Harnesses moved onto the systems** (each re-run once with `--tree both --fresh`; output files byte-identical, `SAME`):

1. `world_doors`: the scene is an app with the world plugin over the `FlatWorld`; each op is a `StateRequest` (or, for the permanent lock that no character can make, a recorded `SetObjectState` edit), one tick each, and a refused edit is an error of the case. The answers are read from the terrain's view. Shared helpers: `nav/examples/shared/world_edits.rs`.
2. `nav_map_paths`: the app holds the real map with the world and nav plugins and a plugin that asks for routes (`examples/shared/asking.rs`, also used by `nav/tests/support`, which had its own copy). Chunks are made by the World stage from a demand, the solid things are `PlaceObject` and `RemoveObject` edits, the door and window changes are requests, and every route is asked through the path service and waited for. The `ticks` column of these rows is now the measured number of ticks between the ask and the delivery (it equals the formula in every row, as the equal files show).
3. `save_roundtrip` (the world rewrite): `golden_world_rewrite` loads every saved chunk of the three golden worlds in the World stage, makes each dirty with an edit that changes nothing (an object's sprite set to the sprite it has), and runs one save by the plugin's seven systems and their run conditions in a copy of the golden folder; 1,344 chunk files come out unchanged, none written, none skipped. The old test called `rewrite_chunk_bytes` directly.

**Left as they are, with the reason.**

- `nav_paths`: the arena is a `NavView` with abstract edge pieces (`ThumpWall`, `BareSash`) and vehicle hulls, not a `TerrainWorld`, so the path service (which reads a `WorldView`) cannot run on it. Making a terrain of it would mean tile sprites standing for each abstract piece, a research project of its own. The `ticks` column stays the delay formula; the queue behind it is covered by `nav_map_paths` now.
- `sim_time_lua`: `GameTime.update` is a single call of the clock with the raw multiplier the case set. In a tick of a host with the clock plugins, `pace_update` first sets the raw multiplier from the mode and the tick rate (the cases set 0.5 to 64,800 by hand), and the Characters and Movement stages move the characters too. The call may therefore move the clock and nothing else, and a tick would need `pace_update` replaced and the character stages left out to say the same; that proves less than it costs. The Clock stage itself is proved by `climate/tests/clock_stage.rs`. Decision: stays a clock call outside a tick.
- `zombie_population`: confirmed, `zombies/tests/population_chain.rs` passes (the four World-stage systems, two runs, equal zombies).

**The audit's counts checked** (by grep, on six rows): `zombie_senses` (the zombie host's `run_ticks`), `vision` (`VisionHost::step`), `client_window` (`client-skeleton` builds an `App` and a `Runner`), `sim_body_engine` (`scenario/run.rs` builds a `CharacterHost::new`), `sim_combat_lua` (`sim_lua/mod.rs` builds a `CharacterHost::new`), `net_pump` (`ServerHost::new`, `update`, datagrams by hand) are as stated. One error found: the table named 31 harnesses and there are 35 `tree_aware` scenarios; the four net harnesses were missing (`net_stub_bot` and `net_stub_client` yes, `net_pump` partly, `net_session` no and fine; rows added above). Counts now over 35: 6 yes (`zombie_senses`, `render_scene`, `render_projection`, `net_stub_bot`, `net_stub_client`, `nav_map_paths`), 13 partly (`vision`, `client_window`, four engine, four Lua, `net_pump`, `world_doors`, `save_roundtrip`), 16 no (13 fine, 3 gaps: `zombie_population`'s harness, `nav_paths`, `sim_time_lua`).


## 41. Rust mods tried on the whole simulation: placebo mods, replacing in place, and what a mod cannot reach (2026-11-07)

Owner question: are there tests on replacing existing systems in place, to make sure Rust modding is possible in a context this large?
Until now `replaces` was tested on graphs of three to five systems (`core/tests/scheduler.rs`). The answer now: a crate of placebo mods,
`crates1/apps/placebo-mods` (`pz-placebo-mods`), written against the public items of the plugins and `pz-entities` only (its `Cargo.toml`
lists the crates it may use, and `xtask check-deps` enforces them), and 17 tests in the integrated scene (16 when first written; 41.7),
`crates1/apps/sim-determinism/tests/mods.rs`. The scene is the one of section 40 (real map, three players, about 340 zombies, sounds, doors,
a horde call); each run is 200 ticks. The state hash is now kept in six parts (`PartHashes`: clocks, zombies, characters, vision, audio,
world) so that a test can say which area a change reached; `hash_of` is their combination. Every "equal" below was checked at the serial
run, the pool of 1, 2 and 8 threads fused and not fused, the plan wave by wave and two chaos orders (10 ways), at a checkpoint every 10 ticks.
All 16 tests pass in release (25 s).

### 41.1 The mods and what the tests show

| Mod (tag) | What it does | Result |
|---|---|---|
| Spectator (D028) | Two systems in the Audio stage (after Vision) read positions, zombie minds and goals and write only their own report | State equal to vanilla in all 10 ways; the planner puts them in the wave of `audio::change_mix`, as their own tasks, with no edge to any vanilla system; the report counts 200 ticks and the crowd |
| Region order (D029) | Replaces `follow_routes` with a walk by chunk; hands on the moves, requests and sounds in the order of the actions, with the same handoff types | State equal in all 10 ways; the chunk order differed from the action order in 197 of 200 ticks (15,990 zombie walks), so the test is not trivially equal |
| Deaf zombies (D030) | Replaces `perceive_hearing` with a system that takes the same two handoffs and gives no responses | 0 zombies react to a sound (vanilla 125); characters, vision, audio, world and clocks equal vanilla at every checkpoint; only the zombies part differs; all 10 ways agree with the serial run of the same mod |
| Keen ears (D031) | Replaces `perceive_hearing` with a copy that doubles the radius factors of the same `ZombieTunables` | 199 zombies react (vanilla 125); the other five parts equal vanilla; all 10 ways agree. Changing the numbers in the resource instead (`KeenEarsByTunablesPlugin`) gives the same state as replacing the system |
| Slow metabolism (D032) | Replaces `actors::update_body_stats` with a variant at half the pace, calling the public `update_body_stats_with` | Only the characters part differs; zombies, vision, audio, world, clocks equal vanilla at every checkpoint; all 10 ways agree |
| Reaction tally (no row: it is only a counter) | A system ordered `after(decide_goal)` that takes the replacement's `HearingResponses` | State equal to vanilla; it counts 125 reactions with vanilla hearing, 200 with the keen ears and 0 with the deaf one: a mod system takes the handoff of a replacement |

Replacements stand in place (found by these tests, fixed): `replaces` removed the replaced system and left the replacement at the place of
its own registration, which for a mod is after everything. The reference order R, by which the conflicts of every other system are oriented,
then moved: with the keen ears in the Zombies stage `decide_goal` and `apply_goal_changes` ran after `choose_actions` and `follow_routes`,
a tick late, so a mod that wanted only a wider radius also changed the timing of the goals (the tunables route and the replacement route
differed from tick 10). `core/src/replace.rs` now exchanges the replacement with the first system it replaces (`move_survivors_into_place`),
whichever plugin was added first; a replacement of several systems stands where the first stood; a chain stands where the root stood.
`core/tests/scheduler.rs` has the unit test, and `assert_replaced_in_place` in `mods.rs` checks the order of the stage on the real plugins
(the replacement's name in place of the replaced name gives the vanilla order, for the chunk walk, both hearings and the body update).
The rest of the table in section 28 is unchanged.

### 41.2 Plans a mod must be refused (tests assert the `PlanError` variant)

| Mod | Refusal |
|---|---|
| deaf and keen ears together, both replacing `perceive_hearing` | `TwoReplacements`, with the function's bare name (`perceive_hearing`) and the two systems' shown names |
| the keen hearing replacing the deaf system that replaced `perceive_hearing` (a chain) | not refused: collapses onto the keen hearing, state equal to the keen ears alone; the Zombies order shows no deaf and no vanilla hearing |
| two systems replacing each other (`ping`, `pong`) | `ReplacementCycle` |
| a replacement that no longer hands on `HearingResponses` | `NoProducer` for `zombies::decide_goal` |
| a replacement that also hands on `SightNotices` | `TwoProducers` |
| a replacement registered in the Vision stage for a Zombies-stage system | `ReplacementInOtherStage` |
| a replacement of a function nobody registered | `ReplacesNothing` |

### 41.3 A hazard that is not fixed: `before` against a vanilla system

Superseded the same day by the guarantee of 41.7 (kept below as the record of what the tests found).

Conflicts are oriented by R and R is a topological order of the explicit edges, so an edge from a mod system to a vanilla system can move
that vanilla system past others. `TallyBeforeGoalsPlugin` is a read-only counter ordered `after(decide_goal)` and `before(apply_goal_changes)`:
it registers last, so Kahn's order puts `apply_goal_changes` after everything that was ready, behind `choose_actions` and `follow_routes`,
and the zombies' state changes (test `a_mod_ordered_before_a_vanilla_system_can_move_that_system`; the characters, vision, audio, world and
clocks parts stay equal, and every way of running agrees with the serial run of the same mod). The `after`-only tally leaves the order alone.
Rule for mods today: order a new system `after` vanilla systems, never `before` one it does not replace. Open for the owner: make R stable for
the systems that exist before the mod (ties by plugin build order, then the mod's constraint only moves the mod's own system), or give
`before` a check that warns when it moves a vanilla system. Not done: it changes the planner's contract.

### 41.4 Private-API gaps (every one hit, and what was reachable)

Reachable and enough, because every simulation plugin exports `ecs::systems::<name>::<name>` as public items, plus `ecs::handoffs`,
`ecs::step_env`, `logic::*` and the resources: the system functions (a function that is not public cannot be named in `replaces`, `after` or
`before`, so this export is a rule for plugins, not a courtesy), the handoff types and their fields, `StepOut`, `step_env`, `walk_route`,
`cross`, `heard_sound`, `update_body_stats_with`, `SimOptions`, `SimTunables`, `ZombieTunables` (and `Clone` on it). No item had to be made public
for these five mods. The gaps:

1. **Rules inside a system.** `update_body_stats_with` calls private helpers for boredom, thirst, fatigue, stress, hunger and idleness
   (`logic/body_rates.rs`); a mod that wants a different hunger rate must replace the whole update and either call the composite with other
   numbers or rewrite the six. Likewise `heard_sound` holds three rules (who hears, how long the reaction takes, where it walks to) and the
   mod copied its body. The remedy is not a wider API but smaller systems (41.5).
2. **Numbers that are a resource are the lightest hook** (`ZombieTunables`, `SimTunables`, `SimOptions`): a mod edits them in place from its
   own `build` (`ctx.resources.write`); no system is replaced. Rules with constants inside functions have no such hook.
3. **No mod loader.** The host builds the app and adds the mod plugins (`Scene::with_mods`); the stage list is fixed by `App::new`, so a mod
   cannot add a stage, only systems to the existing ones. A build manifest of mod crates is section 13.
4. **Names are strings.** `Runner::order` returns display names, so the tests match `"keen_ears::keen_hearing"`; `PlanError::TwoReplacements`
   carries the replaced function's bare name (`perceive_hearing`), which two modules can share. A typed system id would remove both.
5. **Mod state is invisible to the hash.** `PartHashes` covers the plugins' components and resources by type; a resource or component a mod adds
   is not in it, so a mod that makes state of its own needs its own check (the placebo mods keep their reports in resources and the tests read them).
6. **A closure cannot be replaced or ordered against** (section 28): only a function item can be named, so a system a plugin registers as a closure
   is closed to mods.
7. **`Local` state is unreadable from outside**: a mod that wants to report must use a resource.

### 41.5 Systems too coarse for a mod to replace a single rule (recommendation for the next splits, no splitting done)

`COARSE_SYSTEMS` in `mods.rs` asserts each is one system today, so the list is kept when one is split. In the order of how much a mod would
likely want to change them:

| System | Rules inside it | Split into |
|---|---|---|
| `actors::update_body_stats` | boredom, thirst, fatigue, stress, hunger, idleness (private helpers of one function) | one system per statistic |
| `zombies::perceive_hearing` | who hears, the reaction timing, the spot walked to | `find_listeners`, `draw_reactions`, `choose_spots` (the ray-traced sound idea replaces the first only) |
| `zombies::perceive_sight` | cone, distance and notice chance | the same split by rule |
| `zombies::follow_routes` | walking a route, and crossing doors, windows and fences | `walk_routes`, `cross_obstacles` |
| `zombies::plan_routes` | when a zombie asks for a route (turn, none, door, moved target) | one system per trigger |
| `zombies::update_population` | spawning, absence, arrivals, indoor placement, outfits | by rule |
| `actors::refresh_moodles`, `actors::set_speed_variables` | every moodle; walk, run, injury and idle variables with the gear factors | per moodle, per variable |
| `world::apply_world_edits` | every kind of edit of an object | per kind of edit |
| `nav::run_path_searches` | the search, the step cost, the doors | the cost as a replaceable function in a resource |
| `vision::work_out_sight` | could-see and can-see flags with windows, doors and the field | by flag |
| `audio::play_sound_requests` | choosing, placing and starting a sound | by step |

The Climate, Items, Light, Animals, Vehicles and Net stages have no system in this scene (or none that a rule lives in yet), so there is
nothing to replace there until their rules are built.

### 41.7 The vanilla order is guaranteed (owner decision, 2026-11-07)

Decision: the relative order of two vanilla systems depends on vanilla alone. A mod can add constraints that involve its own systems and can
never reorder one vanilla system against another. What changed in `crates1/core` (the old tree is untouched):

- **Boundary.** The call `begin_mods` on the app: every plugin added before the call is vanilla, every plugin added after it is a mod (calling it again
  changes nothing; an app that never calls it has no mods and plans exactly as before, so no recorded hash and no existing plan moved). The
  scene's `vanilla_app()` makes the call, so the plugins a test or host adds to it are mods. A plugin type is not marked itself: the form is
  the simplest that cannot drift from the host's build order.
- **Rule** (`core/src/vanilla.rs`). (1) In `finish`, before replacements are resolved, the vanilla systems of each stage are planned alone,
  with the same reference order as today, and each gets its place in that order (its slot). (2) A replacement takes the slot of the system it
  replaces (the earliest, for several; a chain takes the slot of the vanilla root), as the in-place fix of 41.1 already put it at the
  replaced system's number. (3) The planner orders the whole stage with one more chain of edges, from each slot to the next. The conflicts of
  vanilla systems are therefore oriented as they are without the mods; a mod system falls where its own edges and conflicts put it, and one
  without edges goes after all the vanilla systems of its stage (so after the ones it conflicts with). the edge list of a stage plan still holds only
  the explicit, handoff and conflict edges; the chain is used for the order only.
- **Refusal.** If the chain and the mods' edges make a ring that the explicit edges alone do not, `finish` returns
  `PlanError::ModReordersVanilla { system, first, second }`: the mod system on the way, and the two vanilla systems (in vanilla order) whose
  order it would reverse. A ring in the explicit edges alone is still `OrderingCycle`.
- **Cost.** Only an app with mod systems pays: one more plan of the vanilla systems of a stage (the order only), one more topological sort
  and the chain; not measured (the bench has no mods). The core tick bench, run once after the change: federated plan of 500 systems 0.30 ms (0.32 ms
  before), of 2,000 systems 1.82 ms (1.87 ms before), the ticks unchanged.
- **Tests.** `core/tests/scheduler.rs`: no ordering, a fit between two systems, `before` of a system with other predecessors, the boundary,
  a refusal naming the three systems, a vanilla-only cycle, replacement chains and a replacement that asks to leave its slot.
  `sim-determinism/tests/mods.rs`: the old hazard test became two, `a_mod_ordered_between_two_vanilla_systems_fits_there_and_moves_nothing`
  (the read-only tally after `decide_goal` and before `apply_goal_changes`: the vanilla systems keep their order and the state equals vanilla
  at the serial run and the other nine ways) and `a_mod_ordering_that_cannot_fit_between_the_vanilla_systems_is_refused`
  (`TallyAgainstTheOrderPlugin`, after `choose_actions` and before `apply_goal_changes`, which vanilla runs the other way round; the error
  names the tally, `apply_goal_changes` and `choose_actions`). 17 tests in all. Registry: D035 in `docs/parity/deviations.md`.
- **Rule for mods now.** Order a new system around vanilla systems as you like; a plan that would move a vanilla system is refused with the
  names, not run.

### 41.6 Files and how to run

`crates1/apps/placebo-mods/src/{spectator,region_order,senses,slow_metabolism,reaction_tally,broken}.rs`; the tests
`crates1/apps/sim-determinism/tests/mods.rs`; the run loop both test files share, `sim-determinism/src/run.rs`; `Scene::with_mods` and
`vanilla_app` in `scene.rs`; `PartHashes` in `state_hash.rs`. Run: `cargo test --release -p pz-sim-determinism --test mods` from `crates1/`.

## 42. The zombie fight: lunge, attack, stagger, knock-down, eat, wounds and thumps (2026-11-07)

Built by an implementer on Track C from `spec/sim/client-rates.md` Z2 to Z5, `zombie-behaviour.md` B2 to B5, `combat-hit.md` H1 to H8, `injury-medicine.md` W1 and W6, `clothing.md` H1, `doors-windows.md` D2, D7, W2, W4 and the oracle goldens of the combat wave; the decompiled source and the shipped Lua were not opened. Ledger rows `sim.zombies.states.002`, `attack.002`, `thump.002`, `toughness.002` (all set to `implemented` with the gaps in their notes).

**What the server can decide and what it cannot.** The spec says the client that owns a zombie decides when it attacks, whether an attack lands, on which part, whether a hit knocks it down and how often it thumps; the server applies the damage. So the fight is two things: the state cycle and the arithmetic the spec gives numbers for, and a set of typed inputs for the decisions it does not. The inputs are one resource, `FightReports`: `post_hit` (a weapon hit with the weapon facts, the attacker, the damage number and delta, the remote and ignore-damage flags and the client's knock-down decision), `post_landing` (an attack that landed: zombie, victim, the part asked and the worn defense against bites and against cuts and scratches) and `post_thump` (zombie, square, the object's place in the square, how many zombies thump it). The network layer, the Lua layer or a test posts them; the systems take them once a tick in the order posted. What the fight did comes out as `FightEvents` (zombie hit, zombie died, wound made, wound stopped, thumped) for the hit events of combat-hit H7.

**An opt-in plugin.** `ZombieFightPlugin` (`pz-zombies`) is separate from `ZombiesPlugin`: without it nothing changes, which is how the zombie state hashes, `zombie_senses`, `zombie_population` and `nav_paths` stay equal (checked below). With it a zombie has two components, `Fight` (the state) and `ZombieBody` (health and count of recent hits); `choose_actions` of the chase skips a zombie whose `Fight` is not free (a one-line filter), so the chase and the fight never move one zombie in a tick.

**The systems** (Zombies stage, after the chase, each with one job): `equip_fighters` (exclusive; gives every zombie without one a body: health from the Toughness option of `SimOptions` when the app has it, else the stock option, from a per-zombie stream), `take_fight_reports`, `hurt_zombies` (hit arithmetic, health, stagger, knock-down, death), `wound_victims` (kind, defense, wound on the part), `advance_fights` (the cycle), `move_fighters` (lunge and stagger steps), `thump_objects`. Pure rules are in `logic/fight/` (`cycle`, `motion`, `body`, `thump`, `streams`, `tunables`); the arithmetic that belongs to the characters is in `pz-actors` `logic/combat/` (`hit_on_zombie`: H1 to H6 and H8; `zombie_wound`: W1 and W6 for the three zombie kinds). Random draws come from `fight_stream(phase_seed, draw, subject, repeat)`: new tags on top of the Zombies stage's phase seed, one stream per zombie, draw kind and report number, so no earlier stream moved and the result does not depend on the order of the zombies or on the executor.

**Object health is the world's** (owner question: why was it in the zombies at first). It moved: `pz-world` has `ObjectDamageRequests` and `ObjectHealth` and the World-stage system `apply_object_damage`, which takes the health from a door (500) or window (50), asks for `SmashGlass` through the state-request path when a window's health is gone and records `RemoveObject` for a door, both applied at the same stage's boundary step. The zombies only compute what a thump does (B5: a window takes the zombie's strength, a door nothing from one thumper, 3 from two or more at strength 3, 5 + 2 per thumper at strength 5) and post the damage; any other rule that hurts a door or window (a weapon hit, D7, a collision) posts the same request. Because the World stage runs before the Zombies stage, damage posted in tick t is taken in tick t+1.

**The cycle (client-rates Z2 to Z5).** Free, then lunge when the target is within 2 squares and the zombie walks straight at it or stands beside it (0.75 s, sprinters 0.55 s, moving at 3.985, 1.523 or 1.525 squares a second and never past the target), then attack cycles of 1.32 s while the target is within reach, stagger back 0.68 s (1.666, 1.663, 1.677 squares a second away from the one who hit), fall 1.42 s, lying 2.3 s, get up 2.33 s, then free again, and eating in 1.5 s stretches when the target carries the `Downed` marker (who is down is the character layer's decision). A hit puts a zombie in stagger back unless it is down, a client's knock-down puts it in the fall, the hit that empties the health kills it. A dead zombie stays in the world as an entity.

**Gaps, tagged `pzr:dev D040` to `D044`.** D040 is the list of numbers the spec does not give and the fight needed anyway: the attack's reach (2 squares, the lunge-start distance of doors-windows Z1), where a lunge stops (at the target), the lying time's spread (the median is used), eating's creep, how the weapon's stagger time sets the 0.68 s, and the test of a clear way for a lunge. D041: the wound sets time and pain but keeps no bleeding time and draws no infection (the injuries have no fields for either), Fast and Slow Healer and `InjurySeverity` are not read, a second wound overwrites the first. D042: the one-tick latency, a door damaged only by strength 3 and 5 zombies (the spec has no other), gates told apart from doors, walls and barricades not thumped. D043: health is drawn in the first tick a zombie exists (so the population and spawn streams did not move), the count of recent hits never falls, no body item. D044: the route follower's own count of a window's glass is separate from the object's health.

**Evidence.**
- Hit rules: `cargo test -p pz-actors --test hit_cases` runs the 1,267 hit cases of the combat wave (`tests/sim/cases/combat/hit.jsonl`, `hit2`, `hit3`) on `hit_on_zombie` and compares damage, health, force, stagger time, hit counter, stagger flag, dead, hitting modifier and weapon level with the recorded oracle reads under `.local/golden/sim/combatw*`: 1,267 of 1,267 agree (tolerance 1e-6 relative). It skips with a message when the golden is absent.
- Unit tests of every rule at the spec's numbers: the H1 examples (0.45, 0.675, 0.225, 1.2), escalation 1, 1, 1, 3, 4.5, facing at 72 and 73 degrees, the part shares, health ranges per Toughness option, durations and speeds of the cycle, wound shares (4,000 attacks at 5 sigma), defense as the chance to be stopped, thump damage (17 thumps of 3 break a window of 50; a door 0, 9, 11 by thumpers at strength 5).
- Scheduler tests: `pz-zombies` `tests/fight.rs` (13 tests through the plugin), `pz-world` `tests/object_damage.rs` (4).
- Determinism: `crates1/apps/sim-determinism/src/fight_scene.rs` and `tests/fights.rs`: 60 zombies (a quarter sprinters, some crawlers) fight three players over a hand-made arena with a window and a door; hits, knock-downs, landings and thumps are scripted by tick; the state hash (positions, minds, fight states, bodies, injuries, events, object health, noises, terrain revision) every 10 ticks over 900 ticks is equal under the 16 ways of `variation::all()` (serial, by waves, chaos in two orders, pools of 1, 2 and 8 threads fused and unfused, auto, search workers, repeated wide pools) and three repeats. At the end 37 of 60 zombies are dead, 15 fight, 2 eat the player that went down at tick 400, 15 body parts are wounded, the window is broken and the door removed.
- Harnesses, once on the final code: `python3 tools/parity.py run zombie_senses zombie_population nav_paths --tree both --fresh` passes on both trees with equal nav files (the first new-tree attempt failed to compile because another agent was editing `crates1/core/src/resources.rs` at that moment; the two new-tree harnesses were rerun alone and pass: 35 checks and 59 checks); `world_doors` passes on both trees with equal files; the zombie state-hash tests are unchanged.
- Bench (`cargo run --release -p pz-zombies --example fight_bench`, shared machine with load 4 to 6, medians of 5 rounds of 120 ticks after 900 ticks of warm-up, five players, a third of the crowd sprinters, four hits, two landings and a thump reported per tick): 1,000 zombies 23.8 us a tick chase only, 30.0 us with the fight (1.26 times); 5,000 zombies 145.3 and 179.9 us (1.24 times). The extra cost is the exclusive `equip_fighters` query and the walk over every zombie in `advance_fights` and `move_fighters`; no threshold was set (none exists for the zombies stage), these are the numbers a later change must not exceed.

**Needs an oracle capture (nothing was faked).** (1) A client run that logs, per zombie, the distance to the target when the lunge starts and when the first attack starts, and the distance it stops at (the reach, the stop gap, D040). (2) The lying time of a knocked-down zombie, 30 or more runs, to give the shape of 1.08 to 2.75 s. (3) A stagger caused by a hit with a known stagger time modifier: its length against the modifier (is 0.68 s fixed?). (4) Door damage by zombies of strength 1, 2 and 4, gates (health 100), and one thumper against a barricade (1 a thump, doors-windows Z). (5) The pace of thumps on a door and a window by kind of zombie (the rate is the client's, unmeasured). (6) The wound of a zombie attack read back with bleeding time and the infected flag, to add them to the body. (7) How fast a zombie's count of recent hits falls in play (combat-hit H4). (8) The creep direction and speed of eating with a known body position. The harness-author role is needed for these; none is a Rust change alone.

**Measured 2026-11-07 (harness author; owner: "do the oracle if we can").** All eight were captured: `spec/sim/zombie-behaviour.md` "Fight measurements" F1 to F8, harness `tools/parity/zombie_fight` (oracle side; the engine probe is pending), rows D040 to D044 carry "oracle measured" in their proof column. The biggest differences from the placeholders: the lunge starts at about 3.4 squares and ends in contact (0.68 squares, 0.62 for sprinters), there is no reach of 2 squares; a thump on a door or gate does the zombie's strength 1 to 5 (not only 3 and 5) from two or more thumpers; a wall piece takes an eighth of a point per thumper; the lying time spans 0.97 to 3.10 s; the stagger is not fixed at 0.68 s; the count of recent hits did not fall in the times watched; eating is a single shuffle of at most 0.25 squares in the first 0.75 s; the real attack's wound mix is not W6's.

**Left.** The Lua and network layers do not post reports yet (the typed inputs are the contract). A `WeaponScript` carries no push-back, thrown or category flags, so the report carries `HitWeapon` and the item adapter that fills it from the item store is not written. The chase does not hand a lunge to a crawler differently (crawlers lunge like shamblers, D040). Dead zombies are never despawned.

## 43. Cutover criterion 4: every old test is ported or dropped with a reason; the audit of the old tree (2026-11-07)

Role: implementer and auditor on our own code (the old tree `crates/` and `xtask`, the new tree `crates1/`); no decompiled source or shipped Lua behaviour read; nothing committed. Criterion 4 of 12.6 asks for a map from every old test to a new one, or a dropped row with a reason, checked in. It is `crates1/PORTED.md`, made by `tools/ported_map.py` (tests: `tests/test_ported_map.py`).

### 43.1 The tool and how to read the map

`python3 tools/ported_map.py` writes `crates1/PORTED.md`; `--check` fails when the file is stale, when any old test or source file has no place, or when a row of the table matches nothing; `--missing` lists what has no place. The old tree is every file of `crates/*` and `xtask` that is source (rs, toml, lua, wgsl, patches and so on); a test is a `#[test]` function, also one made by a macro of its own file (the case-file macros of the engine and Lua harness tests). Doc tests and the Python tests under `tests/` are not counted. A test is placed, in this order: by a `test` row of `tools/ported_map.tsv`; by a `file` row (whole file, glob); as shared when its crate is a library of group A; by the same test name in the crate's new directories (the closest file name wins); by a row of `crates1/TAKEN_OVER.tsv` whose new file holds the name. A file is placed the same way, or as a module root or manifest of the crate's new directory. The table has one `crate` row per old crate (class and new directories) and the exceptions: 35 `file` rows and 39 `test` rows, each with a new place or `dropped: reason`.

Counts (the last run): 2,539 old tests, **1,302 ported** (1,176 in files that were taken over, 80 re-derived and placed by name or row, 46 in `xtask`, which stays one tool for both trees), **1,200 shared** (group A, they move with the crates), **37 dropped**, **0 missing**; 1,263 source files, 669 placed, 561 shared, 33 dropped, 0 missing. The caveat: a re-derived test counts as ported by its name or its row, which the tool does not compare line by line. Per crate, the numbers are the summary table at the top of `crates1/PORTED.md`.

### 43.2 Group A, checked

Claim: the shared libraries are used by path from `crates1/` only and are not edited. Checked by reading every manifest of `crates1/` and every group A manifest: `pz-core`, the eleven `pz-data*` crates, `pz-content`, `pz-erosion`, `pz-save`, `pz-protocol`, `pz-lua` (with its `build.rs` and the `luajit-patches` series) and `pz-probe-kit` depend on no crate outside group A, and the new tree reaches them only by path (no copy). Edits since the pin: three comment lines, the `pzr:fix Q042` tag in `pz-content` (`mods/world.rs`), `pzr:fix Q007` in `pz-data-appearance` (`decals.rs`) and `pzr:quirk Q065` in `pz-erosion` (`plant_pictures.rs`); no code changed. **One claim was wrong:** `pz-harness` is not a pure library. It is an empty stub (one doc line, no code, no user) whose manifest depends on the old `pz-sim` and `pz-lua-api`, so it cannot move to `libs/`; the map drops it (`apps/harness` of 12.3 is built when a harness needs it). `pz-content` stays a shared library, not the plugin with a `LoadedScripts` resource that 12.3 sketched; nothing in the new tree needs the resource yet.

### 43.3 Hook points: per-phase hooks are not needed today (decision)

The old `HookPoint` had `TickStart`, `AfterPhase(phase)` and `TickEnd`. Users: only `crates/sim`'s own tests (`ticks.rs`, `characters.rs`, `paths.rs`, `door_states.rs`, `world_edits.rs`) used them to watch the tick or to record edits; the Lua host never registered an `AfterPhase` hook, and nothing outside `pz-sim` names it. In the new tree the Lua plugin delivers its events at the start and the end of the tick (two boundary steps, `plugins/runtime/lua/tests/hooks.rs`), and a rule that must run between two stages is a system in a stage with `after`/`before`. Decision: **do not build `AfterPhase`**. Reasons: the stages are the phases (`SimStage::ALL` has the old `Phase::ALL` order plus the stages the old tree never ran), a system is the finer tool, a Rust mod orders itself against vanilla systems (41), and every extra boundary inside the tick costs a synchronisation point (6.3). If a Lua event is ever specified as "after the zombies moved", the Lua plugin gets a third delivery step after that stage, not a general hook. The map drops `hooks.rs` with this reason; the tests that watched the tick through hooks are placed on `libs/stages/tests/tick_order.rs`, the scheduler tests and `lua/tests/hooks.rs`.

### 43.4 What was missing and is ported now

Found by the first run of the tool (229 tests and files with no counterpart), after removing the false ones (the old entity store's tests, renamed tests):

1. **The shutoff-day draw** (spec `data/sandbox-options.md` D5; `sim/electricity-generators.md` E1; `sim/fluids-water.md`): the old `pz-sim` had the draw and its one test but nothing called it, and the new tree had neither. Now `crates1/plugins/simulation/world/src/logic/shutoff.rs` (the old rules and test unchanged, with `ShutoffModes`, `ShutoffDays` and the draw from the world seed, each kind on its own stream numbered far above the tick numbers; `grid_works_at` is the E1 test, inclusive at the day times 24 hours), `WorldPlugin::drawing_shutoff_days(modes, &seed)` (the startup draw: the plugin has no startup stage of its own, so the days are drawn when the plugin is made and the app gets the `ShutoffDays` resource when it is built; a host's own value wins), `tests/shutoff_days.rs` (3) and 5 new unit tests. Nothing reads the resource yet: the generator and plumbing rules are not built (E1 is a rule of the world's age and the days), so the host reads the sandbox choices and passes them in.
2. **The sim tests that exercised behaviour now in plugins**: `zombies/tests/zombies.rs` (17: hearing, sight, following, crossings, determinism; the shared scene helper of the zombie probe already had the same names), `zombies/tests/door_states.rs` (5), `zombies/tests/population_in_a_world.rs` (5: the loaded set from the players, the world age from its resource), `nav/tests/path_requests.rs` (10: the delay of an answer, bursts, order, edits after the ask, characters gone), `nav/tests/collision_real_world.rs` (1, the real map), `world/tests/parallel_edits.rs` (3: edits recorded by 1, 4 and 8 workers leave one world, 3 ticks on the scheduler), `climate/tests/modes.rs` (3: the tick rate of each mode, a second of play gives the same game time in each), `libs/stages/tests/tick_order.rs` (2: a tick runs every stage once in order; the app counts its ticks). All pass on the new tree at the numbers of the spec; none needed a change of a rule.
3. **The items probe and the actors probe** (harness probes of the old crates, 1,704 lines): copied into `crates1/plugins/simulation/items/examples/probe` and `.../actors/examples/actors_probe` (formatting only; rows in `TAKEN_OVER.tsv`). `data_items` is now tree aware and passes on both trees with identical output (`python3 tools/parity.py run data_items --tree both --fresh`, 15 s on the new tree). `actors_probe looks` (74 cases) and `trait-exclusions` (97 traits) give byte-identical files in the two trees (run by hand).

### 43.5 What the audit found about the rest of the old tree

- **`crates/sim`** (67 files, 117 tests): the crate disappears; each file has a row. Clock, collision, multiplier, noise, options, tunables, fluids, mode, zombie desk and the population service are in their plugins (taken over or re-derived); `context.rs` (the phase context) and `error.rs` (one error enum) are dropped because systems take their parameters and each plugin has its own errors; `hooks.rs` is 43.3; `phases.rs` is `SimStage`; `world.rs` is the app and runner of the core; `examples/state_trace.rs` is the recorded state hashes of the zombie tests (`zombies/tests/state_hash.rs`); `examples/path_request.rs` is a demonstration, dropped (the same flow is `nav_map_probe`). Of its tests, 135 are placed, 1 is dropped (the dirty marks of changed characters: the core has no dirty sets, ecs.md 24; nothing reads them).
- **`crates/entities`** (40 tests, 24 files): the store with handles, kinds, shards, dirty sets and events is replaced by `hecs` used directly (24). Four tests have a counterpart (commands wait for the boundary, a spawned entity can be used at once); 36 are dropped with the reason: shards and migration are gone (7.7), handle, kind and reservation types do not exist, dirty marks are a bit and a revision per chunk, events are mailboxes and handoffs. These are structure tests, not spec behaviour. The stale-id rule is `hecs`'s generation, and the Lua handle tests (`lua/tests/handles.rs`) check that no old handle reads the entity that took its slot.
- **`crates/client`** (45 tests, 20 files): nothing is lost. Its options (no menu: the client takes command-line options, the same flags in `logic/options.rs`), timing log (`logic/timing.rs`), sound start-up (`client_audio.rs` over the audio plugin, silent by default; the focus pause and the timed shutdown are `AudioDevice` and are tested there), run summary and report (`logic/summary.rs`), the view choice (`renderer_choice.rs`), the world opener (`client_world.rs`), the pan, zoom and drag (`logic/camera.rs`, `logic/zoom.rs`, `tests/controls.rs`) and the focus release (`window/tests/flush.rs`) are in the skeleton or the plugins it uses.
- **`crates/server`**: confirmed an empty shell (`fn main() {}`); dropped. **`crates/harness`**: 43.2. **`crates/lua-api`**: 114 tests, all placed (the one without a counterpart was a zombie-handle test, now `a_live_handle_is_live_and_its_method_runs`). **`xtask`**: one tool for both trees; its 46 tests stay where they are.
- Group A: 1,200 tests and 561 files, shared.

### 43.6 Larger gaps (sizes in agent sessions; none changes a rule)

1. **`data_appearance` and `data_scripts` are old-tree harnesses** (the 17 old-only harnesses are the 15 group A harnesses plus these two). The new tree has the probes that matter (`actors_probe`, `items_probe`, `vehicles_probe`) and they agree with the old ones, but the first probe of each is a group A crate's example (`pz-data-appearance`, `pz-content`), which is not a member of the `crates1` workspace, so the runner cannot give `--tree new` a cargo command for it. Fix: a `[runner.new] probes` list that runs the group A probe from the old workspace and the plugin probe from the new one (`parity.py` change, 0.25) and the `tree_aware` line. Plugin: tooling.
2. **The shutoff days have no reader.** The generator and plumbing rules (E1 and the water rules of `sim/fluids-water.md`) are not built; when they are, they read `ShutoffDays` in the World or Items stage. Plugin: world (draw), items (water), a future power plugin (grid). 1 to 2, with the specs' cases.
3. **`apps/server` and `apps/harness`** (step PB of 12.4): the old `pz-server` and `pz-harness` were empty, so nothing is lost; the dedicated server is `ServerHost` plus the net plugin until the app is built. 2.
4. **The audit's remaining scheduler-path gaps of 40.6** (`nav_paths`, `sim_time_lua`, the population harness itself) are unchanged.
5. **`pz-content` as a plugin** (12.3): kept as a shared library; revisit only if a rule needs the scripts as a resource. 1.
6. **Doc tests** of the old crates are not mapped; the new crates have none that run (`cargo test --doc` runs 0 tests in `pz-actors`).

7. **Item 1 closed (2026-11-07): `data_appearance` and `data_scripts` are tree aware.** The `[runner.new] probes` list already existed (12.5); what was missing was a way to run a group A example from the new tree. Two facts decide it: a path dependency outside the `crates1` root is not a workspace member, so `cargo run -p pz-content --example ...` cannot be given `crates1/Cargo.toml`; and the runner adds `--manifest-path crates1/Cargo.toml` only to a cargo command that has none. So the group A line of a `[runner.new] probes` list carries `--manifest-path Cargo.toml` and is built in the root workspace (its own `target/`, the same build the old tree uses), while the plugin probes (`actors_probe looks` and `trait-exclusions`, `vehicles_probe`) are built in `crates1/` as before. All probes now write to `--out {engine_out}/...` and the two compare scripts read `PZR_ENGINE_OUT`. One group A edit, no change of behaviour: `content_probe scripts` read the two rule value files (traits' exclusions, crawl offsets) from the fixed folder `.local/engine/`; it now reads them from the folder of its dump, which is the same folder when no `--out` is given. Result: `python3 tools/parity.py run data_appearance data_scripts data_items --tree both --fresh` passes on both trees and `SAME data_appearance (1 files)`, `SAME data_scripts (3 files)`, `SAME data_items (1 files)`. Unit tests: `tests/test_parity_runner.py` (`test_a_new_tree_probe_list_may_run_a_shared_library_probe_from_the_old_workspace`, `test_the_two_real_group_a_harnesses_run_on_both_trees`). A limit of the key: the new tree's cache key hashes the group A crate's files but not the root `Cargo.lock`, so a change of an external version that only the old workspace sees does not stale a new-tree pass (the old tree's pass stales and is run first).
8. **The 15 harnesses that stay old-tree only (14 on group A code and one without an engine side), and why none is a wiring gap.** `data_colors` (`pz-data-entity-scripts`), `data_erosion` (`pz-erosion`), `data_tiles` and `tiles_companion` (`pz-data-tiles`), `data_translations` and `data_radio` (`pz-data-text`), `data_recipes`, `data_mods` and `data_legacy_kinds` (`pz-content`), `data_misc_formats` (`pz-data`), `data_fluids` (`pz-data-items`), `data_options` (`pz-data-options`), `xml_inherit` (`pz-data-characters`) and `protocol_codec` (`pz-protocol`): the probe, and everything it calls, is group A code that the new tree uses by path and does not edit (43.2). A run on the new tree would build the same sources with the same compiler into the same output, so `--tree both` would compare a file with itself; the harness checks the shared crate once, on the old tree. They can be made aware with the mechanism of item 7 (an explicit `--manifest-path Cargo.toml`, `--out {engine_out}/...`, `engine_out()` in the compare script) the day a plugin owns part of their behaviour, as `pz-actors` now owns the trait exclusion rule of `data_scripts`. `mods_load_baseline` is the fifteenth: it has no probe at all (the engine side is not built, the compare exits 3), so there is nothing to wire; it is `named_only`.

### 43.7 Files and how to run

`tools/ported_map.py`, `tools/ported_map.tsv`, `tests/test_ported_map.py` (`python3 -m unittest tests/test_ported_map.py`), `crates1/PORTED.md` (generated, do not edit). Gate: add `python3 tools/ported_map.py --check` to the common gate G of 12.4 and the cutover run. After a change to either tree, run `python3 tools/ported_map.py` and commit the new `PORTED.md` with it; a new old-tree test needs a counterpart or a row, a deleted one disappears from the map by itself.


## 44. The net pump's idle cost: `skip_if_empty`, `Filled` and cheaper bookkeeping (2026-11-07)

Role: implementer, performance, on our own new-tree code (`crates1/core`, `crates1/plugins/runtime/net`, `crates1/apps/tick-compare`); no decompiled source or shipped Lua behaviour read. Trigger: the owner's complaint that the net plugin is "so much slower" (the table in section 39: 0.8 us a tick at 1 client against 0.1 in the old tree). Registry rows D045 to D047; numbers in `crates1/apps/tick-compare/results-2026-11-07-net.txt`.

**Where the cost was.** Not in the scheduler's per-system machinery: the core bench runs 500 empty systems in 1.1 us, 2 ns a system, so the 18 systems and 14 stages of the pump cost little as machinery. The 0.8 us was the work of idle systems: each fetched its parameters (an uncontended lock pair is 10 to 15 ns; the core bench's 325 systems with three parameters cost 49 ns each), and the pump has about 45 parameters, three queries over the sessions, eight handoff slots cleared under a lock every tick, a `SipHash` for every resource lookup (3.6 percent of the profile), and 13 empty stages entered. A flat `perf` profile of the 1-client scene showed no single hot spot: the biggest were `handle_client_packets` with its seven-component query, `raise_periodic` and `close_sessions` (a query each tick to find nothing), and the lock traffic. Allocations per tick were not the cost: `malloc` is 0.3 percent of the profile, since an empty `Vec` does not allocate.

**What was done, in order, with the 1-client steady figure (microseconds per tick, new tree; the old tree is 0.08).**

1. Cheap hasher for the `TypeId`-keyed maps and a filled flag on every handoff slot (core): 0.80 to 0.81, within noise alone.
2. `skip_if_empty` (core, API.md "Skipping a consumer of empty handoffs"): eight consumers of the pump and the exclusive `open_sessions` (`takes::<LinkEvents>()`) are skipped when their input is empty: 0.35. The exact rule: a system runs if any handoff it takes was left non-empty by its producer this tick, decided at its turn; a skipped system takes no lock and leaves its output empty, so the skip cascades. The author promises a run on empty input changes nothing; the handoff type's own emptiness method (default "never empty") tells the flag when a value is empty. This is the K3 left-list item "skip_if_empty with the atomic empty flag" (section 25), for handoffs; mailboxes that a host fills between ticks are not covered (see Left).
3. The end of the tick clears only the slots whose flag is set (a load instead of a swap): 0.32. One more shared flag skips the loop when no slot was filled, and a stage with no systems is not entered: 0.30.
4. `Filled<T>` (core): a parameter that says whether a handoff is non-empty by reading its flag, without the lock. `raise_periodic` keeps the earliest due time of the schedules in a `Local` and looks at the schedules only when that time has come or a link event or a client packet arrived (the only ways a schedule can change); `close_sessions` is exclusive with `takes::<LinkEvents>()`, `takes::<ClientPackets>()` and `skip_if_empty`, because only those two systems can mark a session as leaving: 0.246. Coupling to know: a future system that marks a session as leaving or arms a schedule must hand off one of the two lists, or these two will not look.
5. The port, the inbox and the outbox are one resource `Datagrams` (the four systems that move datagrams each touched two of the three) and the outbox is a deque (the host's `pop_datagram` removed the first element of a vector): 0.235.

Final figures, 7 rounds, load 8 to 9: **1 client 0.23 against 0.08 (before 0.80); 8 clients 0.43 against 0.58 (before 1.04); 32 clients 1.37 against 2.77 (before 2.11).** Packets built per second of server time, steady: 29,765 against 82,973 at 1 client, 123,495 against 86,405 at 8, 155,924 against 76,922 at 32; the joining rates rose too (the deque). Targets: 8 and 32 clients met, 1 client not met.

**The floor at 1 client, and why.** About 0.23 against 0.08: the old 0.08 is the timer's two clock reads (about 0.04) and the transport's update (about 0.04); the rest is what cannot be skipped: eight systems (`read_socket`, `feed_link`, `take_link_events`, `collect_changed_chunks` and its condition, `step_link`, `collect_datagrams`, `write_socket`, and `raise_periodic`'s clock) with about 14 lock pairs, three host calls (clock write, `pop_datagram`, `pop_event`) and the end of the tick's time write. Each does real work every tick in a live server (poll the socket, step the link's timers, move its datagrams). The ways down, not done: a lock of one atomic on the serial path (a spin flag with an exchange to take and a plain store to release, about 4 ns a write lock; needs `unsafe` and a lock type in place of `RwLock` in `Resources::read` and `write`, whose guards are public), or fewer and fatter pump systems (against the single-purpose rule), or a mailbox flag so that `feed_link` and `write_socket` also skip (below).

**Side effects.** Core bench (`benches/tick.rs`, load 8, three alternating runs against the K3 binary): 500 empty systems 1.10 against 1.10 us, 2,000 systems 4.4 against 4.4 to 4.7 (noise), 325 function systems 16.1 to 16.5 against 16.1 to 16.5, 13 empty stages 0.05 against 0.04; the wave-order row (a test path) 1.14 against 1.24 to 1.27 us, the one row that is slower (a check per node on a path that is not the fast path). The integrated scene (1,000 zombies, whole simulation) is within noise (medians 1,214 against 1,238 us; the binaries also differ by other agents' zombie work, so the stage rows of the net stage, 0.03 us, are the clean figure) and the empty-tick cost of the whole scheduler is unchanged (1.75 against 1.76 us). Tests: `tests/skip_if_empty.rs` (5: skip and cascade, the same state on the serial path, by waves, on the pool with and without fusion and under `Auto`, the run counters, `SkipWithoutInput`, a run condition beside the skip); `cargo test --release -p pz-net -p pz-entities -p pz-sim-determinism -p pz-zombies` all pass; `net_pump` (wire digests equal on both trees), `net_stub_bot` equal; `net_session` failed once on both trees at the stock server's data size (`data set 0 bytes: rust 133350 python 143962`, the known flake) and passed on re-run on both.

**Left.** (1) Mailboxes: `DatagramInbox` and the outbox are filled by a host between ticks, which a handoff (cleared at the end of the tick, cleared again by `Out` at fetch) cannot model; a flag on a resource that a host and a system set would let `feed_link` and `write_socket` skip too (about two more lock sets). (2) The one-atomic lock above. (3) `collect_changed_chunks` runs a condition and a lock every tick in an app with no world plugin; registering it only when the world is present would save them but changes which systems exist. (4) A debug check that a skipped system really would have changed nothing (run it on a copy and compare) is not built.


## 45. Step PB built: the server and the client as thin wrappers (2026-11-07)

Role: implementer, step PB (the apps), our own new-tree code; no decompiled source or shipped Lua behaviour read; nothing committed. Code: `crates1/apps/server` (package `pz-server`), `crates1/apps/client` (package `pz-client`, the former client skeleton), the new plugins `crates1/plugins/runtime/renderer/window` (`pz-render-window`) and `crates1/plugins/runtime/camera` (`pz-camera`), additions to the time, settings, audio, Lua, save, net, actors and zombies plugins, `tools/parity/net_server_app/` (a new harness), `docs/dev/running-the-server.md`.

**Status.** PB: the dedicated server and the client are built and are wrappers (the owner's rule: main, the command line, the choice of plugins, at most a few specific systems). The stock client joins the server app and holds 60.1 s in the game. Not done: `apps/harness` (nothing to host), world-backed net content, the player as a character in the server's simulation, drawing the player and the server's chunks (Left).

**Decisions.**

1. **The skeleton is the client** (owner): no second app. The package became `pz-client` (0.1.0, binary `pz-client`), the folder `crates1/apps/client`. The new tree's lock file also holds the old tree's `pz-client`, `pz-server`, `pz-net`, `pz-audio` and others (0.0.0) beside the new ones, so cargo commands there name them `-p pz-client@0.1.0`. Files outside `crates1/` touched for the rename, with minimal edits: `tools/parity/client_window/run_client.py` (the package and binary line), `tools/parity/client_window/scenario.toml` (a comment and the crate name of `[runner.new]`), `tools/parity/client_window/moving_exact.py` (one docstring), `tools/ported_map.tsv`, `xtask/src/allowed_new.rs`, `docs/parity/deviations.md` (paths). The word skeleton is gone from the new tree's names, harness files and current docs; sections 30, 36 and 40 keep it as history.
2. **Both apps are wrappers** (owner). Each keeps `main`, the `clap` flags and the choice and order of plugins; the rest went to plugins (table below).
3. **`clap` for the command lines** (owner): version pinned with `=4.6.7` in `crates1/Cargo.toml` (`[workspace.dependencies]`), features `derive`, `std`, `help`, `usage`, `error-context` (no colour, no suggestions), licence MIT OR Apache-2.0 (checked in the crate's metadata), rows added to `THIRD_PARTY_NOTICES.md` with `clap_builder`, `clap_derive`, `clap_lex`, `anstyle`, `heck`; `signal-hook` 0.3.18 and its two dependencies likewise. The plugins know no command line: each app derives clap on its own struct and converts it to plain options the plugins take (`ClientRun`/`pz_render_window::Options`, `pz_server::args::Options`). Every flag of the old client keeps its name and default (the harness scripts pass them; `--credits`, which the skeleton had lost, is back). `xtask check-deps` has no external allow-list, so nothing was added there. Manual parsers that remain under `crates1/` (probes, examples, benches and the tick-compare binary, not touched): 26 files read `std::env::args` (`tick-compare` and `pump_bench` in the apps, the others `examples/` of the plugins).
4. **Single-player is the server's own assembly.** `pz_server::simulation::build_simulation(setup, net, extra)` is the one function that names the simulation plugins and their order; the server calls it with the server mode and the net plugin, the client with the single-player mode (60 ticks a second) and `WalkPlugin`.
5. **The viewer stays a mode of its own, `pzr view`** (free camera, no simulation), so every client harness runs unchanged; `pzr play` and `pzr connect` start a game, and with no command the client starts as the stock does (the main menu).

**Where each piece went.**

| Was in an app | Went to | Notes |
|---|---|---|
| client: the frame runner (`run.rs`), scene thread, scene state, client world, swapchain `Display`, GPU opening for a surface, the nine presentation systems and their resources, the scene thread's app, renderer choice and kind, timing log, run summary, window options | `pz-render-window` (`renderer/window`) | one crate for everything between the renderer's pictures and a window; the timing log stays with it (it formats the window frame's laps, and its `Stopwatch` is the renderer's); the client world is still the render crates' world opener (a world plugin start-up would replace it with the in-process server's world) |
| client: camera, zoom, actions, bindings, the pan, drag, zoom, reset and quit systems, the controls tests | `pz-camera` (`runtime/camera`) | adds `HeldDirections::world_direction` |
| client: sound start-up, focus pause stays in the runner; the credit lines | `pz-audio` (`start_audio`, `update_audio`, `FMOD_CREDIT`) | the runner calls them; `AudioDevice` is the plugin's resource |
| client: the movement of the local player | `pz-player` (`PlayerPlugin`, `PlayerKeys`); `LocalPlayer` in `pz-actors` | D048 closed, D092, D093 (narrowed 2026-11-08: the connected client plays the same player in a world of its own); the held keys come from `pz-camera` (`HeldDirections`, `HeldGaitKeys`) |
| client: the login over a socket | `pz-net` (`UdpClient`) | also used by the server's smoke test |
| client: the old manual option parser | `args.rs` (clap) in the app; the plain options struct in `pz-render-window` | |
| server: signals and the stop flags | `pz-time` (`Signals`) | |
| server: the fixed-rate loop, the headless tick run | `pz-time` (`run_real_time`, `run_ticks`, the `Driven` trait) | the server's few hooks set the net clock, write events and the report |
| server: settings loading | `pz-settings` (`SettingsPlugin` (`resolve`)) | |
| server: Lua boot | `pz-lua-api` (`LuaHost`) | |
| server: save request by signal, save at the end | `pz-persistence` (`SavePlugin` (`asked_by`), `save_now`) | |
| server: event log, report file | `pz-net` (`EventLog`, `ReportFile`, `json_report`; `ServerHost` (`over`)) | the stub example writes the same files |
| server: the population over the town's intensity | `pz-zombies` (`Population::around`) | |

What stays in `apps/client` (about 650 lines with tests): `args.rs`, `main.rs`, `play/` (the choice of game and the mapping of keys to a walk), `logic/mode.rs`, `types/play_summary.rs`. What stays in `apps/server` (about 600 lines with tests): `args.rs`, `main.rs`, `simulation.rs`, `serve.rs`.

**Server behaviour.** 10 ticks a second on `Stepping::Fixed`; the net plugin's clock is the socket's, set before each frame, so the net pump runs once per tick (D049; the stub example polled every 2 ms). SIGINT and SIGTERM stop after the running tick (exit 0, a save first when `--save` is given); SIGUSR1 asks for a save; `--save-every` saves on a timer; `--ticks N` is headless; `--lua` boots the shipped Lua (553 files load; it is a flag because it needs the install and its surface list, and a Lua call cannot yet read the scheduler's world in a tick, section 35 Left 1). Silent: the audio plugin has no device.

**Client behaviour.** `pzr play` ticks the world from the window's frames and moves the character with the keys (the player plugin: gaits, start-up curves, collision; D048 is closed); the camera follows. `pzr connect IP:PORT` logs in with the net plugin's client session over UDP, walks the player the server holds with `walk_to`, and follows it; against the server app it reaches the world and receives all 169 chunks of its first request. The report gains `play`.

**Evidence.** See the report of the session: `cargo test` of `pz-server` (3 unit + 3 smoke: a headless run ticks N times, a save is made at shutdown, a client logs in over UDP and SIGTERM stops the server with status 0), `pz-client` (9 unit + 3 smoke on a private Xvfb: the viewer, single-player, a login to a server), `pz-camera` (15 + 10), `pz-render-window` (5), `pz-time` (6); `python3 tools/parity.py run client_window --tree both --fresh`: 5 of 5 on both trees, output files `SAME`; `python3 tools/parity.py run net_server_app --tree new --fresh`: the stock client connected, passed the login, entered the game and stayed connected 60.1 s, 0 Lua errors, the server app counted 0 decode errors and 0 unexpected packets (26 unanswered packets of the recorded content, the stub's known list). `moving_exact.py` with `PZR_TREE=new` (four cases, 1,022 pictures compared with the exact picture of their camera): 0 inexact. The timing alternation of 12.10 after the move (`cadence.py`, release, `r_ero_c`, 1280x720, 600 px/s, 6 s, old and new alternating, 3 rounds each, a second `net_server_app` run in between): interval median 16.7 ms on both trees; scene-thread answer median 1.5, 1.5, 1.4 ms old against 1.4, 1.5, 1.6 ms new (+2 percent on the mean, limit +10); pictures 361 to 363 on both; new canvases 81 to 82 on both. The first-picture and idle figures were not measured again: the presentation code moved by file, with no change of logic. The second `net_server_app` run, against the final code, passed again (60.1 s in the game, 0 decode errors, 0 unexpected packets, 25 unanswered). Gates: `check-deps` (both trees; rows added for `pz-camera`, `pz-render-window`, `pz-server`, `pz-client` changed), `check-tree`, `check-silence`, `check-shared` (both trees), `spec_names.py --check`, `check_tags.py` (D048, D049), `ported_map.py --check`, clippy `-D warnings` and `cargo fmt --check` on the packages touched.

**Left.**

1. **World-backed net content** (section 39, Left 1): the server serves the recorded world; clients are not characters in the simulation, so the population makes nothing under it.
2. **The player and the server's chunks are not drawn**; the renderer draws the world from the install's files.
3. **Walking** (closed 2026-11-08): the player plugin moves the single-player character by the measured speeds with collision; the connected client simulates its own player the same way in a world of its own (the install's map, `play/connected_world.rs`) and the net session reports the simulated place (`ClientSession::report_player`); what is left of D093 is that the collision is the install's map, not the squares the server sent.
4. **Sound of the simulation** goes to its own silent device, not the client's.
5. **Joining a stock dedicated server** with `--connect` uses the same session as the `net_session` bot but was not tried.
6. **Still app-shaped in `pz-render-window`:** the options of a window run are one flat struct (a settings-plugin home for `--settings`/`--set`/`--profile` is not made, the apps derive them), the timing log could move to a profiling plugin, the client world could be the world plugin's start-up, and `run.rs` still builds the frame app by hand.
7. **`apps/harness`**: no content, not created.

## 46. The zombie fight tightened to the oracle's measurements (2026-11-07)

Implementer, Track C, from `spec/sim/zombie-behaviour.md` "Fight measurements" F1 to F8 and the recorded goldens under `.local/golden/fight`; the decompiled source and the shipped Lua were not opened. Section 42's placeholders (D040 to D044) are replaced where a measurement settles the number; the rest stay, each with its row. Ledger rows `sim.zombies.states.002`, `attack.002` and `thump.002` go from `implemented` to `partial` (their gaps are real and listed below); `toughness.002` stays `implemented`.

**What changed, per measurement.**
- **F1 chase.** A zombie lunges from 3.43 squares (sprinters 3.2) and the lunge ends in contact at 0.68 squares (sprinters 0.62), where the first attack starts: one distance for both. The 2-square start and reach and the stop at the target's place are gone. `FightState::Lunging` has no end time (it ends by distance; a lunge whose target is lost or farther than the start distance is dropped, D040); an attack cycle that ends with the target out of contact becomes a lunge again. The probe's 48 chase trials: attack start 0.680 (options 2, 3) and 0.620 (option 1), lunge start 3.39 to 3.40 from far for the shamblers and 3.10 for the sprinters, all inside the oracle's extremes.
- **F4 thump damage.** `logic/fight/thump.rs`: a door or gate takes 0 from one thumper and the zombie's strength (1 to 5) from two or more; under the Superhuman option (a switch of the thump tunables, read at the time of the thump) strength + 2 per thumper; a window the strength; a barricade (planks or sheet) the strength from one thumper with nothing for the door behind; a wall piece an eighth of a point per thumper. Through the world: `ObjectDamage` has a `target` (`Object`, `Barricade`, `WallPiece`); `ObjectHealth` keeps eighths and shows the points not yet taken; `StateChange::HurtBarricade` lowers the last plank (the barricade's health, the average of its planks, falls by a quarter of the strength with four planks) or the sheet. A report says `wall_piece` because the world keeps no wall kind. The probe's 330 damage series (door, gate, window, both barricades, wall piece; strengths 1 to 5; 1 to 3 thumpers; both options; 6 thumps, 24 for the wall) all equal the oracle's.
- **F5 thump rate.** A crawler never thumps: its reports make no noise and no damage. The pace of the other kinds is the client's report; the engine has none (D042).
- **F2 lying.** Fall 1.17 s, get up 2.40 s, the time on the ground drawn when the zombie is knocked down from the measured spread by the per-zombie stream (its own draw kind): ten values at the weights of the spec's counts per 0.25 s bin (2, 9, 4, 5, 3, 8, 17, 9, 9, 5). The probe's 300 knock-downs per speed option agree with the 71 measured by the two-sample test (scaled statistic 0.79 to 0.95 against 2.75).
- **F3 stagger.** Unchanged at 0.68 s, as asked: five lengths were measured and no rule found (QUESTIONS sim.zombie.stagger.rule.001). 18 harness rows fail for it.
- **F6 wounds.** `PartInjury` of the new tree's actors plugin has `bleeding_time` and `infected`. A laceration and a bite set the bleeding time by part within the range of the landed wounds (hands 2.26 to 2.97, forearms 3.09 to 4.81, upper arms 5.80 to 6.18, upper torso 5.84 to 6.24, lower torso 10.70, neck 17.65; a bite hand 1.75, forearm 4.21, upper torso 6.98); a scratch does not bleed; a bite flags the wound infected; a second wound adds its own fields and keeps the first, with the longer bleeding time. The kind mix stays W6's (chi-square against the 33 real attacks 18.1 at 28.9 for 5 sigma, so the harness does not call it a failure; QUESTIONS sim.zombie.attack.mix.001). Not built: whole-body infection; bleeding of the parts never read back (323 of 680 probe wounds); landings 2.72 s apart are the client's.
- **F7.** The recent-hit count still never falls; the oracle's did not fall in 150 s (D043 holds).
- **F8 eating.** `FightState::Eating { since }` has no stretches: a zombie in contact with a downed target eats without a break, shuffles straight at the body at 0.33 squares a second for the first 0.75 s (at most 0.25 squares) and no nearer than 0.2, then stays still. The eater that began 0.49 squares away and did not move in the oracle moves in the engine (QUESTIONS sim.zombie.eat.start.001).

**Harness.** `tools/parity/zombie_fight` is complete: `[runner.new]` runs `compare.py --prepare` and the example `fight_probe` (`crates1/plugins/simulation/zombies/examples/fight_probe/`, modules `chase`, `knockdown`, `stagger`, `thump_damage`, `thump_rate`, `eat`, `wound`), and the compare script's section E holds the rows to the goldens (README). On the new tree it fails on purpose, with the oracle's tolerances unchanged; the failing rows are the placeholders that remain: the stagger lengths other than 0.683 s (18), the gate's start health (the world gives 500, the original 100), the thump pace of the five kinds and objects measured (5), the eater at 0.49 squares (1), and the bleeding of parts never read back (1). The old tree has no fight and passes on the oracle side.

**Evidence.** `cargo test --release -p pz-zombies -p pz-actors -p pz-world -p pz-sim-determinism` green; new unit tests in `logic/fight/{cycle,motion,thump}.rs`, `zombie_wound.rs`, `barricade.rs`, `object_health.rs`, new scheduler tests (`tests/fight.rs`: contact lunge, eating shuffle, crawler, barricade, wall piece; `world/tests/object_damage.rs`: barricade and wall). The determinism scene (`tests/fights.rs`) is equal under the 16 variations and 3 repeats; its final fight hash changed by design (lunge to contact, new fall and lying times, eating without stretches, bleeding and infection in the injuries, thump damage by strength): `0984ad673e1a20a0` at 900 ticks (the earlier value was not recorded). The no-fight scenes' hashes (`pz-zombies` `state_hash`) and the harnesses `zombie_senses`, `zombie_population`, `nav_paths`, `world_doors` pass on both trees with equal files. Bench (`fight_bench`, shared machine): 1,000 zombies 24.1 us a tick chase only, 31.6 us with the fight (1.31 times; section 42 had 23.8 and 30.0).

**Still placeholders** (rows kept): D040 (stagger length, the clear-way test of a lunge, the dropped lunge, the eating shuffle's 0.2 limit), D041 (bleeding for unseen parts, the second wound's combination, the W6 mix, whole-body infection, healer traits and severity), D042 (gate health, what a wall piece or barricade does at zero, the thump pace, the one-tick latency), D043 (the count's reset, the body), D044 (unchanged). The Lua and network layers still do not post reports.

## 47. The cutover: `crates1/` is `crates/`, the old tree is in `attic/` (2026-11-07)

Role: maintainer, on our own tree; no decompiled source or shipped Lua behaviour read; nothing committed (the owner commits). Owner approval: "lets do it then". Backup before the first move: `.local/backups/cutover-20261107-203010.tar.zst` (79 MB; every source file of `crates/`, `crates1/`, `xtask/`, `tools/`, `tests/`, `docs/` without `docs/references/`, `spec/`, the manifests and the top-level files; no `target/`, no `.local/`; it lists and extracts). The repository had about 167 uncommitted entries, so a `git revert` was not available; every step is below with its reverse.

### 47.1 Before the move

1. **A resource lock in the runner.** `net_stub_client` (UDP 27710) and `net_session` raced when run in parallel. A scenario now names shared resources (`resources = ["net-session"]` in `[runner]`); `tools/parity_runner/resources.py` holds one lock per name for the length of a harness whatever `-j` says. The four live net harnesses (`net_stub_client`, `net_session`, `net_stub_bot`, `net_server_app`) name it. Tests: `ResourceLockTests` in `tests/test_parity_runner.py`.
2. **Tracked gaps in `zombie_fight`.** `tools/parity/zombie_fight/compare.py` has a `KNOWN_GAPS` list: the 26 engine rows that differ from the oracle (18 stagger lengths and the creep of the eater, D040; the wound that bleeds on parts never read back, D041; the gate's health, D042 and the five thump paces, D042), each with its deviation row. They are printed (`known gap D0xx ...`) and do not fail the run; any other failing row fails it, no tolerance was changed, and a listed row that starts to hold is reported so it can leave the list. The result line reads `1073 of 1099 checks hold, 26 tracked gaps, 0 fail`.
3. `python3 tools/parity.py run net_stub_client net_session zombie_fight --tree both --fresh -j 3`: all three pass on both trees (net harnesses equal on both trees, `SAME`; `zombie_fight` differs between the trees by design, the old tree has no fight).

### 47.2 What moved where

| From | To |
|---|---|
| 18 libraries of group A: `crates/{core,data,data-items,data-text,data-options,data-appearance,data-presentation,data-vehicles,data-characters,data-entity-scripts,data-maps,data-tiles,content,erosion,save,protocol,lua,probe-kit}` | `crates/libs/<same name>` (package names and versions unchanged; the version is the workspace's 0.1.0, the old 0.0.0 is gone from the shared crates) |
| the other 25 old crates, `crates/*` | `attic/crates-v0/*` |
| old root `Cargo.toml`, `Cargo.lock`, `target/` (24 GB, kept: the attic reuses it) | `attic/crates-v0/` (members edited: the libraries and `xtask` taken out, path dependencies on the libraries now `../../../crates/libs/<name>`); `rustfmt.toml` copied there |
| `crates1/` | `crates/` (with `crates1/target`, so one rebuild of the workspace's own crates) |
| `crates/apps/tick-compare`, `crates/libs/tree-check`, `apps/client/examples/pump_bench.rs` (old-against-new benchmarks, they need the old crates by path) | `attic/tick-compare/`, `attic/client-pump-bench/`; the three `pz-old-*` dev-dependencies of `apps/client` were removed |
| `xtask/src/allowed.rs` (the old tree's dependency table) | `attic/xtask-v0/allowed.rs` |

There is no Cargo manifest at the repository root now. `crates/Cargo.toml` is the workspace (55 packages since 2026-11-08, section 47: `pz-collision`, then `pz-data-models` and `pz-skeleton`, then `pz-animation`), `xtask/` is a package of its own (`[workspace]` in its manifest, own `Cargo.lock`), `.cargo/config.toml` aliases `cargo xtask` to `run --manifest-path xtask/Cargo.toml --` so it works from the root and from `crates/`. The version split of 0.1.0 against 0.0.0 is kept: the attic crates stay 0.0.0, the engine and the libraries 0.1.0, so the attic can use the libraries by path and a lock file never holds two equal names and versions; `-p pz-server@0.1.0` in scenario files still works and was left.

Depth: the libraries sit one folder deeper (`crates/libs/<name>`) and the attic crates too (`attic/crates-v0/<name>`), so repository-relative paths got one more `../`: 10 `include_str!` paths in 5 library crates, `pz_core::local_config::repo_root` (now three levels above the manifest), the test and the draw-table path of `pz-erosion`, the four VM tests of `pz-lua`, and 8 files of the attic (`lua-api/tests/{math_digits,os_time_date}.rs`, `actors/src/combat/config.rs`, `audio/src/fmod/sys/table.rs`, `net/{src/replay_content/loader.rs,tests/replay_transport.rs,tests/common/mod.rs}`, `world/tests/wall_cases.rs`). The test `the_repository_root_holds_the_engine_workspace_and_the_research_lock` replaces the one that expected a root `Cargo.toml`.

Formatting: the libraries keep the old dense style (`crates/libs/rustfmt.toml`, a copy of the old root file), `crates/libs/stages` and everything else the spread-out style of `crates/rustfmt.toml` (`crates/libs/stages/rustfmt.toml`); the root `rustfmt.toml` stays for `xtask`.

Tools and checks, all retargeted:

- **Runner** (`tools/parity_runner`): `--tree new|old|both`, default **new** (`PZR_TREE`). New = `crates/`, state in `.local/parity-runner/new/`, outputs in `.local/engine/new/` (all three unchanged, so earlier outputs compare). Old = `attic/crates-v0/`, state in `.local/parity-runner/`, outputs in `.local/engine/` (the frozen reference). Every cargo command gets `--manifest-path`; on the old tree a command whose `-p` package is not a member of the attic (a library) goes to `crates/Cargo.toml`, so `--manifest-path Cargo.toml` is gone from `data_appearance` and `data_scripts`. The crate graph for the cache key is `crates/` always, plus the attic joined to it for the old tree. A harness that is not `tree_aware` runs as written on the new tree alone (it used to be old-only); with `both` it still runs once, on the old side (`NEW-SKIP`). Details: `docs/parity/runner.md`, "Two trees".
- **Harness scripts**: `net_tree.py`, `net_stub_bot/drive.py`, `client_window/run_client.py` (the offscreen reference is still built from the old tree), `audio_banks/run_probe.py`, `data_gate.py` (now builds in `crates/`), `world_gate.py`, `l0_verify.py` (old tree, attic), `gen_item_keys.py`, `gen_packet_table.py`, `data_import_matrix.py`.
- **xtask**: `check-deps` reads `crates/` against `allowed_new.rs` (the 18 libraries have rows now; `pz-tree-check`, `pz-tick-compare` and the old-client dev-dependency rows are gone; `Edges` is gone, all edges are members); `--tree` accepts `new`, `old` is an error that says where the old tree went; `check-tree` scans the index and the untracked files but ignores paths that are no longer on disk (moved files that the index still lists until the owner commits), accepts engine Lua under `crates/**/lua/` and `attic/crates-v0/<crate>/lua/`; `check-silence` unchanged; `check-shared` reads `crates/TAKEN_OVER.tsv`.
- **TAKEN_OVER.tsv**: the rule is that `old_path` is where the old file is now: `attic/crates-v0/<crate>/...` (a shared library: `crates/libs/<crate>/...`), `new_path` has `crates/`. The blob ids did not change; 8 rows were re-hashed (the 8 attic files above, now with the deeper `../`). `check-shared` stays meaningful: it says the attic is as it was when each row was written.
- **ported_map.py / PORTED.md**: reads the old tree from `attic/crates-v0`, the shared libraries from `crates/libs`, writes `crates/PORTED.md`; `--check` passes (0 missing).
- `check_tags.py` scans `crates`, `attic`, `xtask`, `tools`; `spec_names.py` the same; the registry rows of `docs/parity/deviations.md`, the ledgers in `spec/ledger/` and the living docs had their paths rewritten (old crate paths to the attic, library paths to `crates/libs`, `crates1` to `crates`). The logs (`ecs.md`, `roadmap.md`, `agent-queue.md`, `spec/QUESTIONS.md`) keep the paths of their day.

### 47.3 Gates (all from the repository root unless said; one run each)

| Gate | Result |
|---|---|
| `cd crates && cargo build --release --workspace` | ok; **24.8 s** wall (170 s CPU) on the first build after the move: the third-party artifacts were reused, only the workspace's own crates were rebuilt because their paths changed; the same again after the last edits: 14 s |
| `cargo test --release --workspace --no-fail-fast` (in `crates/`) | **2,739 passed, 0 failed, 1 ignored**, 218 result lines, 2 min 58 s. The first run (without `--no-fail-fast`) stopped at the one test that expected a `Cargo.toml` at the repository root; it was rewritten (47.2). `draw_order` passes (GPU lock) |
| `cd attic/crates-v0 && cargo build --release --workspace` | ok, 22 s (it reuses the old 24 GB `target/` that moved with it) |
| `cargo clippy --workspace --all-targets -- -D warnings` (crates) | clean. `cargo fmt --all -- --check` clean (see the two rustfmt files in 47.2) |
| `xtask`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | clean, 43 tests |
| `cargo xtask check-deps`, `check-tree`, `check-silence`, `check-shared` (repository root) | ok, ok, ok, ok |
| `python3 tools/spec_names.py --check` / `tools/check_tags.py` / `tools/regen_tables.py --check` | 0 class B names / 0 problems / ok |
| `python3 tools/ported_map.py --check` | ok: 1,298 tests ported, 1,200 shared, 38 dropped, 0 missing; 669 files placed, 561 shared, 33 dropped, 0 missing |
| `python3 -m unittest discover -s tests` | 197 tests ok (1 skipped); the runner's own are 80 of them |
| `python3 tools/parity.py run --fresh -j 3 --tree new` (the default tree, every harness, before the last comment-only edits to scenario folders) | **54 passed, 0 failed, 0 blocked** in 9 min 40 s (the 55th harness, `mods_load_baseline`, is `named_only`) |
| `python3 tools/parity.py run --tree both --fresh -j 3` (after the last edit) | old tree (the attic, run fresh): **54 passed, 0 failed**, 477 s; new tree: the 40 tree-aware harnesses **40 passed**, 468 s (`zombie_fight` with `1073 of 1099 checks hold, 26 tracked gaps, 0 fail`); output files **39 of 40 compared harnesses equal**, `zombie_fight` has no declared `outputs` (the old tree has no fight); exit 0; 15 min 47 s together. A plain `python3 tools/parity.py run` afterwards refreshed the 3 harnesses with changed files: all 54 are up to date |

The old side of the comparison is the attic tree run fresh in the same sweep, not the outputs saved earlier today (those under `.local/engine/` were overwritten by it with equal bytes where the harness is deterministic). Before the move the pass set was 53 old-side passes plus `zombie_fight` (new side: every harness except the 26 gaps); it is 54 of 54 now on both sides.

### 47.4 The steps as a script, each with its reverse

The text below is the log kept while migrating (`.local/cutover/steps.log` has the same). Paths are relative to the repository root. To go back by hand: unpack the backup into an empty folder next to the repository and copy `crates`, `crates1`, `xtask`, `tools`, `tests`, `docs` (without `docs/references`), `spec`, the top-level files back over, after moving `attic/` out of the way; `target/` folders need no restore (the old root `target` is `attic/crates-v0/target`, `crates1/target` is `crates/target`).

```
PRE 1   tools/parity_runner/resources.py new; model.py/scheduler.py read `resources`; four net scenario.toml files name `resources = ["net-session"]`; tests/test_parity_runner.py ResourceLockTests      UNDO: delete resources.py, restore model.py/scheduler.py and the four scenario files from the backup
PRE 2   tools/parity/zombie_fight/compare.py: KNOWN_GAPS (26 rows) and the result line/exit rule                      UNDO: restore compare.py from the backup
STEP 1  for c in <18 shared crates>: mv crates/$c crates1/libs/$c        UNDO: for c: mv crates1/libs/$c crates/$c  (18 names in .local/cutover/shared.txt)
STEP 2  mkdir attic; mv crates attic/crates-v0                           UNDO: mv attic/crates-v0 crates; rmdir attic
STEP 3  mv crates1 crates                                                 UNDO: mv crates crates1
STEP 4  mv Cargo.toml Cargo.lock target -> attic/crates-v0/; cp rustfmt.toml -> attic/crates-v0/ and crates/libs/   UNDO: mv attic/crates-v0/{Cargo.toml,Cargo.lock,target} .; rm attic/crates-v0/rustfmt.toml crates/libs/rustfmt.toml
STEP 5  xtask/Cargo.toml made standalone ([workspace] of its own, no inheritance); original text is in the backup  UNDO: restore xtask/Cargo.toml from the backup
STEP 6  .cargo/config.toml alias xtask = run --manifest-path xtask/Cargo.toml --   UNDO: alias back to 'run --package xtask --'
STEP 7  mv crates/apps/tick-compare attic/tick-compare/tick-compare; mv crates/libs/tree-check attic/tick-compare/tree-check; mv crates/apps/client/examples/pump_bench.rs attic/client-pump-bench/
        UNDO: move them back (tick-compare to crates/apps/, tree-check to crates/libs/, pump_bench.rs to crates/apps/client/examples/) and restore the three pz-old-* dev-dependencies of apps/client/Cargo.toml and the members in crates/Cargo.toml
STEP 8  depth edits: '../' added in include_*! macros and CARGO_MANIFEST_DIR joins of the 18 libs (crates/libs/*) and of 7 attic files (attic/crates-v0/{lua-api,actors,audio,net,world}); UNDO: remove one '../' in those lines (see ecs.md 47 list) or restore from backup
STEP 9  path text rewritten in living docs/specs/ledgers by /tmp rewrite script: crates/<old crate> -> attic/crates-v0/<crate>, crates/<shared> -> crates/libs/<shared>, crates1 -> crates (logs ecs.md, roadmap.md, agent-queue.md, QUESTIONS.md left as history). UNDO: restore those files from the backup tar
STEP 10 crates/libs/stages/rustfmt.toml (copy of crates/rustfmt.toml: stages is new-style; crates/libs/rustfmt.toml is the old dense style for the 17 moved libs)
STEP 11 mv xtask/src/allowed.rs attic/xtask-v0/allowed.rs (the old tree's dependency table; xtask no longer has 'mod allowed')   UNDO: mv back, restore 'mod allowed;' and the Tree::Old branch of check_deps from the backup
STEP 12 attic/README.md written (new file)  UNDO: rm attic/README.md
STEP 13 tools/parity_runner/{tree,crates,execute,selection,cli,model,scheduler,resources}.py, tests/{test_parity_runner,parity_fixture,test_check_tags,test_ported_map,test_spec_names}.py, tools/parity/* scripts and scenarios (see 47.2), tools/{check_tags,spec_names,ported_map,l0_verify,gen_item_keys,data_import_matrix}.py, tools/ported_map.tsv (crates1/ -> crates/), crates/PORTED.md regenerated, crates/TAKEN_OVER.tsv paths rewritten and 8 rows re-hashed   UNDO: restore these files from the backup (tools/, tests/, crates1/PORTED.md and crates1/TAKEN_OVER.tsv)
STEP 14 xtask/src/{main,trees,tree,deps,allowed_new,shared}.rs edited; xtask/Cargo.lock new   UNDO: restore xtask/ from the backup
STEP 15 docs: AGENTS.md (CLAUDE.md is a link to it), CONTRIBUTING.md, crates/{README,DIRECTORIES}.md, docs/parity/runner.md, docs/dev/*.md, docs/design/{architecture,ecs}.md, attic/README.md   UNDO: restore from the backup
```

### 47.5 Left

1. **`libs/stages` (`pz-stages`)** was to move into `pz-core` at the cutover (section 29); it stayed a library of its own, with the new-style rustfmt file, so that the move cost no rewrite of the plugins. A separate small step.
2. **The two old-against-new benchmarks** (`attic/tick-compare`, `attic/client-pump-bench`) are in no workspace; to run them again put them in a workspace beside `attic/crates-v0` with path dependencies on it. Their recorded numbers stay in sections 26, 30 and 40 and in `crates/apps/client/results-2026-11-07.txt`.
3. **`tools/dashboard.py`** lists crates by the folders directly under `crates/` (`apps`, `core`, `libs`, `plugins` now); it needs a per-package listing. Not changed.
4. **Source comments** in `crates/` that name old paths in prose (for example "taken over from `crates/nav`") are history and were not rewritten; the logs of `ecs.md`, `roadmap.md`, `agent-queue.md` and `spec/QUESTIONS.md` keep the paths of their day.
5. **Pre-existing, not touched:** `crates/plugins/runtime/net/tests/{replay_transport,common/mod}.rs` look for `.local/...` two levels up (three or four are right from `plugins/runtime/net`), so their capture tests skip.
6. **The git index** still lists the old paths: `git add -A` will show the moves as renames with edits. `attic/crates-v0/target` (25 GB) and `crates/target` (17 GB) are ignored; the attic's can be deleted and rebuilt. Deleted nothing else: the backup stays in `.local/backups/`.
7. **`zombie_fight` keeps its 26 tracked gaps** (D040 to D044); `python3 tools/parity.py run --tree both` reports it as not comparable between trees.
8. The owner sign-off of criterion 6 (12.6) is the owner's.

### 47.x The old tree leaves the repository: `attic/` to `.local/old-tree/` (2026-11-07, later the same day)

Owner decision: `attic/` is to be deleted from the repository, and the old tree stays only as a local, gitignored comparison baseline. So everything the repository still used moved out of `attic/` first; nothing was deleted. Backup of the touched non-target files: `.local/backups/attic-move-20261107-213531.tar.zst` (the tracked files of `attic/` without `target/`, every file that named `attic`, `xtask/`, `tools/parity_runner/`).

**What moved** (same file system, so a rename; the 25 GB `target/` went with its workspace and was reused: a build of `pz-net` in the new place took 6 s):

| from | to |
|---|---|
| `attic/crates-v0/` (with `target/`) | `.local/old-tree/crates-v0/` |
| `attic/tick-compare/`, `attic/client-pump-bench/`, `attic/xtask-v0/`, `attic/README.md` | `.local/old-tree/` (no repair; the two benchmarks are in no workspace, as before) |

`attic/` is empty and gone from the disk. `.local/` is ignored, so git sees the 715 tracked files of `attic/` as deleted; nothing is staged or committed.

**Depth.** The old tree is one level deeper (`.local/old-tree/crates-v0/<crate>` against `attic/crates-v0/<crate>`), so repository-relative paths got one more `../`: the path dependencies on `crates/libs` in the 22 member manifests of the old workspace (`../../../crates/libs/...` to `../../../../...`) and eight Rust files (`world/tests/wall_cases.rs`, `actors/src/combat/config.rs`, `audio/src/fmod/sys/table.rs`, `lua-api/tests/{math_digits,os_time_date}.rs`, `net/src/replay_content/loader.rs`, `net/tests/{replay_transport,common/mod}.rs`). Their rows in `crates/TAKEN_OVER.tsv` were re-hashed (the same eight as in 47.2, the rule is unchanged: the old file is changed only by this path depth). Shared libraries find the repository root from their own place, which did not change, and `.cargo/config.toml` is still found from the new place.

**What changed in the repository.**
- `tools/parity_runner/tree.py`: the old tree's workspace is `.local/old-tree/crates-v0` (`OLD_TREE_DIR`); a tree is marked `local_only`, and `require_present` stops a run on a missing local tree. `cli.py` calls it for every command (`run`, `status`, `list`) after the choice of trees, so `--tree old|both` (also through `PZR_TREE`) prints `error: the old tree is not present (...)` as one line and exits 2 before anything runs; `--tree new` needs nothing of it. `selection.py` and `crates.py` use the new place.
- `xtask`: `check-shared` prints `skipped: old tree not present (.local/old-tree): N rows are checked on the new side only` when `.local/old-tree/crates-v0/Cargo.toml` is missing, still checks every row of `crates/libs` in full and, for the rows whose old file is in the old tree, that the new file exists and an edited row has a reason; exit 0 when that holds. `tree.rs` no longer knows an old-tree place for engine Lua (the folder is under `.local/`, which `check-tree` rejects whatever it holds). `trees.rs` and `main.rs` say where the old tree is.
- `tools/ported_map.py`: without the old tree it prints `skipped: old tree not present`, maps only the shared libraries and `xtask`, does not compare or write `crates/PORTED.md`, and exits 0 when those parts are fine. `crates/PORTED.md` was regenerated with the old tree present. `tools/gen_item_keys.py` makes or checks the probe's getter file in the old tree only when the folder is there (and says it skipped it). `tools/spec_names.py` and `tools/check_tags.py` no longer scan the old tree (it is not a repository file, and a check must give one answer on every clone); the 207 names of our own that only the old tree defined, and that older docs still mention, are in the committed list `tools/spec_names_old_tree_vocab.txt`, read by `spec_names.py`. `tools/l0_verify.py`, `tools/parity/client_window/run_client.py` and the prose and comments in `tools/parity/*` point to the new place.
- `crates/TAKEN_OVER.tsv` (591 rows repointed to `.local/old-tree/crates-v0/...`, the header and eight reasons reworded), `.cargo/config.toml`, `crates/Cargo.toml`, `crates/apps/client/Cargo.toml` and `crates/DIRECTORIES.md` (comments only), `AGENTS.md` (`CLAUDE.md` is a link to it), `CONTRIBUTING.md`, `docs/parity/runner.md`, `docs/dev/{tools,running-the-client,running-the-server}.md` and the living design docs and specs that named `attic/crates-v0/...` in a path. The logs (`roadmap.md`, older sections of this file, `agent-queue.md`, `spec/ledger/*.tsv`, `spec/QUESTIONS.md`) keep the paths of their day.
- Tests: `tests/test_parity_runner.py` (presence and `require_present`, `--tree old|both` with the folder missing for `run`, `status` and `list` while `--tree new` still runs; the fixture makes the old manifest), `tests/test_ported_map.py` (the skip, no write, only shared libraries and xtask), `tests/test_spec_names.py` (the committed list), and `xtask` unit tests in `shared.rs` (rows without the old tree: new side only; a missing new file, a missing reason and a changed library file still fail) and `tree.rs`.

**Gates** (one run each, from the repository root): `cargo xtask check-deps|check-tree|check-silence|check-shared` ok; `python3 tools/ported_map.py --check`, `check_tags.py` (0 problems), `spec_names.py --check` (0 names), `regen_tables.py --check` ok; 206 Python tests ok (1 skipped, as before); `cd xtask && cargo test` 46 passed, `cargo clippy --all-targets -D warnings` clean; `cd crates && cargo build --release --workspace` ok (no Rust file under `crates/` changed); `python3 tools/parity.py run net_pump data_items nav_paths --tree both --fresh -j 2`: 3 of 3 passed on each tree and the output files are equal (`net_pump` 1 file, `data_items` 1, `nav_paths` 28). With `.local/old-tree` renamed away for a moment: `parity.py --tree old` and `--tree both` stop with the one line (status 2), `--tree new` runs; `check-shared`, `ported_map.py --check` and `gen_item_keys.py --check` print their `skipped: old tree not present` line and exit 0; `check-deps`, `check-tree`, `check-silence`, `check_tags.py` and `spec_names.py --check` pass; the runner, ported-map and spec-names tests pass. The folder was renamed back afterwards.

**The steps, each with its reverse** (paths from the repository root):

```
X1  mkdir -p .local/old-tree; mv attic/{crates-v0,tick-compare,client-pump-bench,xtask-v0,README.md} .local/old-tree/     UNDO: mkdir attic; mv .local/old-tree/{crates-v0,tick-compare,client-pump-bench,xtask-v0,README.md} attic/
X2  depth edits in .local/old-tree/crates-v0 (path dependencies and the eight files above, one more ../)      UNDO: take one ../ out again (or restore the files from the backup tar)
X3  crates/TAKEN_OVER.tsv: .local/old-tree/crates-v0/ for attic/crates-v0/ in column 1, eight blob ids re-hashed, header and eight reasons    UNDO: restore the file from the backup tar
X4  tools/parity_runner/{tree,cli,selection,crates}.py, tests/{test_parity_runner,parity_fixture}.py      UNDO: restore from the backup tar (the old place in OLD_TREE_DIR is attic/crates-v0)
X5  xtask/src/{main,shared,tree,trees,allowed_new}.rs      UNDO: restore xtask/ from the backup tar
X6  tools/{ported_map,gen_item_keys,spec_names,check_tags,l0_verify}.py, tools/spec_names_old_tree_vocab.txt (new), tests/{test_ported_map,test_spec_names}.py, crates/PORTED.md      UNDO: restore from the backup tar; delete the vocabulary list
X7  text: .cargo/config.toml, AGENTS.md, CONTRIBUTING.md, crates/{Cargo.toml,DIRECTORIES.md,apps/client/Cargo.toml}, docs, specs, tools/parity/* comments   UNDO: restore from the backup tar
```

To bring the old tree back after a fresh clone: unpack or rebuild it at `.local/old-tree/crates-v0/` (it needs its `Cargo.toml`, `Cargo.lock` and the members; the backup of 47.4 and the git history of `attic/` hold them); then `cd .local/old-tree/crates-v0 && cargo build --release --workspace`. If `attic/` is deleted in git, `git log -- attic` keeps its text.

**Left.** `tools/parity/client_window/run_client.py` still builds the old tree's offscreen renderer as the reference, also in a `--tree new` run, so that harness fails with a cargo error on a clone without the old tree (it is not run by `--tree both` then either). A few source comments in `crates/` and the dated logs name `attic/`; harmless. The git index still lists `attic/`; the owner commits the deletion.

### 47.y The repository forgets the old tree (2026-11-07, later the same day)

Owner decision (final): a committed file must not name anything under `.local/` for the old tree. Section 47.x had left the old tree at `.local/old-tree/` and made the tools, `xtask`, the scenarios and the docs point there; that is undone. The repository now has one tree, the workspace `crates/`, and nothing in it reads, builds, compares with or names the old tree. The old tree itself, on the disk, was not touched. Backup of the touched files (every tracked file of `tools/`, `xtask/`, `.cargo/`, `tests/*.py`, `crates/PORTED.md`, `crates/Cargo.toml`, and every file that named the old tree, as they were before this change): `.local/backups/oldtree-refs-20261107-215000.tar.zst`.

**Removed.**
- Runner: `--tree old|new|both`, `PZR_TREE`, the old workspace choice and the second state folder, the `[runner.new]` table, the `tree_aware`, `outputs` and `ignore_json_keys` scenario keys, `tools/parity_runner/compare_trees.py` (the `SAME`, `DIFFERENT` and `NOCOMPARE` report lines) and the `NEW-SKIP` rule. `tools/parity_runner/tree.py` became `workspace.py` (the workspace `crates/`, its build files, `--manifest-path`, the engine output folder). The 17 scenarios that had a `[runner.new]` table now hold its values in `[runner]` (their comments reworded); the other 38 only lost the `tree_aware` and `outputs` lines. The effective crates, inputs, probes, compare command, timeout, resources, oracle fields and tier of all 55 harnesses were dumped before and after: identical, except that four `inputs` entries read `tools/parity/net_engine.py` (the file `net_tree.py` was renamed).
- `xtask`: `--tree`, `$PZR_TREE`, `trees.rs`, the whole of `check-shared` (`shared.rs`; it only ever compared the old tree with the new) and `crates/TAKEN_OVER.tsv` (deleted). Left: `check-deps`, `check-tree`, `check-silence`. `allowed_new.rs` is `allowed.rs`; the old-tree test of `tree.rs` is gone.
- `tools/ported_map.py`, `tools/ported_map.tsv`: they only scanned the old tree and regenerated `crates/PORTED.md`; with nothing to scan they had no job. `crates/PORTED.md` stays as a frozen record of the cutover of 2026-11-07 (a note at its top); `tests/test_ported_record.py` only keeps it well formed (no MISSING row). `tools/l0_verify.py` and `tools/l0_frozen.json` (the L0 freeze: they measured the old tree's traces, tests and outputs) are deleted; `docs/plans/l0-freeze.md` remains as history.
- `tools/gen_item_keys.py` no longer writes the old probe's getter file. `tools/spec_names_old_tree_vocab.txt` is `tools/spec_names_extra_vocab.txt` (same names, header reworded; `spec_names.py` answers as before).
- `tools/parity/client_window/run_client.py` built the old tree's offscreen renderer as the reference. The reference is now the `vanilla_offscreen` example of `pz-render-vanilla` in `crates/`, the renderer the client presents; the harness still holds the presented picture equal, pixel for pixel, to the offscreen picture of the same view, and no threshold or case was changed. This remains a meaningful check (the window path must not change the picture); the renderer itself is held against the stock game by `render_scene` and `render_projection`.
- Text: `.cargo/config.toml`, `AGENTS.md` (the layout row of the old tree is gone), `CONTRIBUTING.md`, `crates/{Cargo.toml,DIRECTORIES.md,apps/client/Cargo.toml}` and many `crates/` comments, `docs/dev`, `docs/design`, `docs/parity`, `spec/` and the harness READMEs and scenario comments: reworded to the present state of the single tree. Dated logs (the roadmap log, older sections of this file, `docs/plans/agent-queue.md`, the ledger notes) keep the words of their day and therefore still name `attic/`, `.local/old-tree/`, `--tree`, `TAKEN_OVER` and `check-shared`; they are history, not instructions. Runner state and engine output folders keep their names (`.local/parity-runner/new/`, `.local/engine/new/`), so the pass records stay valid; `tools/dashboard.py` reads that state file now.
- The empty folder `attic/` may still be on the disk; the owner can delete it. The git index still lists the 715 files of the old `attic/` as deleted, and the removed tools above as deleted; the owner commits.

**The steps, each with its reverse** (paths from the repository root; `BACKUP` is the tar above):

```
Y1  tar --zstd -cf BACKUP of the touched files                                                             UNDO: delete the tar
Y2  tools/parity_runner/{tree->workspace,cli,context,crates,execute,keys,model,repo,selection}.py, compare_trees.py deleted      UNDO: tar --zstd -xf BACKUP tools/parity_runner; rm tools/parity_runner/workspace.py
Y3  tools/parity/*/scenario.toml (17 folded, all lose tree_aware/outputs), net_tree.py -> net_engine.py, the importers of parity_runner.tree     UNDO: tar --zstd -xf BACKUP tools/parity; rm tools/parity/net_engine.py
Y4  tests/{test_parity_runner,parity_fixture}.py, test_ported_map.py -> test_ported_record.py, test_spec_names.py   UNDO: tar --zstd -xf BACKUP tests; rm tests/test_ported_record.py
Y5  xtask/src/{main,tree,deps}.rs, shared.rs and trees.rs deleted, allowed_new.rs -> allowed.rs, Cargo.toml    UNDO: tar --zstd -xf BACKUP xtask; rm xtask/src/allowed.rs
Y6  crates/TAKEN_OVER.tsv deleted; tools/{ported_map.py,ported_map.tsv,l0_verify.py,l0_frozen.json} deleted; crates/PORTED.md note   UNDO: tar --zstd -xf BACKUP crates/TAKEN_OVER.tsv crates/PORTED.md tools
Y7  tools/{gen_item_keys,spec_names,dashboard}.py, spec_names_old_tree_vocab.txt -> spec_names_extra_vocab.txt        UNDO: tar --zstd -xf BACKUP tools; rm tools/spec_names_extra_vocab.txt
Y8  text and comments: AGENTS.md, CONTRIBUTING.md, .cargo, crates, docs, spec, tools/parity READMEs      UNDO: tar --zstd -xf BACKUP (the same paths)
```

Extracting the whole tar over the tree returns the state of 47.x exactly (it still needs the old tree at `.local/old-tree/`).


### 47.z Smooth camera, presenting on every pass, zoom filter (2026-11-07)

The client's camera followed the played player with a pan of the walk keys on top (the keys are the free camera's pan keys too), 0 to 20 pixels off by a different amount every pass; fixed in `pz-camera` (`Camera::follow` ends the pan and the drag) and in the net client (`update_walking`: the walk uses the real length of the pass). The window loop presents on every pass, paced by the display; `--idle-rest` keeps the old idle window (D008). Above zoom 1 the picture is scaled with the stock filter in every profile (Q113, `pz-render-window` `logic/zoom_rules.rs`). Single-purpose systems unchanged: the camera systems still only read the action state, the follow is written by the frame runner after the game's step. Open: whole canvases from zoom 1.5 (scene thread). Measurements: the roadmap log of 2026-11-07, "the camera jitter after the login".

### 47.za Free camera cuts nothing (2026-11-08)

A view whose `ViewDescription::player` is `NO_CHARACTER` makes a shot with `PlayerMode::Absent`; the plan system `select_cuts` (renderer `Plan` stage) then chooses no flags and no collapsed building when the render rule `free_camera_shows_whole_buildings` (Q182, `fix-free-camera-whole-buildings`) is on, and the usual rules for the camera's place when it is off. The viewer's window systems have to pass `NO_CHARACTER` (not wired yet). The stock check of the cut-away rules at a storage-unit block is the run `cut-store` (`docs/plans/roadmap.md`, 2026-11-08).

### 47.z Jumbo trees anchored by their frame (2026-11-07, later the same day)

The sprite frame is centred on the tile with its bottom on the south corner, whatever its size (renderer `pz-render-shared`, `Camera::sprite_rect` takes the frame). Before, the 896 by 1024 jumbo frames were placed by the 128 by 256 rule and the crowns lay beside and below their trunks, cut into tile diamonds by the floors in front (owner report, orange foliage near the spawn house). Numbers, scenes `r_spawn_foliage` and `r_spawn_foliage_far`, the gate effect (30 of 342 shots change) and what stays open (tree fade, R-tree) are in the roadmap log of the same date.

### 47.zb Tree objects and the centred frame (2026-11-08)

The centred frame of 47.z is the rule of tree objects only: `ObjectSprites::is_tree` (the object's picture is a tile of object type `tree`, set where the render world reads the object; a sprite a scene adds as a plain object is never one) travels with `DrawnSprite` to `placed_rect`, and `projection::anchor_frame` gives every other sprite the default 128 by 256 frame whatever its size. The tree fade is not built yet (it needs a per-pixel zone term in the painter, a tree flag per quad and the squares of trees east and south of the player counted as touched in the plan system); the measured part is in `spec/QUESTIONS.md` (R-tree) and the roadmap log of 2026-11-08.

### 47.zb Frame rate above 60 Hz, interpolated motion (2026-11-08)

The loop no longer holds the client to 60 passes a second (`--fps-limit N` sets a limit, 0 none; D051). The fixed 60 Hz update stays the game's rule; what the player watches move is drawn between its last two updates: `pz-render-window` `logic/interpolation.rs` (pure `blend_place`, `LastTwoUpdates`), the resource `PlayedCharacter` (written by the frame runner from `Play::step`, which now returns a `PlayedPlace`), and the single-purpose Update system `follow_played_character`, which points the camera at the blended place (D050). The free camera pans by `FrameTicks::elapsed`, the real time of the frame (`Camera::pan_held_for`). The same two functions are meant for zombies and other players. The zoom filter of the client is the stock's except at whole magnifications (`zoom_rules.rs`). Open: the part redraw of the scene thread gives way to whole canvases from zoom 1.5 because of the depth tie class (roadmap, 2026-11-08).

### 47.zc The tree fade as the stock does it (2026-11-08)

Rebuilt from `spec/render/tree-fade.md` (it replaces the first fitted build). Pure rules in `logic/world/trees/fade.rs` (flag TF3 and TF4, the step TF8 to TF11, the cut TF13, the look TF12 and TF14), the see-through picture read from the install in `trees/mask.rs` (`media/mask_transparency_player.png`, class A, never committed), and `trees/env.rs` (`TreeEnv`: the character, the rooms of the map round him, the clock, the numbers; one per picture). The numbers outlast the picture in the resource `TreeFades` (`TreeFadeStates`: one entry per tree object, keyed by square and place in the square's tree list; a tree not drawn is not touched). `place_window_sprites` builds the `TreeEnv` and `place_sprites` asks it for the look of every tree sprite; tall trees (sprite name with `XL`) get their stump pictures (`_12`, `_13`, `_14`) as extra sprites that are drawn only while the tree is cut. The look travels with the sprite (`PlacedSprite::tree`, `SpriteQuad::tree`, compared in world coordinates by `Placement` so the held canvas redraws a tree whose fade changed) and the painter does the per-pixel part: `Frame::tree_mask` becomes an R8 texture, the fragment shader reads it bilinearly with the alpha test 0.1 at the pixel's place from the window's middle in units. A tree with a look goes to the late pass and writes no depth.

Time: `FrameMaker::set_tree_clock(frame, multiplier)` gives the frame's number and the 30-frame multiplier; a tree steps once per frame number whatever the number of requests. Without a call the picture is the settled one (the harness). The window client does not call it yet (the scene thread belongs to the window crate); until it does the live client shows the settled fade and no fade-in. Not built, with no input in the renderer: the aim key, the vehicle (TF3 a and b, TF13 c and d, TF16), TF7, TF17.


Update 2026-11-08 (owner reports): `TreeOptions` carries the rules of the tree fade into `TreeEnv` (`dissolve`, `cull_by_foot`, `new_trees_fade_in`, `fade_seconds`, the character-independent window and its middle); the cull is the pan-shifted window: the tree's 8 by 8 chunk must meet it and the square's corner must be inside it enlarged by 384 (sides), 64 (above), 960 (below), in the `faithful` profiles, and the picture's rectangle alone in `clean` (Q299); `TreeFadeStates` holds the first-draw values (Q298) and the two fade speeds (`FadeSpeeds`, Q300); the dissolve (Q297) is the shader's, one noise per 2 by 2 texel cell of the sprite.
### 47.zf The camera plugin: the stock camera whole (2026-11-08)

`pz-camera` now holds the stock camera (spec `spec/render/camera.md`) beside the viewer's free camera (D058). One frame of it runs in the client's `Update` stage as single-purpose systems with typed handoff, in the order of spec O1: `sample_camera_input` (wheel, zoom keys, aim input, pan key, mouse, window size, clocks) then `choose_pan_source` (P1) then `update_pan` (P2, P3; the clock is the wall clock in whole milliseconds under Q280) then `reset_zoom_on_resize` (Z8), `scroll_zoom_target` (Z2, Z7), `choose_auto_zoom_target` (Z4), `step_zoom` (Z3), `recentre_on_character` (F1, F4, F5, P2; 32-bit arithmetic, exact against the oracle in every frame of the follow legs) and `publish_camera_frame`. Handoffs: `SampledInput`, `ChosenPan`, `PanMoved`, `ZoomMoved`, `RecentredOffsets`. `logic/` holds only shared pure functions (offsets, pan targets and rates, zoom list and state, viewports, the vehicle and joypad pan from the spec text). The camera reads the character only from the resource `FollowedCharacter` (the window's follow system fills it with the place the picture draws it at, D050, before the camera's first system) and publishes `CameraFrame` (offsets, offsets of the frame before, pan, zoom, target and list ends, camera level, viewport, off-screen size, the view centre for the renderer, the audio parameter); the renderer's `ask_scene` reads it. The stock systems run only while a character is followed and the window size is known; the viewer's systems run in the other case. A script that reads the camera at the update event sees the offsets of the previous frame because the camera is recentred before the pass's simulation step on the place the previous pass left (spec O2, owner decision: reproduced, no switch). Open: the renderer's view description has no pan field, so a panned view hands the renderer the shifted centre as the player's place (D060); the Lua bindings and the audio parameter's consumer wait for their plugins. Harness `camera` (91 checks against `camsuite3`), tests in `crates/plugins/runtime/camera/tests/`.

Live clock (2026-11-08, later): the scene thread (`renderer/window/src/scene_thread.rs`) gives the renderer a clock for every drawn frame: `FadeClock` counts served requests and works out `m = 30 x seconds since the previous one` (at most 0.1 s, the unsmoothed client multiplier of `time/frame-time-multiplier.md` M3), calls `FrameMaker::set_tree_clock`, and after the tick asks `FrameMaker::trees_are_fading()`: while a tree is still on its way to its goals the thread draws the newest camera again after 16 ms without a new request (`Wake::Idle`), so the fade moves with nothing else changing. The held canvas follows because `Placement` carries the tree look and `same_in_window` compares it in world coordinates: a tree mid-fade changes its sprite's rectangle on the canvas each frame and nothing else. Not wired: the game-speed multiplier and the pause (the client has none yet), the vehicle.

Gates from their model and the roof hip seam (2026-11-08, implementer, Track C, renderer): two Plan systems `model_gates` and `model_missing_gates` (Q272, `quirk-gate-from-model`) give the gate and fence-door tiles of `fixtures_doors_fences_01` the picture the stock's model camera makes of their mesh (`logic/models`: glb reader, skeleton pose, software draw), in place of the flat sprite, between `load_sprites` and `repaint_west_doors` (two new handoffs, `GatesModelled` and `MissingGatesModelled`); and the faint pixels of upper-level roof tiles sit two depth levels farther (D090), which removes the grass-coloured hip lines of `r_int_house_b2`. Numbers and what stays open: roadmap log of the same date.

The Lua-visible classes in their own crate (2026-11-08, implementer, Track C, Lua): `pz-lua-classes` (`plugins/runtime/lua_classes`) sits below the host `pz-lua-api` and holds one hand-written file per class (58 classes, 2 holders of global functions moved from the host, behaviour identical), their registry, `SimApi`, the support the classes share, and the generator of the placeholders (surface list reader, install, stubs; a run-time step, no `build.rs`). It depends on the domain plugins directly (`pz-actors`, `pz-items`, `pz-climate`, `pz-time`, `pz-audio`), so the VM crate stays domain-free and the host only boots, fires events and carries the hooks. The dependency table of `xtask/src/allowed.rs` has the row. Numbers and the harness evidence: roadmap log of the same date; layout and how to add a class: the crate's README.

The player plugin, first slice: locomotion and collision (2026-11-08, implementer, Track C, player): `pz-player` (`crates/plugins/simulation/player`) over `pz-actors`, `pz-world` and `pz-nav`. Logic: keys to the eight directions, the gait (walk, run, sprint with the endurance, hand-item, tree, slow-walk and signed-injury conditions and the sprint toggle), the speed from the variables (the fitted lines of client-rates G2 anchored on the neutral speeds, the sneak clip, the limping rows of I2), the start-up curves (G4, from the rose runs), the factors of the surroundings on the variables (tree size, thermoregulator step, slowed timer), the body angle turning (steady 3.45 degrees an update, the turning clip above 110 degrees), the step against the squares (PK1 to PK5: the feeler, axis cancel, the 2 x 2 rule), the separation of characters (PK10, PK11) and the sprint-into-wall rule (PK8). Plugin: the resource `PlayerKeys` (the host sets it), one component per file, four handoffs (`MoveIntents`, `Gaits`, `WantedSteps`, `StepOutcomes`), the World system `demand_squares_around_players` and the Movement systems `player_input`, `player_speed_variables`, `player_gait`, `player_turning`, `player_step`, `player_collision`, `character_separation`, ordered after the actors' `set_speed_variables`. The client wires it through the `Play` seam (the run, sprint and sneak keys are `ClientAction::{Run, Sprint, Sneak}`); the 1.6 and 2.168 walkers (`WalkPlugin`, `walk_step`) are gone and D048 is closed. The determinism app has a key-driven local player; the state hash is equal under every executor, order and thread count.

The placeholder character (2026-11-08, implementer, Track C, renderer): the played character is one more sprite of the world picture, made by two single-purpose Plan systems after `place_window_sprites`: `place_placeholder_character` (reads the request, the rules and the picture setup; hands `PlaceholderCharacter`) and `add_character_sprite` (moves `TileSprites`, the squares' sprites, into `PlacedSprites` with the character last). Before this `place_window_sprites` wrote `PlacedSprites` itself; a scheduler system takes at most eight parameters and an `Out` is cleared on fetch, so the list is now a moved handoff (`TileSprites`) like the chain of raw lists. Nothing in the Canvas or Compose stages changed: the capsule rides the atlas, the comparison of the held canvas with the exact picture (`Placement::depth_shift_levels` is part of it) and the part redraw. Switch `extra-placeholder-character` (Q296, D094). See `docs/dev/running-the-client.md`.

The character's place beside the camera's (2026-11-08): `ViewDescription::character_place` (set by the window from the interpolated played place), `Shot::view_centre`; the capsule and every rule that reads the player (cut-away, field of view, tree flags) use the character, the projection and the tree zone the camera. D060 closed. See the roadmap log of the same date.

The collision crate (2026-11-08, implementer, Track C, owner decision of the day: collision is its own crate, shared by everything): `pz-collision` (`crates/plugins/simulation/collision`, the 52nd package) holds what was in `pz-player` and is not the player's: the pure rules (`logic/cells`, `move_test` with the diagonal 2 x 2 rule, `step` with the feeler and the axis cancel, `separation`, `wall_hit`), the types one to a file (`types/`: `Cell`, `Side`, `Blocker`, `CollidedSides`, `Axis`, `StepOutcome`, `Body`, `WallHitInputs`, the `CollisionView` trait), the `Collided` component, the `CollisionCache` resource and `TerrainCollision`, the `CollisionView` over the world's squares (tag D091 moved with it). It has no plugin and no system; it depends on `pz-world` and `pz-nav` only (nothing above them). `pz-player` keeps the systems `player_collision` and `character_separation` and the `StepOutcomes` handoff, inserts the cache, and re-exports `Collided`, `CollidedSides`, `CollisionView` and `Side`; the `Separation` component stays in the player for now. A pure move: the tests went with their code (15 unit tests and the matrix test in `pz-collision`, 32 left in `pz-player`; 47 before), and the collision matrix (57 of 3,872 side pairs and 5 of 3,872 diagonal pairs differ), the 374 move cases, `client_window` (8 of 8) and the determinism hash (`f957d7264e581488`) are the same before and after. The next task moves the nav view, zombies, animals and vehicles onto the crate where their rules are the same (`README.md` of the crate).

### 47.zg The animation foundation: `pz-data-models` and `pz-skeleton` (2026-11-08)

Two shared libraries of group A (the 53rd and 54th packages), tasks M1 and M2 of the model and animation list: `pz-data-models` (`crates/libs/data-models`) reads the DirectX text model and clip files and the game's own text model (all 2,232 clips and 1,781 models, 46 text models; about 1.0 s on one thread); `pz-skeleton` (`crates/libs/skeleton`) holds the pose maths over `glam` (clip types, skeleton, sampler, track clock, ease curve, mixer with the weight budget, skin matrices, root motion). The animation plugin (M3) and the renderer 3D pass (M6) will call these functions as single-purpose systems; neither crate has a system or a component. FBX (through the `ufbx` crate) and binary glTF (through the `gltf` crate) are read too, mapped into plain types (all 2,031 and 59 stock files). See [animation](animation.md).


### 47.zh The DirectX text readers made faster (2026-11-08)

`pz-data-models` read the stock `.x` files at about 0.7 GB/s on one thread; two changes with a measured gain bring the clips from 758 to 333 ms and the models from 223 to 107 ms (8 threads: 107 to 48 ms and 30 to 16 ms), with every decoded value unchanged (fingerprints in `tests/decoded_values.rs`): a plain-decimal fast path in `decimal.rs` (exactly the value `str::parse` gives; other shapes fall back to it) and `memchr` for skipping blocks. Reading the files is now about 45 % of the time, the rest is float parsing. Details and the rejected ideas: roadmap log 2026-11-08, step 8.2b.

### 47.zi The animation plugin and the Animation stage (2026-11-08)

`pz-animation` (`crates/plugins/simulation/animation`, the 55th package) is task M3. `SimStage::Animation` is the fifteenth stage, between `Vehicles` and `Vision`: it reads what the movement and behaviour stages set (the animation variables), and the vision, audio and net stages read its events in the same tick. Its stream key is the next free number (15) and the keys of Vision, Audio and Net are written out (12 to 14), so no existing random stream moved. `ActorAnimationPlugin` is generic over the actor kind (the kind is data: an `AnimationKind` name into the `AnimationLibrary`, plus whichever small system sets the kind's variables); `AnimationPlugin` adds the local player's. Eleven single-purpose systems, four handoffs (`ActionStateChanges`, `NodeChoices`, `TrackSteps`, `FiredEvents`), `pz-player` reads the clip speed through its own `ClipSpeed` component, so the dependency runs animation to player and never back. See [animation](animation.md).

### 47.zj The animation plugin finished: clips move the player, the client animates it (2026-11-08)

`PlayerSpeedSource::ClipTravel` is the default: the animation plugin's `RootMotion` (forward and side, per second) reaches `player_step` through `pz-player`'s `ClipSpeed` component, so the dependency still runs animation to player. Transitions are applied across layers after every layer has been reconciled (`reconcile_layer` returns the changes, `apply_transitions` pairs them), the clip store can be lazy (`lazy_clip_store`: a clip file is read the first time a track plays it, behind `OnceLock`), and `XmlTree::read_subfolders` reads only the kinds an app animates. The single-player client adds `ActorAnimationPlugin` and `AnimationPlugin` and the two resources (library 80 ms, lazy clips 4 ms); `--no-animation` turns it off. See [animation](animation.md).

### 47.zk The 3D body pass (2026-11-08, implementer, Track C, task M6 first slice)

The played character is drawn as the stock male body by a 3D pass of the vanilla view (D100, Q301). In the renderer plugin three Plan systems, after `place_window_sprites`: `collect_character_models` (reads the request, the rules, the resources `CharacterModels` (the bodies of the install, read once) and `PlayedBody` (the host's sex, pose palette and body angle; the seam of the animation plugin) and hands `CharacterBodies`), `pose_characters` (hands `PosedBodies`: the palette of the pose, or the bind pose, and the signature) and `place_body_footprint` (hands `BodyFootprintSprite`, an invisible sprite whose signature changes with the body's place, facing and pose, so the canvas redraws the body's part). `place_placeholder_character` gives way when a body is drawn; `add_character_sprite` adds the capsule or the footprint. In the vanilla view the Canvas stage's `world_pass` system takes `PosedBodies` and records the sprites in two render passes (`WorldPipelines::record_between`), cut at `Frame::body_after_draw`, with `model_pass::draw_bodies` between them: the 3D pass loads the colour, depth and stencil of the first part, draws the skinned bodies with a pipeline of its own (`shaders/character.wgsl`, depth test `Less`, depth write, the depth key of the stock body) and the late sprites of the second part are tested against the body's depth. The pure parts are in `pz-render-shared` `logic/character_model/` (loader, camera, palette, footprint, signature), one type per file in `types/`. The one scheduler limit met: a system takes seven parameters (clippy), so `Frame::smallest_key` carries the depth reference and `world_pass` needs no map handoff. See `docs/design/animation.md` (draw section) and the roadmap log of the same date.

**Follow-up 5 (2026-11-08): the depth rule against objects, and the gate.** The offset of the body behind its feet plane stays 0 (`BODY_BEHIND_FEET_KEYS`): a fit over 173 places of the stock (real fences and house walls on both sides, trees, jumbo trees, hedges, bushes, stumps) puts the best constant within 0.1 key of 0, and 1.1 gives 51 bands apart against 4. The harness path for a character is a scene key `character` (`body` or `capsule`): `vanilla_offscreen` draws such a scene through the canvas path (`FrameMaker::set_scene_of_views` hands the shot's objects and tiles to the pictures of views; harness only), so the stock's scene files serve both sides; harness `render_char_depth` compares the rows of the body each frame shows.

### 47.zl The shaders in parts (2026-11-08, implementer, renderer)

`pz-render-vanilla` assembles each shader module at build time from WESL parts (`wesl` 0.6.0, pinned, a build dependency: WGSL with `import package::...`, one job to a file). `build.rs` compiles four root files of `src/shaders/` into `$OUT_DIR` and the passes `include_str!` the result: `tile.wesl` (entry points `vertex_main`, `fragment_main` only) over `tile/` (`globals` the uniforms, atlases, tree picture and depth constants; `vertex`; `depth_key`; `sprite_colour`; `tree_outline`; `tree_mask`; `tree_look`; `fragment`), `clear_region.wesl` (its own module and entry points `vertex_clear`, `fragment_clear`; shares nothing, so the world pass builds a second shader module for it), `final_pass.wesl` over `final_pass/` (`globals`, `full_screen`, `resample`, `neighbour_blend`, `colour_curve`) and `character.wesl` over `character/` (`globals`, `skinning`, `lighting`, `vertex`, `fragment`). The entry points keep their names, so the pipeline code did not change but for the second module. WESL mangles the imported names in the assembled text and keeps the entry points; wgpu's naga validates the text when the pipelines are made. Before: `shaders/tile.wgsl` and `shaders/final_pass.wgsl` (and the first `character.wgsl`); after: the 22 `.wesl` files above. A pure move: the 152 pictures of `render_scene`'s `scenes.txt` are byte-identical to a run taken first, `client_window` 8 of 8, the GPU tests pass. No `@if` was used: no run-time flag of the shaders is a build-time choice yet (the tree dissolve is a per-sprite value, not a switch of the module).

### 47.zm The played body's pose reaches the renderer (2026-11-08)

The animation plugin's `AnimationPose` of the single-player character is handed to the scene thread with the played place: `Play::played_body` (window crate `play.rs`, default none) -> `PlayedBodyState` resource of the window app (the body and a change serial) -> `ask_scene` puts the serial in `ViewDescription::pose_serial` and the body in `SceneThread::set_played_body` -> the scene thread's mailbox -> `FrameMaker::set_played_body` (the renderer app's `PlayedBody` resource) -> `pose_characters` (palette) -> the footprint's signature. See `docs/design/animation.md`, "The pose is wired".


### 47.zn One registry of the engine's settings (2026-11-08)

The new package `pz-engine-settings` (`plugins/runtime/engine-settings`) joins the constant declarations of the renderer, the camera and the player (switches, numbers, key actions) in `logic/owners.rs` and builds the registry every program that reads settings uses: the client (`--set`, `--profile`, the file, `pzr settings list`), the single-player simulation (the client puts the registry in `SimulationSetup::registry`; before, the in-process server resolved the same pairs against an empty registry and refused every switch) and `vanilla_offscreen --setting`. It depends on `pz-settings`, `pz-render-shared`, `pz-camera` and `pz-player`; `pz-render-window` and `pz-client` depend on it, `pz-render-vanilla` as a dev dependency (row in `xtask/src/allowed.rs`). The control options (`toggle-to-run`, `toggle-to-sprint`, `double-tap-to-sprint`, `toggle-to-sneak`) are switches of the new kind `Option(default)`; the player plugin has a `PlayerControls` resource the client sets from the rules, and `player_input` and `player_gait` read it (single-purpose systems unchanged in number). The key bindings are the camera plugin's `KeyBindings` (names from the settings' `[keys]` table, keys by name from `pz-input`). See `docs/design/engine-settings.md`, "One registry for the whole engine".


### 47.zo Animation: turn-arounds and reversals from per-update traces (2026-11-08, implementer, Track C)

No new system: `player_animation_variables` ramps `momentumScalar` (rise 0.5 s, fall 0.25 s, from `Time`) and stores the turn's heading (`turnHeading`, an animation variable); `extract_root_motion` writes the part of the movement from clips that turn the body (`RootMotion::turning`) and `publish_clip_speed` (now also reads `AnimationVariables` and `BodyTurn`) turns that part by the heading of the turn start. A node's fade is a progress (`LiveNode::progress`). Handoffs unchanged. See `docs/design/animation.md`, "Turn-arounds, reversals and the stock's per-update traces".

### 47.zp The stock game's options: the package `pz-options` (2026-11-08, implementer, Track C)

New package `pz-options` (`plugins/core/options`, 57 packages now): the stock game's own options as resources. `OptionsPlugin` (made with `OptionsPlugin::load(&OptionFiles, &OptionOverrides)` or `from_loaded`, read when the plugin value is made, as `SettingsPlugin`) inserts `ClientOptionsStore` (the 157 keys of `options.ini`), `ServerSettings`, `SandboxVariables` and the typed groups `ControlOptions`, `SoundOptions`, `GraphicsOptions`, `ZoomOptions`. The readers and writers are `pz-data-options` (no parsing of ours); the plugin adds the files (a cache folder, or named files; none is the stock's defaults), the `option.NAME=VALUE` command-line overrides, the two-copy rule (a value given for one run is never written back by a save of another option), the atomic write and the setter API the Lua class will call (`set_client_option`, `save_client_options`: store and groups change together). It depends on `pz-entities` and `pz-data-options` only. `pz-player` (run, sprint, double tap), `pz-camera` (`CameraOptions::from_stock_options`: zoom, zoom levels, auto zoom, the aim pan and the driving pan), `pz-engine-settings` (the listing and the one-source test) and `pz-client` (`--cache-dir`, `--options`, `option.` pairs, the options given to the single-player simulation and the connected client) depend on it; the xtask table has the rows.

`GaitToggles::from_options(&ControlOptions)` is read by `player_gait` from the `ControlOptions` resource (`PlayerPlugin` inserts the stock defaults unless `OptionsPlugin` did), and `PlayerControls` keeps only the sneak toggle (`toggle-to-sneak`, Q306, D110: the stock has no option for it). `pz-settings` skips the `option.` pairs. `pz-engine-settings`'s `list_settings_text(&LoadedOptions)` prints two sections. Design and precedence: `docs/design/engine-settings.md`, "Two layers".

### 47.zq The stock options' open items: key bindings, sound volumes, server options, the cache folder key (2026-11-08, implementer, Track C)

`pz-input`: one key table, `KEY_TABLE` (`KeyRow`: our `PhysicalKey`, the stock's name and code, the SDL scancode, the display name, the aliases; 139 rows), from which `physical_key_from_name`, `stock_key_code` and `physical_key_of_sdl_scancode` are derived (the window plugin's own key list and its `Key` enum are gone; events carry `Option<PhysicalKey>`); 22 new `PhysicalKey` variants (`KeyF13` to `KeyF19`, `KeyNumpadEqual`, `KeyNumpadComma`, `KeyIntlBackslash`, `KeyKana`, `KeyConvert`, `KeyNoConvert`, `KeyYen`, `KeyStop`, `KeyClear`, `KeyMetaLeft`, `KeyMetaRight`, `KeyPower`, `KeySleep`); 8 stock keys without an SDL scancode stay in the table as unsupported with a reason. `pz-options` (57 packages unchanged): `StockKeyBindings` (resource, read from `Lua/keysB42.ini` by `load_options`; `OptionFiles::keys`, `OptionFiles::server_files`), `parse_key_file`, `STOCK_BINDING_NAMES`. `pz-settings`: `StockKeyDecl`, `Registry::with_stock_keys` (stock key actions: command line only). `pz-camera`: `logic/stock_keys.rs` (the actions the stock binds and their default codes) and `KeyBindings::from_sources(&StockKeyBindings, &KeyNames)`; `CLIENT_KEYS` holds only our actions. `pz-engine-settings`: `STOCK_KEY_OWNERS`, the one-source test over key names. `pz-audio`: `UserVolumes` (new dependency on `pz-options`), applied by `pz-render-window` (new dependency on `pz-options`, `Options::stock_keys`, `Options::user_volumes`). `pz-server` (new dependency on `pz-options`): `SimulationSetup::{server_settings, sandbox}`, `SandboxLookup`, `--cache-dir`, `--servername`; `pz-climate`: `WorldClock::for_new_world`; `pz-zombies`: `Population::around_with`, `ZombieLore::from_lookup`; `pz-core`: `local_config::cache_dir`. Design and the table of the sandbox options read today: `docs/design/engine-settings.md`. D112.

### 47.zr Aiming: the aim input, the facing, the strafe and the turn law (2026-11-09, implementer, Track C)

The aim input is sampled once, by the camera (`AimInput`, the aim key or the right button), and the camera's pure `mouse_world_point` turns the mouse into a world point at the aim origin height (0.49 level); the window gives it to the play (`CameraFacts::aim_point`) and the client hands `PlayerAim` to the player. In `pz-player`, `player_aim` (after `player_input`) makes the `Aiming` flag and the `Aims` handoff; `player_gait`, `player_turning` and `player_strafe_variables` (new, after the turn) read the handoff; `player_step` moves an aiming player by the strafe clips' travel when `StrafeByClips` says the animation plays them, and otherwise (no animation plugin, D111) along its keys by the stock's aiming grid `spec/data/aim-speed-by-angle.tsv` with the start and stop shapes of `logic/strafe_ramp.rs`. The components `Aiming` and `StrafeVariables` are what the animation plugin copies into `aim`, `isStrafing`, `StrafeSpeed`, `DeltaX`, `DeltaY` (the plugin does not do it yet). `BodyAngle` turns by the stock's law: steady 3.4377 degrees (sprint 0.75 of it, no turning clip), no steady step within a degree of the facing, an exact half turn the negative way, and with the clips `(1 - w) steady + w |rotation|` of the update before. The tree fade's aim flag comes from `PlayedBody.aiming` through `TreeFades.aiming`. Evidence and numbers: the roadmap log of 2026-11-09.

### 47.zs The motion oracle's client side: key scripts without a window (2026-11-08, harness author)

The client plays a file of JSON lines as its input (`pzr script FILE.jsonl`, plan [motion-oracle](../plans/motion-oracle.md), harness `tools/parity/player_motion/`). `crates/apps/client/src/logic/input_script.rs` (no scheduler: parse, keys and pointer at an update; events are refused, none is run yet) and `play/script_run.rs` (the headless run: the single-player `Play` stepped one update at a time with exactly the scripted keys, 460 updates in about a second, two runs write the same places) are the whole of it; `play/script_window.rs` wraps the same `Play` for the window (`ScriptedPlay`: one update a frame whatever the real keys and time are, held after `--step-to N`, so `--capture` writes the picture of update N). The scheduler, the plugins and the logging system are those of a played game: the script only replaces what `Play::step` is given, so a script run exercises the same systems as a key press. The position log (`pzr-position-log/1`) gained, under `anim`, every animator layer with its live nodes and tracks, the root motion and the animation variables (`sample_player_position`, `AnimationFacts`), so that the stock's per-update log and ours can be diffed with one tool. The stock side is a Lua client mod and needs no engine code. A later actor kind or event adds a handler in `script_run.rs` and one in the stock mod (README of the harness, "How to add a kind of actor or event").

Gates, second pass (2026-11-08, implementer, Track C, renderer): the model picture of a gate now carries the model's own depth (so the floors of the squares in front no longer cut the lower half of the flat gate), back faces are culled, the canvas fits the mesh (the gates of two squares are one model over both frames) and every row of the gate sheet is drawn from its model; stock runs `gates-1` and `gates-2`, scenes `r_gate_iso` and `r_gate_map_*`. Numbers: roadmap log of the same date.
