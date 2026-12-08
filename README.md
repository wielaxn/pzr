<p align="center">
  <img src="docs/media/banner.webp" alt="[TODO banner: the project in one picture]" width="100%">
</p>

<p align="center">
  <a href="https://discord.gg/kfGYvgfazq"><img src="https://img.shields.io/badge/chat-Discord-5865F2?logo=discord&logoColor=white" alt="Join the Discord"></a>
  <a href="[TODO CI URL]"><img src="[TODO CI badge]" alt="CI"></a>
  <img src="https://img.shields.io/badge/Project%20Zomboid-Build%2042.22-informational" alt="Project Zomboid Build 42.22">
  <img src="https://img.shields.io/badge/Rust-nightly-B7410E?logo=rust&logoColor=white" alt="Rust">
  <!-- ledger-badge:start --><a href="#project-status"><img src="https://img.shields.io/badge/ledger%20verified-37%25-informational" alt="Ledger rows verified: 1219 of 3324"></a><!-- ledger-badge:end -->
  <a href="#project-status"><img src="https://img.shields.io/badge/player--visible%20gaps-[TODO N]%20open-[TODO colour]" alt="Player-visible gaps open"></a>
  <img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-[TODO]" alt="Linux, Windows and macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B2F7E" alt="MIT licence"></a>
</p>

<p align="center">
  <a href="https://discord.gg/kfGYvgfazq"><b>Discord</b></a> ·
  <a href="[TODO website]"><b>Website</b></a> ·
  <a href="#download"><b>Download</b></a> ·
  <a href="[TODO docs]"><b>Documentation</b></a> ·
  <a href="[TODO releases]"><b>Release notes</b></a> ·
  <a href="docs/plans/roadmap.md"><b>Roadmap</b></a> ·
  <a href="#project-status"><b>Project status</b></a> ·
  <a href="#contributing"><b>Contributing</b></a>
</p>

# pzr

**Join the [Discord](https://discord.gg/kfGYvgfazq)** for questions, testing and news.

Project Zomboid, Build 42.22, rewritten in Rust. The same rules, the same world, the same Lua, checked against the original
game by <!-- harness-count:start -->72<!-- harness-count:end --> differential harnesses, and [TODO: one honest sentence on what it adds: for example native performance,
a cleaner mod story, platforms the original never reached, original servers and clients that can join each other]. Free, open source
and unofficial.

> Not an official Project Zomboid product, nor approved by or associated with The Indie Stone. This project contains no Project
> Zomboid code, art, sound, maps, scripts or Lua: you need your own copy of the game (Build 42.22).

## Download

[TODO] Get the **installer** for your platform from [TODO website] or [TODO releases] ([TODO platforms]). It sets up the engine and its
built-in modules (the game's rules and data come in as the **vanilla module**, see [Mods](#mods)) in a data folder of its own. Nothing is
put into your Project Zomboid folder, and nothing from the game is copied or downloaded: the installer only reads it.

**You need** a legitimate copy of Project Zomboid (Build 42.22) and a GPU with Vulkan, Direct3D 12 or Metal.
The installer finds the game by reading Steam's own files (GOG: you point it at the folder). The first run builds its caches from your
own game files, then starts the game; later runs start straight away.

**Starting it:** make Steam start the engine instead of the game: right-click Project Zomboid, **Properties**, **Launch Options**, and enter
`"<path to>/pz-client" -- %command%` (Windows: `"<path to>\pz-client.exe" -- %command%`). Steam puts the game's own start command where
`%command%` stands, and the engine ignores it after the `--`. [TODO: untested, checked by hand before release; the installer can also make a
shortcut]. To go back to the original game, clear the launch option.

**Saves and settings:** by default the engine shares the original's options, mod folder and saves ([TODO the one warning the installer
shows, and what is not covered yet]). Opt out of sharing saves in the installer.

