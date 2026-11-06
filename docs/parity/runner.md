# Parity runner

`tools/parity.py` runs the harnesses in `tools/parity/<name>/`, remembers which ones passed, and picks the ones a
change can affect. Python 3.11+, standard library only; the code is the package `tools/parity_runner/`. Tests:
`python3 -m unittest tests/test_parity_runner.py`. Pattern modelled on Horizon's runner (read for ideas, own code).
How a harness is built is in [workflow](workflow.md); the oracle side is in [oracle](oracle.md).

```
python3 tools/parity.py list [--changed-files FILE]     harnesses (and, with the file, those the paths can affect)
python3 tools/parity.py status                          up to date, stale (and why) or blocked, plus the last result
python3 tools/parity.py run [names...]                  probes, then compare; PASS/FAIL per harness and a summary
python3 tools/parity.py --changed-files FILE --list     same as `list --changed-files FILE` (`--status` likewise)
python3 tools/parity.py run NAMES --tree old|new|both   pick the source tree (default old; see "Two trees" below)
```

`run` options: `--all` (every harness, `named_only` ones too, ignoring passes), `--failed` (only those whose last run
failed), `--fresh` (run the selected harnesses even if up to date), `--changed-files FILE` (only the harnesses the
listed paths can affect), `--oracle` (see below), `-j N` / `--jobs N` (default 4), `--tree old|new|both` (see "Two trees"). Without names, `run` takes every
harness except `named_only`; up-to-date ones print `SKIP name: up to date, skipped`. Exit status 0 only when every
selected harness passed or was skipped; 1 for any FAIL or BLOCKED; 2 for a usage error (unknown name, no cargo).
A broken `scenario.toml` is printed as `problem: ...` on stderr and makes the exit status non-zero.

## Harness schema (`scenario.toml`)

The runner reads the fields below and ignores the rest, so a harness keeps its own sections (data_items has
`[engine]` and `[compare]` for its compare script).

```toml
[harness]
name = "data_items"        # must equal the folder name; `list`, `status` and `run` are reserved
tier = "exact"             # exact | statistical | free
spec = "spec/data/..."     # optional, informational

[oracle]                   # leave out when the harness needs no golden run
scenario = "items_dump"    # the id given to tools/oracle/run.py --scenario
runs_required = 2          # valid golden runs for the pinned build needed before one is trusted (default 1)
golden_dir = "..."         # optional; default <golden root>/<scenario>, root from .local/config.toml [scratch] golden
args = ["--samples", "6"]  # optional extra arguments for tools/oracle/run.py
timeout_s = 900            # optional, per oracle run

[runner]                   # new table; compare is required
crates  = ["pz-data"]      # package names the engine side exercises (dependencies are found by the runner)
inputs  = ["spec/x.md"]    # extra files, folders (recursive) or globs, relative to the repository root
probes  = ["cargo run -p pz-items --release --example items_probe -- items"]   # run in order from the repository root
compare = "python3 tools/parity/data_items/compare.py --strict --golden {golden}"   # exit 0 = pass
timeout_s = 1800           # optional, per command
```

Command lines are split like a shell would (no shell is involved). `{golden}` is the golden run folder the runner
chose, `{golden_id}` its id, `{root}` the repository root, `{engine_out}` the folder the engine side writes under
(`<root>/.local/engine` on the old tree, `<root>/.local/engine/new` on the new one; see "Two trees"). Passing `{golden}` to the compare script is what makes the
pass cache and the comparison refer to the same run. Engine probes are `crates/<crate>/examples/probe` binaries.
Each command's output goes to `.local/parity-runner/logs/<name>.log`; the first probe or compare that exits non-zero
fails the harness, with one exception: a compare command that exits **3** says it cannot run here (its golden runs,
install or other inputs are missing). The harness is then BLOCKED, not failed, no pass is recorded, and the exit
status of `run` is 1 as for any BLOCKED. Probes cannot block. The last line of the compare output that starts with
`result: ` (prefix removed) is shown after the PASS, FAIL or BLOCKED line of the harness, for a one-line count.

A harness whose golden is several case-file runs rather than one oracle scenario (`sim_items`, `sim_body`) leaves out
`[oracle]`, lists the golden folders as `inputs` (globs such as `.local/golden/sim/items_*`) and has its compare script
check them and exit 3 when they are missing. The probe may be `env VAR=value cargo test ...` (no shell is involved, so
`env` sets variables; `{root}` gives an absolute path, as cargo runs tests from the package folder).

`tools/parity/runner.toml` (optional, keep it short; every entry needs a reason):

```toml
[[known_flaky]]    # a failing run is repeated once from scratch; a pass then counts and is shown as RETRIED
name = "..."
reason = "..."
[[named_only]]     # never selected by a plain `run`, `--failed` or `--changed-files`; runs when named or with --all
name = "..."
reason = "..."
```

Fix the cause of a flaky harness, then remove its entry ([workflow](workflow.md)). The summary prints a
`RETRIED name: ...` line for each retry. A harness not listed is never retried.

