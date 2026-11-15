<p align="center">
  <img src="docs/media/banner.webp" alt="[TODO banner: the project in one picture]" width="100%">
</p>

<p align="center">
  <a href="[TODO CI URL]"><img src="[TODO CI badge]" alt="CI"></a>
  <img src="https://img.shields.io/badge/Project%20Zomboid-Build%20[TODO%2042.xx]-[TODO colour]" alt="Project Zomboid [TODO build]">
  <img src="https://img.shields.io/badge/Rust-[TODO version]-B7410E?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/parity-[TODO percent]-[TODO colour]" alt="Parity with the original">
  <a href="#project-status"><img src="https://img.shields.io/badge/player--visible%20gaps-[TODO N]%20open-[TODO colour]" alt="Player-visible gaps open"></a>
  <img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-[TODO]" alt="Linux, Windows and macOS">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B2F7E" alt="MIT licence"></a>
</p>

<p align="center">
  <a href="[TODO website]"><b>Website</b></a> ·
  <a href="#download"><b>Download</b></a> ·
  <a href="[TODO docs]"><b>Documentation</b></a> ·
  <a href="[TODO releases]"><b>Release notes</b></a> ·
  <a href="ROADMAP.md"><b>Roadmap</b></a> ·
  <a href="#project-status"><b>Project status</b></a> ·
  <a href="#contributing"><b>Contributing</b></a>
</p>

# pzr

Project Zomboid, Build [TODO 42.xx], rewritten in Rust. The same rules, the same world, the same Lua, checked against the original
game by [TODO N] differential harnesses, and [TODO: one honest sentence on what it adds: for example native performance,
a cleaner mod story, platforms the original never reached, original servers and clients that can join each other]. Free, open source
and unofficial.

> Not an official Project Zomboid product, nor approved by or associated with The Indie Stone. This project contains no Project
> Zomboid code, art, sound, maps, scripts or Lua: you need your own copy of the game ([TODO build]).

## Download

[TODO] Get the **executable** for your platform from [TODO website] or [TODO releases] ([TODO platforms]). There is no launcher and no
installer: it is one program that you put in your **Project Zomboid folder**, next to the game's own files, and run instead of the
game's own start command.

**You need** a legitimate copy of Project Zomboid (the build in the badge above) and a GPU with [TODO Vulkan / Direct3D 12 / Metal].
The first run builds its caches from your own game files (the same step as `pz-prepare`, built in), then starts the game; later runs
start straight away. Nothing from the game is copied anywhere else, and nothing is downloaded.

**Install, with Steam:**

1. Find the game's folder: in Steam, right-click Project Zomboid, **Manage**, **Browse local files**.
2. Put the executable there.
3. Make Steam start it instead of the game's own launcher: [TODO the exact way: the launch-option form that replaces the game's start
   command with `./[executable]` (Linux and macOS) or `[executable].exe` (Windows); document the real, tested form per platform].
4. Press Play in Steam as usual. To go back to the original game, remove the launch option.

**Without Steam:** [TODO run the executable from the game folder, or point it at the folder: `--game-dir <path>`].

Updating: [TODO replace the executable with the new one; caches rebuild when the game's build changes].

## What works today

[TODO fill from the real status; keep each line to something a player can check]

- **The game:** [TODO world, zombies, survival systems, building, crafting, farming, animals, vehicles, saves: what is in].
  Vanilla saves load and save back unchanged ([TODO supported builds]).
- **Same look and feel:** the renderer is compared with the original's screenshots scene by scene ([TODO N scenes, the floor
  achieved]); the default profile adds look-only improvements, and the `faithful` profile reproduces the original exactly.
