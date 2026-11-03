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
```

`run` options: `--all` (every harness, `named_only` ones too, ignoring passes), `--failed` (only those whose last run
failed), `--fresh` (run the selected harnesses even if up to date), `--changed-files FILE` (only the harnesses the
listed paths can affect), `--oracle` (see below), `-j N` / `--jobs N` (default 4). Without names, `run` takes every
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
chose, `{golden_id}` its id, `{root}` the repository root. Passing `{golden}` to the compare script is what makes the
pass cache and the comparison refer to the same run. Engine probes are `crates/<crate>/examples/probe` binaries.
Each command's output goes to `.local/parity-runner/logs/<name>.log`; the first probe or compare that exits non-zero
fails the harness.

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
