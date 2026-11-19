# pzr: a map for agents

A private, clean-room Rust reimplementation of Project Zomboid, pinned to one game build. The game's own Lua
(UI, crafting, farming and the rest) runs unmodified from the user's install on a Rust Lua runtime, and Lua mods
run the same way; the Rust engine provides the API that Lua calls. There is no Java mod support. Read
[docs/clean-room.md](docs/clean-room.md) before doing anything. It decides what you may read and write.

## Rules that bite

- **Pick a role and a track first** (docs/clean-room.md). One role per session. Skills: `spec-writer`,
  `implementer`, `harness-author`, `version-port` in `.claude/skills/`.
  Track C (clean): build from specs and oracle outputs only; do not open the decompiled source in
  `../pzr-reference/` or the shipped Lua's behaviour for that work. Track P (ported): you may read the
  decompiled Java and the shipped Lua while writing (owner decision, 2026-11-03), but mark the work
  `origin: ported` in the ledger and provenance and keep it in its own module, so it can be replaced before any
  release. A session that read the source for a behaviour must not write Track C code for it.
- **Write readable code in `crates/`** (docs/dev/conventions.md, "Readability"): plain names in gameplay terms, small
  functions, one rule per function, named constants. `spikes/` is exempt.
- **Keep `docs/plans/roadmap.md` current.** Set a step's status when you start and finish it, and add a dated log
  entry (role, what changed, paths, evidence, what is left). Append only.
- **Never commit game material**: jars, assets, Lua, scripts, decompiled source, golden oracle outputs, `.local/`.
- **Specs state behaviour, not structure.** No pasted code, no class or method names from decompiled source.
  Never copy comments or text from the original's source, on either track.
  Every constant needs an oracle, data-file or public-doc source.
- **Tag every difference from vanilla.** Any non-vanilla change, even an optimization, gets a one-line `pzr:` comment tag and a registry row in
  the same change (docs/dev/conventions.md, "Tags for non-vanilla changes"; registries `docs/parity/fixes.md` and `docs/parity/deviations.md`;
  check `python3 tools/check_tags.py`). Tags state behaviour and reason, never the original's code.
- **Tag every difference from vanilla.** Any non-vanilla change, even an optimization, gets a one-line `pzr:` comment tag and a registry row in
  the same change (docs/dev/conventions.md, "Tags for non-vanilla changes"; registries `docs/parity/fixes.md` and `docs/parity/deviations.md`;
  check `python3 tools/check_tags.py`). Tags state behaviour and reason, never the original's code.
