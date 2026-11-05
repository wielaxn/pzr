<!-- Opened by an AI agent? First line: "> 🤖 Opened by <your GitHub login>'s AI agent (<tool, model>), not by <your GitHub login> personally." Use your own login, not someone else's. -->

## What and why

<!-- What this changes, and why. Link the issue it fixes ("Fixes #123"). -->

## Kind

<!-- Tick one: it sets the pull request's label (CONTRIBUTING.md "Pull requests"). -->

- [ ] parity: pzr now does what the original does (pinned build)
- [ ] bug: a crash or a breakage
- [ ] perf: faster, or less memory
- [ ] feature: something new for players
- [ ] extra: pzr-only, off by default (an extension or a switch)
- [ ] spec: a behavioural spec, oracle probe or ledger change
- [ ] tooling: tools, CI, tests, harnesses
- [ ] docs

## Original reference

<!-- The spec rule or ledger row this implements (spec/..., e.g. data.maps.rooms.001), the oracle run id or data file it was measured
     from, and the harness that checks it (tools/parity/<name>). "pzr-only" for a feature the original doesn't have; "none" for
     tooling or docs. Facts about the pinned build, not memory of the game. -->

## Did you read the original game's code?

<!-- Why: whoever reads the original's code and whoever writes the code for that behaviour must be different people, so the code
     cannot accidentally follow the original's structure. This is not an accusation of copying. This keeps the project clean-room (CONTRIBUTING.md "Clean room: what you may read"). It applies to people and to AI tools alike.
     Tick one. "Code" means the game's decompiled Java or its shipped Lua, not its documentation, data files or wiki. -->

- [ ] No: I wrote this from the specs (`spec/`), oracle measurements and public documentation.
- [ ] Yes, to find out what it does and describe that in a spec in my own words (no copied code, comments, class or method names).
      Someone who has not read it writes the code from my spec; I do not write the code for the behaviour I read.
- [ ] Yes, and I wrote the code with it open: I marked it `origin: ported` in the ledger and kept it in its own module.
- [ ] Not about the original's behaviour (tooling, docs).

## Deliberate differences

<!-- If this reproduces an odd behaviour of the original, fixes a bug in it, or adds a look-only improvement: the registry row
     (docs/parity/fixes.md, Q###), its switch and its namespace. "none" otherwise. -->

## Other projects' code

<!-- "none", or for each project you read or copied from: its link at the commit, its licence (only MIT, BSD-2-Clause,
     BSD-3-Clause, Apache-2.0, ISC, zlib, 0BSD, MIT-0, Unlicense or CC0-1.0), and what you took.
     CONTRIBUTING.md "Only original code, or code whose licence allows it". -->

## Self-check

<!-- Paste the output of the checks (CONTRIBUTING.md "Before asking for review"): cargo fmt, clippy, test, `cargo xtask check-deps`,
     `cargo xtask check-tree`, and the harnesses your change affects (python3 tools/parity.py run). [TODO] `tools/pr_ready.py` will
     print one block for all of it. -->

## Screenshots

<!-- For anything players see: the original's frame, ours, and the heatmap, with the scene name. Delete this section otherwise. -->

<!-- Please tick "Allow edits by maintainers": small fixups get pushed directly instead of a round trip. See CONTRIBUTING.md. -->
<!-- Never include game files, decompiled source, golden oracle outputs or prepared caches. -->
