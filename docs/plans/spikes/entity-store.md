# Spike 2.4: Entity store (`hecs`)

Role: implementer. Date: 2026-11-03. Roadmap step 2.4 in [roadmap](../roadmap.md).

Code: `spikes/entity-store/` (standalone Cargo project with its own `[workspace]`, not in the main workspace;
`hecs` 0.11.2 and `rayon` 1.12 only; `cargo xtask check-deps` and `check-tree` still pass). Raw outputs:
`.local/spikes/entity-store/` (not in the repository): `final-*.txt` are the tables below, `final-*.quiet` the
quiet-machine records, `bench-run1..4` are earlier runs kept for comparison. No game material is involved:
every number comes from a synthetic world.

    cd spikes/entity-store
    cargo build --release
    ./target/release/entity-store-spike checks        # design questions, prints verdict and evidence
    ./target/release/entity-store-spike bench         # all timed groups (a..i); `bench bh` runs groups b and h

## Verdict

`hecs` handles this workload with a large margin, and the facade shape works. Nothing the project needs is
missing. Three things need a decision or a rule, none of them a blocker: runtime borrow conflicts panic (rules
below), there is no built-in change tracking (use the explicit `DirtySet`), and a handle's raw bits do not fit
a Lua number (use userdata, not a number). At a 10 Hz tick (100 ms budget) the whole synthetic zombie update is
0.3 ms sequential and 0.06 ms on 8 threads. The synthetic kernel is much lighter than real zombie logic, so
the table that matters for planning is the per-operation cost, not the totals.

## Setup

- Machine: AMD Ryzen 9 9950X3D 16-Core Processor, 16 cores, 32 logical (`/proc/cpuinfo`), cpufreq governor
  `powersave`. Linux 7.2.8, `cargo 1.101.0-nightly (2026-09-29)`, edition 2024. Release profile: thin LTO,
  `codegen-units = 1`.
- Quiet-machine check (step 5 of the task): `pgrep` for the dedicated server found no process at 02:59:01 and
  again at 03:02:07 before the timed runs. The check passed, but another agent started the stock server
  repeatedly while I worked (03:03:31, 03:04:36, 03:07:19 and others). Runs 1 to 4 overlapped a server for part
  of their time and were discarded for the tables below. The tables come from reruns with `spikes/entity-store/run-quiet.sh`: a
  1-second sampler logged the server process count during each run, and a run is kept only when every sample is
  zero. Kept runs: group a,c,d,e,f,g 03:09:14 to 03:09:21; group b 03:08:02 to 03:08:30; group h 03:08:30 to
  03:09:04; group i 03:09:04 to 03:09:07; every sample 0 servers. Load average during the kept runs was 8.4 to
  12.8, which includes the benchmark's own threads and the usual desktop applications (browser, chat); the CPU
  was about 82% idle before the runs. This is not a lab-grade quiet machine; treat differences under about 10%
  as noise (the spread columns show run-to-run variation, 15 runs per row, 7 for the cold group).
- Method: every row is the median over 15 runs of the mean per-tick time of a run (a fresh world each run, 5
  untimed warm-up ticks, then 200 to 2000 ticks; fewer for heavy kernels and the 50k world). Min and max of the
  run means are in the raw files. Table (b2) uses 7 runs of 30 ticks, one tick per 20 ms, each tick timed alone.
- World: 5,000 zombies plus 300 others (20 players, 100 animals, 100 vehicles holding seat ids, 80 ground
  items). Components: `Position`, `Velocity`, `Health`, `ZombieState` (enum), `Target(Option<Entity>)`, kind
  markers, four toggled tags (`Crawling`, `Stunned`, `OnFire`, `Attacking`), `Dirty`. Zombies spawn through typed
  bundle structs. "5 layouts" means five archetypes; "tag combinations" is a world where zombies carry random
  combinations of the four tags (20 archetypes). A 50,000-zombie world checks scaling.
- Kernels: light = `p += v * dt`. Heavy = a synthetic "think" step (24-iteration arithmetic loop, a state
  switch, steering), 55 ns per zombie measured. It stands in for real update cost; it is not derived from any
  game behaviour.

## Results

All times are per tick unless noted. "5k" is the 5,300-entity world.

### (a) Sequential iteration

| case | 5k, 5 layouts | 5k, 20 layouts | 50k |
|---|---:|---:|---:|
| light, `query_mut` | 2.57 us | 2.63 us | 25.6 us |
| light, `query` (runtime borrow) | 2.16 us | 2.46 us | 21.3 us |
| light, `PreparedQuery` | 2.57 us | 2.60 us | 25.7 us |
| heavy think | 278 us (56 ns/zombie) | 273 us | 2,781 us |
| reference: two plain `Vec`s, light | 1.63 us | | |

Reading: about 0.5 ns per entity for a streaming kernel, 1.5 times a plain-vector loop; tag fragmentation (20
layouts) costs 2 to 15%. The 0.4 us gap between `query` and `query_mut` repeats in every run; I did not
investigate it (probably per-call archetype matching), and it is below anything that matters.

### (b) Parallel batched iteration (rayon, `iter_batched`)

Median us per tick; speedup over sequential in brackets. Batch size 256 (5k) or 1024 (50k). The pool is
created once; each tick collects the batches into a `Vec` and runs `into_par_iter` inside `pool.install`.

| case | seq | 2 thr | 4 thr | 8 thr | 16 thr | 32 thr (all) |
|---|---:|---:|---:|---:|---:|---:|
| heavy 5k, 5 layouts | 275.5 | 161.2 (1.7x) | 88.4 (3.1x) | 63.2 (4.4x) | 67.1 (4.1x) | 166.1 (0.8x) |
| heavy 5k, 20 layouts | 276.3 | 161.2 (1.7x) | 101.6 (2.7x) | 64.5 (4.3x) | 67.1 (4.1x) | 112.0 (2.5x) |
| heavy 50k | 2,771 | 1,550 (1.8x) | 783 (3.5x) | 453 (6.1x) | 334 (8.3x) | 296 (9.4x) |
| light 5k, 5 layouts | 2.12 | 4.34 | 5.20 | 8.19 | 18.1 | 141.6 |
| light 5k, 20 layouts | 2.26 | 4.99 | 6.83 | 6.03 | 14.9 | 109.6 |
| light 50k | 21.7 | 12.8 (1.7x) | 16.6 | 10.6 (2.0x) | 22.0 | 60.5 |

Batch size sweep, heavy kernel, 8 threads (table b3):

| batch | 32 | 128 | 512 | 2048 | 8192 |
|---|---:|---:|---:|---:|---:|
| 5k world | 51.9 | 51.0 | 78.7 | 137.0 | 309.7 |
| 50k world | 424.8 | 411.1 | 429.7 | 493.6 | 564.4 |