## Two trees (`--tree`, ECS port)

[ECS design](../design/ecs.md) section 12 builds a second Cargo workspace, `crates1/`, beside `crates/`. `--tree old|new|both`
(environment `PZR_TREE`, default `old`) says which tree a command acts on. With no flag nothing differs from before: no new
state folder, no new output folder, the same cache keys.

| | old (`crates/`) | new (`crates1/`) |
|---|---|---|
| Cargo workspace | the root manifest | `crates1/Cargo.toml`: every `cargo` command of a scenario (also behind `env VAR=x cargo ...`) gets `--manifest-path crates1/Cargo.toml` after its subcommand |
| `{engine_out}` | `.local/engine` | `.local/engine/new` |
| runner state and logs | `.local/parity-runner/` | `.local/parity-runner/new/` |
| cache key, crate graph | the root workspace | `crates1/` plus the crates of the old tree it depends on by path (the shared libraries of group A, ecs.md 12.3a), so a change to a shared crate stales both trees |
| harnesses | all | those with `tree_aware = true` |

Every probe and compare command also gets the environment variables `PZR_TREE` (`old` or `new`) and `PZR_ENGINE_OUT` (the
absolute `{engine_out}`); a compare script that reads engine files imports `engine_out` from `parity_runner.tree` and does not
spell `.local/engine` (the five freeze harnesses `nav_paths`, `nav_map_paths`, `zombie_senses`, `world_doors` and
`zombie_population` do so already; the rest follow when their plugin is ported, then their `tree_aware` line is added).

Scenario fields (all optional):

```toml
[runner]
tree_aware = true                  # the harness also runs on the new tree: commands use {engine_out}, the compare script reads PZR_ENGINE_OUT
outputs = ["nav_paths"]            # files, folders or globs under {engine_out} that the probes write (all harnesses declare them; used by --tree both and by tools/l0_verify.py)

[runner.new]                       # replaces the same-named [runner] fields on the new tree; needs tree_aware = true
crates = ["pz-zombies"]            # e.g. `pz-sim` disappears into plugins: the probe moves to another package
probes = ["cargo run -p pz-zombies --release --example zombie_probe -- --scenarios {engine_out}/zombie_senses/scenarios.jsonl --out {engine_out}/zombie_senses/rows.jsonl"]
```

`[runner.new]` may hold `crates`, `inputs`, `probes`, `compare`, `timeout_s` and `outputs`. Package names are the same in both
trees, so most harnesses need no table. A harness that is not `tree_aware` runs on the old tree only: `--tree new` leaves it
out, naming it there is a usage error (exit 2), and `--tree both` prints `NEW-SKIP name` and runs it on the old tree.

`--tree both` runs the selected harnesses on the old tree, then on the new one (`== tree old`, `== tree new` headings), then
compares, for every harness that passed or was up to date on both, the files its `outputs` name: the same relative path under
`.local/engine` and `.local/engine/new` must hold the same bytes. The report is `SAME name (N files)`, `DIFFERENT name: k of N
files differ` with the first differing file and line (up to five files), or `NOCOMPARE name` when no `outputs` are declared.
A difference makes the exit status 1; an accepted one needs a line in the roadmap with the reason (ecs.md 12.5). Statistical
harnesses are compared the same way (the new tree keeps the old random streams, so equal seeds give equal rows).

The data gate and the world gate still read `scenario.toml` as the old tree runs it; a `--tree` option for them is added with the
step that needs it (the world plugin's step for the data gate, the renderer's for the world gate).

## Pass cache

A harness's key is the SHA-256 of:

| Group | Contents |
|---|---|
| harness | every file in `tools/parity/<name>/` (the scenario, compare script, README) |
| inputs | the files its `inputs` name |
| crates | every file of each declared crate and of every workspace crate it depends on (all dependency kinds, from `cargo metadata`), plus the root `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml` and `rust-toolchain.toml` |
| pinned | build id, jar SHA-256 and version from `research-lock.json` (not the rest of the file) |
| golden | the id of the golden run it compared (empty when it has no oracle scenario) |

A recorded pass stands until the key changes. A failure at an unchanged key removes the pass. State is
`.local/parity-runner/state.json` (JSON, written to a temporary file and renamed, under a file lock): the last result
of each harness and its pass record, which keeps the per-file digests so `status` can say what changed, for example
`stale: crates changed: crates/core/src/lib.rs`. What the key does not cover: the user's install (pinned by the jar
hash), tools the harness calls outside its folder (list them as `inputs`), and files a probe reads from places the
runner cannot see. Note for the data_items probe: it takes the discomfort factor from the newest oracle scratch
folder unless given `--sandbox-vars`; that file is not in the key.

## Which harnesses a change affects

`--changed-files FILE` reads one repository-relative path per line (`git diff --name-only main > FILE`). A harness is
affected by a path that is: in its own folder; one of its declared inputs; in a crate it declares or in any workspace
crate it depends on (so a change to `pz-core` reaches a harness that declares `pz-data`, which depends on it, but a
change to `pz-sim` does not reach it); a workspace build file (Rust harnesses only); `research-lock.json`; the runner
itself; or the oracle runner or scenario mod (harnesses with an oracle scenario). `list --changed-files` prints the
first reason for each.

