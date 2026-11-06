# The ECS port: plugins, schedules and systems from the owner's engine, in `pz-entities`

Status: **accepted by the owner (2026-11-06); steps L0 (freeze) and T (tools) done 2026-11-06** ([l0-freeze](../plans/l0-freeze.md): frozen test counts, harness output hashes, state hash traces, `hecs` baseline, `tools/l0_verify.py`; `parity.py --tree`, `cargo xtask --tree` and `check-shared`, the empty second workspace `crates1/`); **step SP (the storage and scheduler spike) done 2026-11-06, results in section 19: `hecs` stays the store behind the `Store` seam (the port does not beat it by the 7.6 margin), the federated graph is accepted (all four 5.7 conditions hold)**; next is K1 after the owner reviews the API. Written by the designer (Track C, 2026-11-06; docs only, no code changed). It replaces the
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
| `replaces<T>` is global, by type, order-dependent when two plugins replace the same type | Not ported. Replacement is a build-time call that errors on a second replacement; strategy switches use conditions |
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
scheduler. A later option (nav.md section 6): one finder per worker, requests queued and solved in a parallel step before delivery,
tickets assigned in R order; measure first (about 260 us per street route, 700 us worst case in the town test).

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
    simulation/           world, climate, light, vision, nav, items, actors, zombies, animals, vehicles,
                          audio, networking, renderer                              (el: plugins/simulation)
    tools/                profiler, console, gizmos (debug draw)                   (el: plugins/tools)
  apps/                   client, server, harness binaries (thin: plugin list, runner)
  xtask/