Updating: [TODO run the new installer; caches rebuild when the game's build changes; `pzr repair` restores the built-in modules].

## What works today

Early and incomplete: a playable slice, not the whole game. The live list is [milestones](docs/plans/milestones.md) (major parts) and the
[gap list](docs/plans/checklist-to-pz.md) (every line), both dated.

- **Playing today:** main menu with the original's Lua UI, new game and custom sandbox, a save that loads back (the character with its items,
  the clock, the sandbox options and dropped items; the world's chunk files are not written yet), walking, running, vaulting and
  climbing with the original's movement checked against it per update (most, not all, of the scenarios equal), the inventory and loot
  windows and the right-click world menu (first cuts, not every entry), doors, windows, containers, weather, day and night.
- **Not there yet:** zombies (a test zombie that wanders, notices, hears and chases without attacking exists in a game started with
  `-debug`; the start population is made from the options but not drawn or moved), combat and death, the body (health, injuries, temperature),
  crafting and farming, vehicles, animals and multiplayer play (a vanilla client can join the replay stub only). The in-game HUD and the
  world map are missing. Audio is partial. The milestone page says which; this list is checked against it (audit 2026-11-17).
- **Same look and feel:** the renderer is compared with the original's screenshots scene by scene; the default profile adds look-only
  improvements, and the `faithful` profile reproduces the original exactly.
- **Lua and mods:** the game's own Lua runs unmodified on our Lua runtime (the class surface is built area by area, see the
  milestones A3). The aim is that Lua mods run as in the original; loading mods (load order, mod data, mod options, mod maps) is not
  built yet (milestones A4). Java mods do not run. The module layer for the engine's own content is being built ([Mods](#mods)).