## Oracle step

A harness with an oracle scenario compares the latest valid golden run for the pinned build: its `meta.json` says
`valid: true`, the right scenario, build id and jar SHA-256, and it has `snapshots.jsonl`; `discarded/` is skipped.
If fewer than `runs_required` valid runs exist, the harness is BLOCKED and the message says how many exist. The runner
starts the oracle server only when given `--oracle`; then it calls `tools/oracle/run.py --scenario <id>` once for each
missing run (at least one), before any harness runs. It refuses (the harness stays blocked) when `pgrep` shows a game
server or client already running, or when another runner holds `.local/parity-runner/oracle.lock`. A failed oracle run
is not retried by the runner. `--fresh` reruns harnesses against the existing golden run; it never starts a server.

## Parallelism

Up to `--jobs` harnesses run at once (threads, each command a subprocess in its own process group; `cargo` serialises
builds with its own lock). Oracle runs happen first and one at a time, so at most one oracle server runs, whatever
`--jobs` says. A command over its `timeout_s` is killed with its group.

## Limits (first version)

- Dependencies are declared in `scenario.toml`, not traced; an undeclared input does not invalidate a pass.
- Whole crates, not files a probe reaches, are hashed: any file of a dependency reruns the harness.
- No sharding, repeat runs, remote hosts or shared passes between worktrees; no memory-aware admission.
- Statistical-tier harnesses run as one compare command; running N seeds is the harness's job.

## The data gate (`tools/parity/data_gate.py`)

A second guard beside the pass cache, for changes that must not alter what the data and map readers produce (the `pz-data`
split, [data-split](../design/data-split.md) section 6, step S0). The pass cache says a harness still passes; the gate says the
engine dumps are **byte-equal** to a baseline and no test was lost. Model: `tools/parity/render_scene/world_gate.py`. Standard
library plus `tools/parity_runner/` (scenario reading, golden lookup, hashing, logged runs).

```
python3 tools/parity/data_gate.py capture NAME [--only NAME ...] [--keep] [--no-tests] [--test-crates CRATE ...] [--jobs N]
python3 tools/parity/data_gate.py compare BASELINE NEW [--allow-new] [--no-tests] [--baseline-count CRATE=N ...]
python3 tools/parity/data_gate.py twice NAME [--only NAME ...] [--with-tests]
python3 tools/parity/data_gate.py --self-test
```

- `capture` runs the `probes` of every harness whose `crates` list `pz-data`, `pz-content`, `pz-data-text`, `pz-data-options`, `pz-data-appearance`, `pz-data-characters`, `pz-data-entity-scripts`, `pz-data-maps`, `pz-data-tiles` or `pz-data-items` (`DATA_CRATES` in the tool; each step that moves a harness to a new crate adds its name), plus `data_items` (probe in `pz-items`), in
  scenario order, then hashes the files its `[engine] output` / `outputs` name. Probe lines are read from `scenario.toml`, so
  a harness edited by a step is gated with its new commands. `{golden}` is filled as the runner does; a harness with no probe
  (`mods_load_baseline`) is listed as skipped. The extra probes in `EXTRA_PROBES` (a subcommand no harness runs) are run too:
  when a step moves one, edit its command there. Then `cargo test -p CRATE --lib` for each of `--test-crates` (default: the
  crates the split touches). Output: `.local/engine/data_gate/NAME/gate.json` (hash, bytes and lines of each dump; passed,
  failed and ignored of each crate; git head, number of changed files, a hash of `crates/` and the build files), `logs/`, and
  with `--keep` the dumps (`dumps/`, about 100 MB). A finished capture is never overwritten. A capture fails when a probe exits
  non-zero, leaves a dump it did not rewrite, or `crates/` changes while it runs.
- `compare` lists each dump that differs (hash, bytes, lines; with `--keep` copies on both sides, the first differing line),
  each dump in only one capture (`--allow-new` accepts new ones in NEW), each crate whose test count changed, and the sum over
  the recorded crates. Exit 0 only when no dump differs, no test failed and the sum did not drop (tests move between crates in a
  split; they must not vanish). `--baseline-count CRATE=N` gives the baseline the count of a crate it did not record, measured
  before the step, for a step that moves a test into such a crate (A3: `--baseline-count pz-sim=28`).
- `twice NAME` captures `NAME-a` and `NAME-b` (dumps only unless `--with-tests`; both with `--keep`) and fails on any dump that
  differs. A dump that is not deterministic must be normalised or excluded in `NORMALISERS` / `EXCLUDED_DUMPS` of the tool,
  each with its reason; none is listed there without a measured one.
- Do not run the gate and `tools/parity.py run` at the same time: both rewrite the same files under `.local/engine/`. Cargo
  runs with `CARGO_BUILD_JOBS` (`--jobs`, default 4) and the gate waits while less than `--min-available-gb` (default 4) is free.
