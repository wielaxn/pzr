# Conventions

Rules for code in `crates/` and `tools/`. The clean-room rules in [clean-room](../clean-room.md) come first;
this page covers how the code is written.

## Clean-room rules that show up in code

- **Comments never cite the original.** No original class, method or field names, no "ports X", no pasted
  comments. Horizon opens each ported function with the name of the vanilla method it ports; this project does
  the opposite, because that line is a derivation record.
- **Tag what differs.** A change that is not vanilla behaviour, even an optimization, carries a `pzr:` tag and a registry row
  ("Tags for non-vanilla changes" below). The tag states behaviour and reason, never the original's code.
- **Cite specs instead.** Where a rule comes from a spec, point to it: `// spec: zombie.hearing.001`. Ledger ids
  are the only cross-reference to behaviour.
- **Names come from our own gameplay terms.** Do not mirror the original's package, class or method structure.
- **Exception: the Lua-visible API.** Names and signatures that Lua scripts call must match exactly. They are
  the interface ([lua](../design/lua.md)). Keep them in `pz-lua-api` and the generated glue only.
- **Implementers never read the decompiled tree.** If a rule is unclear, write the question in
  `spec/QUESTIONS.md` (behaviour terms, not code terms) and stop work on that rule until a spec answers it.

## Rust

- Edition 2024, set in the workspace `Cargo.toml`. The toolchain is the installed nightly and is not pinned
  yet; pin it in `rust-toolchain.toml` once a feature depends on a specific version. Format with `rustfmt`; lint with
  `clippy -D warnings`. **Tabs, not spaces** (`hard_tabs = true` in `rustfmt.toml`, with `.editorconfig` for editors; owner decision
  2026-11-04): run `cargo fmt --all` and never hand-indent Rust with spaces. Other languages keep their own style (Python four spaces).
- Workspace lints in the root `Cargo.toml`. Allow a lint locally with a reason, not workspace-wide.
- Errors: library crates return `Result` with a crate error type. No `unwrap` or `expect` in simulation code
  except for invariants that cannot fail, with the reason in the message. A panic in the server is a bug.
- No global mutable state. World state is passed in. No `static mut`. No hidden singletons; the original is full
  of them and the design deliberately is not.
