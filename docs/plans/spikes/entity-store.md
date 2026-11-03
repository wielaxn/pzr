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
