# L0 and T: the frozen references and the tool changes of the ECS port

*A frozen record of 2026-11-06. `tools/l0_verify.py` and `tools/l0_frozen.json` were removed with the cutover of 2026-11-07; the paths and commands below are those of the day.*

Role: implementer (tooling and baselines), Track C, 2026-11-06. Steps L0 and T of [ecs](../design/ecs.md) section 12.4, run on the
owner's checkpoint `63c348a`. Nothing under `crates/` changed except one new file, `crates/sim/examples/state_trace.rs`. The probe
outputs, captures and traces stay under `.local/` (never committed); only counts and hashes are committed, in
[`tools/l0_frozen.json`](../../tools/l0_frozen.json), which `tools/l0_verify.py` reads.

## Re-verify

```
python3 tools/l0_verify.py verify                 # traces, the five freeze harnesses, static gates: about 1.5 minutes
python3 tools/l0_verify.py verify harnesses       # every offline harness, run fresh, outputs hashed: about 6 minutes (-j 2)
python3 tools/l0_verify.py verify tests           # cargo test --workspace -j 3, counts per crate and target: about 1 minute with a warm build, 5 cold
python3 tools/l0_verify.py verify gates           # a fresh world gate (342 shots) and data gate (24 dumps) against capture `l0`: about 1.5 minutes
python3 tools/l0_verify.py verify --all           # all of the above: 9 minutes 43 seconds on 2026-11-06 at load 20
```

Exit status 0 when nothing differs from the freeze, 1 on any difference (each is printed as `difference: ...`, with the first
differing tick or file where it can), 2 on a usage error. Run before every port step with the default areas, and the full set at
each step's gate. The tool waits (up to `--wait-minutes`, default 30) while another `parity.py`, `data_gate.py` or `world_gate.py`
runs, because they all write under `.local/engine/`. Cargo runs with `-j 3`. `freeze AREA ...` re-measures and rewrites the frozen
values; only a step that changes a number on purpose does that, with a roadmap line (the xtask row below is such a case).