- `unsafe` only in FFI and platform code (`pz-platform`, `pz-net` Steam loading, `pz-render-*`, and `pz-audio` in its one module `fmod::sys`, which calls the user's installed FMOD), each block with a
  comment on why it is sound. Simulation and domain crates use no `unsafe`.
- **One hold of the shared terrain at a time on a thread** (2026-11-15): `SharedTerrain::read()` is a std `RwLock`, and a second read on a thread that already holds one waits behind
  any writer that queued in between (the scene thread making chunks), so the thread waits for itself for good and the window stops answering. Code that holds a guard takes
  what it needs from that guard and calls no helper that reads the terrain again. The gate is `cargo test -p pz-client --test world_menu` (the pointer test with a hammering writer).
- Third-party crates: few, well-tested, added with a reason in the PR or commit. Check the licence of each. No
  crate that needs the game's files to build.
- Dependencies between workspace crates follow the table in [architecture](../design/architecture.md). `xtask`
  enforces it.
- Public items in domain crates have a one-line doc comment saying what, in gameplay terms.

## Third-party crates

Owner decision (2026-11-03): third-party crates are fine when there is a reason, such as a speed difference
measured against our own code, a risky format that is better left to a fuzzed decoder, or a platform binding.
Record the reason next to the dependency in `Cargo.toml`, the licence in `THIRD_PARTY_NOTICES.md`, and run
`cargo xtask check-deps`.

| Crate | Use | Status |
|---|---|---|
| `png` | texture pack pages and depth pictures (`pz-assets`), the offscreen PNG (`pz-render-shared`) | in use |
| `sha2` | the one hash helper `pz_core::hash::sha256_hex` (probe output hashes, the fingerprint of the erosion draw table file), and the hash of the offscreen PNG in the sidecar (`pz-render-shared`, own copy for now) | in use |
| `flate2`, `crc32fast` | zlib inflate and CRC-32 of map chunk downloads (`pz-protocol`) | in use |
| `bcrypt`, `md-5` | the login password field: bcrypt (cost 12, fixed salt) of the lowercase hex MD5 (`pz-net`, `session::password`). Blowfish's constant tables are not worth retyping | in use (2026-11-05, roadmap step 7.1) |
| `socket2` | the UDP receive buffer size (`pz-net`, `socket`); the only call `std::net::UdpSocket` lacks | in use (2026-11-05, roadmap step 7.1) |
| `serde`, `serde_json` | JSON in tools, saves and harness output | in use in `xtask`, `pz-render-shared` (scene files, sidecars), `pz-probe-kit` (probe lines and JSON files for every probe), `pz-lua-api` (probe lines, boot report); add to other `crates/` when the engine reads or writes JSON in volume |
| `toml`, `serde` | the settings file `pzr-settings.toml` (reader only, no writer) and the serialisable server-wide switch values (`pz-settings`) | in use (2026-11-04) |
| `hecs` | entity storage behind the `pz-entities` facade | in use in `pz-entities` only, pinned `=0.11.2` (2026-11-03, milestone M2 foundation; [architecture](../design/architecture.md)) |
| `bevy_ecs`, `bevy_tasks` | the scheduler comparison of `pz-entities` (`crates/core/benches/vs_bevy`, [ecs-benchmarks](../performance/ecs-benchmarks.md)): bevy's `Schedule` against ours on the same generated schedules. **Development dependencies only** of `pz-entities`: never a normal dependency, never in a shipped crate, no other bevy crate; `bevy_ecs` without default features (no reflection, no backtraces) and with the multi-threaded executor, `bevy_tasks` only to set the worker count. Pinned `=0.20.1`; MIT OR Apache-2.0; the reason is the owner's request (2026-11-12) to measure the ported scheduler against the best known one, which no code of our own can replace; a bench-only helper would still need it, and a dev-dependency adds nothing to the program (about 60 small crates, all permissive, in `THIRD_PARTY_NOTICES.md`) | in use as dev-dependency (2026-11-12) |
| `tikv-jemallocator`, `mimalloc`, `rpmalloc` | the process's memory allocator, one per Cargo feature of `pz-allocator` (`jemalloc`, `mimalloc`, `rpmalloc`; the client's `alloc-*` features); pinned with `=`; MIT or MIT OR Apache-2.0; the reason is the owner's request (2026-11-14) to compare allocators for speed first with a middle-ground memory margin, which no code of our own replaces; default off, the C library's allocator stays until the owner picks ([allocators](../performance/allocators.md)) | optional, off by default (2026-11-14, queue task MEM9) |
| `wgpu` | renderer (`pz-render-vanilla` so far; Vulkan backend and WGSL only, no window) | in use (2026-11-03, milestone M1 first slice) |
| `sdl3` (with `raw-window-handle`) | window, input, gamepad (`pz-platform`; audio later) | in use (2026-11-04, roadmap step 8.1): version 0.22, links the system SDL3 library through pkg-config (no network or C build at build time; the SDL library itself must ship with a release, Zlib licence), features `raw-window-handle` only |
| `glam` | vectors, quaternions and matrices of the pose maths (`pz-skeleton`: `Vec3`, `Quat`, `Mat4`, `Affine3A` in its public API, so the animation plugin and the renderer share them); pinned `=0.34.3`, `f32` types only (`default-features = false`, `std`), pure Rust, no C toolchain; the game's own rules (sampler, mixer, root motion) are ours on top | in use (2026-11-08, roadmap 8.2b, task M2) |
| `ufbx` | FBX reading (`pz-data-models`): the binding of the C library ufbx, which the build script compiles with the `cc` crate (a C compiler is needed); pinned `=0.11.5`; reads all 2,031 stock FBX files | in use (2026-11-08, roadmap 8.2b, task M1) |
| `gltf` | glb reading (`pz-data-models`): gltf-rs, pinned `=1.4.1`, no `import` feature (no image decoder); reads all 59 stock glb files | in use (2026-11-08, roadmap 8.2b, task M1) |
| `memchr` | SIMD byte search (`pz-data-models`): the DirectX text reader finds the next brace, quote or comment when it skips a block, and the end of a line; pinned `=2.8.3`, already in the tree through `serde_json`; skipping is most of the clip files, and the change took the clips from 450 to 338 ms on one thread | in use (2026-11-08, roadmap 8.2b, DirectX reader speed-up) |
| `wesl` | build dependency of `pz-render-vanilla`: assembles the shaders from their WESL parts (`src/shaders/<module>.wesl` and its folder, `import package::...`) into one WGSL string per module at build time (`build.rs`), exact version `=0.6.0` (pre-1.0), pure Rust | in use (2026-11-08, the shader split) |
| `libloading` | opens the user's installed FMOD libraries at run time and resolves their functions by name (`pz-audio`, `fmod::sys`); ISC licence; nothing of FMOD is linked at build time or shipped | in use (2026-11-05, roadmap step 8.1, task A3; [audio](../design/audio.md) section 5). Already in the build through `wgpu` |
| `libc` | the local time of the log stamps and `Logs/` folder names (`pz-log`, `clock/local_time.rs`, `localtime_r`; std has no local time); the one module of the crate with `unsafe`; MIT OR Apache-2.0; already in the build through `wgpu` and `sdl3` | in use (2026-11-12, logging task L1) |
| `luajit-src` (source only, build dependency) and `cc` | the patched LuaJIT built by `pz-lua`'s build script; direct bindings, no `mlua` (2026-11-05) | in use |
| An XML crate (`quick-xml`, `roxmltree`, `xmlparser`) | animation sets, action groups, mod XML | measured 2026-11-03 and not added: on the 6231 install files (3.03 MB) the in-house reader in `pz-data` takes 8.1 ms, quick-xml 9.2, xmlparser 9.5, roxmltree 12.1 (with the same `Element` tree built), and all four give equal trees. Reopen only if mod XML needs namespaces or DTD entities, or the in-house reader fails a robustness case. [Numbers](../plans/spikes/xml-crates.md); rerun with `cargo run --release -p pz-data --example xml_bench` |