- **Nothing important lives only in a final report.** Every "not done", "not run", "needs review" and owner-decision item goes into `spec/QUESTIONS.md`, the queue (`docs/plans/agent-queue.md`, under "Needs owner review" for owner decisions) or a registry row before the report is sent; the roadmap log entry says where. The lead checks it when summarising.
- **Keep the status pages current.** When a task finishes, update the milestone line (`docs/plans/milestones.md`) and the checklist lines (`docs/plans/checklist-to-pz.md`) it changes, in the same change, with the date; name both files in the roadmap log entry or say that no line changes.
- **Move the ledger rows your change touches** (docs/dev/conventions.md, "Ledger tags"): `implemented` with a code path and a test, `verified` only with a golden comparison of our code against the stock and its run, `spec-verified` only for a spec model; add a `// ledger: ID` tag at the test, a dated note; run `python3 tools/check_ledger.py --changed` and `python3 tools/ledger_counts.py --write`; name the rows in the roadmap entry.
- **Parity is statistical where the game is random.** Do not chase random-draw order.
- **Silence the game.** Our client plays sound **by default** (owner, 2026-11-10), and Xvfb does not mute audio: every
  client an agent or tool starts must pass `-nosound` (the stock's word, in front of `pzr`) or set `PZR_AUDIO=nosound`, or it plays on the owner's real
  speakers. The stock game needs `silent_audio_env`. See docs/parity/oracle.md, "Audio must be silenced". Never touch
  other apps' streams.
- **Never launch the game through Steam.** No `steam://` URL, no `steam -applaunch`, no `projectzomboid.sh` or any start script of the real install, nothing run against `~/.local/share/Steam`: Steam shows a dialog on the owner's screen and may start the real game with his profile. The stock runs only through the oracle tooling (`tools/oracle/*`) on the copy in `.local/oracle-install`, private display, `silent_audio_env`, resource guard, scratch home. If the tooling cannot pass an argument, report it as unmeasured. (Owner, 2026-11-12: a subagent tried a Steam launch.)
- **No windows on the owner's screen.** SDL3 opens a Wayland window when `WAYLAND_DISPLAY` is set, even with a private
  `DISPLAY`. Start a window client only through `tools/parity/client_window/run_client.py` (private Xvfb, `WAYLAND_DISPLAY`
  removed) or window-less (`pzr script FILE --then-exit`, offscreen examples); never straight from the shell.
  `.claude/settings.json` points the display variables at nothing so an unguarded start fails.
- **The command line has two layers** (docs/plans/cli.md, spec/ui/command-line.md; D243). The stock's arguments (`-cachedir=`, `-nosound`, `-servername`, `-ip`, `-port`, `+connect`, `+password` and the rest of its table) stand in front, in the stock's spelling; everything of ours stands behind the bare word `pzr`, as a command with its own options (`pz-client -nosound -cachedir=DIR pzr view r_zoom --frames 3`, `pz-server -port 0 pzr run --ticks 30`; `pz-client` with no argument is the stock's own start, the main menu). A word of ours in front of `pzr` is an unknown option; the commands are listed by `pzr` alone, the options of one by `pzr COMMAND --help`; `cargo xtask check-cli` fails on a caller that still passes a replaced spelling.
- **Keep runs away from the real `~/Zomboid`.** Use a scratch directory per run.
- The project is private. Do not publish, push or share anything outside this machine without the owner asking.
  The owner asks TIS for permission when the project looks good enough to publicise, not only when it is release
  ready. If it looks like that point is near, say so.
- The shell is zsh: an unquoted variable never splits into arguments. Pass flags as an array (`"${F[@]}"`).
- Never `pkill -f '<pattern>'` with a pattern that appears in your own command line. Use `[P]rojectZomboid64`.

## Layout (planned; create as needed)

| Path | Purpose |
|---|---|
| `spec/` | Behavioural specs and `PROVENANCE.md` |
| `crates/` | The engine: one Cargo workspace of 68 packages (own lock file and `target/`; `cd crates && cargo build --release --workspace`). `core/` is the scheduler (`pz-entities`), `plugins/{core,runtime,simulation}/` the plugins, `apps/` the client, the server and the checks that run whole apps, `libs/` the shared libraries of group A (`pz-core`, the `pz-data-*` readers, `pz-content`, `pz-erosion`, `pz-save`, `pz-protocol`, the Lua VM `pz-lua`, `pz-probe-kit`, `pz-log` for the logging facade, `pz-allocator` for the program's memory allocator, `pz-cli` for the stock layer of the command line, `pz-install-finder` for the Steam finder and verifier, `pz-modules` for the module system (manifest, loader, shipped-files check), `pz-data-models` for the model files and `pz-skeleton` for the pose maths) and `pz-stages`. [docs/design/ecs.md](docs/design/ecs.md) sections 12 and 47, [docs/design/architecture.md](docs/design/architecture.md), `crates/DIRECTORIES.md`; `crates/PORTED.md` is a frozen record of the cutover of 2026-11-07 (where the old tests went) |
| `xtask/` | The repository checks (`cargo xtask check-deps\|check-tree\|check-silence`); a package of its own, there is no Cargo manifest at the repository root |
| `tools/` | Harness drivers, oracle runner, similarity gate, public-tree check |
| `tests/` | Unit tests; harness tests |
| `docs/` | Process and design docs; `docs/clean-room.md` is the rulebook |
| `docs/references/` | Other projects, read-only: `horizon/` (Rust Minecraft port), `PZ_Optimization/` (Java mod and benches; its `src/overrides/` is read-denied), `PZO-Launcher/`. The decompiled game is in `../pzr-reference/`, outside this repo |
| `.local/` | Gitignored: pinned install copy, golden oracle outputs, scratch runs |
| `research-lock.json` | Pinned game build and checksums |

## Where the models come from

- Process and harness shape: `docs/references/horizon/AGENTS.md`, `docs/parity-workflow.md`, `tools/parity.py`.
- Oracle game driving and run validity: `docs/references/PZ_Optimization/harness/CLAUDE.md`.
- Horizon is MIT: ideas first, check licence before copying anything. PZ_Optimization and PZO-Launcher are reference only: read for what changed and why, copy nothing (owner decision, 2026-11-03).

## Docs

- [docs/clean-room.md](docs/clean-room.md): roles, source classes, provenance. Read first.
- [docs/design/architecture.md](docs/design/architecture.md): decisions, crate layout, entity storage, Lua boundary.
- [docs/design/data-split.md](docs/design/data-split.md): how `pz-data` was split into the thin core plus the `pz-data-*` kind crates and `pz-content` (done 2026-11-05): crate list, what each holds, corrections found by each step.
- [docs/design/ecs.md](docs/design/ecs.md): proposal (owner decides): the ECS port from the owner's eldritch engine into a second tree `crates1/`, cut over to `crates/` on 2026-11-07 (section 47) (plugins, stages, systems with declared access, single-purpose systems with typed handoff, window and input plugins, networking, cutover plan, storage `hecs` versus an own port, Rust-side modding).
- [docs/design/world.md](docs/design/world.md): `pz-world`, the `WorldView` trait, how a world is built for a seed (map files, basement placement, erosion, saves), migration from the render loader.
- [docs/design/vision.md](docs/design/vision.md): `pz-vision`, the one shared vision implementation (line of sight, cone and circle, seen memory, the server's block): API, measured agreement, what is modelled.
- [docs/design/nav.md](docs/design/nav.md): `pz-nav`, the path finder: API (pure query over a read-only view, costs as data, the answer-delay queue), how a route is made, open extension points, timing.
- [docs/design/lua.md](docs/design/lua.md): Lua runtime, API surface, hooks, compat suite.
- [docs/design/debug-tools.md](docs/design/debug-tools.md): the debug tools as Lua UI over the emulated-Java classes layer, our extras under a debug-gated `pzr` namespace, the security rules (all gated on `-debug`). Design; the research is `spec/ui/debug-mode.md`.
- [docs/design/native-subsystems.md](docs/design/native-subsystems.md): what the original's closed native libraries do and how we specify them.
- [docs/design/audio.md](docs/design/audio.md): audio: the user's installed FMOD loaded at run time, `pz-audio`, silent default, call-trace parity, fallback, task list. Specs in `spec/audio/`.
- [docs/design/mods.md](docs/design/mods.md): Lua mods supported, Java mods not.
- [docs/design/wasm-mods.md](docs/design/wasm-mods.md): wasm mods as plugins on the engine's own API (no SDK, wasmtime, structure and patch version rule, no vanilla promise), and the vanilla-as-a-mod idea. Late, not scheduled.
- [docs/parity/oracle.md](docs/parity/oracle.md): running the real game headless as ground truth.
- [docs/parity/workflow.md](docs/parity/workflow.md): parity tiers, harness anatomy, runner.
- [docs/parity/runner.md](docs/parity/runner.md): the parity runner `tools/parity.py`: commands, harness schema, pass cache.
- [docs/parity/spec-guide.md](docs/parity/spec-guide.md): how to write a behavioural spec.
- [docs/parity/ledger.md](docs/parity/ledger.md): the behaviour ledger.
- [docs/design/parity-policy.md](docs/design/parity-policy.md): original bugs (keep or fix behind one switch each), English reference, render similarity floor.
- [docs/plans/agent-queue.md](docs/plans/agent-queue.md): the queue of agent tasks for the restart after a pause: state check first, ready tasks, later research.
- [docs/parity/sim-coverage.md](docs/parity/sim-coverage.md): how spot-on simulation parity is checked, about 1,760 cases by area, scenario generator.
- [docs/parity/deviations.md](docs/parity/deviations.md): the registry of non-vanilla differences that are not defects (optimizations, implementation differences, extensions), `D###`, tied to `pzr:` tags; includes the retro-tag worklist.
- [docs/parity/deviations.md](docs/parity/deviations.md): the registry of non-vanilla differences that are not defects (optimizations, implementation differences, extensions), `D###`, tied to `pzr:` tags; includes the retro-tag worklist.
- [docs/design/engine-settings.md](docs/design/engine-settings.md): run-time switches for fixes and extras, who decides (server or client), settings file and menu.
- [docs/parity/fixes.md](docs/parity/fixes.md): fixes to original bugs, one switch each; candidates list (renderer included).
- [docs/legal-notes.md](docs/legal-notes.md): how the project reads The Indie Stone's terms (not legal advice), risks, what to ask before release.
- [docs/plans/platforms.md](docs/plans/platforms.md): far-future Xbox and mobile idea, what to keep portable now. Not scheduled.
- [docs/plans/extensions.md](docs/plans/extensions.md): ideas beyond the original (spectator client, time travel debugger with its viewer and trace channels, and others), separate crates, off by default.
- [docs/design/time-and-determinism.md](docs/design/time-and-determinism.md): fixed tick, RNG policy, parallel rules.
- [docs/dev/conventions.md](docs/dev/conventions.md): code rules, including no comments citing the original.
- [docs/dev/running-the-client.md](docs/dev/running-the-client.md): running the window client (`pz-client`), its keys and options, how it presents the renderer's picture, the hidden-display smoke test.
- [docs/dev/tools.md](docs/dev/tools.md): planned dev tools and their models.
- [docs/dev/tool-formats.md](docs/dev/tool-formats.md): shared formats for the render scene and sidecar, scripted input, world snapshot, debug console and profiler output.
- [docs/plans/motion-oracle.md](docs/plans/motion-oracle.md): the motion oracle: stock against ours per update from a key script, without recordings; frame isolation, plain background, Lua first with Java only for gaps; phases from the player's movement to zombies, animals, vehicles and item use.
- [docs/plans/potential-oracles.md](docs/plans/potential-oracles.md): ideas for more oracles with the structure of the motion oracle (zombies, combat, item use, vehicles, animals, scripted render capture, UI capture, audio trace, packet scripts, save round trips, replay recorder, auto-bisect). Not scheduled.
- [docs/plans/logging.md](docs/plans/logging.md): plan for logging on par with the original's logs and better: one facade with levels and categories, zero cost when off (feature flags, null sink), the stock's `console.txt` and `Logs/` files, JSON output, ring buffer on panic. Not scheduled.
- [docs/plans/cli.md](docs/plans/cli.md): the command line: the stock's arguments as the stock spells them, all of ours behind the word `pzr` as commands, the temporary test flags to delete. Plan.
- [docs/plans/to-playable.md](docs/plans/to-playable.md): the order of work from today's engine to a playable game (phases 1 to 5; vehicles, animals and deep crafting after everything else).
- [docs/plans/milestones.md](docs/plans/milestones.md): the MAJOR parts as a checklist (sections A to O, grouped), plus the ladder of what the client can do. A companion to the gap list, which keeps every line.
- [docs/plans/lua-sweeps.md](docs/plans/lua-sweeps.md): two sweeps over the Lua when parity is good: replay every oracle probe in our engine and diff it against its stock golden, and run the shipped scripts on both runtimes. Plan; the inventory (SW1) is done: [docs/parity/probe-inventory.md](docs/parity/probe-inventory.md) (rebuild with `python3 tools/parity/probe_inventory/build.py`).
- [docs/plans/checklist-to-pz.md](docs/plans/checklist-to-pz.md): the gap list (not a roadmap): per feature what exists and what is missing across research, code, drawing, sound, UI, network and save, the stock features on no list, counts, and the research items queued from it.
- [docs/plans/roadmap.md](docs/plans/roadmap.md): project steps, status and progress log. Update it when you start or finish a step.
- [docs/plans/enhanced-rendering.md](docs/plans/enhanced-rendering.md): late idea for an opt-in enhanced rendering layer over a parity baseline. Not scheduled.
- [docs/plans/desync.md](docs/plans/desync.md): far-future plan to reduce multiplayer desync. Not scheduled.
- [docs/performance/approach.md](docs/performance/approach.md): where the speed comes from and the benchmark gate.
- [docs/performance/parity-cost.md](docs/performance/parity-cost.md): what keeping parity costs in memory and run time, measured rows only.
- [docs/versioning.md](docs/versioning.md): the pinned build and how to port to a new one.

## Status

The engine is under way: see `docs/plans/roadmap.md` for what is done and the log. Pinned build recorded in `research-lock.json`. The decompiled tree is moved out to
`../pzr-reference/` and read-denied here. The data layer is the thin `pz-data` core (script format, XML, tables) with one `pz-data-*` crate per kind of file and `pz-content` above them (split finished 2026-11-05, [data-split](docs/design/data-split.md)); generated tables and case files are made by `python3 tools/regen_tables.py`.