Where things are kept: values `tools/l0_frozen.json`; detail `.local/baselines/ecs/l0/` (`state_trace/` the traces,
`harness_files.json` every output file's hash, `hecs_bench/run{1,2,3}.txt`, `cargo_test.log`, `logs/`); gate captures
`.local/engine/world_gate/l0/` (528 MB) and `.local/engine/data_gate/l0/` (69 MB).

## What was frozen

| Area | What | Value |
|---|---|---|
| tests | `cargo test --workspace --no-fail-fast`, per crate and test target | 44 crates, **2,520 passed, 0 failed, 1 ignored** (table below) |
| harnesses | 49 offline harnesses run `--fresh` twice: result, compare line and the sha256 of every file under `outputs` | 49 pass; 3,393 output files; stable across the two runs except 3 harnesses (below) |
| gates | world gate capture `l0` | 342 shots (9 folders), pictures and squares files hashed; adapter NVIDIA GeForce RTX 5080 (Vulkan), not software |
| gates | data gate capture `l0` (`--no-tests`) | 24 dumps from 21 harnesses and extra probes |
| traces | per-tick state hash of four scenes, two runs identical | zombies 1,200 ticks (6 zombies at the end), nav 1,800 (1), doors 2,400 (2), population 600 (181) |
| bench | the `hecs` entity-store spike, three runs | 100 rows, medians below |
| static | `cargo xtask check-deps`, `check-tree`, `check-silence`, `spec_names.py --check`, `regen_tables.py --check` | all exit 0 (checked, not stored) |

### Test counts (lib and bin tests + integration tests, examples included)

pz-actors 79+31, pz-assets 7, pz-audio 61, pz-client 45, pz-content 56, pz-core 32, pz-data 84, pz-data-appearance 59,
pz-data-characters 58, pz-data-entity-scripts 56, pz-data-items 102, pz-data-maps 78, pz-data-options 47, pz-data-presentation 44,
pz-data-text 23, pz-data-tiles 39, pz-data-vehicles 62, pz-entities 0+40 (39 in `tests/` and one in the `shard_bench` example),
pz-erosion 138, pz-items 61+1, pz-lua 13+82, pz-lua-api 6+108, pz-nav 4+57, pz-net 49+80, pz-platform 22, pz-probe-kit 4,
pz-protocol 0+88, pz-render-shared 123+8, pz-render-vanilla 3+17, pz-save 92+41, pz-settings 14+36, pz-sim 31+105, pz-vehicles 1,
pz-vision 57+16, pz-world 145+28, pz-zombies 58, xtask 29. No tests: pz-animals, pz-climate, pz-harness, pz-light,
pz-lua-ports, pz-render-enhanced, pz-server. Doc tests: none anywhere. The ignored test is in `pz-lua`. The per-target numbers
are in the frozen file. **After step T xtask has 45** (16 new: tree selection, the new tree's tables, the sync guard, engine Lua
under `crates1/`); the frozen xtask row was updated for that (L0 total 2,520, now 2,536; the change is recorded under
`tests.changes_since_l0`), so `verify tests` expects 45.

### Harness baselines worth knowing

- Every frozen harness passes. Known partial results are inside their compare lines: `vision` ends `server differing squares 27`
  (the one-sided diagonal model, spec S3a), `nav_paths` `53 routes differ in the checker's sections (all known)`, `zombie_senses`
  `2 known cases not modelled`, `lua_boot_globals` passes through its `--expected` file `.local/lua-api/expected/lua_boot_globals.txt`.
- Not frozen, because they need the stock server or client or cannot run (`not_offline` in the frozen file): `mods_load_baseline`
  (blocked, named-only, no engine side), `net_stub_client` (blocked, needs the stock client for 60 s), `net_session` (starts a real
  stock dedicated server through the resource guard; it failed once and passed once on 2026-11-06, `DIFF data set 0 bytes: rust
  133351 python 144069`, so it is not a stable reference).
- Files that differ between two runs of the same code, left out of the hash (`unstable_files`): `audio_banks.jsonl` (holds the
  bank load time; the compare line is dropped for the same reason), `client_window` (27 of 48 files: logs, timings, probe json; its
  21 pictures and files are frozen), `net_stub_bot` (5 of 8: event times and ports). All others are byte-identical across runs,
  including `render_scene` (342 pictures), `vision` (540 files), `zombie_population` (691 files) and `xml_inherit` (1,542 files).
- The `tests/sim` case tables are generated and ignored by git (`python3 tools/regen_tables.py`); the runner makes them when missing.

### State hash traces

The sim exposes no state hash, so `crates/sim/examples/state_trace.rs` defines one from the public accessors only (no library code
changed): per tick the tick number, game time, terrain revision, sounds waiting, entity count, and every player and zombie sorted
by handle with position, stats, mind and state as `Debug` text, hashed with FNV-1a (64 bit) into one line `{"tick":N,"hash":"..."}`;
`summary.json` holds the SHA-256 of each trace file. Scenes: `zombies` (six zombies of three speed kinds, a sound at 2 s, one made to
notice the player at 8 s), `nav` (a zombie round a wall column, the player steps aside at 4 s), `doors` (a zombie and a player on
the two sides of a closed door, then of a closed window), `population` (a player loads an area, the clock jumps, the player leaves
and returns). Run twice the files are byte-equal. **The sim has no parallel step today** (the library starts no thread; `tests/ticks.rs` spreads a
step over four threads inside the test to check the per-worker streams), so there is no thread count to vary; the K-steps must add the thread-count and chaos runs
of ecs.md section 10.

What the K-steps must add: the registered, hashed per-tick state hash of ecs.md 10 item 3 (components registered with
`register_hashed`, resources with `StateHash`) in `pz-entities` of the new tree. Its trace for these four scenes must equal the
frozen file's tick count, and the scenes get ported to the new tree's runner; the comparison across trees uses the
**behaviour** (positions, states) not this text hash, because the new tree's text differs by construction. Until then
`verify traces` guards the old tree only.

### The `hecs` baseline

`spikes/entity-store` (hecs 0.11.2, rayon 1.12, release, thin LTO), `bench` (groups a to i), three runs of 68 to 69 s on
2026-11-06, 00:58 to 01:02. **The machine was not quiet: the load average was 18 to 28 during the runs and a stock dedicated
server was running throughout** (the spike's own `run-quiet.sh` would have discarded and repeated these runs; with research agents
using the machine it would never have started). The run-to-run spread of the medians is 1 to 2 percent for the sequential rows and up to
15 percent for the many-thread rows. The earlier numbers in [entity-store](spikes/entity-store.md) (load 8 to 13) are the first
baseline; these are the second, taken at load 20, and SP must rerun both stores on one day. Medians of the three runs:

| Row (group, case) | Median |
|---|---:|
| (a) light `query_mut`, 5k zombies + 300 others, per tick | 2.61 us |
| (a) heavy think kernel, sequential, 5k (56 ns per zombie) | 281.7 us |
| (b) heavy 5k, 2 / 4 / 8 / 16 / 32 threads, batch 256 | 165.8 / 90.8 / 63.5 / 62.2 / 161.1 us |
| (b) light 5k sequential | 2.20 us |
| (c) tag toggling at 5 % (about 250 a tick), deferred / inline / bits in place | 54.0 / 31.8 / 9.3 us |
| (d) spawn and despawn 2 % of 5,000 per tick, deferred `Commands` / inline | 18.7 / 12.9 us |
| (e) `get_mut` by handle, 5.3k world, per lookup | 6.5 ns |
| (g) change reporting with a `DirtySet`, 5 % of 5.3k | 10.7 us |

All 100 rows with the three runs each are in `tools/l0_frozen.json` under `bench.rows`. `freeze bench` reruns the spike three times
and re-summarises (it records the load average and the stock servers it saw).

## Step T: the tool changes

| Piece | What it does | Where |
|---|---|---|
| `parity.py --tree old\|new\|both` | picks the tree (default `old`, environment `PZR_TREE`); `new` uses `crates1/`, adds `--manifest-path crates1/Cargo.toml` to every `cargo` command of a scenario, expands `{engine_out}` to `.local/engine/new`, keeps its own state and logs in `.local/parity-runner/new/`, keys the pass cache by the new tree's build files and crates (plus the shared crates of the old tree it depends on by path); `both` runs old then new and compares the `outputs` files byte for byte | `tools/parity_runner/{tree,compare_trees,cli,execute,model,crates,keys,repo,context,selection}.py`, [runner](../parity/runner.md) |
| scenario fields | `outputs` (all 52 scenarios), `tree_aware` and `[runner.new]` (crates, inputs, probes, compare, timeout_s, outputs for the new tree) | `tools/parity/*/scenario.toml` |
| `{engine_out}` and `PZR_ENGINE_OUT` | done for `nav_paths`, `nav_map_paths`, `zombie_senses`, `world_doors`, `zombie_population`, `vision` (scenario lines and one `ENGINE = engine_out(ROOT) / "name"` line each in the compare script) | those six folders |
| `cargo xtask --tree old\|new` | `check-deps --tree new` reads `crates1/` against `xtask/src/allowed_new.rs` and counts path dependencies on the old tree's shared crates; `PZR_TREE` is the default | `xtask/src/{main,trees,deps,allowed_new}.rs` |
| `cargo xtask check-shared [--refresh]` | the sync guard of ecs.md 12.3a over `crates1/TAKEN_OVER.tsv` (old path, new path, git blob id of the old file, `identical` or `edited`, reason); fails when an old file changed and its row did not, when an `identical` copy differs, when an `edited` row has no reason or a file is missing; `--refresh` rewrites the blob ids of `identical` rows whose copy was brought up to date | `xtask/src/shared.rs` |
| `check-tree` | accepts engine Lua (marker line required) below a crate's `lua/` folder in `crates1/` (`core`, `store`, `libs/X`, `apps/X`, `plugins/G/X`) and rejects it elsewhere; the old rule is unchanged | `xtask/src/tree.rs` |
| `crates1/` | the second Cargo workspace: own `Cargo.toml`, `Cargo.lock`, `target/`, the old tree's profiles; one placeholder member `libs/tree-check` (`pz-tree-check`) with a path dependency on `pz-core` and one test; a two-sentence README; `TAKEN_OVER.tsv` (no rows yet) | `crates1/` |
| `tools/l0_verify.py` | the freeze and its check | `tools/l0_verify.py`, `tools/l0_frozen.json` |
| `crates/sim/examples/state_trace.rs` | the state hash traces | `crates/sim/examples/` |

**The path dependency across the two workspaces works.** `crates1/libs/tree-check` depends on `../../../crates/core` (`pz-core`),
and `cargo test --offline` in `crates1/` builds it: `pz-core` keeps its own workspace inheritance (`version.workspace`, `lints`) from
the root manifest, because cargo finds a path dependency's workspace root from its own folder. What it costs and what to know:

- The shared crate is compiled twice, once per `target/` (`crates1/target` has its own copy of `pz-core` and `sha2`). The group A
  libraries are about 70,000 lines, so the first build of the new tree compiles them again.
- `crates1/Cargo.lock` is its own file (started from a copy of the root lock, so third-party versions are the same; cargo pruned it
  to 100 lines). It must be committed. `.gitignore` already ignores `target/` at any depth.
- Profiles come from the workspace being built: `crates1/Cargo.toml` repeats the old root's profile settings (the per-package
  `opt-level` lines of the old root are added one by one with the packages they name, because a name that matches no package is a
  warning). A shared crate such as `pz-data` (`opt-level = 1` in the old root) therefore needs its line copied when the new tree uses it,
  or timings differ between the trees.