Benchmark a crate against our own code before adding it for speed alone, and keep a parity test that does not
depend on which one is used.

## Readability (crates/ only)

Code in `crates/` should be easier to read than the original, without giving up the clean-room rules or the
plain-functions-over-entities design. `spikes/` and throwaway scripts are exempt.

- **Name things in gameplay terms**, plainly: `zombie_hears_sound`, not an abbreviation or a borrowed class name.
  A newcomer should be able to guess what a function does from its name and signature.
- **Small, single-purpose functions.** One rule per function where it can be done; the phase function reads as a
  short list of those steps. Prefer early returns over deep nesting.
- **Explicit data flow.** Inputs come in as parameters and results go out as return values or deferred commands.
  No hidden state, no action at a distance. Avoid clever generics, long macro-generated code and trait towers
  unless they remove real repetition (the generated Lua glue is the main exception).
- **Named constants** with the unit and the source in the name or comment: `HEARING_RADIUS_TILES` with
  `// spec: zombie.hearing.003`. No bare magic numbers in rules.
- **Comments say why or which rule**, in gameplay terms. Do not restate the code, and never cite the original's
  code or paste its comments. Nothing is copied from PZ_Optimization or PZO-Launcher either (reference only);
  credit their ideas in `docs/performance/upstreamed.md`, not in code comments
  ([performance](../performance/approach.md)).
- **Size limits.** Aim for files under about 500 lines and functions under about 60. Do not let any file grow past
  about 1,500 lines; split by rule or by phase. Horizon's single 20k-line `game.rs` is the example to avoid.
- **One domain per module**, with a short module doc saying what it owns and which phases call it.
- **Same shape for the same thing.** Phases, spawn code, event handling and Lua bindings each follow one
  pattern, so reading one teaches the rest.
- **Easy to port from a spec.** The structure should follow the spec's rules, one function per rule where
  practical, so a reader can check code against spec side by side. Do not mirror the original's class layout.
