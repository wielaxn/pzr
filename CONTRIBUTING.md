# Contributing to pzr

Thanks for helping. pzr is Project Zomboid rewritten in Rust, and the rule that shapes everything is that **it plays like the
original**, checked against the real game, not against memory or the wiki. This page is the short version of how we work.
Questions: [TODO Discord or discussions link]. Bugs: [issues](https://github.com/wielaxn/pzr/issues).

This repository holds the game (client and dedicated server), plus the tools, specs, tests and docs that build and check it. It
contains no Project Zomboid code, art, sound, maps, scripts or Lua, and neither may a contribution.

> **Status: the project is still private and not open to outside contributions.** This page describes how contributing will work at
> release. Fill the [TODO] items before the repository goes public ([docs/clean-room.md](docs/clean-room.md), "Before anything goes
> public").

## Build it

You need Rust (a recent nightly for now), a C compiler (the patched LuaJIT builds from source), Python 3.10+ for the tools, and a
GPU with Vulkan. The game is never downloaded: the port reads **your own copy** of Project Zomboid, as described in
[Build from source](README.md#build-from-source).

```sh
git clone https://github.com/wielaxn/pzr.git
cd pzr/crates          # the Cargo workspace of the engine; the repository root has no Cargo manifest
cargo build --workspace
cargo test --workspace
```

The harnesses compare against the original game running headless (the "oracle"). They need your own install; see
[docs/parity/oracle.md](docs/parity/oracle.md). Without it, the unit tests and the dependency and tree checks still run.

## The original first

Wherever the original has a behaviour, the original is the specification. "Parity" means this project gives the same results as the
pinned build ([research-lock.json](research-lock.json)) for the same inputs, checked by a **harness** (`tools/parity/<name>/`): the
original runs a scenario and records its output, this project runs the same one, and a compare script says whether they agree.
Where the original is random, parity means matching distributions, not the same random sequence.

- **Facts, not assumptions.** The game has changed a lot over the years and the pinned build is a recent prerelease. What you
  remember about it, or read on a wiki or in an older version's notes, is a pointer to look at, not an answer. Measure it with the
  oracle or read the pinned build's own data.
- **Gameplay changes come with a harness**, new or extended, so the next change can't silently break them. Copy a nearby one
  ([docs/parity/workflow.md](docs/parity/workflow.md), [docs/parity/runner.md](docs/parity/runner.md)).
- **Every deliberate difference is a switch.** If you reproduce an odd behaviour of the original, fix a bug in it, or add a
  look-only improvement, it gets a row in the registry ([docs/parity/fixes.md](docs/parity/fixes.md)) and its own setting under a
  profile ([docs/design/engine-settings.md](docs/design/engine-settings.md)). The default profile must not change what the original
  does in ways players rely on.
- **Everything players run is Rust.** Python is fine for dev tools and harness drivers, never for player-facing code.
- **Tabs.** Rust is indented with tabs (`rustfmt.toml`); `cargo fmt --all` does it.
- **Readable code.** Plain names in gameplay terms, small functions, named constants with their source
  ([docs/dev/conventions.md](docs/dev/conventions.md)).

## Clean room: what you may read

pzr is written from specs, oracle measurements and public documentation, not from the original's source. This matters legally and
we enforce it ([docs/clean-room.md](docs/clean-room.md)):

- **Implementers** (most contributors) write code from the specs in `spec/` and from oracle outputs. **Do not open decompiled
  source of the game**, and do not paste or paraphrase it. If a rule is unclear, write the question in `spec/QUESTIONS.md` in
  behaviour terms and stop on that rule.
- **Spec writers** may read the game's decompiled source and shipped Lua to find out what it does, and write the behaviour down in
  our own words: no copied code, no class or method names, no pasted comments. A person or tool that has read the source for a
  behaviour must not also write the implementation of that behaviour. Say which role you are in your pull request.
- **Ported work** (`origin: ported`, marked in the ledger and kept in its own module) may be written with the source open, and is
  the first thing replaced before any release.
- **Never commit game material**: jars, assets, scripts, Lua, decompiled source, golden oracle outputs, prepared caches. `.local/`
  is gitignored for that reason, and `cargo xtask check-tree` rejects them.

## Only original code, or code whose licence allows it

pzr is MIT. Another project's source may be read and used **only when that project's licence allows it**:

- **Allowed:** MIT, MIT-0, BSD-2-Clause, BSD-3-Clause, 0BSD, ISC, zlib, Apache-2.0, Unlicense, CC0-1.0.
- **Off limits, even to read:** GPL, LGPL, AGPL, MPL, EPL, the Creative Commons licences other than CC0, custom or "source
  available" licences, all rights reserved, and any project with no licence or an unclear one. Do not read, copy, translate or
  paraphrase their source, and do not send code an AI tool wrote from it.
- **Say it in the pull request:** the project, a link to the commit, its licence, and what you read or copied. Copied or adapted code
  keeps its copyright line and licence notice, and gets an entry in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Mods, launchers and optimisation projects for the original game are reference only: read what they changed and why, then build it
yourself from a spec. Do not copy their code, configuration or scripts.

## Before asking for review

Run the checks and paste their output into your pull request:

```sh
(cd crates && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
cargo xtask check-deps        # the crate dependency graph stays one-way (from the repository root)
cargo xtask check-tree        # no game material in the repository
cargo xtask check-silence     # launchers silence the audio
python3 tools/parity.py run   # the harnesses your change affects (needs your own install)
```

[TODO] `python3 tools/pr_ready.py` will run the right subset and print the block to paste; until it exists, run the list above.

## Claim before you start

[TODO] Work is tracked in issues and in [docs/plans/roadmap.md](docs/plans/roadmap.md). Before you start, comment on the issue that
you are taking it. A claim with no open pull request is released after a few days. Open a draft early.

## Pull requests

- **Small.** One change per pull request, under about 500 lines where you can. Split bigger work into pieces that each make sense.
- **Say what and why**, which spec rule or ledger row it implements, the harness that shows it, and screenshots for anything you can
  see (ours against the original's, with the heatmap).
- **Tick its kind:** `parity` (now matches the original), `bug`, `perf`, `feature`, `extra` (project-only, off by default),
  `tooling`, `docs`, `spec`.
- **Specs state behaviour, not structure.** No pasted code, no class or method names from the original, every constant with an
  oracle, data-file or public-document source ([docs/parity/spec-guide.md](docs/parity/spec-guide.md)).
- **Do not loosen a harness to make a change pass.** The harnesses are the specification. A threshold may only be tightened; if one
  must move, say why in the pull request.

## Bugs of ours do not go to The Indie Stone

If a bug cannot be reproduced in the unmodified original Project Zomboid, it belongs to this engine and to us alone. Do **not** send
anything about it, or about this project or its engine, to The Indie Stone (forums, issue tracker, Discord, mail): it is useless
information to them and it only makes noise for them. Report it in our [issues](https://github.com/wielaxn/pzr/issues). Only a bug you
have reproduced in the original game, with no part of this project involved, is theirs to hear about.

## Talk to us

[TODO Discord or discussions link] for questions and ideas, [issues](https://github.com/wielaxn/pzr/issues) for bugs.