Cold start (table b2): the same phase run once per 20 ms, so worker threads are asleep when it starts, as the
10 Hz server would run it.

| case | sequential | 4 thr | 8 thr | 32 thr |
|---|---:|---:|---:|---:|
| heavy 5k | 283 | 113 (2.5x) | 91 (3.1x) | 238 (0.8x) |
| light 5k | 5.6 | 30.6 | 47.4 | 216.5 |

Reading:

- Parallel batching pays for per-entity work of roughly 50 ns or more. The light kernel is faster
  sequentially at 5k entities on any thread count, and only 2 to 8 threads win at 50k.
- Best thread count at 5k is 8; more threads is slower (wake-up and synchronisation cost, and 32 logical cores
  are 16 SMT pairs over two chiplets). Use a small dedicated pool (about 8 on this machine, never "all
  logical cores") and size batches so there are at least 4 batches per thread: 128 to 256 here.
- Batches are cut per archetype. A batch size above the archetype's entity count gives one batch per
  archetype, so 8192 on a 5k world gives no parallelism at all. Tag fragmentation (20 layouts) costs nothing
  measurable at this size.
- Cold threads cost about 30 us extra on 8 threads (91 versus 63 us). Fine for heavy phases; do not
  parallelise phases under about 100 us of sequential work.
- The parallel phase must collect its batches (`Vec<Batch>`) while it holds the query borrow; `Batch` is
  `Send`. No `unsafe` was needed in the spike.

### (c) Tag toggling churn

Each tick every zombie is visited by a decision query (`Entity` plus `Satisfies<&Tag>` for the four tags), a
deterministic hash picks the fraction to toggle (one random tag each, add if absent, remove if present), and
the changes are applied. "Deferred" records into a `CommandBuffer` while the query borrow is alive and applies
at the phase boundary. "Inline" collects decisions into a `Vec` and calls `insert_one`/`remove_one` directly
between phases. "Bits" keeps the four tags as bits of one `TagBits` component and flips them in place.
Net cost is the row minus the 0% row (the decision pass, about 7 us).

| toggled per tick | deferred | inline | bits in place | deferred net per toggle | inline net | bits net |
|---|---:|---:|---:|---:|---:|---:|
| 0% (decision only) | 7.2 us | 7.0 us | 6.9 us | | | |
| 5% (250) | 52.1 us | 31.5 us | 9.3 us | 180 ns | 98 ns | 9 ns |
| 20% (1,000) | 173.6 us | 105.3 us | 17.3 us | 166 ns | 98 ns | 10 ns |

After 100 ticks of churn the world holds 20 layouts (16 tag combinations of zombies plus 4 other kinds).
A structural toggle moves the entity's whole row to another archetype, which costs a copy of about 40 bytes
and two bookkeeping updates; a command buffer adds a type-erased record and a replay on top, about 1.8 times
the inline cost. Both are far below the tick budget (0.2 ms of 100 ms at 20% churn).

### (d) Spawn and despawn churn (2% per tick: 100 zombies out, 100 in, of 5,000)

| case | us per tick | net of selection (7.5 us) |
|---|---:|---:|
| deferred: `Commands` spawn and despawn, applied at the boundary | 18.7 | 11.2 us (112 ns per pair) |
| inline: despawn then spawn between phases | 13.1 | 5.5 us (55 ns per pair) |
| inline: despawn, then `spawn_batch` | 12.6 | 5.1 us (51 ns per pair) |

### (e) Random access by handle (100,000 lookups)

The access pattern of a Lua binding: one component lookup per method call, by handle, in no useful order.

| case | 5k world | 50k world |
|---|---:|---:|
| facade `get_mut::<Health>` (`&mut` store, no runtime borrow) | 6.6 ns | 7.9 ns |
| same, handles sorted by slot | 5.9 ns | 5.8 ns |
| facade `get::<Health>` (runtime borrow guard) | 10.8 ns | 10.9 ns |
| raw `World::get::<&mut Health>` | 10.3 ns | 10.7 ns |
| `u64` -> `EntityId::from_raw` -> `get_mut` (the Lua call path) | 6.6 ns | 7.9 ns |
| `EntityRef`, three component reads per handle | 29.8 ns | 31.0 ns |
| stale handle (reports `Stale`) | 0.35 ns | |
| reference: `Vec<Health>` indexed by slot (loads overlap, so this is a throughput figure) | 0.42 ns | 0.52 ns |

A binding that takes `&mut Entities` and returns plain values is the cheap path (about 7 ns). Handing out
`Ref`/`RefMut` guards costs about 4 ns more and creates the panic risk below. Lookup cost is a rounding error
next to the Lua call itself (not measured here).

### (f) Generational handle round trip

`EntityId::to_raw` / `from_raw` (wrapping `Entity::to_bits` / `from_bits`) is a bit move: 0.16 ns per round
trip, indistinguishable from nothing. The proof that stale handles are detected is in the design questions
(F1, F2) below.

### (g) Change reporting, 5% of the world changes per tick

| case | us per tick | added over the change step alone |
|---|---:|---:|
| no reporting (change step only) | 9.2 | |
| `DirtySet` (per-slot generation plus list), mark during the change, drain at send | 10.4 | +1.3 us |
| flag bit in a component, scan all entities at send | 12.6 | +3.5 us |
| `hecs::ChangeTracker<Position>` (hidden copy, compare each tick) | 16.9 | +7.7 us |
| `Dirty` marker component added and removed through `Commands` | 70.3 | +61 us (two structural moves per dirty entity) |

## Design questions

Each answer is demonstrated by `entity-store-spike checks` (output in `.local/spikes/entity-store/final-checks.txt`);
compile-time claims were checked in a scratch crate and quote the compiler.

| # | Question | Answer | Evidence |
|---|---|---|---|
| Q1 | Can a query borrow be held while a command buffer records changes? | Yes | 2,448 tag additions recorded inside a live `query` loop, applied after it. `CommandBuffer` is independent of the world. Applying it (`run_on(&mut world)`) while the query is alive does not compile: `E0502 cannot borrow world as mutable because it is also borrowed as immutable`. That is the phase-boundary rule enforced by the compiler. |
| Q1b | Can a phase get the id of an entity it is spawning (for a relationship component)? | Yes, with a shared query | `World::reserve_entity(&self)` hands out an id; `CommandBuffer::insert(id, bundle)` fills it at apply time. The reserved entity is invisible to queries until applied (80 ground items before, 81 after). Under `query_mut` it does not compile (`E0502`, `&mut` held), so reserve ids before the loop there. |
| Q2 | How do runtime borrow conflicts show up? | Panic, not `Result` | Caught messages: `Position already borrowed` (two `&mut Position` queries; a `get` guard then a `&mut` query; reading another entity's `Position` while iterating `&mut Position`), `Health already borrowed` (`get::<&mut>` twice). Missing component and stale entity are `Result`s (`Missing`, `Stale`). A panic in the server is a bug (conventions). |
| Q2b | How do phase functions avoid it? | By type, using `&mut` | Phase functions take `&mut Entities` and use `query_mut`, `get_mut`: two such borrows fail to compile (`E0499 cannot borrow world as mutable more than once`). Shared `query`/`get` guards only in read-only or parallel phases whose component sets are disjoint by construction. Never hold a guard across another access. Copy any other entity's data out before the loop. |
| Q3 | Can two disjoint queries run on different threads over the same world? | Yes | `&Entities` is `Sync`; `&mut Position` and `&mut Health` queries ran on two scoped threads over 50,300 entities with no panic. Borrow flags are per component column per archetype. |
| Q3b | Does an overlapping access wait? | No, it panics | With one thread holding `&mut Position`, a second thread's `&Position` query got `Position already borrowed uniquely` immediately. The failure is timing-dependent, so parallel phases must declare disjoint components by construction, and only one parallel phase runs at a time. |
| Q4 | Does `hecs` track which components were written? | No | A write through `&mut` leaves no trace. 0.11 ships `hecs::ChangeTracker<T>`, an opt-in helper: it stores a hidden copy `Previous<T>` of every tracked component and compares on each `track` call (saw 5,300 added, then exactly 100 changed after 100 real writes; a same-value write is not reported). It needs `Clone + PartialEq`, doubles that component's memory and costs +7.7 us here (table g). |
| Q4b | What does an explicit dirty convention cost? | `DirtySet` +1.3 us, in-component flag +3.5 us, `Dirty` marker via commands +61 us | See table (g). The marker-component form is about 50 times worse than the set, because each mark and each clear moves the entity to another archetype. |
| F1 | Is a stale handle detected after despawn, never silently reused? | Yes | Slot 0 was reused: old handle generation 1, new generation 2. Old handle: `contains` false, `get` returns `Stale`; `from_raw(to_raw)` returned the same id and it is still stale. Deferred commands recorded against the old handle (insert `Health`, despawn) were dropped on apply: the new occupant kept its data and gained no `Health`. `from_raw(0)` and a zero generation are rejected. |
| F2 | Can a generation come back? | Yes, after 2^32 - 1 reuses of one slot | Forced with `spawn_at` at generation `u32::MAX`: the next occupant of the slot got generation 1, and a handle issued long before became valid again. At 10 reuses per second of one slot (the free list is last in, first out, so a hot slot is reused first) this takes about 13.6 years. A documented limit, not a risk. |
| F3 | Does a tag toggle change the handle? | No | Churn tables (c): handles stay valid across archetype moves; commands addressed by id keep working. Only despawn bumps the generation. |
| D1 | Does `DirtySet` survive slot reuse? | Yes | Marked `a` twice (listed once), despawned it, spawned `b` in the same slot, marked `b`: `take_live` returned only `b`. The per-slot stored generation is why a bit-per-slot set would be wrong. |
| E1 | Event queue visibility | Previous phase only | An event sent this phase is invisible until `advance`; then only earlier events are readable. |

## Facade sketch: `pz-entities`

What the spike implements in `spikes/entity-store/src/facade.rs` (about 330 lines, all of it exercised by the
checks or benchmarks), as signatures. The real crate adds the extras listed after the code.

```rust
/// Opaque generational handle. Never zero; `to_raw` is the Lua and wire form.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntityId(/* NonZeroU64: generation << 32 | slot */);
impl EntityId {
    pub fn to_raw(self) -> u64;
    pub fn from_raw(raw: u64) -> Option<Self>;          // None for 0 or generation 0
}

pub enum AccessError { Stale, Missing }                 // stale handle / component absent

pub trait Component: Send + Sync + 'static {}           // blanket impl
pub trait Tag: Component + Default {}                   // zero-size marker, blanket impl
pub trait Bundle { type Parts; fn into_parts(self) -> Self::Parts; }   // typed spawn sets

pub struct Entities { /* backend world */ }
impl Entities {
    pub fn new() -> Self;
    pub fn len(&self) -> u32;
    pub fn spawn<B: Bundle>(&mut self, b: B) -> EntityId;
    pub fn despawn(&mut self, id: EntityId) -> Result<(), AccessError>;
    pub fn contains(&self, id: EntityId) -> bool;

    // single-entity access (the Lua path): `&mut` form has no runtime borrow
    pub fn get_mut<T: Component>(&mut self, id: EntityId) -> Result<&mut T, AccessError>;
    pub fn get<T: Component>(&self, id: EntityId) -> Result<Ref<'_, T>, AccessError>;   // may panic on conflict
    pub fn has_tag<T: Tag>(&self, id: EntityId) -> bool;
    pub fn add_tag<T: Tag>(&mut self, id: EntityId) -> Result<(), AccessError>;         // between phases only
    pub fn remove_tag<T: Tag>(&mut self, id: EntityId) -> Result<bool, AccessError>;

    // typed queries; `Q` is the backend query language (re-exported With, Satisfies)
    pub fn query<Q: Query>(&self) -> QueryBorrow<'_, Q>;     // shared; runtime-checked; iter_batched for rayon
    pub fn query_mut<Q: Query>(&mut self) -> QueryMut<'_, Q>;// exclusive; conflicts are compile errors

    // deferred changes
    pub fn reserve(&self) -> EntityId;                       // id for a deferred spawn
    pub fn apply(&mut self, commands: &mut Commands);        // phase boundary only
}

pub struct Commands { /* recorded changes */ }
impl Commands {
    pub fn new() -> Self;
    pub fn spawn<B: Bundle>(&mut self, b: B);
    pub fn spawn_reserved<B: Bundle>(&mut self, id: EntityId, b: B);
    pub fn despawn(&mut self, id: EntityId);
    pub fn insert<C: Component>(&mut self, id: EntityId, c: C);
    pub fn remove<C: Component>(&mut self, id: EntityId);
    pub fn add_tag<T: Tag>(&mut self, id: EntityId);
    pub fn remove_tag<T: Tag>(&mut self, id: EntityId);      // commands on a stale id are dropped on apply
}

pub struct EventQueue<E> { /* front, back */ }
impl<E> EventQueue<E> {
    pub fn send(&mut self, e: E);                            // visible next phase
    pub fn iter(&self) -> impl Iterator<Item = &E>;
    pub fn advance(&mut self);                               // at a phase boundary
}

pub struct DirtySet { /* per-slot generation + list */ }     // one per entity kind, owned by pz-sim
impl DirtySet {
    pub fn mark(&mut self, id: EntityId);                    // O(1), deduped, no archetype move
    pub fn take_live(&mut self, e: &Entities) -> Vec<EntityId>; // send time: drains, drops despawned
}
```

Conventions the sketch implies (to move into `docs/design/architecture.md` when the crate is written):

- A phase is `fn(&mut Entities, &mut Commands, &mut EventQueue<..>, &mut DirtySet, ..)`. Structural changes are
  recorded in `Commands` and applied by `pz-sim` between phases; `EventQueue::advance` runs at the same
  boundary. Immediate `add_tag`/`despawn` are for code that runs between phases (Lua callbacks after the sync
  point, setup).
- The sim's only call sites of the backend are `pz-entities` plus the query type parameters. Queries leak the
  backend's query language (`&T`, `&mut T`, tuples, `With`, `Satisfies`). That is acceptable: a custom backend
  would have to accept the same query forms, and the facade re-exports those type names from one module.
- Replicated state changes only through methods that call `DirtySet::mark`. Parallel phases collect marks in a
  per-worker `Vec<EntityId>` and the join step feeds them to `mark` (a `DirtySet` needs `&mut`).
- Lua handle = `EntityId` plus a kind tag. See the first risk below for its representation.
- Additions for the real crate, not built here: an `EntityKind` tag stored as a component and checked by every
  binding; `par_for_each_batched` helper that owns the rayon pool, the batch size rule and the `Vec<Batch>`
  collect; sealing `Bundle::Parts` so no `hecs` type is nameable; optional `hecs` `macros` feature for
  `#[derive(Bundle)]` (it pulls `syn`/`quote`; the spike used hand-written bundle structs instead).

## Risks and recommendations

1. **A handle does not fit a Lua number.** The raw bits are `generation << 32 | slot`; Lua 5.1 numbers are
   `f64` with 53 exact bits, so bits are lost once a slot's generation reaches 2^21 (about 2 million reuses of
   one slot). Expose handles to Lua as userdata (or a table holding slot and generation), never as a number.
   Not tested with `mlua` here. Wire formats are separate.
2. **Runtime borrow panics.** A panic that depends on thread timing is possible only in shared-query code.
   Rule: sim phases use `&mut Entities`; shared queries only in parallel phases that name disjoint component
   sets; code review item. Consider a debug-build check that two parallel phases never overlap.
3. **No change tracking.** Use the explicit `DirtySet` per entity kind (+1.3 us per 5% churn here) and keep
   the "replicated writes go through methods that mark" rule from conventions. Do not use `Dirty` marker
   components (50 times worse) or `ChangeTracker` for replication (copies the component, wrong shape).
4. **Tag design.** Marker components cost about 100 ns per toggle inline (180 ns through the command buffer)
   and fragment storage into up to 2^n archetypes per kind. For tags toggled on thousands of entities per tick
   this is still tiny; but if a tag is part of nearly every hot query, prefer a bit in one component (10 ns).
   Decide per tag by whether queries want to filter on it (marker) or the code reads it inside a loop (bit).
5. **Deferred mode is 1.7 to 2 times slower than inline** for structural changes. Cost is negligible at this
   scale; the benefit is the safety rule (Q1). Keep it as the default inside phases.
6. **Parallelism is a tuning question, not a default.** Gain only with at least about 50 ns of work per entity
   and with a pool of about 8 threads, not all logical cores. Re-measure with real kernels.
7. **Generation wrap** (F2): 2^32 - 1 reuses of one slot. Document; no action.
8. **Dependencies**: `hecs` MIT or Apache-2.0 (brings `spin` MIT, `hashbrown` and `foldhash`); `rayon` MIT or
   Apache-2.0 (`crossbeam-*`, `either`). Licences checked from the crates' manifests. `hecs` is declared
   actively developed and `no_std` capable; its `Cargo.toml` says minimum Rust 1.81.
9. **Backend swap later** (architecture row "Custom storage backend"): the sketch keeps `get_mut`, tags,
   commands, events and dirty sets backend-free. Queries and `Bundle::Parts` are the two leaks.

## Honest limits

- The workload is synthetic. The heavy kernel is arithmetic on three components at 55 ns per entity, with no
  cross-entity reads, no pathing, no perception, no Lua. Real zombie logic reads other entities and the world
  grid; its cost and memory pattern are not represented. Memory behaviour at 5,300 entities is L2-resident
  (about 300 KB), so cache effects are understated; the 50,000-entity runs are the only hint.
- Parallel scaling numbers depend on this machine (32 logical cores over two chiplets, `powersave` governor)
  and on whatever else was running; the machine was not lab quiet (see Setup). Differences under about 10%
  are noise. The 32-thread results look poor and I did not determine why (SMT sharing, wake-up cost and
  cross-chiplet traffic are the candidates).
- The Lua side is a `u64` round trip only. No `mlua` binding was built, so the per-call cost of a real Lua
  method (userdata creation, stack handling) is unmeasured.
- Single-writer only: one simulation thread plus rayon workers inside phases, as the architecture says. No
  test of structural changes from several threads (not supported by `hecs` except `reserve_entity`).
- Not measured: serialisation (`hecs` has `row-serialize`/`column-serialize` features, relevant to saves),
  memory per entity, world with many more component types, or archetype counts above 20.
- Generation wrap was forced with `spawn_at`, not reached by real churn.

## Open follow-ups

1. Build the `pz-entities` crate from this sketch when step 3.1 starts; port the checks into tests there (they
   assert behaviour, not numbers).
2. Re-run (b) and (c) with a real zombie phase once specs exist (step 5.4).
3. Check the Lua handle as userdata in `pz-lua` (step 6.1), including the cost of creating one per call.
4. Look at `hecs` serialization against the save format work (step 9.1).

## The real crate and its benchmark (2026-11-03, implementer, Track C)

Roadmap: M2 foundation (`pz-entities` and the `pz-sim` tick skeleton). No game rules are involved; every number comes
from invented data.

Code: `crates/entities/` (`pz-entities`, `hecs` pinned with `=0.11.2`, the only crate that names it) and
`crates/sim/` (`pz-sim`). Tests: `crates/entities/tests/` (23 behaviour tests: handle staleness and slot reuse, wrong
kind, deferred spawn visible only after `apply`, commands against a despawned entity dropped, `DirtySet` dedup and
drain, parallel marks merged in worker order) and `crates/sim/tests/ticks.rs` (9 tests: phase order, boundaries,
hooks, same seed gives the same world after N ticks with four threads, different seeds differ). Benchmark:
`cargo run --release -p pz-entities --example entities_bench` (`-- core` or `-- loaded` for one part). Raw outputs:
`.local/spikes/entities-bench/` (not in the repository).

### How the real facade differs from the sketch above

- `EntityId` is `hecs::Entity` re-exported under our name, not a newtype. Reason: queries can then yield ids directly
  (`query::<(EntityId, &T)>`) with no conversion at every call site, and `to_raw`/`from_raw` became the free
  functions `id_to_raw`/`id_from_raw`. A later backend swap would have to replace this one alias.
- `Handle` (id plus `EntityKind`) is what Lua userdata holds. `Entities::resolve(handle)` returns `Stale` or
  `WrongKind`. Every entity carries a private kind tag plus a zero-size marker type (`ZombieKind` and so on), so a
  query can filter by kind for free and a handle can be checked against the entity's real kind. Six kinds so far
  (player, zombie, animal, vehicle, ground item, world object); finer classes are components.
- `spawn::<Kind, _>((component, ...))` takes a plain tuple (up to 13 components). The sealed `Bundle` trait hides
  the backend's bundle type, so `Bundle::Parts` no longer leaks.
- `DirtySet` ignores a mark for an older occupant of a slot than one already marked. The sketch could list an
  entity twice when a late mark of a despawned occupant arrived between two marks of its successor. Per-kind sets are
  `DirtySets`; parallel workers fill `WorkerMarks` (handles, so the kind is known) and `merge_worker_marks` feeds the
  sets in worker order.
- Not built: the rayon batch helper. `pz-entities` has no `rayon` dependency; the tests use scoped threads. Decide
  with the first real parallel phase.

### Benchmark setup

- Machine: AMD Ryzen 9 9950X3D, 32 logical cores, cpufreq governor `powersave`, Linux 7.2.8, cargo
  1.101.0-nightly, release profile (thin LTO, `codegen-units = 1`). Single-threaded except the join-step row.
- World: 90% zombies (components `Position`, `Velocity`, `Health`, `Mood`, `Target`; one in 16 also has a `Crawling`
  tag, so two zombie layouts), vehicles (`Position`, `Seats`, `Health`) and ground items (`Position`, `ItemStack`):
  five layouts in all. Each row is the median of the repeats (21 at 100,000 entities, 15 at 1,000,000 in the last
  runs; 11 and 7 in the table below) after one untimed warm-up; min and max beside it. Spawn rows build a fresh store each
  repeat. Lookups use 100,000 handles picked at random.
- Quiet-machine conditions. The machine is shared with other agents that start the stock dedicated server on and off,
  and the desktop is never idle. The table is from a run that started and ended with no server process (checked by
  the benchmark itself and by a 1-second sampler, `run-quiet.sh`, which only keeps a run with no server in any
  sample) at 20:08:34 to 20:08:36, load average 10.1 (1 minute) on 32 logical cores, 11 repeats at 100,000 and 7 at
  1,000,000. The loaded-area table is from a run at 21:13:33 with zero servers at its start and a load average of
  17.6; one server had started again by its end. Three later core runs (repeats 21 and 15) overlapped one or two
  servers: spawn, despawn and streaming queries agreed with the quiet run within about 15%, but random lookups and
  first marks were 1.1 to 2.7 times slower in individual runs (worst: `resolve` then `get_mut` at 1,000,000
  entities, 22 ns quiet against 30 to 60 ns), which is cache contention. Waiting for a quiet window took more than
  30 minutes in total because a server was running nearly all the time. Treat streaming and spawn differences
  under about 15% as noise, and lookup numbers as best case.
  The tag-filter row below is from one of the overlapped runs (the quiet run's row divided by the wrong count);
  the three overlapped runs gave 0.38 to 0.39 ns.

### Results: core operations (ns per entity or lookup; median, min to max)

| operation | 100,000 entities | 1,000,000 entities |
|---|---:|---:|
| spawn, direct (mixed layouts) | 49.5 (47.6 to 54.7) | 42.1 (41.5 to 44.1) |
| spawn, deferred (record, then apply) | 139 (126 to 153) | 119 (117 to 123) |
| despawn, direct | 17.6 (16.5 to 27.2) | 18.3 (16.9 to 19.4) |
| `query_mut` `(&mut Position, &Velocity)`, per matching entity | 0.40 (0.40 to 0.54) | 0.42 (0.41 to 0.42) |
| `query` `(&Position, &Health)`, shared | 0.41 (0.41 to 0.42) | 0.42 (0.42 to 0.43) |
| `ids_of_kind::<ZombieKind>()` into a `Vec` | 0.44 (0.43 to 0.48) | 0.49 (0.48 to 0.50) |
| `query With<&Position, &Crawling>` (tag filter) | 0.38 | 0.38 to 0.39 |
| `resolve(handle)`, random | 11.7 (11.4 to 19.4) | 15.4 (15.3 to 33.4) |
| `get_mut::<Position>(id)`, random | 9.7 (9.7 to 12.2) | 11.3 (11.2 to 11.8) |
| `resolve` then `get_mut` (the Lua call path) | 18.6 (18.4 to 20.1) | 22.5 (22.4 to 22.5) |
| `DirtySets::mark`, first mark (5% of entities) | 4.7 (4.6 to 5.8) | 5.0 (5.0 to 5.1) |
| `DirtySets::mark`, repeat mark | 1.2 (1.1 to 1.3) | 1.4 (1.4 to 1.4) |
| `take_live`, every entity marked | 1.4 (1.4 to 1.7) | 1.4 (1.4 to 1.4) |
| `merge_worker_marks`, every entity (4 threads fill, one joins) | 2.1 (2.0 to 7.6) | 2.0 (1.9 to 2.0) |

Reading:

- Streaming queries cost about 0.4 ns per entity at 1,000,000 entities, the same as at 100,000 and as the spike's
  0.5 ns: the store scales linearly and the memory pattern is sequential. A million-entity pass is 0.4 ms of a 100 ms
  tick.
- Spawning costs about 45 ns direct and about 120 to 140 ns deferred (2.5 to 3 times, more than the spike's 1.7 to
  2 times because the buffer stores a type-erased record of five components). Spawning 100,000 zombies is 5 ms
  direct. Despawn is 18 ns.
- A lookup by handle costs 10 to 11 ns for `get_mut` and about 19 to 22 ns with the kind check (`resolve`) in front.
  The spike measured 7 to 8 ns on 5,000 to 50,000 entities; the extra here is cache misses on random access in a
  bigger world, plus about 8 to 11 ns for `resolve`, which reads the kind through a run-time borrow guard. If the
  Lua call path turns out hot, a `resolve_and_get_mut` that checks the kind and fetches the component in one
  lookup is the first thing to try. A Lua call costs far more than this (unmeasured).
- A dirty mark is 5 ns the first time and 1.2 to 1.4 ns for a repeat; draining is 1.4 ns per entry; the parallel
  join step is 2 ns per mark. Marking 5% of 1,000,000 entities (50,000) is 0.25 ms. This is consistent with the
  spike's 1.3 us per 5% churn at 5,300 entities.
- The tag filter query is as fast as an untagged one: the store skips archetypes that lack the tag.

### Results: the loaded area (50,000 squares, 1 to 5 objects each, 150,035 objects in all)

Two ways to hold the same objects, each in a fresh process (9 per variant) so that memory is read from an empty
heap. Both keep the ordered object list per square as one flat list with per-square start offsets.
**Packed**: an 8-byte record (sprite id 4 bytes, health 2, material 1, owner 1) in the list itself. **Entity**: one
entity per object (position of three `i32`, sprite id, and the same three small fields as components), the list holds
the 8-byte entity ids. "Scan by list" walks the squares in order and reads two fields per object (what a draw or
save pass over the lists does); "scan by query" is a plain query over the sprite and state components (what a
system that does not care about squares does, only possible for entities); "random read" reads the sprite of every
object on 20,000 random squares (what Lua's `getObjects()` or a click does).

| variant | build (ms) | memory per object | scan by list (ns / object) | scan by query (ns / object) | random square read (ns / object) |
|---|---:|---:|---:|---:|---:|
| packed | 0.5 (0.5 to 0.6) | 10.8 bytes (10.7 to 10.9) | 1.71 | not possible | 2.24 |
| entity | 6.0 (5.7 to 6.5) | 53.1 bytes (52.7 to 59.0) | 19.3 | 0.37 | 19.5 |

Memory is the growth of resident memory around the build (list included, allocator overhead included). A first
run with 5 processes per variant at load average 10 gave 11.1 and 58.2 bytes, 1.73 and 19.8 ns for the list scan,
2.31 and 18.9 ns for random reads, and 0.5 and 5.7 ms to build.

What it says for the later `pz-world` decision:

- An entity costs about 5 times the memory of a packed record (53 against 11 bytes), about 40 ns to create against 3
  ns, and about 11 times as much to walk through the square lists (19 against 1.7 ns), because each object is a
  random lookup with two run-time borrow guards. Reading sequentially by query is cheaper than either
  (0.37 ns), so passes that do not need square order (lighting sources, growth, fire) are not penalised by
  entities.
- In absolute terms the loaded area is small either way: 150,000 objects are 1.6 MB packed and 8 MB as entities,
  and a full walk of every list is 0.26 ms packed and 2.9 ms as entities (3% of a 100 ms tick, and a render pass
  walks only the visible squares). The tier rule in the architecture ("big bases must stay cheap") matters more for
  saves, network and Lua handle counts than for loaded-area memory; this benchmark does not measure those. Numbers for a
  1,000,000-object base scale linearly: about 11 MB packed against 53 MB as entities.
- Not measured: promotion cost from packed to entity (it is one spawn, about 45 ns, plus a list edit), mixed lists
  of both kinds, objects with many component types, and chunk load and save costs.

## Packed-store edit rate (2026-11-03, implementer, Track C)

Roadmap: M2 foundation, input for `pz-world`'s layout. Question from the architecture ("Updates to the packed store must
stay cheap"): is an edit of a square's ordered object list under about 100 ns with no allocation in the common case, and
which layout holds the lists best? No game rules; every number comes from invented data.

Code: the `edits` part of `crates/entities/examples/entities_bench.rs` (modules in `examples/entities_bench/`:
`edit_layouts.rs` the layouts, `edit_rate.rs` the workloads, `big_base.rs` the save-style pass; the counting allocator lives in the tooling crate
`pz-probe-kit`, module `counting_alloc`, so `pz-entities` itself has no `unsafe`). Run: `taskset -c 31 cargo run --release -p pz-entities --example entities_bench -- edits`
(about 20 s). It starts by checking every layout against a plain `Vec<Vec<Object>>` model on 60,000 random places,
removes and replacements, then times. Raw outputs: `.local/spikes/entities-bench/edits-final.txt` (core 19) and
`edits-core31.txt` (not in the repository).

### What is modelled

- **List element**: 12 bytes, sprite id `u32`, flags `u16`, 6 bytes of inert state. An entity reference is the same 12
  bytes with a flag bit set and the 64-bit entity id in the sprite and state bytes, so one list holds both.
- **Grid**: 224 x 224 = 50,176 squares (about 50,000) with 1 to 5 objects each (mean 3, about 150,500 objects), and
  704 x 704 = 495,616 squares (about ten times, 1.49 million objects). Squares are numbered chunk-major, 64 squares per
  chunk; every edit sets one bit in a per-chunk dirty bitset, inside the timed code.
- **Layouts for the square list**: (a) `Vec<Object>` per square; (b) inline array of 4 that spills to the heap, written
  twice: hand-written and safe (an enum of array-or-`Vec`, 56 bytes per square) and the `smallvec` crate
  (`SmallVec<[Object; 4]>`, 56 bytes, dev-dependency only, MIT OR Apache-2.0, already in the lockfile through wgpu);
  (c) one arena per chunk with a range per square (start `u32`, length `u16`, room size `u8`), room sizes growing by about
  1.5 times, a full range moving to the next room size and the old range going to an intrusive free list of its size
  (no separate free-list allocation, no per-edit `Vec`). Two arena variants: rooms from 2 (tight: 2, 3, 4, 6, 8, ...) and
  rooms from 4 (a square of up to four objects takes one more without moving). The arena grows 64 slots at a time and is
  trimmed after a bulk load.
- **Operations**, single thread, all random numbers drawn before the timer starts: place at the end, place at a random
  position, remove a random object (each one operation per square, so 50,176 and 495,616 operations per phase); steady
  churn (4 times per square: a place at a random position then a remove, alternating, population constant); a mixed
  stream of 4 operations per square, 90% walks of one square list (sum two fields per object), 5% random-position
  places and 5% removes, plus the same stream with every operation a walk as a baseline; promotion of 10,000 packed
  objects to entities (find a packed object near the drawn spot, spawn an entity from its fields, overwrite its list
  element with the entity id, keep the handle, mark the chunk), checked afterwards to leave one list element per handle,
  all alive. Each timed number is the median of 7 repeats on a freshly built store, after one warm-up repeat that also
  does the allocation counting (counting is off in the timed repeats, which pay one relaxed flag read per allocation).
- **Memory**: a fresh process per run (5 per layout): bytes requested from the allocator (exact) and growth of resident
  memory, per object, after the build and again after the steady churn.

### Conditions (honest)

Both runs below are **busy**. Two stock dedicated servers (other agents') ran during the whole 10 minutes of waiting for a
window (21:41 to 21:51) and during both runs; load average 16.4 to 18.0 on 32 logical cores, governor `powersave`, one
core pinned with `taskset`. The 1-second sampler saw a server in every sample. Within a run, min and max are close (the
pinned core is not shared with anything heavy), but across runs a few figures differ by 10 to 25%.
**The pinned core matters**: this CPU (Ryzen 9 9950X3D) has one chiplet with 96 MB L3 (cores 0 to 7 and 16 to 23: run
"core 19") and one with 32 MB (cores 8 to 15 and 24 to 31: run "core 31"). The ten-times grid is 37 to 45 MB of lists, so
it stays in cache on core 19 and does not on core 31. Core 31 is the pessimistic result and the one to plan with; core 19
shows the best case. A first 4-layout smoke run on core 31 at load 9 with one server (before the arena variants and the
spill-capacity fix) gave the same picture.

### Results: ns per operation, median (min to max), 7 repeats, core 31 (32 MB L3, busy)

| operation | Vec per square | inline 4 (hand) | inline 4 (smallvec) | arena, rooms from 2 | arena, rooms from 4 |
|---|---:|---:|---:|---:|---:|
| **50,176 squares** | | | | | |
| place at end | 13.7 (13.4 to 16.8) | 11.6 (11.2 to 12.2) | 10.1 (10.0 to 13.7) | 25.7 (24.5 to 27.1) | 17.0 (16.2 to 17.8) |
| place at random position | 18.4 (17.5 to 20.5) | 19.2 (18.8 to 20.1) | 20.0 (18.8 to 20.6) | 24.3 (23.4 to 24.7) | 21.3 (20.7 to 23.0) |
| remove random object | 13.8 (13.0 to 14.3) | 18.8 (18.5 to 22.1) | 17.5 (16.9 to 21.1) | 16.0 (15.2 to 19.3) | 15.6 (15.3 to 17.6) |
| steady churn (place + remove, per op) | 15.6 (14.8 to 17.6) | 19.5 (18.7 to 20.0) | 19.0 (18.5 to 20.2) | 18.9 (17.9 to 20.1) | 18.0 (17.6 to 18.6) |
| mixed 90% walks / 10% edits, per op | 12.6 (12.5 to 13.5) | 15.6 (14.6 to 15.8) | 14.9 (14.6 to 15.5) | 13.5 (13.1 to 14.1) | 13.5 (13.2 to 13.7) |
| walks only, same stream (baseline) | 10.6 | 13.2 | 13.2 | 11.3 | 11.6 |
| promote packed to entity (10,000) | 47.2 (45.5 to 56.9) | 53.2 (51.6 to 64.4) | 52.7 (51.4 to 61.7) | 44.9 (42.5 to 56.5) | 44.7 (43.2 to 46.6) |
| **495,616 squares (ten times)** | | | | | |
| place at end | 61.1 (57.9 to 67.8) | 31.4 (30.7 to 32.6) | 27.0 (26.1 to 29.4) | 65.1 (64.3 to 79.2) | 41.9 (36.4 to 47.5) |
| place at random position | 56.3 (55.2 to 59.7) | 48.4 (46.7 to 51.9) | 46.5 (44.4 to 50.0) | 59.0 (54.7 to 69.0) | 52.0 (42.1 to 58.6) |
| remove random object | 39.7 (38.1 to 44.5) | 46.1 (44.7 to 54.6) | 41.9 (40.0 to 43.7) | 43.0 (39.4 to 50.3) | 37.3 (33.7 to 44.3) |
| steady churn (place + remove, per op) | 44.4 (42.0 to 49.0) | 47.4 (47.0 to 58.2) | 45.4 (43.8 to 48.2) | 45.7 (44.7 to 54.9) | 39.1 (34.7 to 46.5) |
| mixed 90% walks / 10% edits, per op | 29.5 (27.2 to 43.3) | 33.7 (32.5 to 38.5) | 33.5 (32.4 to 37.5) | 27.0 (25.7 to 33.8) | 22.4 (21.6 to 28.4) |
| walks only, same stream (baseline) | 25.9 | 31.9 | 31.2 | 23.2 | 19.5 |
| promote packed to entity (10,000) | 181 (171 to 226) | 170 (165 to 226) | 172 (163 to 194) | 125 (111 to 189) | 101 (90 to 147) |

Same, ten-times grid on core 19 (96 MB L3, busy, best case): place at end 20.4 / 11.6 / 9.8 / 28.9 / 19.1; place at random
position 21.5 / 19.0 / 19.7 / 26.5 / 24.5; remove 14.9 / 18.4 / 17.5 / 17.5 / 18.7; churn 16.7 / 18.8 / 18.5 / 22.0 / 19.8;
mixed 13.4 / 14.7 / 14.7 / 15.1 / 15.5; promote 65 / 55 / 54 / 52 / 52 ns (columns in the table's order). The small grid
on core 19 agrees with core 31 within about 10%.

Operations per second follow from the medians: 1e9 divided by ns. A 20 ns edit is 50 million per second; 40 ns is 25
million. The loaded area never needs more than thousands of edits per second.

The "implied cost of one edit inside the mixed stream" printed by the benchmark (mixed time minus the walks priced at the
baseline walk cost, divided by the edit count) is 22 to 38 ns on the small grid and 30 to 58 ns on the large one, but its
min to max range is wide and went negative once; read the single-purpose rows instead.

### Results: allocations per operation (counting allocator, one untimed run, same on both grids)

| operation | Vec per square | inline 4 (hand) | inline 4 (smallvec) | arena, rooms from 2 | arena, rooms from 4 |
|---|---:|---:|---:|---:|---:|
| place at end | 0.327 | 0.205 | 0.205 | 0.033 | 0.028 |
| place at random position | 0.127 | 0.113 | 0.113 | 0.016 | 0.015 |
| remove random object | 0 | 0 | 0 | 0 | 0 |
| steady churn, per operation | 0.026 | 0.026 | 0.026 | 0.003 | 0.003 |
| mixed 90/10, per operation | 0.0024 | 0.0024 | 0.0024 | 0.0003 | 0.0003 |
| promote (spawn, handle list) | 0.0075 | 0.0075 | 0.0075 | 0.0075 | 0.0075 |

The place-at-end phase is the worst case for spills: it adds a third of an object to every square, and 20% of the
squares start at 5 objects. Removes never allocate in any layout (none shrinks). Promotion's 0.0075 per call is the entity
store growing its columns, the same for every layout.

### Results: memory per object (bytes, median of 5 fresh processes; 1.49 million objects, the small grid agrees within 0.5)

| layout | requested after build | requested after churn | resident after build | resident after churn |
|---|---:|---:|---:|---:|
| Vec per square | 24.8 | 30.8 | 30.4 | 40.5 |
| inline 4, hand-written | 25.0 | 32.5 | 26.1 | 34.7 |
| inline 4, smallvec | 27.7 | 35.1 | 28.8 | 37.4 |
| arena, rooms from 2 | 17.7 | 26.6 | 18.9 | 31.8 |
| arena, rooms from 4 | 21.7 | 29.5 | 22.9 | 36.6 |

For scale, the loaded-area spike's flat packed lists (no edits possible) were 10.8 bytes per object and 8-byte records.
Every editable layout costs 2 to 3 times that, because of the room for growth (and per square: 24 bytes of `Vec` header
or 56 of inline array, 8 of arena range). "After churn" is a worst case, two places and two removes per square with no
compaction; lists only grow their room, never give it back. A save and reload (or any chunk reload) rebuilds the compact
form.

### Results: promotion at 10,000 per second

One second's worth (10,000 promotions) takes 0.45 to 0.53 ms on the small grid and 0.5 to 1.8 ms on the large one
(44 to 181 ns each, including the search for a packed object, the entity spawn, the list overwrite and the dirty bit).
That is 0.05 to 0.18% of one core. The handle is stable by construction (it is created at promotion and the list element
is rewritten in place); the benchmark checks that every handle is alive and that the lists hold exactly one entity
reference per handle.

### Results: big base (100,000 packed objects placed into one area, then a full save pass and a read back)

Setup: the 50,176-square store above, then 100,000 packed objects placed at the end of the lists of the first 256 chunks,
square by square in sweep order (about 6 per square on top of the existing 3), then the save-style pass over **every**
record of the store (250,000 records of a fake 16-byte fixed record: square number, sprite, flags, state), written into
a growing `Vec<u8>`, and a load that rebuilds a store from those bytes. The loaded store is compared list by list with
the original (it must be identical). Core 31, busy, median of 7 (min to max within 5%):

| layout | place burst (100,000) | per placement | save all 250,000 records | save only the 256 dirty chunks | load 250,000 records |
|---|---:|---:|---:|---:|---:|
| Vec per square | 0.83 ms | 8 ns | 0.54 ms (2.2 ns/record) | 0.29 ms | 1.08 ms (4.3 ns/record) |
| inline 4, hand-written | 0.74 ms | 7 ns | 0.56 ms | 0.30 ms | 0.90 ms (3.6 ns/record) |
| inline 4, smallvec | 0.73 ms | 7 ns | 0.57 ms | 0.30 ms | 1.06 ms |
| arena, rooms from 2 | 1.06 ms | 11 ns | 0.59 ms | 0.32 ms | 1.26 ms (5.0 ns/record) |
| arena, rooms from 4 | 1.03 ms | 10 ns | 0.61 ms | 0.33 ms | 1.31 ms (5.2 ns/record) |

A base of 100,000 pieces is placed in about 1 ms against a budget of 1,000 ms, saved in about half a millisecond, loaded
back in about a millisecond. Even at a serialiser 100 times slower than this fake record (a real save also builds the
original's object records) it stays under 100 ms. The placements here are in sweep order, so they are cache friendly;
random placement costs as much as the "place at end" rows above (up to about 65 ns).

### Recommendation

1. **All of the layouts are cheap.** Every edit costs 10 to 25 ns on a cache-resident grid and 30 to 65 ns on the ten-times
   grid with only 32 MB of L3 (random squares across 37 to 45 MB), with a busy machine: well under the 100 ns target.
   Nothing is slow, and the differences between layouts are within about 1.5 times except for the tight arena's
   place-at-end (it moves a range whenever a list fills its room, 65 ns at the large size). Removes never allocate.
2. **The allocation target** ("no allocation in the common case") holds everywhere: 97% to 99.7% of edits in steady churn
   do not allocate. A Vec or inline-4 square allocates about once per 38 churn edits (0.026), the arena once per 310
   (0.003), because a range moves inside a pre-sized arena rather than reallocating. The worst phase (adding a third of an
   object to every square) allocates on 20 to 33% of Vec and inline edits and 3% of arena edits.
3. **Recommended layout for `pz-world`: the chunk arena with rooms from 4**. Reasons, in order: walks are the
   dominant operation (draw order, `getObjects()`, saving) and the arena walks fastest at the large size (19.5 ns per
   walk operation against 25.9 for `Vec` and 31 for inline arrays; the inline array's 56-byte square header spreads
   the lists over more cache lines); in the 90/10 mixed workload it is best on the pessimistic core (22.4 ns per
   operation against 29.5, 33.7 and 33.5); about ten times fewer allocations per edit; one allocation per chunk instead
   of one per square when a chunk loads (50,000 allocations less for the small grid); a chunk is one contiguous block, which
   suits chunk save, chunk network send and the per-chunk dirty bit. Costs: about 150 lines of list-management code
   instead of 30 for the hand-written inline array (the benchmark's model-checked version in `edit_layouts.rs` is the
   starting point), a copy of the whole chunk arena on the rare growth (not timed separately), and the arena (like every layout here) never gives back room until
   the chunk is rebuilt. The memory ordering favours rooms from 2 (19 bytes per object after build against 23), but it
   moves a list on almost every end-place (65 ns), so rooms from 4 is the better trade; tune the room table once real
   object counts per square are known.
4. **If simplicity wins**, the hand-written inline array of four (safe, 30 lines, 11.6 ns to place at the end, 17 to 19 for
   the others, 46 ns for a random edit at the large size) is the runner-up; `Vec` per square is simplest and is as fast on
   the small grid (it wins the removes), but costs the most memory (40 bytes resident per object after churn) and one
   allocation per square at load. `smallvec` behaves like the hand-written array (same layout, same speed within 5%), so
   it brings nothing that justifies a dependency.
5. Promotion in place is cheap (44 to 180 ns including the entity spawn; 10,000 per second costs under 0.2% of a core).
   A packed object that is found by the list scan is promoted without moving any other element, so list order and
   handle stability hold in every layout.

### Honest limits

- Both runs are on a busy machine (see Conditions); no quiet window appeared in 10 minutes. The numbers move 10 to 25%
  between runs; the ranking of layouts moved only where two layouts were within 10% of each other.
- Edit squares and positions are uniform random across the grid. Real building is clustered (an area at a time), which
  is closer to the cache-friendly big-base row (7 to 11 ns per placement) than to the random rows.
- One thread. No lock, no replication or save work beyond setting the dirty bit; the cost of what happens after the bit
  is set (building the packet, writing the record in the original's format) is not measured, and the save pass is a fake
  16-byte record, not the original's object records. Step 9.1 owns that.
- Lists are 1 to 5 objects with a few growing; real squares with dozens of objects (a shelf of items is entities, not
  list elements, so rare) are covered by the model check but not timed. The largest arena room is 256.
- Promotion is timed with an empty entity store that grows during the run, and the entity side has no further
  components than a position, a sprite and three small fields.
- The counting allocator needs `unsafe`, which the workspace lint forbids. `pz-entities` now sets `unsafe_code = "deny"`
  in its own `Cargo.toml` (not `workspace = true`) so that the one example file can allow it; `src/` still has no
  `unsafe`. Remove or move the allocator if that exception is not wanted.