- **Tests next to behaviour**, named for the rule they check, using the test rules below.

## Simulation code

- Update phases are plain functions called in a fixed order by `pz-sim`. No scheduler.
- Structural entity changes during iteration are deferred and applied at phase boundaries.
- Randomness only through the project's RNG types ([time and determinism](../design/time-and-determinism.md)).
- Replication change tracking uses a per-kind `DirtySet` (marks deduplicated by slot and generation, despawned
  entities dropped when drained), not marker components: the spike measured a `Dirty` marker through the command
  buffer at about 50 times the cost ([entity-store spike](../plans/spikes/entity-store.md)). Parallel phases mark
  into per-worker lists merged at the join.
- Parallel phases take disjoint component sets by construction; overlapping access in `hecs` panics instead of
  waiting. Phases use `&mut Entities` with `query_mut` and `get_mut` so conflicts are compile errors.
- Anything that replicates to clients changes only through methods that set its dirty flag. Direct field writes
  on replicated components are a bug. The server clears flags when it sends.
- Server state and client presentation state are separate types. Rendering reads replicated state and never
  writes simulation state.
- Lua handles are generational entity ids plus a kind tag. Never expose raw pointers or indices to Lua.

## Tests

Adapted from Horizon's rules:

- Test observable behaviour, not words in docs, comments or source.
- Expected values come from an oracle run or a spec, never derived from the code under test.
- Test outcomes, not only calls to stubs.
- Skip tests of trivial constants, derives and getters, and behaviour another test already covers.
- Do not pin implementation details; a harmless refactor must not break a behaviour test.
- Never delete a harness or loosen its tolerance to make a change pass ([workflow](../parity/workflow.md)).

Where tests live (owner request 2026-11-05; new code follows it, older crates are converted crate by crate):

- **Small module, small tests: inline.** When the module and its tests together stay under about 400 lines, the tests sit
  at the bottom of the module file in `#[cfg(test)] mod tests { ... }`.
- **Large tests: a sibling file, no folder for it.** When they would not stay under that, the tests go in a file next to
  the module, `square_tests.rs` beside `square.rs`, declared with
  `#[cfg(test)] #[path = "square_tests.rs"] mod tests;` (the `path` is needed because `square.rs` is not a `mod.rs`).
  The tests stay a child module (`super::*` reaches private items) and keep the name `tests`.
- **A folder only for real submodules.** `foo/` exists when it holds submodules of `foo` (`decision/` with `redress.rs`
  and `new_growth.rs`); then `mod.rs` or `foo.rs` declares a `tests.rs` inside it for large tests. Never a folder whose
  only file is `tests.rs`.
- Tests that need several modules at once, or the public API only, go in the crate's `tests/` folder.

## Repository hygiene

- Game material (jars, assets, Lua, scripts, decompiled source, golden outputs, `.local/`) is never committed.
  A pre-commit check rejects it ([tools](tools.md)).
- Runs use scratch directories for the game's user data. Never touch the real `~/Zomboid`.
- Commit messages say what changed and which ledger rows or specs it relates to.
- The project is private. Do not publish or push anywhere without the owner asking.

## Lua the engine ships (owner, 2026-11-05)

- **Engine Lua is a file, never a long string.** The shims, rule scripts and helper chunks that the engine itself runs
  live in `crates/<crate>/lua/*.lua` (for example `crates/libs/lua/lua/failure_report.lua`). Rust embeds them at compile time
  with `include_str!` through `pz_lua::engine_script`, so the Lua is in the binary and no file is read at run time.
  Never write such a script as a raw string in a `.rs` file; a one-line helper such as `"return t[k]"` may stay inline.
- **The first line is the marker** `-- pzr engine script (written for this project; not game material)`.
  `cargo xtask check-tree` allows a `.lua` file under `crates/*/lua/` only when its first line is exactly that, and
  rejects `.lua` anywhere else under `crates/`. `engine_script` drops the marker line when it embeds the file, so a line
  `n` of the chunk is line `n + 1` of the file and the line numbers in messages do not change. A file without the marker
  fails the build.