- **Settings and profiles:** every deliberate difference (original quirks reproduced, bug fixes, cosmetic fixes) is its own switch,
  grouped into profiles: `faithful`, `faithful-cosmetic` (default) and `clean`. [Profiles](#profiles-and-fixes).
- **Extras:** performance work, an extension with its own page, not part of parity:
  [docs/performance/approach.md](docs/performance/approach.md); further ideas: [docs/plans/extensions.md](docs/plans/extensions.md).

In the Rust client, with the original's assets and no mods:

<table>
  <tr>
    <td colspan="2"><img src="docs/media/[TODO street].webp" alt="[TODO a town street at dusk]"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/[TODO interior].webp" alt="[TODO an interior with furniture and cut-away walls]"></td>
    <td width="50%"><img src="docs/media/[TODO vehicle].webp" alt="[TODO driving]"></td>
  </tr>
</table>

## Profiles and fixes

The original has quirks, some of them relied on by players and some of them bugs. This project keeps them in one registry,
[docs/parity/fixes.md](docs/parity/fixes.md), and gives each its own switch under a profile:

| Profile | What it does |
| --- | --- |
| `faithful` | Reproduces the original, quirks included. Every parity test runs this one |
| `faithful-cosmetic` | The default: the original's behaviour plus look-only improvements (cleaner edges and shadows, stray-pixel patches) |
| `clean` | No reproduced accidents, every behaviour fix on |

Profiles can be overridden per namespace or per switch in `pzr-settings.toml`. Details: [docs/design/engine-settings.md](docs/design/engine-settings.md).

## Host a server

[TODO] The dedicated server is [TODO how it installs and runs: one command, no Java]. Original clients join it, and it joins the same
way original servers do ([TODO no-Steam mode, Steam when supported]). [Host a server](docs/hosting.md).

## Mods

The engine is an engine, and the game is a **module** on top of it: the vanilla module points at your own install, and the engine has
no special case for the game's files. Modules (ours) live in the data folder, one folder per namespace; Workshop and local mods stay
as they are. Module order uses the same rules as Workshop mods, with a blacklist (`conflicts`) for what cannot run together; nothing
requires vanilla. Lua mods (Workshop and local) run as in the original; Java mods do not run. Built-in gameplay Lua can be replaced
by faster Rust versions per file, switched back automatically when a mod needs the Lua version ([docs/design/lua.md](docs/design/lua.md)).
Design: [spec/mods/pzr-layout.md](spec/mods/pzr-layout.md). [TODO mod compatibility list and how to report a mod that fails].

## Multiplayer

[TODO] Join by address over the original's UDP protocol; hosting behind a NAT or on a console can use a relay
([docs/plans/platforms.md](docs/plans/platforms.md), not scheduled). Known differences from original servers: [TODO].

## Build from source

Needs Rust nightly (edition 2024), a C compiler (the patched LuaJIT is built from source), Python 3.10+ for the tools, and a GPU with
Vulkan, Direct3D 12 or Metal. The tools read **your own copy** of Project Zomboid (checked against `research-lock.json`) and never download it:

```sh
git clone https://github.com/wielaxn/pzr.git
cd pzr/crates
cargo build --release --workspace   # one workspace, its own lock file and target/
cargo run --release -p pz-client     # TODO: how it finds your install, options
```

Pinned copies, caches and golden outputs land in the gitignored `.local/`: never commit or share them. Options, controls and architecture:
[TODO client guide]; developer docs: [AGENTS.md](AGENTS.md) is the map.

## Roadmap

What is in progress, what comes next and where to help: [roadmap](docs/plans/roadmap.md). Questions and chat: [Discord](https://discord.gg/kfGYvgfazq).

## Contributing

Issues and pull requests are welcome, and so is a chat on [Discord](https://discord.gg/kfGYvgfazq): read [CONTRIBUTING.md](CONTRIBUTING.md) (the original first, small pull requests, and the
clean-room rules for anyone who has read the original's decompiled source: [docs/clean-room.md](docs/clean-room.md)). Before a pull
request, run the self-check and paste its output:

```sh
python3 tools/pr_ready.py   # TODO: rustfmt, clippy, touched crates' tests, the public-tree check and the harnesses your change affects
```

Never commit game files, decompiled source, golden oracle outputs or prepared resources.

**Do not report our bugs to The Indie Stone.** If something is wrong here and does not happen in the original Project Zomboid, it is a
problem of this engine and of nothing else: do not send it, or anything about this project, to The Indie Stone, on their forums, their
issue tracker, their Discord or by mail. It is useless information to them. Report it here instead. Only a bug you can reproduce in the
unmodified original game is something to be reported on their side.

## Project status

The project's own list of behaviours is the [behaviour ledger](spec/ledger) ([how it works](docs/parity/ledger.md)). Each row is one
behaviour a player could recognise, with a status. The table is generated from those files (`python3 tools/ledger_counts.py --write`).

A row is one behaviour, not one test: the <!-- harness-count:start -->72<!-- harness-count:end --> harnesses (each one folder in `tools/parity/`, run by `python3 tools/parity.py`) and the stock-game probes behind them check many rows each.

**Read the percentages with one rule:** they are shares of the rows researched so far, not of the whole game, so a high percentage on a thin
area means little and the real share of the game is lower.

- **Verified:** our engine code is compared with the original (a harness or a golden-file test) and the comparison passes.
- **Spec-verified:** the original was measured and our own spec model (a Python checker or a stock capture compared with the spec) equals
  it, but no engine code does the behaviour yet (animals, fire, power, vehicles, chat, factions, PvP, the multiplayer server rows). Not built;
  it counts in "Not built yet" (split of 2026-11-17, [ledger audit](docs/parity/ledger-audit-2026-11-17.md)).
- **Built:** verified, plus built but not yet compared (`implemented`), plus built in part (`partial`). `spec-verified` is not built.
- The rest is described in a spec or researched from the source, and not built yet.

<!-- ledger-tldr:start -->
| Part of the game | Weight | Built rows | Counts as | |
| --- | ---: | ---: | ---: | --- |
| Characters and animation | 15 | 335 (57%) | 72% | ███████░░░ |
| World, weather and map | 15 | 128 (61%) | 77% | ████████░░ |
| Zombies, animals and vehicles | 14 | 66 (28%) | 35% | ████░░░░░░ |
| Items, inventory and crafting | 12 | 57 (76%) | 95% | ██████████ |
| Combat and weapons | 12 | 51 (42%) | 53% | █████░░░░░ |
| Menus and UI | 10 | 385 (46%) | 57% | ██████░░░░ |
| Rendering and look | 10 | 194 (52%) | 64% | ██████░░░░ |
| Multiplayer and network | 6 | 287 (53%) | 67% | ███████░░░ |
| Game data, saves and start | 4 | 128 (88%) | 100% | ██████████ |
| Lua, mods and tests | 2 | 40 (25%) | 31% | ███░░░░░░░ |
| Audio | 0 | 15 (42%) | not counted | █████░░░░░ |
| **All (weighted)** | **100** | | **66%** | ███████░░░ |
<!-- ledger-tldr:end -->

<details>
<summary><b>For the nerds: every area, with its own row counts</b></summary>

Everything here is flat: every row counts the same, with no weights and no cap.

<!-- ledger-flat:start -->
Flat share, every row equal, no weights, no cap: 1688 of 3324 rows built (51%).

| Part of the game | Rows | Verified | Spec-verified (not built) | Built (incl. verified) | Verified bar |
| --- | ---: | ---: | ---: | ---: | --- |
| Menus and UI | 840 | 329 (39%) | 0 (0%) | 385 (46%) | ████░░░░░░ |
| Characters and animation | 583 | 230 (39%) | 0 (0%) | 335 (57%) | ████░░░░░░ |
| Multiplayer and network | 539 | 272 (50%) | 120 (22%) | 287 (53%) | █████░░░░░ |
| Rendering and look | 376 | 104 (28%) | 1 (0%) | 194 (52%) | ███░░░░░░░ |
| Zombies, animals and vehicles | 234 | 8 (3%) | 17 (7%) | 66 (28%) | ░░░░░░░░░░ |
| World, weather and map | 209 | 84 (40%) | 8 (4%) | 128 (61%) | ████░░░░░░ |
| Lua, mods and tests | 159 | 8 (5%) | 0 (0%) | 40 (25%) | █░░░░░░░░░ |
| Game data, saves and start | 146 | 115 (79%) | 0 (0%) | 128 (88%) | ████████░░ |
| Combat and weapons | 121 | 13 (11%) | 14 (12%) | 51 (42%) | █░░░░░░░░░ |
| Items, inventory and crafting | 75 | 50 (67%) | 1 (1%) | 57 (76%) | ███████░░░ |
| Audio | 36 | 4 (11%) | 0 (0%) | 15 (42%) | █░░░░░░░░░ |
| Other | 6 | 2 (33%) | 0 (0%) | 2 (33%) | ███░░░░░░░ |
| **All** | **3324** | **1219 (37%)** | **161 (5%)** | **1688 (51%)** | ████░░░░░░ |
<!-- ledger-flat:end -->

Every area:

<!-- ledger-table:start -->
| Area | Rows | Verified | Spec-verified (not built) | Built (incl. verified) | Not built yet | Verified bar |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Menus and UI | 840 | 329 (39%) | 0 (0%) | 385 (46%) | 455 (54%) | ████░░░░░░ |
| Rendering | 376 | 104 (28%) | 1 (0%) | 194 (52%) | 182 (48%) | ███░░░░░░░ |
| Network protocol | 357 | 251 (70%) | 0 (0%) | 266 (75%) | 91 (25%) | ███████░░░ |
| Characters (general) | 229 | 121 (53%) | 0 (0%) | 139 (61%) | 90 (39%) | █████░░░░░ |
| Player and movement | 138 | 34 (25%) | 0 (0%) | 66 (48%) | 72 (52%) | ██░░░░░░░░ |
| Animation | 125 | 45 (36%) | 0 (0%) | 66 (53%) | 59 (47%) | ████░░░░░░ |
| Multiplayer | 116 | 0 (0%) | 103 (89%) | 0 (0%) | 116 (100%) | ░░░░░░░░░░ |
| Weapons | 100 | 6 (6%) | 6 (6%) | 42 (42%) | 58 (58%) | █░░░░░░░░░ |
| Stock unit tests | 87 | 0 (0%) | 0 (0%) | 0 (0%) | 87 (100%) | ░░░░░░░░░░ |
| Game data files | 83 | 70 (84%) | 0 (0%) | 79 (95%) | 4 (5%) | ████████░░ |
| Zombies | 81 | 6 (7%) | 1 (1%) | 47 (58%) | 34 (42%) | █░░░░░░░░░ |
| Vehicles | 75 | 0 (0%) | 9 (12%) | 4 (5%) | 71 (95%) | ░░░░░░░░░░ |
| Animals | 66 | 0 (0%) | 7 (11%) | 7 (11%) | 59 (89%) | ░░░░░░░░░░ |
| Map files | 65 | 45 (69%) | 0 (0%) | 45 (69%) | 20 (31%) | ███████░░░ |
| Body and injuries | 41 | 12 (29%) | 0 (0%) | 31 (76%) | 10 (24%) | ███░░░░░░░ |
| Items | 41 | 27 (66%) | 0 (0%) | 28 (68%) | 13 (32%) | ███████░░░ |
| Audio | 36 | 4 (11%) | 0 (0%) | 15 (42%) | 21 (58%) | █░░░░░░░░░ |
| World and chunks | 33 | 3 (9%) | 0 (0%) | 20 (61%) | 13 (39%) | █░░░░░░░░░ |
| Replication | 30 | 13 (43%) | 0 (0%) | 13 (43%) | 17 (57%) | ████░░░░░░ |
| Inventory | 29 | 23 (79%) | 0 (0%) | 28 (97%) | 1 (3%) | ████████░░ |
| Saves | 29 | 22 (76%) | 0 (0%) | 24 (83%) | 5 (17%) | ████████░░ |
| Lua API | 25 | 4 (16%) | 0 (0%) | 13 (52%) | 12 (48%) | ██░░░░░░░░ |
| Lua VM | 21 | 3 (14%) | 0 (0%) | 20 (95%) | 1 (5%) | █░░░░░░░░░ |
| Sandbox options | 21 | 15 (71%) | 0 (0%) | 15 (71%) | 6 (29%) | ███████░░░ |
| Traits and professions | 21 | 12 (57%) | 0 (0%) | 13 (62%) | 8 (38%) | ██████░░░░ |
| World objects | 21 | 10 (48%) | 0 (0%) | 13 (62%) | 8 (38%) | █████░░░░░ |
| Weather | 20 | 8 (40%) | 0 (0%) | 17 (85%) | 3 (15%) | ████░░░░░░ |
| Mods | 15 | 0 (0%) | 0 (0%) | 5 (33%) | 10 (67%) | ░░░░░░░░░░ |
| Chat | 14 | 0 (0%) | 10 (71%) | 0 (0%) | 14 (100%) | ░░░░░░░░░░ |
| Persistence | 14 | 8 (57%) | 0 (0%) | 8 (57%) | 6 (43%) | ██████░░░░ |
| Loot | 13 | 5 (38%) | 0 (0%) | 8 (62%) | 5 (38%) | ████░░░░░░ |
| Game start | 13 | 8 (62%) | 0 (0%) | 10 (77%) | 3 (23%) | ██████░░░░ |
| Movement rules | 12 | 2 (17%) | 0 (0%) | 9 (75%) | 3 (25%) | ██░░░░░░░░ |
| PvP | 11 | 0 (0%) | 8 (73%) | 0 (0%) | 11 (100%) | ░░░░░░░░░░ |
| Combat | 10 | 7 (70%) | 0 (0%) | 9 (90%) | 1 (10%) | ███████░░░ |
| Simulation tooling | 10 | 1 (10%) | 0 (0%) | 2 (20%) | 8 (80%) | █░░░░░░░░░ |
| Skills | 10 | 4 (40%) | 0 (0%) | 8 (80%) | 2 (20%) | ████░░░░░░ |
| Fire | 9 | 0 (0%) | 3 (33%) | 4 (44%) | 5 (56%) | ░░░░░░░░░░ |
| Path finding | 9 | 1 (11%) | 0 (0%) | 7 (78%) | 2 (22%) | █░░░░░░░░░ |
| Factions | 8 | 0 (0%) | 7 (88%) | 0 (0%) | 8 (100%) | ░░░░░░░░░░ |
| Fluids | 8 | 5 (62%) | 0 (0%) | 5 (62%) | 3 (38%) | ██████░░░░ |
| Power and generators | 8 | 0 (0%) | 5 (62%) | 1 (12%) | 7 (88%) | ░░░░░░░░░░ |
| Clothing | 7 | 0 (0%) | 0 (0%) | 3 (43%) | 4 (57%) | ░░░░░░░░░░ |
| Farming | 7 | 0 (0%) | 0 (0%) | 0 (0%) | 7 (100%) | ░░░░░░░░░░ |
| Random stories | 7 | 2 (29%) | 0 (0%) | 6 (86%) | 1 (14%) | ███░░░░░░░ |
| Time | 6 | 4 (67%) | 0 (0%) | 4 (67%) | 2 (33%) | ███████░░░ |
| Crafting | 5 | 0 (0%) | 1 (20%) | 1 (20%) | 4 (80%) | ░░░░░░░░░░ |
| Physics | 5 | 0 (0%) | 0 (0%) | 0 (0%) | 5 (100%) | ░░░░░░░░░░ |
| Noise and hearing | 4 | 0 (0%) | 0 (0%) | 2 (50%) | 2 (50%) | ░░░░░░░░░░ |
| Climate | 3 | 2 (67%) | 0 (0%) | 3 (100%) | 0 (0%) | ███████░░░ |
| Gameplay rules | 3 | 0 (0%) | 0 (0%) | 0 (0%) | 3 (100%) | ░░░░░░░░░░ |
| Other | 3 | 2 (67%) | 0 (0%) | 2 (67%) | 1 (33%) | ███████░░░ |
| Population | 3 | 1 (33%) | 0 (0%) | 1 (33%) | 2 (67%) | ███░░░░░░░ |
| Lua | 1 | 0 (0%) | 0 (0%) | 0 (0%) | 1 (100%) | ░░░░░░░░░░ |
| All areas | 3324 | 1219 (37%) | 161 (5%) | 1688 (51%) | 1636 (49%) | ████░░░░░░ |
<!-- ledger-table:end -->

</details>

> **Only an estimate.** The ledger keeps growing as more behaviours are researched, so the row counts change and the percentages move with
> them (a percentage can go down when new rows are added). Treat every number here as approximate.

Every deliberate difference
from the original is in [docs/parity/deviations.md](docs/parity/deviations.md) and [docs/parity/fixes.md](docs/parity/fixes.md).
Open items per feature: [gap list](docs/plans/checklist-to-pz.md).

### Known issues

The gap list above and the open questions in [spec/QUESTIONS.md](spec/QUESTIONS.md) are the live list; the registry rows marked
`kept-gap` or `candidate` in [docs/parity/fixes.md](docs/parity/fixes.md) are the known differences from the original.

## How this project is built

Specs and tests first. The original game, run headless as an oracle, is the ground truth, and harnesses compare this
implementation with it. Implementation code is written from specs and oracle measurements, under the rules in
[docs/clean-room.md](docs/clean-room.md). Where the original is random, parity means matching distributions, not the same random
sequence. [AGENTS.md](AGENTS.md) is the map of the repository.

## Repository layout

| Path | What |
|---|---|
| `crates/` | The Rust workspace, one-way dependency graph ([docs/design/architecture.md](docs/design/architecture.md)) |
| `spec/` | Behavioural specs, the behaviour ledger, provenance |
| `tools/` | Oracle runner, parity runner, protocol and render tools, benchmarks |
| `tests/` | Oracle probes and checkers, tool tests |
| `docs/` | Design, process, parity and plan documents |
| `spikes/` | Throwaway experiments |
| `.local/` | Gitignored: your install copy, golden outputs, caches |

## Licence

[MIT](LICENSE), for the project's original work; dependencies keep their own licences ([notices](THIRD_PARTY_NOTICES.md)). Project
Zomboid, its code, art, sound, maps, scripts and Lua belong to The Indie Stone Limited and are used here only from your own
copy, under [their Terms and Conditions](https://projectzomboid.com/blog/support/terms-conditions/) and
[Modding Policy](https://projectzomboid.com/blog/modding-policy/). Nothing from the game is in this repository or in any
release. See [docs/legal-notes.md](docs/legal-notes.md) for how this project reads those terms.

## Credits

Thanks to The Indie Stone for creating Project Zomboid (https://projectzomboid.com/). This is an unofficial fan project, not
affiliated with or endorsed by them. The process (differential harnesses against the original) follows the
[Horizon](https://github.com/horizon-rust/horizon) Minecraft port.

## Author

Made by Wieland Kaufman ([@wielaxn](https://github.com/wielaxn)).