```

**Inside one plugin** (el's convention, `plugins/simulation/physics/solver` and others):

```
plugins/simulation/zombies/        package pz-zombies
  Cargo.toml
  REFERENCE.md                     the old crate, files, tests, spec ids and harnesses this plugin was re-derived from (12.7)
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
| `pz-data`, `pz-data-items`, `pz-data-text`, `pz-data-options`, `pz-data-appearance`, `pz-data-presentation`, `pz-data-vehicles`, `pz-data-characters`, `pz-data-entity-scripts`, `pz-data-maps`, `pz-data-tiles` | | `libs/data*/` | same | lib | share (12.3a, group A) |
| `pz-erosion`, `pz-save`, `pz-protocol`, `pz-lua` | | `libs/erosion`, `libs/save`, `libs/protocol`, `libs/lua` | same | lib | share |
| `pz-probe-kit` | | `libs/probe-kit/` | same | tool lib | share |
| `pz-content` | | `plugins/core/content/` | `pz-content` | plugin (startup) | re-derive: `LoadedScripts` resource, load systems |
| `pz-settings` | | `plugins/core/settings/` | `pz-settings` | plugin (resource) | re-derive; the registry and resolver logic taken over |
| `pz-sim` (clock, pacing, options, tunables, collision, fluids, phases, hooks, noise, paths, zombie desk, characters, world API) | 9,400 | distributed: `plugins/core/time` (tick, rate, multiplier, loop control; `pz-time`), `pz-climate` (clock), `pz-nav` (paths), `pz-zombies` (noise), `pz-actors` (characters, movement), `pz-items` (fluids, `ItemStore`), `pz-world` (collision, terrain edits), `pz-lua` plugin (host `World` API); `SimStage` in `pz-core` | | | **the crate disappears**; its logic is the reference for each plugin (12.9) |
| `pz-world` | 17,200 | `plugins/simulation/world/` | `pz-world` | plugin | re-derive: `ResourceTerrain`, chunk systems, edit apply; building a world for a seed and the tile rules are `logic/` |
| `pz-climate` | 1 | `plugins/simulation/climate/` | `pz-climate` | plugin | new: `WorldClock`, calendar, weather |
| `pz-light`, `pz-animals`, `pz-vehicles` | stubs | `plugins/simulation/{light,animals,vehicles}/` | same | plugin | shells that grow with their specs |
| `pz-vision` | 3,100 | `plugins/simulation/vision/` | `pz-vision` | plugin (small) | rules to `logic/`; the seen memory is a resource |
| `pz-nav` | 5,300 | `plugins/simulation/nav/` | `pz-nav` | plugin | finder and queue to `logic/`; `PathService` and `NavCache` resources, delivery system |
| `pz-items` | 6,100 | `plugins/simulation/items/` | `pz-items` | plugin | rules to `logic/`; `ItemStore` resource |
| `pz-actors` | 7,100 | `plugins/simulation/actors/` | `pz-actors` | plugin | body, moodles, looks to `logic/`; characters and movement systems |
| `pz-zombies` | 6,200 | `plugins/simulation/zombies/` | `pz-zombies` | plugin | the single-purpose chain of 17.7 |
| `pz-lua-api`, `pz-lua-ports` | 11,600 + ports | `plugins/core/lua/` (host, API surface, boot, hooks) and `plugins/core/lua_ports/` | `pz-lua-api`, `pz-lua-ports` | plugin | re-derive the host over resources; the API surface list and shims taken over; ports keep `origin: ported` |
| `pz-net` | 9,700 | `plugins/simulation/networking/` (with `core/`, `transport/`, `sync/`, `replication/`, `prediction/` as in el) | `pz-net` | plugin | the RakNet link and sessions taken over as the vanilla backend (16.2) |
| `pz-server` | | `apps/server/` | `pz-server` | app + plugin | accounts, saves as background systems |
| `pz-assets` | | `plugins/core/assets/` | `pz-assets` | plugin | decoders to `logic/`, caches as resources |
| `pz-render-shared`, `pz-render-vanilla`, `pz-render-enhanced` | 20,000 with the client | `plugins/simulation/renderer/{shared,vanilla,enhanced}/` | same | plugin | pz specific: re-derive the structure (extract, plan, canvas, compose), take over the render logic and its gates (12.10) |
| `pz-platform` | 1,300 | `plugins/core/window/` (SDL3 backend inside, el's `backend_sdl3`) | `pz-platform` | plugin | port of el's window plugin over the existing SDL3 code (15.2) |
| (new) | | `plugins/core/input/` | `pz-input` | plugin | the full port of el's input plugin (15.2) |
| `pz-audio` | | `plugins/simulation/audio/` | `pz-audio` | plugin | the `SoundBackend` and FMOD loader taken over |
| `pz-client` | | `apps/client/` | `pz-client` | app | plugin list and client runner |
| `pz-harness` | | `apps/harness/` | `pz-harness` | app / tool | headless runner and scenario types |
| `xtask` | | `xtask/` (new) and the old one extended with `--tree` | `xtask` | tool | 12.5 |

### 12.3a The libraries: three groups (owner decision, 2026-11-06)

Rule: **re-derive only what touches the world** (the world view, entities, simulation state, the live services) as plugins in el's layout. **Pure code
with no world coupling** (maths, parsers, formats, readers, the core of path search, the sight law, formulas, models) is **shared** and moves at the
cutover. The classification below is a first cut by an import scan of 2026-11-06 (a file is "coupled" when it mentions `pz_entities`, `Entities`,
`WorldView`, `WorldMap`, `PhaseContext`, `pz_sim`, `EditableWorld`, `WorldCommands`, `Handle`, `ChunkRef`, `ObjectRef` or `FlatWorld`); each plugin's
`REFERENCE.md` records the final split after reading its files. Lines are `wc -l` as read on 2026-11-06.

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
| **PM** | small plugins: `vision`, `light`, `animals`, `vehicles`, `audio` | PWo | `vision`, audio silence test | 2 to 3 |
| **PL** | `lua`: host as a plugin, boot, API surface, hooks as boundary steps, Rust events to Lua, `lua_ports` | PZ, PA | `lua_api_surface`, `lua_boot_globals`, `lua_audio_surface`, `sim_*_lua` | 3 to 5 |
| **PR** | `renderer` (shared, vanilla, enhanced shell) and `assets` (12.10) | PWo, PW | world gate (342 shots), render gates, timing thresholds | 6 to 10 |
| **PP** | persistence in `apps/server`: save and load systems, accounts | PL | `save_roundtrip` | 2 to 3 |
| **PNet** | `networking`: the RakNet link and sessions as the vanilla backend and the vanilla content systems (N1, N2); the native stack (N3 on) is an extension after the cutover (16) | PL, PP | 16.5 gates | 6 to 8 (vanilla), 12 to 17 (native) |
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
   reason; behaviour tests of the specs are never dropped.
5. The exit checklist of 12.8 passes, and the new tree's sim tick time is not worse than the old tree's by more than 5% on the standard scenarios.
6. The owner has played the client and the dedicated server for a session and signs off.

**Procedure.** One announcement; a last `--tree both` run; `git mv crates attic/crates-v0`; `git mv crates1 crates`; one commit that flips the
`--tree` default, fixes the paths in docs, tools and `xtask`, and removes `crates1` from the scan lists; the full gate run on `crates`; the attic
is deleted after an agreed period (git history keeps it). **Rollback:** revert that commit.

### 12.7 Rules while the port runs

- **The old tree is frozen** except maintenance: a bug fix is made there only while it is the shipping tree, with a line in the roadmap
  ("mirror list"); every fix that touches a rule or a number is mirrored into the new tree at once if its plugin exists, and at its step otherwise.
  No new features in the old tree after the corresponding new plugin exists.
- **Agents who write code in the new tree are the port itself, the one allowed exception** to the engine freeze; everyone else keeps to research,
  specs, harnesses and tooling. The population and world-reader implementers now running finish in the old tree; what they write is logic
  reference: pure functions with their tests (12.9), thin wrappers, no new fields on `PhaseContext`.
- **Each plugin folder has a `REFERENCE.md`:** the old crate, the files read, the tests ported, the spec ids and harnesses; it states that nothing
  was copied structurally. Track C stays Track C: the port reads the old crates and the specs, never the decompiled source; Track P pieces keep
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
10. **Layout:** each plugin folder has `REFERENCE.md`, `src/{ecs,logic,types}` as in 12.2 where it has such parts; names follow the rules of 12.2.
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
  of `crates1/core`, in a header comment in each ported file ('Rust port of eldritch engine (C++), by its author; Apache-2.0'), and
  in each plugin's `REFERENCE.md`. The agent that builds the core adds these in the first commit of the core and checks them with a
  script (every file under `crates1/core` and `crates1/plugins` that came from el has the header).
- **Licensing.** el is Apache-2.0 (`LICENSE`, `NOTICE`: 'Copyright 2026 eldritch engine contributors'). The pzr port keeps that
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