- `cargo fmt --all` and `cargo clippy --workspace` at the root do not reach `crates1/`; use `--manifest-path crates1/Cargo.toml`
  (`cargo fmt` finds the root `rustfmt.toml` from the file, so the style is the same). rust-analyzer needs `linkedProjects`.
- `cargo xtask check-deps --tree new` sees the path dependency (the metadata of a path dependency carries its `path`); the plain
  `cargo xtask check-deps` and the old tree's gates never look at `crates1/`.

### Making another harness tree-aware (about nine lines)

1. In `scenario.toml`, replace `{root}/.local/engine/` and `.local/engine/` in the probe lines by `{engine_out}/` and add
   `tree_aware = true` under `outputs`. If the new tree names the packages differently (for example `pz-sim` disappears), add a
   `[runner.new]` table with the new `crates` and `probes`.
2. In the compare script (and any helper that spells the path), after `ROOT = ...` add `sys.path.insert(0, str(ROOT / "tools"))` and
   `from parity_runner.tree import engine_out  # noqa: E402`, and write `engine_out(ROOT) / "name"` where it had
   `ROOT / ".local" / "engine" / "name"`.
3. A probe in Rust takes its output path from an option (`--out {engine_out}/...`); a probe with a hard-wired default path under
   `.local/engine/` needs the option in the new tree's version of the probe (it is new code there anyway).