- **Lua and mods:** the game's own Lua runs unmodified, and Lua mods work as in the original (UI, recipes, events, hooks). Java mods
  do not run. [TODO N of N tested Workshop mods load]. [Mods](#mods).
- **Multiplayer:** joins original servers and can host servers original clients can join, over the original's protocol
  ([TODO no-Steam first, Steam later]). [Multiplayer](#multiplayer).
- **Settings and profiles:** every deliberate difference (original quirks reproduced, bug fixes, cosmetic fixes) is its own switch,
  grouped into profiles: `faithful`, `faithful-cosmetic` (default) and `clean`. [Profiles](#profiles-and-fixes).
- **Extras:** [TODO extensions that exist and are off by default: for example a server spectator client, relay hosting for
  consoles and phones], and the performance work, which is an extension with its own page, not part of parity:
  [docs/performance/approach.md](docs/performance/approach.md).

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

Lua mods (Workshop and local) run as in the original; Java mods do not run. Built-in gameplay Lua can be replaced by faster Rust
versions per file, switched back automatically when a mod needs the Lua version ([docs/design/lua.md](docs/design/lua.md)).
[TODO mod compatibility list and how to report a mod that fails].

## Multiplayer

[TODO] Join by address over the original's UDP protocol; hosting behind a NAT or on a console can use a relay
([docs/plans/platforms.md](docs/plans/platforms.md), not scheduled). Known differences from original servers: [TODO].

## Build from source

Needs Rust [TODO version], a C compiler (the patched LuaJIT is built from source), Python 3.10+ for the tools, and a GPU with
[TODO backend]. `pz-prepare` converts **your own copy** of Project Zomboid (checked against `research-lock.json`) into local caches and
never downloads it:

```sh
git clone https://github.com/wielaxn/pzr.git
cd pzr
cargo run --release -p pz-prepare -- --prepare [TODO options]   # TODO: reads your install, writes the gitignored .local/
cargo run --release -p pz-client                                  # TODO single player
```

Prepared files land in the gitignored `.local/`: never commit or share them. Options, controls and architecture:
[TODO client guide]; all developer docs: [docs/README.md](docs/README.md).

## Roadmap

What is in progress, what comes next and where to help: [ROADMAP.md](ROADMAP.md) [TODO or the project hub].

## Contributing

[TODO] Issues and pull requests are welcome: read [CONTRIBUTING.md](CONTRIBUTING.md) (the original first, small pull requests, and the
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

**Player-visible gaps: [TODO N] open** of the [TODO N] the [behaviour ledger](spec/ledger) found: original behaviour a player would
notice that this project does not have yet. By area: [TODO list with links]. This number goes down as gaps close; the harness results
below say that what is tested matches.

The table is the project's own audit: every subsystem matches the original in every harness that compares it. 100% means 100% of
what the harnesses compare, not that nothing else differs.

### Parity: [TODO]%

Scores: 0 (absent), 0.25 (started), 0.5 (playable, major features missing), 0.75 (mostly complete) or 1 (complete and verified by
differential tests); the percentage is their average. Last audited [TODO date]: all [TODO N] harnesses pass on [TODO platforms].

| Subsystem | Score | Main gaps |
| --- | ---: | --- |
| Game data and formats (scripts, maps, tiles, textures, translations, options) | [TODO] | [TODO] |
| Protocol and multiplayer | [TODO] | [TODO] |
| Rendering (world, interiors, cut-away walls, fog of war, lighting, night) | [TODO] | [TODO] |
| Erosion and vegetation | [TODO] | [TODO] |
| World, chunks, saves | [TODO] | [TODO] |
| Characters, body and health | [TODO] | [TODO] |
| Zombies and population | [TODO] | [TODO] |
| Items, containers, crafting | [TODO] | [TODO] |
| Vehicles | [TODO] | [TODO] |
| Animals | [TODO] | [TODO] |
| Climate, time, lighting | [TODO] | [TODO] |
| Lua runtime and mod compatibility | [TODO] | [TODO] |
| Audio | [TODO] | [TODO] |
| UI and input | [TODO] | [TODO] |

### Known issues

[TODO from the quirk registry's `kept-gap` and `candidate` rows, the open `R-*` questions in spec/QUESTIONS.md, and known differences
listed in the harness READMEs]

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
