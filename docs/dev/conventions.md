# Conventions

Rules for code in `crates/` and `tools/`. The clean-room rules in [clean-room](../clean-room.md) come first;
this page covers how the code is written.

## Clean-room rules that show up in code

- **Comments never cite the original.** No original class, method or field names, no "ports X", no pasted
  comments. Horizon opens each ported function with the name of the vanilla method it ports; this project does
  the opposite, because that line is a derivation record.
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
- `unsafe` only in FFI and platform code (`pz-platform`, `pz-net` Steam loading, `pz-render-*`), each block with a
  comment on why it is sound. Simulation and domain crates use no `unsafe`.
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
| `sha2` | probe output hashes (dev), the hash of the offscreen PNG in the sidecar (`pz-render-shared`), the fingerprint of the erosion draw table file (`pz-erosion`) | in use |
| `flate2`, `crc32fast` | zlib inflate and CRC-32 of map chunk downloads (`pz-protocol`) | in use |
| `serde`, `serde_json` | JSON in tools, saves and harness output | in use in `xtask`, and in `pz-render-shared` (scene files, sidecars); add to other `crates/` when the engine reads or writes JSON in volume |
| `toml`, `serde` | the settings file `pzr-settings.toml` (reader only, no writer) and the serialisable server-wide switch values (`pz-settings`) | in use (2026-11-04) |
| `hecs` | entity storage behind the `pz-entities` facade | in use in `pz-entities` only, pinned `=0.11.2` (2026-11-03, milestone M2 foundation; [architecture](../design/architecture.md)) |
| `wgpu` | renderer (`pz-render-vanilla` so far; Vulkan backend and WGSL only, no window) | in use (2026-11-03, milestone M1 first slice) |
| `sdl3` | window, input, gamepad, audio (`pz-platform`) | decided, not yet added |
| `mlua` or direct bindings over the patched LuaJIT | Lua VM (`pz-lua`) | decided, not yet added |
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

## Repository hygiene

- Game material (jars, assets, Lua, scripts, decompiled source, golden outputs, `.local/`) is never committed.
  A pre-commit check rejects it ([tools](tools.md)).
- Runs use scratch directories for the game's user data. Never touch the real `~/Zomboid`.
- Commit messages say what changed and which ledger rows or specs it relates to.
- The project is private. Do not publish or push anywhere without the owner asking.