4. `python3 tools/parity.py run NAME --tree both` and `python3 tools/l0_verify.py verify harnesses` must then agree with the freeze.

### What did not work as the design assumed, and what is not done

- **No mechanical edit of all 52 scenario files.** The design (12.5) says the literal paths in about 60 scenarios and compare
  scripts become `{engine_out}` in one change. About 45 compare scripts and several Rust probes spell the path in their own
  way, and a wrong edit would only show when a harness runs against goldens that are absent on some machines. Six were migrated and
  proven identical (below); the runner leaves the others out of `--tree new`, so nothing can write into the old tree's folders by mistake.
- **The probes of the old tree keep their hard-wired defaults** (for example `.local/engine/map_dump.jsonl`); only the harnesses
  that pass an output option moved to `{engine_out}`.
- **`{engine_out}` is not `.local/engine/<tree>/<harness>/`** (12.5 said so): the old tree's folder had to stay `.local/engine` for
  the freeze to hold, and the harness name is already part of each path.
- **The sync guard hashes with git, not SHA-256**, so `xtask` gains no dependency (a `sha2` edge would also have rewritten the
  root `Cargo.lock` and staled every cached pass).
- **`check-plugins` is not built**: it needs a plugin crate to check (K2). `check-tree` and `check-silence` scan the whole
  repository, so `--tree` does not change them; `check-shared` is the same.
- **The data gate and the world gate have no `--tree` option** (12.5 said they follow it): their probe lines come from the same
  `scenario.toml` and will follow `{engine_out}` when the harnesses they run are migrated; the option is added with the first
  step that needs a gate on the new tree.
- **The 1, 2, 8 thread and chaos runs of L0's exit line** cannot exist before the new core (see the traces above); the second-run
  check (identical) is done.
- `parity.py status --tree new NAME` fails on argument order (`NAME` must come before the option: `status NAME --tree new`), the
  same as every other option of the runner; not changed.

### Evidence that nothing changed in the old tree

Before: the freeze above, taken with the unchanged runner. After step T (runner, 52 scenario files, six compare scripts, xtask,
`crates1/` added):

- `python3 tools/parity.py run nav_paths nav_map_paths zombie_senses world_doors zombie_population --fresh`: five PASS and the sha256 of
  all 726 output files equal to the freeze (`python3 tools/l0_verify.py verify core`), the four state traces equal.
- `python3 tools/l0_verify.py verify --all` (9 min 43 s): traces, core, static, all 49 harnesses (3,393 files), the world gate (342 shots) and
  the data gate (24 dumps) all **same**; the only difference was the 16 new xtask tests, now frozen.
- `python3 -m unittest tests/test_parity_runner.py`: 72 tests (51 before; 21 new for `--tree`, `[runner.new]`, the new tree's crate graph and
  cache key, `both`, and the helpers). `cargo test -p xtask`: 45 (29 before). `cargo test` in `crates1/`: 1.
- `cargo xtask check-deps`, `check-deps --tree new`, `check-tree`, `check-silence`, `check-shared`, `python3 tools/spec_names.py --check`
  (0 B), `python3 tools/regen_tables.py --check`, `rustfmt` on every file touched, `cargo clippy -D warnings` on `xtask`, the
  example and `crates1/`: all clean.