- **Test snippets.** A Lua snippet of up to about 10 lines may stay in the test. A longer one goes in
  `crates/<crate>/lua/tests/*.lua` with the same marker, included with a plain `include_str!` (the marker is a comment,
  so the chunk runs unchanged). Game Lua is never copied into any of these files.

## LuaJIT patches (owner, 2026-11-05)

Every patch in `crates/libs/lua/luajit-patches/` says in its own text that it is ours and why it exists (the full rule and the table of
patches: that folder's `README.md`, "Marking convention"). In short: (1) a header block in the patch's preface, before the first
`diff --git` line (`patch` ignores it), with TITLE, WHY (the observed behaviour of the game's Lua VM, with the spec rule ids, probe ids
and ledger or QUESTIONS ids that measured it), WHAT, EFFECTS, RISKS, ORIGIN (`clean` or `ported`, as in the ledger) and TESTS;
(2) every logical change in the patched C, assembler and `.dasc` code carries a short `pzr:` comment naming the patch
(`/* pzr: what and why in a few words; patch 0007 */`, `|// pzr: ...` in `.dasc`), so `grep -rn 'pzr:'` over a patched tree lists them
all; (3) a file the patch adds starts with a header that says it is a pzr addition, its origin and its licence (a third-party licence
notice stays intact). The reasons use observed behaviour and spec ids only: no text of the game, no decompiled names. A reason that is
not recorded is written `reason not recorded`, never guessed. `spikes/luajit-patches/annotate/` regenerates the series from the pinned
tree; new patches follow the same rule from the start.

## Tags for non-vanilla changes (owner, 2026-11-07)

The code is clean-room, so nothing in it comes from the original's code. We still must be able to show exactly where and why we
differ from the game. **Any change that is not vanilla behaviour gets a tag in the code and a registry row, in the same change**,
even when it is only an optimization. The LuaJIT patch series above is the model: one greppable comment per place. The whole
list: `grep -rn 'pzr:' crates`.

**The tag** is one comment line on or directly above the first line of the difference, in the comment style of the file (`//` in
Rust and WGSL, `--` in Lua, `#` in Python, TOML and shell). It starts `pzr:` with the kind written straight after the colon (the
LuaJIT family has a space there: `pzr: text; patch 0007`), then the id, then the words:

| Tag | Use it for | Registry | The words say |
|---|---|---|---|
| `pzr:fix Q### text` | A fix of a defect of the original; a crash guard; a defined order where the original has none | [fixes](../parity/fixes.md) | what the original does wrong and what we do. The row names the switch |
| `pzr:quirk Q### faithful.x.y text` | A deliberate copy of an original quirk, as a patch on top of a correct core (status `introduced`) | fixes | the quirk, after the leaf namespace of its switch |
| `pzr:opt D### text (proof)` | An optimization whose results are identical | [deviations](../parity/deviations.md) | the cheaper way, why results are unchanged, and in brackets the harness or test that proves it |
| `pzr:dev D### text` | A difference with an observable effect, even a small one: an edit applied once per tick, a dropped mark, a different input rule, a known gap, a limit that a later change must lift | deviations | the vanilla behaviour, ours, the reason |
| `pzr:ext D### text` | An extension beyond the original; off in the `faithful` profile (a render extra of fixes.md may use its `Q###`) | deviations | what it adds and how it is switched off |

Examples:

```
// pzr:opt D002 finder chunk cache uses a cheap integer hash; answers unchanged (nav_paths)
// pzr:dev D011 two zoom presses in one frame count as one; the action state keeps the newest state of a key
// pzr:quirk Q067 faithful.sim.spawn the last point of the profession's list is never drawn
```

**Choosing the kind.** Ask in this order. Does the original do something wrong and we do it right (or guard it)? `fix`. Does the
original do something odd that we copy on purpose? `quirk`. Is the result exactly the same and only the way is cheaper? `opt`,
and the proof is required: if you cannot name a test or harness that shows equal output, it is a `dev`. Is there a difference
anyone could observe, a timing, an input rule, a missing feature, a limit? `dev`. Is it something the original does not have at
all? `ext`. A quirk we simply keep, and a structural choice with the same state and the same speed, need no tag.

**What a good tag says.** Behaviour and reason in plain words, in gameplay terms, short enough for one line (about 120
characters; the registry row carries the rest). Never the original's code: no class, method or field names, no "ports X", no quoted
comments (the rule at the top of this page). `python3 tools/spec_names.py` runs over the tag words and a class B name fails the
check. A reason that is not recorded is written `reason not recorded`, never guessed. Mark every place of a difference, not only
the first.

**The registry row** carries the rest: what differs, why, the proof, the switch, the status and the paths of the code. Ids are
permanent; a removed difference becomes `closed` and its tags go. Add the row and the tag in the same change as the code. A second
agent or a reviewer who finds a non-vanilla change without both sends it back.

**The check** is `python3 tools/check_tags.py` (tests: `python3 -m unittest tests/test_check_tags.py`). It finds every tag in
`crates`, `crates`, `xtask` and `tools`, checks the grammar, that every id has a row of the right kind and status, that every row
marked `partial` or `tagged` has a tag and every tag has a row, that an `opt` names its proof, and that no tag holds a class B name.
It prints a summary by kind and area, counts the LuaJIT patch marks, and `--todo` prints the retro-tag worklist. Run it with the
other gates before a handover.

## Ledger tags (owner go, 2026-11-18)

The ledger (`spec/ledger/*.tsv`) fell behind the code because nothing tied a row to its code. A comment line names the row, in the
comment that carries the behaviour (above the test that checks it, in the doc comment of the system that does it):

```
// ledger: sim.weather.front.001
// ledger: sim.inventory.hands.001, sim.inventory.events.001 the hand setters and their events
```

One or several ids, separated by spaces or commas; the first word that is no id ends the list and prose may follow. Put the tag at
the test that makes the claim, not in a far-off module. When you change what a row says is built, move the row in the same change:
`implemented` with a code path and a test, `verified` only with a golden comparison of our code against the stock and its run,
`spec-verified` only for a spec model (no engine code), with a dated note ([ledger](../parity/ledger.md)).

**The check** is `python3 tools/check_ledger.py` (tests: `python3 -m unittest tests/test_check_ledger.py`; read-only, no build). A tag
naming an unknown id fails (exit 1). Warnings, which do not fail: a tag on a row below `implemented` (the code exists, the row did
not move; a tag on a `spec-verified` row is one too) and the count per area of `verified` or `implemented` rows that no tag and no
`tools/parity/` folder back (`--list AREA` lists them). `--changed` names the rows of the tags in the files changed in the working
tree, for the finish step; `--tags` lists every tag. Run it with `check_tags.py` before a handover.

## Gameplay constants (owner, 2026-11-04)

The original has a lot of constants, in three places: values in shipped Lua tables (a mod can change them), values in the engine's
code (a mod cannot), and sandbox or server options (the server owner can). Which one decides parity, because a mod that changes a
Lua table value must change it here too (compatibility rule, [parity-policy](../design/parity-policy.md)).

- **One place per crate.** A crate keeps its gameplay constants in one `Tunables` struct (a `tunables.rs` module), with a
  `Default` that holds the vanilla values, each field documented with its unit and where the value comes from (oracle, data file or
  public doc, as for any constant). Rule code reads the struct, not a scattered `const`. Formulas stay named functions.
- **Where the original reads the value from a Lua table, ours does too.** The field is filled from that table at the same time the
  original reads it (once at start or every update; the oracle says which, see `spec/sim/tunable-constants.md` when it exists), by
  a loader in the crate that owns the Lua boundary, not by the rule crate. Until that is measured, the field is plain vanilla data.
- **Engine-side constants** (not mod-changeable) are the candidates for the engine's own tuning settings
  ([engine-settings](../design/engine-settings.md), "Tuning constants"): a field can be overridden by a server setting, and the
  parity harnesses always run the defaults.
- **Ledger and census.** Every constant a spec states gets its place recorded (Lua table and key, code, or option) in the spec,
  next to the value. The constants census (agent queue) lists the shipped Lua tables of numbers the engine may read, so the
  list is complete before the rules are built on it.
- Existing code that has plain `const` values for gameplay rules (`pz-actors` body rates and trait factors, `pz-items` rule
  numbers) is moved into `Tunables` structs after the probe of `sim.body.constants.001` says which are Lua-backed.
  Done 2026-11-04 for `pz-actors` (`tunables.rs`: the seven base rates) and `pz-items` (`tunables.rs`: the equipped or
  worn weight factor); the constants that are not in a Lua table stay engine constants. The Lua-boundary loader is
  still to come: each struct has `from_table` over a small `TableLookup` trait, which the Lua crate implements.

## One component per file (owner, 2026-11-08)

Components are never defined together in one file. Every plugin has `ecs/components/` with one component per file, named after the component; `mod.rs` only declares and re-exports, and each component is implemented on its own in its file. The same holds for resources (`ecs/resources/`), for handoffs (`ecs/handoffs/` once a plugin has more than one), for systems (`ecs/systems/`, one system per file) and for shared types (`types/`). The Lua classes crate follows it too (one class per file). A file that holds several is split when it is next touched, with the public paths kept by re-exports.

## No duplicated helpers (owner, 2026-11-04)

One implementation of each small utility, in one shared place. Do not write a local copy because the shared one is a crate away.

- **Rust, JSON:** write and read JSON with `serde_json`. No hand-rolled writers or string escapers (`format!` with braces, a local
  `quote` or `json::string`). A probe line whose fields must keep their order is a `pz_probe_kit::ordered::Json` (`serde_json`
  writes it; the workspace does not turn on `preserve_order`, which would also reorder the renderer's sidecars) or a struct with
  `#[derive(Serialize)]` (`pz-lua-api`'s `probe/lines.rs`, which is library code and so does not use the dev-only kit). The one exception is a reader that must accept more than JSON does because the game does
  (`crates/libs/data/src/json.rs`, the lenient translation reader, spec data.translations.001 R3); its module comment says
  why it exists, and it is not a general JSON reader.
- **Rust, helpers for probes and harness binaries** (repository root, `.local/config.toml`, install path, hashes, JSON lines):
  the repository root and the oracle install of `.local/config.toml` are `pz_core::local_config::{repo_root, oracle_install}`
  (the owner allowed one small module in `pz-core` for them, 2026-11-05); `pz-probe-kit::config` re-exports them, and the
  client (`src/options.rs`) and the offscreen example of `pz-render-vanilla` call them directly (`pz-core` is in their rows of
  `xtask/src/allowed.rs`; the example's use is dev-only). The rest is one copy in `pz-probe-kit` (`options::parse`,
  `files::read_json_lines` and `files::write_json_pretty`, `dump::write_lines`); examples and tests use it. Hashes use one
  helper, `pz_core::hash::sha256_hex`. A crate that has a probe or case runner lists `pz-probe-kit` as a dev-dependency and in
  its row of `xtask/src/allowed.rs`. Kept on purpose: `xtask` has its own `repo_root` (it may depend on no workspace crate),
  and `pz-render-vanilla`'s `examples/offscreen/shot_run.rs` keeps a three-line `write_json` over `serde_json` (its row allows
  `pz-render-shared` and `pz-core` only, not the kit). `pz-render-shared` re-exports `pz_core::hash::sha256_hex` from
  `output.rs` (its row lists `pz-core`).
- **Python:** shared helpers live in `tools/pzlib/` (repository root, `.local/config.toml`, JSON and JSON lines reading and writing,
  SHA-256, golden run lookup, subprocess helpers). A tool imports them; it does not define its own `ROOT`, `read_jsonl` or hash
  function.
- **Before adding a helper,** search for an existing one (`grep` the name and the behaviour). Review rejects a second copy.
- Existing duplicates are tracked in `docs/plans/agent-queue.md` ("Remove duplicated helpers"); fix them when the files are free
  of other agents' edits.

## No tombstones for things that never shipped (owner, 2026-11-08)

The project is private and nothing is released, so nobody has an old name, file, setting or behaviour to migrate from. Do not keep a list,
a function, a test or a comment whose job is to remember a thing that was removed or renamed ("retired names", "moved to X, must never come
back", "no longer supported", compatibility shims, old-format readers nobody writes). Delete the thing and its trace. A guard that checks
the rule itself (for example, no name is in both settings layers) stays; a guard for one named past mistake goes, because the rule already
catches it and the list only confuses the next reader. A thing the stock really has and we do not support is not a tombstone: it belongs
in the deviation registry.

## Audio is a dedicated pass (owner, 2026-11-11)

Sound is not added feature by feature. It is one dedicated pass, started when the agents running now have reported and the work has
reached a good stopping point (the owner says when). The pass is done properly, in this order: the call-trace tool (A4), the audio specs
per category from stock traces (A5), then the drivers (A9) with the interface first, the volumes (A8) and the fallback mixer (A10);
the plan and the order are in `docs/design/audio.md` and `docs/plans/agent-queue.md` ("Audio pass"). Until then:

- **Owner lifted this for the character shadow, fringe and placement (2026-11-16) and asked for action animations and the display of primary and secondary held items next (2026-11-16): those passes start; sound hooks come from the animation events the stock fires, listed for the audio pass, not retrofitted.**
- Work already running when the rule was made (2026-11-11) continues in full; the rule is for agents and passes started after it. No new player or character pass (player, animation, clothing, character look) starts: those areas wait for the audio pass so their
  sound hooks are designed with the traces and not retrofitted. Lighting, cut-away, vision, UI work, specs, harness and audit work with
  no player change continue.
- A feature with a sound in the original lists the missing sound as an open item in its report, so the pass has the list.

## Derived or fitted, and what else was happening (owner, 2026-11-11)

Parity can go wrong by matching a measurement and not the game: a stock run has its own noise and quirks (a double step after a paused
picture, positions rounded to 1/1024 tile, a fence climbed in the capture, a stale seen memory, the lighting-off picture darker
outside a rhombus of chunks), and a constant fitted to it copies the sample. Every agent follows these rules from now on:

1. **Mechanism before fit.** Look for the rule behind a number (the animation's own twist, the clips' travel, the property a tile
   has) before fitting a constant to it. A fitted constant is the last resort and is written as one.
2. **Mark every constant `derived` or `fitted`.** `derived`: it follows from a rule, a data file or a public document, and the source
   is named. `fitted`: it was chosen to match measurements; the code comment starts `fitted:` and names the runs it was fitted on and
   their number, and the ledger row's notes start `fitted:` with the same and with "replace with a rule when found". A review lists
   the fitted constants of a pass in its report.
3. **Hold out.** A fitted constant is checked on stock runs that were not used to fit it (a second set of scenes, other places, other
   speeds or angles, another seed). The report gives the fit numbers and the hold-out numbers apart; a gap between them is a finding.
4. **Ask of every stock capture what else was happening** before trusting it: paused updates (double steps), obstacles and climbs,
   hitches under load (keep only clean runs), the display's own noise, rounded positions, seen memory and time of day, lit or lighting
   off, the player's state (tired, sneaking, aiming), anything the script did before the shot. Say in the report what you checked.
5. **A tolerance comes from the stock's own run-to-run spread**, never from our result, and a fit is not a pass: a row that passes
   because the constant was tuned on it is reported as fitted, not as verified.
6. **Do not copy the quirk of the measurement.** Copying a quirk of the game is the policy (faithful profiles); copying a quirk of
   how it was measured is a defect. When an agent finds an artifact, the correction goes into the spec and the harness, not only
   into the code.

## Keep the status pages current (owner rule proposed 2026-11-14)

When a task finishes, update in the same change, with the date, the line of [milestones](../plans/milestones.md) it moves and every line of
[checklist-to-pz](../plans/checklist-to-pz.md) it changes (research, impl, drawing, sound, ui, net, save, and the counts it quotes). Claim only what
a gate number, a registry row or a ledger status supports; a count nobody re-measured says "not re-measured since DATE". Name both files in the
roadmap entry, or say that no line changes. Standing gate in [agent-queue](../plans/agent-queue.md).
