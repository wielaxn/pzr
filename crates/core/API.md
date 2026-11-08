# Public API of pz-entities

The whole public surface, as of 2026-11-07 (K3 added: executors, fusion, exclusive systems, `Local`, conditions, time; the names pass of the same day: plugins and systems named by type, optional resources, handoffs for exclusive systems; the typed-names pass: stages as values, sets as marker types, `PlanError` as an enum). The owner reviews it before game code is written against it. Names follow the spike and el's scheduler layer (`App`, `Plugin`, `Res`, `ResMut`, `Query`, `Commands`, `In`, `Out`); hecs items keep hecs's own names (`Query` wraps `hecs::QueryBorrow`; `Commands` uses hecs's `spawn`, `insert`, `insert_one`, `remove`, `remove_one`, `despawn`). `pz_entities::hecs` re-exports the dependency.

## Building an app

| Item | What it is |
|---|---|
| `App::new<S: Stage>(stages: &[S])` | an app with these stages, run in the order of the list every tick; public fields `world: hecs::World`, `resources: Resources` |
| `App::add_plugin(plugin) -> &mut App` | queues a plugin; it is built in `finish`, after its dependencies. A plugin type added twice is a `PlanError` |
| `App::run_stage_if(stage, condition) -> &mut App` | the whole stage runs only in ticks where `condition: Fn(&Resources) -> bool` is true at its start |
| `App::begin_mods() -> &mut App` | the boundary between vanilla and mods: plugins added before it are vanilla, plugins added after it are mods (see "Mods and the vanilla order"). Calling it again changes nothing; an app that never calls it has no mods |
| `App::finish() -> Result<Runner, PlanError>` | builds the plugins, checks handoffs, plans every stage (a condition naming a stage that is not in the app, or a stage listed twice, is a `PlanError`) |
| `trait Stage: Copy + Debug + 'static` | one stage of a tick: `index(self) -> usize`, a number that tells the stages of one app apart (the order is the order of the list given to `App::new`, not the number). A game uses an enum (`SimStage` in `pz-stages`); `Debug` is only for error messages |
| `StageId(pub usize)` | a `Stage` that is just a number, for tests, benchmarks and the generated schedules |
| `trait Plugin: 'static` | `build(&self, &mut PluginCtx)`; `dependencies() -> Vec<PluginKey>` (default none; write `deps![InputPlugin]`); `key() -> PluginKey` (default `PluginKey::of::<Self>()`, overridden only by generated plugins). There is no `name()`: a plugin is its type |
| `PluginKey` | the identity of a plugin: `of::<P>()` (a `TypeId`), `numbered::<P>(n)` (instance `n` of one generated plugin type, for tests and benchmarks that build many plugins from one struct); `Display` is the type name trimmed to its last two path segments (`movement::MovementPlugin`); `scope()` is the prefix of the plugin's systems (`movement`: the type name without module, without a trailing `Plugin`, in snake case) |
| `deps![A, B]` | macro: a `Vec<PluginKey>` of plugin types; a type that does not exist does not compile. A dependency that was not added is a `PlanError` |
| `PluginCtx` | public fields `world: &mut hecs::World`, `resources: &mut Resources`; `add_system(stage: impl Stage, f) -> SystemBuilder`, `add_exclusive(stage, f: FnMut(&mut hecs::World, &Resources)) -> SystemBuilder`, `add_boxed(stage, Box<dyn ErasedSystem>) -> SystemBuilder`. A system is named after its function (the last path segment of the function's type, `fall`) and shown with its plugin's scope in front (`movement::fall`) in plans, errors and `Runner::order`. Two systems with one qualified name in one plugin (any stage) are a `PlanError`; a closure has no name of its own, so it needs `.named` |
| `SystemBuilder` | `named(name)`: a name instead of the function's (a closure, or one function registered twice); `takes::<T: Handoff>()`: the system also takes the handoff `T` (runs after its producer; an exclusive system reads it with `Resources::handoff::<T>()`); `in_set::<L>()`, `before_set::<L>()`, `after_set::<L>()`: ordering by sets, where a set is a marker type `L` (across plugins too); `after(f)`, `before(f)`: ordering against the one system registered from the function item `f` (every function has a type of its own; nothing is ordered when no such system is registered); `replaces(f)`: this system takes the place of every system registered from the function item `f` (see "Replacing a system" below); `run_if(condition)`: the system runs only in ticks where `condition: Fn(&Resources) -> bool` is true at the start of its stage; `skip_if_empty()`: the system is skipped in a tick where every handoff it takes is empty (see "Skipping a consumer of empty handoffs" below) |
| `Resources` | `insert<T>`, `contains<T>`, `read<T>() -> Option<guard>`, `write<T>() -> Option<guard>`, `handoff<T: Handoff>() -> Option<guard>` (this tick's value of a handoff, for exclusive systems); one value per type behind a lock; `Resource` is `Send + Sync + 'static` |

## Running

| Item | What it is |
|---|---|
| `Runner::tick()` | one tick on the chosen `Executor` (default `Serial`, the fast path): each stage in the order of the reference run, commands applied at the stage boundary, handoff slots emptied and the clock advanced at the end |
| `Executor` | `Serial` (default), `Pool` (every stage on the worker threads, the chains of a wave side by side), `Auto` (a stage is serial while light and goes to the pool once its measured serial time passes 40 us, re-measured every 64 ticks). Every choice gives the same world and resource state |
| `Runner::set_executor(Executor)`, `set_threads(n)`, `set_fusion(bool)` | choose the executor, the worker count (default: the cores) and whether chains run as one task (default on; off makes every system its own task, the test configuration) |
| `Runner::tick_by_waves()` | the same plan run wave by wave on one thread (proves the plan) |
| `Runner::tick_timed() -> Vec<Duration>` | one tick like `tick` that also says how long each stage took, in the order of the stage list (the per-stage cost of the benchmarks) |
| `Runner::tick_in_orders(order_of)` | one tick with each stage's systems run on this thread in the order `order_of(&StagePlan) -> Vec<u32>` gives (node numbers); the chaos run on real systems |
| `Chaos`, `Disorder`, `random_valid_order`, `shuffled_waves` | the chaos orders: a seeded generator (`Chaos::new(seed)`), `Disorder::{AnyValidOrder, ShuffledWaves}` with `order(plan, chaos)`, and the two functions behind them; used by `tick_in_orders` and by the generated schedules' chaos run |
| `Runner::handoff_stats() -> Vec<HandoffStats>`, `handoff_stats_of::<T>() -> Option<HandoffStats>` | per handoff: `name` (the type's name, for display only), `produced`, `taken_fused` (consumer runs in the producer's chain), `taken_split`; the second finds a handoff by its type |
| `Runner::{world, resources}` | public fields; `ticks()`; `plan(stage: impl Stage) -> Option<&StagePlan>`; `system_name(stage, node)`; `order(stage) -> Vec<&str>` |
| `StagePlan` | `order` (the reference order R), `edges` (explicit, handoff and conflict edges), `waves`, `tasks` |
| `Tasks` | `chains` (node numbers of each fused chain), `waves` (chain numbers by wave), `widest_wave()`, `Tasks::unfused(&waves)` |

## Time and the run loop

| Item | What it is |
|---|---|
| `Time` | a resource every app has (read it with `Res<Time>`): `delta()`, `elapsed()`, `ticks()`, `tick_rate()`, `game_seconds()`, `game_scale()`, `set_game_scale(scale)`. In tick `n`, `ticks() == n` and `elapsed()` is the simulated time before the tick. `DEFAULT_TICK_RATE` is 60 |
| `Time::scale_rate / scale_hazard / scale_count(value, reference_delta)` | the three conversions of time-and-determinism.md for a rule written at the original's tick length: an amount per tick times `dt / dt_ref`; a chance per tick as `1 - (1 - p)^(dt / dt_ref)`; a delay of `n` reference ticks as whole ticks of this length, rounded up |
| `Stepping` | `Fixed { tick_rate, max_catch_up }` (an accumulator of real time yields whole ticks, at most `max_catch_up` per frame, the rest dropped) or `Variable { max_delta }` (one tick per frame of the frame's time, capped) |
| `Runner::set_stepping(Stepping)`, `run_frame(real_time: Duration) -> Frame` | the run loop; `run_frame` is the only place real time enters. `Frame { ticks_run, alpha, dropped_seconds }`; `alpha` is the leftover fraction for interpolation |

## Systems and parameters

| Item | Access it declares |
|---|---|
| `Res<T>` | reads the resource `T` |
| `ResMut<T>` | writes the resource `T` |
| `Option<Res<T>>`, `Option<ResMut<T>>` | the same when `T` was inserted before the system was registered (by the app or by a plugin built earlier); `None`, and no access declared, when not. A system can therefore be registered whether or not the resource exists |
| `Query<Q>` | any `hecs::Query`: reads the types under `&T`, writes the types under `&mut T`; derefs to `hecs::QueryBorrow` (`iter`, `with`, `without`, `view`) |
| `Local<T: Default + Send>` | nothing; per-system state that lasts between runs, starting as `T::default()` (two systems made from one function have two) |
| `Commands` | nothing; records `spawn`, `despawn`, `insert`, `insert_one`, `remove`, `remove_one`, applied at the boundary in the order of the reference run; `spawn` returns an entity id that is valid at once |
| `In<T: Handoff>` | reads the handoff slot `T`; orders the system after the producer |
| `Out<T: Handoff>` | the cleared slot `T` to fill in place; the system is the producer |
| `Filled<T: Handoff>` | reads whether the producer left anything in `T` this tick (`any()`), from a flag, without taking the slot's lock; orders the system after the producer. For a system that has other work and only needs to know whether there is news |
| tuples of up to 8 parameters; a return value `T: Handoff` | the same as `Out<T>` |
| `trait Handoff` | `Default + Send + Sync + 'static`, `clear()` and `is_empty()` (default `false`, which means "never known to be empty"; implement it to let consumers be skipped); implemented for `Vec<T>` |
| `IntoSystem`, `SystemParam`, `SystemParamFunction`, `SystemOutput`, `InitCx`, `ParamItem`, `SystemIo` | the machinery behind the above; a new kind of parameter implements `SystemParam` |

## Planner (used by `finish`, public for tests and tools)

`Access` (component and channel reads and writes as bit sets; `exclusive()`; `conflicts`), `NodeDesc`, `LocalGraph::compile`, `plan_federated`, `PlanError` (an enum, below), `ErasedSystem` (with `run_exclusive`), `ExclusiveSystem`, `Condition`, `ClosureSystem` (a closure with hand-written access, for tests and benchmarks).

A chain is fused when, in the transitive reduction of the plan's edges, each system has no successor but the next and the next has no other predecessor. Exclusive systems conflict with every system, run alone on the calling thread, and are never fused.

## Access checks

The access of a system is read from its parameter types, so a system cannot reach a component or resource it did not declare through its parameters. What can still go wrong, and what catches it:

- Two systems that conflict on a component run at once: `hecs`'s borrow flags panic (always, release too).
- Two systems that conflict on a resource run at once, or a lock is held by something the plan does not know (a plugin's own thread, a leaked guard): a debug build takes the resource locks without waiting and panics with the resource's type name (`resource X is locked by another system ...`); a release build waits.
- An `Option<Res<T>>` or `Option<ResMut<T>>` system registered before `T` was inserted never sees it and declares no access to it: if `T` is in the app when it is finished, `finish` returns `PlanError::OptionalResourceInsertedLater { system, resource }` (insert the resource before the plugins that read it). A resource inserted after `finish` is not seen either, and the app cannot report it (see `tests/access_checks.rs`).
- Exclusive systems are declared as everything. State outside the parameters (statics, a captured `Arc`, thread-locals) is not covered: the chaos run and the pool runs of the determinism app (`apps/sim-determinism`) are what finds it.

## Skipping a consumer of empty handoffs

`SystemBuilder::skip_if_empty()` is the rule, and it is exact: when the turn of the system comes (after its producers, so it is decided per system and not at the start of the stage like `run_if`), the system runs if at least one handoff it takes (its `In<T>` and `Filled<T>` parameters and its `takes::<T>()`) was left non-empty by its producer this tick, and is skipped when all of them are empty. A skipped system does not run its parameters' fetch, so it takes no lock, records no commands, leaves its `Out` or returned handoff empty (so the systems that take that handoff and say `skip_if_empty` are skipped in turn: the skip cascades down a chain) and does not count as a run in `handoff_stats`. A system that takes no handoff cannot say it (`PlanError::SkipWithoutInput`). `run_if` and `skip_if_empty` both hold when both are given.

The author's side of the rule: a run of the system with all its inputs empty must change nothing: no resource, no component, no command and an empty output. The scheduler cannot check this; the net plugin's tests, the `net_pump` wire digests and `tests/skip_if_empty.rs` (every executor gives the same state) are the checks, and a system that fails the promise is declared without `skip_if_empty`.

How emptiness is known: each handoff slot has an atomic flag. The producer sets it when it leaves a value that `Handoff::is_empty` says is not empty (a returned value that is empty is not even stored, an `Out` sets or clears the flag when the system ends), the consumer reads it with one load, and the end of the tick locks and clears only the slots whose flag is set (one more flag for the whole app says whether any is). A handoff type that keeps the default `is_empty` (false) is always "filled": its consumers are never skipped and nothing else changes for it. Under the pool the producer's wave ends before the consumer's turn, so the flag is always seen. Registry: D045 (the skip), D046 (the cheaper bookkeeping below).

Also in the same change, with no change of behaviour: resource and slot lookups use a cheap hasher for `TypeId` keys (the standard one cost more than the rest of a lookup), a stage with no systems is not entered at all (a `run_stage_if` condition of an empty stage is therefore not evaluated), and `Node` keeps its skip list behind one pointer.

## Rules to know

- Two systems that write one component type always conflict, even if their queries match different entities. hecs's `With` and `Without` filters are not readable from the query type (its `Fetch::for_each_borrow` reports the fetched types only), so disjointness by filter is not planned. Make the writes different component types (or one system) when two writers must run side by side.
- Conditions are evaluated once, at the start of the stage, so the answer cannot depend on which system ran first. A skipped system leaves its handoff empty.
- No unsafe: the crate keeps `#![forbid(unsafe_code)]`. The pool is `rayon` (pinned, MIT OR Apache-2.0), which runs closures that borrow the stage; each system sits behind an uncontended `Mutex` that the serial path bypasses with `get_mut`.

## Support, not for game code

There is no test support in the crate: no `synthetic` module, no cargo feature and no self dev-dependency. The generated schedules (many plugins and systems with random declared access, sets and handoffs, with empty or order-sensitive mixing bodies) are `tests/support/synthetic.rs`, and the chaos run (a random valid topological order and random wave shuffles from the public `StagePlan`, three seeds, state equal to the serial run) is `tests/support/chaos.rs`; `tests/scheduler.rs` includes both and `benches/tick.rs` includes the first, each with `#[path]`. They use the public API only (`ClosureSystem`, `add_boxed`, `PluginKey::numbered`, marker types for the ranks of the sets), and nothing was made public for them. The crate README is included as the crate documentation and its example is a doctest.

## Changes of the names pass (2026-11-07)

- `Plugin::name()` is gone; `dependencies()` returns `Vec<PluginKey>`; `add_system` and `add_exclusive` lost their name argument; `SystemBuilder::named` is new. Before and after:

```rust
// before
impl Plugin for ZombiesPlugin {
	fn name(&self) -> &'static str { "zombies" }
	fn dependencies(&self) -> Vec<&'static str> { vec!["nav"] }
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.add_system(stage, "zombies.collect_players", collect_players);
	}
}
// after
impl Plugin for ZombiesPlugin {
	fn dependencies(&self) -> Vec<PluginKey> { deps![NavPlugin] }
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.add_system(stage, collect_players); // shown as zombies::collect_players
	}
}
```

- The generic arguments of a function or plugin type are not part of its name (`Setup<P>` is `Setup`); two instances of one generic plugin are two plugins (different `TypeId`s) with the same shown name.
- A resource that fails to exist at registration still gives a `PlanError` for `Res<T>`; the error names the system by its default qualified name (`.named` is applied after the system is built).
- Friction items resolved: the optional resource parameter and `takes` for exclusive systems (above). Not done, on purpose: more than eight parameters, ports and `InAll` (two producers of one kind of value still need two handoff types), and an exclusive system that produces a handoff.

## Typed names (2026-11-07)

The audit of the stringly-typed leftovers ended in these changes; behaviour is identical (the recorded state hashes, the five parity harnesses and the plan orders did not move).

| Was | Now |
|---|---|
| a stage was a `&'static str`; `App::new(&["update"])`, `add_system("update", f)` | a stage is a `Copy` value implementing `Stage` (an enum in a plugin crate, `StageId(n)` in generated schedules); `App::new(&[Phase::Update])`, `add_system(Phase::Update, f)`; `run_stage_if`, `Runner::plan`, `order`, `system_name` take the same values. An unknown stage or a stage listed twice is a `PlanError`. The generated schedules of the tests make `StageId`s and no longer leak strings |
| a set was a `&'static str`; `in_set("late")` | a set is a marker type; `in_set::<Late>()`, `before_set::<Late>()`, `after_set::<Late>()`. A typo does not compile (internally the key is a `TypeId`; the generated schedules of the tests use a marker type per rank) |
| ordering against one system needed a set of one member | `after(fall)`, `before(fall)` take the function item; every system made from a function is a member of an implicit set keyed by the function's type, which these use |
| `PlanError(pub String)` | an enum with data: `MissingResource { system, resource }`, `UnknownStage { stage }`, `UnknownConditionStage { stage }`, `DuplicateStage { stage }`, `PluginAddedTwice { plugin }`, `MissingDependency { plugin, dependency }`, `DependencyCycle { plugins }`, `DuplicateSystemName { plugin, name }`, `TwoProducers { first, second }`, `NoProducer { system }`, `ProducedLater { system, stage, producer, producer_stage }`, `OrderingCycle { systems }`, `TwoReplacements { replaced, first, second }`, `ReplacesNothing { system, replaced }`, `ReplacementCycle { systems }`, `ReplacementInOtherStage { system, replaced }`. `Display` gives the sentences it gave before; tests match variants |
| a handoff's stats were found by its type name | `Runner::handoff_stats_of::<T>()`; `HandoffStats::name` stays for display |

### Replacing a system

`ctx.add_system(stage, streaming_upload).replaces(naive_upload)` (el's usurpation, `replaces<T>()`) removes every system registered from `naive_upload` from the plan, in whichever plugin and whatever order the plugins were added, and is resolved once in `finish` (nothing to undo). It is global and by function type on purpose; use it for a strategy with one instance, not for a phase over many entities. Compared with el:

| el | here |
|---|---|
| ordering that named the replaced type is rerouted | the same: `after(old)`, `before(old)` and any set the old system was in now include the replacement |
| the replacement stands where it was registered | it stands where the replaced system stood (the first of them, for a replacement of several), whichever plugin was added first: the reference order, which the conflicts of every other system are oriented by, does not move (ecs.md section 41) |
| set membership and run condition of the replaced system are lost | they pass to the replacement; a run condition of its own is kept and both must hold. The replaced system's own `before_set` and `after_set` do not pass |
| two replacements of one type: whichever the hash map keeps | `PlanError::TwoReplacements` |
| chains `A` replaces `B`, `B` replaces `C` collapse onto `A`; a ring is guarded | the same; a ring is `PlanError::ReplacementCycle` |
| a type nobody registered: ignored | `PlanError::ReplacesNothing` |
| (not checked) | `PlanError::ReplacementInOtherStage`: the ordering that named the old system only exists inside its stage |
| lambdas are distinct types, so useless as targets | only a function item can be named; a closure cannot be replaced |

A handoff the replaced system produced is simply no longer produced unless the replacement produces it (a consumer left without a producer is `NoProducer`).

Kept as they are, on purpose:

| Where | Why |
|---|---|
| System names (`ErasedSystem::name`, `NodeDesc.name`, `ClosureSystem.name`, `SystemBuilder::named`, `Runner::order -> Vec<&str>`, `system_name`) | display strings; the rule is that the name comes from the function and `named` is the exception. Optionally `Runner::order` could return a typed id later |
| `Condition` and `Resources::read::<T>()`, resource, component and channel keys, thread names `pz-sched-{i}` | typed by `TypeId` or a format string for display; nothing to fix |
| raw `u32` ids in `ClosureSystem` access | a form for generated systems in tests and benchmarks (`tests/support/synthetic.rs`) |

Not done: a warning at `finish` for a set with users on one side only (a legal case when the other plugin is optional), and an error for `after(f)` or `before(f)` naming a function nobody registered (the same optional-plugin reason). Stage numbers inside `PlanError::ProducedLater` are positions in the app's stage list, not `Stage::index` values.

## Mods and the vanilla order (2026-11-07, owner decision)

The relative order of two vanilla systems depends on the vanilla systems alone: adding a mod can add constraints that involve mod systems and can never reorder one vanilla system against another. "Mod system" is a system registered by a plugin added after `App::begin_mods()`; vanilla is everything the host added before. (A call, not a marker on the plugin, so the boundary is the host's build order and a plugin cannot claim to be vanilla.)

| Step | What happens in `finish` |
|---|---|
| 1 | the vanilla systems of each stage are planned alone, with the reference order as before, and each gets its slot in that order |
| 2 | a replacement takes the slot of the system it replaces (the earliest, for several; a chain takes the vanilla root's), as `replaces` already stood it in place |
| 3 | the whole stage is ordered with the explicit edges plus a chain from each slot to the next, so conflicts among vanilla systems are oriented as without the mods; a mod system falls where its edges and conflicts put it, and one without edges goes after all the vanilla systems of the stage |
| 4 | if the chain and the mods' edges make a ring that the explicit edges alone do not, `PlanError::ModReordersVanilla { system, first, second }`: the mod system on the way and the two vanilla systems, in their vanilla order, whose order it would reverse. A ring in the explicit edges alone is still `OrderingCycle` |

An app without mod systems skips steps 1 to 3 and plans as before. `NodeDesc` gained `is_mod` and `vanilla_slot` for this (planner input, set by `finish`; hand-made descriptions use `false` and `None`). Registry: D035; tests: `tests/scheduler.rs` (`a_mod_*`) and `apps/sim-determinism/tests/mods.rs`.

## Not in the crate

A world type, events, states, history, change tracking, hierarchy, relationships, a registration rule, disjointness by filter, `InMut`/`InTake`/`InAll`, dependency counters instead of waves, batched kernel fusion. See `README.md`.
