# Engine settings (options specific to this port)

Owner request, 2026-11-03: fixes and extras need run-time switches, not only build flags, and the port needs its own
settings menu for engine-specific options. This page is the design; the switch list is the registry
([fixes](../parity/fixes.md)).

## Switch levels

- **Run-time setting (default for every fix).** All fixes are compiled in and chosen at run time by a settings key, so a
  player can turn one on or off without a rebuild. The cost of carrying the code is small.
- **Build feature (`fix-<slug>`).** Only where a fix cannot be compiled in cheaply or must be absent from a build (a
  hot path, or a change to a data layout). The registry row says which. A feature sets the default and can remove the
  setting.
- **Never one global switch.** One key per registry row.

## Who decides

- **Simulation fixes** (physics, combat, AI, anything that changes world state) are server settings. The server's value
  applies to everyone and is sent to clients that join, so the world stays in step. A vanilla client on our server sees
  our server's behaviour; our client on a vanilla server cannot change the server's rules and must not predict
  differently from it (to check per fix: where the original runs that rule, on the server or the client).
- **Render and UI fixes** are client-local settings.
- **Extensions** ([extensions](../plans/extensions.md)) are off unless enabled in the same place.

## Storage and menu

- **Settings file:** `pzr-settings.toml` under the user's data directory (never the real `~/Zomboid`), plus
  command-line overrides and a server-side file for server settings. Format and precedence: "Settings file" below.
- **Menu:** an "Engine" page in the options screen, listing each switch with its registry id, a short plain description
  and whether it needs a restart or is server-wide. It is added through the engine's UI, not by editing the shipped
  Lua; the shipped options screen stays as the game has it. Built after the Lua UI boots (milestone M4); until then
  the file and command line are the interface.
- **Debug console:** `toggle fix <id>` and `list fixes` (see [tool formats](../dev/tool-formats.md), section 4).
- **Logging:** the engine logs which fixes are on at start, and the settings file records the registry version.

## Profiles

Profiles are namespace trees (see [fixes](../parity/fixes.md), "Architecture rule"). Every switch names one leaf
namespace, for example `faithful.sim.spawn`. A namespace covers everything below it. A profile is a name with a list of
namespaces to include and a list to exclude:

- A switch covered by an include reproduces the original: quirk patches on, fixes off, cosmetic fixes off. An `Extra` (an option the original does not offer) is off whatever the profile says. **The `Extra` kind is accepted as defined here (decided by the assistant under the owner's delegation, 2026-11-05; the owner can reverse it):** off by default in `faithful`, selectable in `faithful-cosmetic` and `clean`; the reason is that it gives players the new options without touching parity. Any earlier "Extra acceptance" question is closed.
- A switch covered by an exclude, or by no rule, gets the clean value: quirk patches off, fixes on, cosmetic fixes on.
- The deepest namespace covering the switch decides. At equal depth the later source wins (a settings file reverses
  the profile's rule on the same namespace). One list may not include and exclude the same namespace.
- A per-switch override then sets the final value.

Built-in profiles, as data in `crates/settings/src/profile.rs`: `faithful` (include `faithful`; every parity harness
forces it), `faithful-cosmetic` (include `faithful`, exclude `faithful.render.cosmetic` and `faithful.render.sampling`; the player default: the stock picture's content with the cleaner look) and `clean`
(nothing included). A settings file adds more by name with a `[profiles.<name>]` table, no code change. One name per
profile, no aliases; a file may not reuse a built-in name. Valid namespaces are the built-in areas (`faithful`,
`.sim`, `.render`, `.render.cosmetic`, `.render.sampling`, `.net`, `.data`) plus every parent of a namespace some
switch declares. An unknown namespace, switch slug or profile name is an error that says where it was written.

## Settings file

```toml
profile = "faithful-cosmetic"        # a built-in profile or one defined below
include = ["faithful.sim"]           # namespaces added on top of the profile
exclude = ["faithful.render.cosmetic"]

[switches]                           # final values, by slug (the registry id Q### is not accepted: no aliases)
quirk-spawn-last-point = false

[profiles.competitive]
include = ["faithful"]
exclude = ["faithful.render"]
```

Every key is optional and an unknown key is an error. **Precedence**, lowest first: built-in default (profile
`faithful-cosmetic`), the settings file, command-line `key=value` pairs (`profile=NAME`, `include=A,B`, `exclude=A`,
`<slug>=true|false`). A layer that chooses a `profile` starts afresh: it drops the includes, excludes and overrides of
the layers below it. So `profile=faithful` on the command line gives pure faithful whatever the file says, which is what
the harnesses use (they pass no file).

## Audio settings

Not switches: three plain values in an `[audio]` table of the settings file, or `audio.*` pairs on the command line (`--set audio.mode=nosound` in
`pz-client`), resolved built-in default, then file, then command line (`pz_settings::load_audio`, `explain` says which layer decided).

| Key | Values | Default |
|---|---|---|
| `audio.mode` | `off` (silent backend, no library), `nosound` (installed FMOD, no output device), `fallback` (not built yet, runs as `off`), `live` (installed FMOD, the sound device), `auto` (live if FMOD loads, else fallback, else off) | `off` |
| `audio.fmod_dir` | the folder holding `libfmod.so` and `libfmodstudio.so` | `<install>/natives` |
| `audio.master_volume` | 0 (silent) to 1 (full) | 1 |

The environment variable `PZR_AUDIO` overrides `audio.mode`; every tool, harness and agent sets it to `nosound` ([audio](audio.md), section 6). The default is
`off`, so a client the owner starts without a settings file is silent; `live` and `auto` are an explicit choice. Per-category volumes are not here until the
spec of the options (task A8) says which volume handle each one moves.

## Server-wide and client-local

Each switch is declared `ServerWide` or `ClientLocal`, plus a restart-required flag. Resolving for a server (or a
single-player run) gives every switch its value. `ResolvedSettings::server_values()` returns the server-wide ones as a
plain serialisable struct (`ServerSwitchValues`, slug to value) for the network layer to send on join.
`resolve_as_client` takes those values for server-wide switches whatever the client's file and command line say, and
resolves client-local switches as usual. With no values (a stock server sends none) server-wide switches take the value
that reproduces the original. Values naming a switch this build lacks, or lacking a server-wide switch this build has,
are errors.

## API (`pz-settings`)

The crate depends on no domain crate. Each owner declares its switches as `const` [`SwitchDecl`] data (registry id,
slug, leaf namespace, kind `Quirk`/`Fix`/`Cosmetic`, one-line description, scope, restart flag); start-up code passes the
slices to `Registry::new(&[a::SWITCHES, b::SWITCHES])`, which rejects malformed names, duplicate ids and duplicate slugs.
Then `load(&registry, file_text, &command_line_pairs)` returns `ResolvedSettings`: `value(slug)`, `explain(slug)` (the
value and the rule or override that decided it) and `list()` (one aligned line per switch, usable by the debug console).
`load_layers` returns the chain as data for `resolve` and `resolve_as_client`. The tool `cargo run -p pz-settings
--example settings_probe -- --profile clean --explain quirk-spawn-last-point` prints the result for the two switches of crates that do not
declare their own yet (its `known_switches.rs`).

**Render switches (wired 2026-11-05).** `pz-render-shared` (`src/switches.rs`) declares twelve render switches (the twelfth, `fix-furniture-in-ordinary-pass`, Q115, leaf `faithful.render.cosmetic.furniture-in-ordinary-pass`, kind `Cosmetic`, is on in the player default) (a registry id may carry one
letter for a part of a row: `Q081a`), builds a `RenderRules` from the resolved values (`RenderRules::from_settings`, `for_profile`) and
holds no profile logic. `pz-render-vanilla` and the client get the rules through the frame (`Frame::rules`), so a switch is a run-time
setting; the cargo feature `fix-final-pass-filter` is gone. Namespaces: `faithful.render.trees`, `.west-doors`, `.ties` (quirks and the
plain tie fix), `faithful.render.final-pass-filter` (a fix, outside the sampling area: off in the player default, which keeps the stock's blend because the owner likes the look), `faithful.render.sampling.zoom-filter` (a fix: on in the player default), `.late-bilinear`,
`.late-shift` (kind `Extra`, new: off in every profile; they imitate the stock's softer late pass for whoever turns them on, so every
profile reads everything by nearest and the harness limits hold), and `faithful.render.cosmetic.sprite-strays.depth-holes`, `.exact-ties` (cosmetic: on in the player default) and `faithful.render.cosmetic.ground-cover-behind-objects` (kind `Extra`, off everywhere until the owner chooses). The
table of values by profile and the explanation of one switch: `cargo run -p pz-render-shared --example render_settings` and
`... -- --explain fix-zoom-filter --profile faithful-cosmetic`. Every program that renders for a comparison passes `--profile faithful`
(the offscreen example, whose default it is, and the client, whose default is `faithful-cosmetic`; `--set slug=true|false` overrides one
switch). Programs that load `pzr-settings.toml` for the render side resolve with the render registry alone until one registry joins
every owner's switches.

## Defaults

Faithful unless the registry row says "default on" (crashes and memory problems). The parity harnesses always run the
faithful defaults.

## Tuning constants (owner idea, 2026-11-04; not scheduled)

Idea: expose some of the game's fixed constants (body rates, trait factors, thresholds) as the engine's own server settings.
Rules that follow from what is already decided:

- **They are extras, not fixes.** Default is the vanilla value; a server that changes one is no longer a parity server. They live in
  their own namespace (for example `extra.tuning.<area>.<name>`), outside `faithful`, and the parity harnesses always force the
  vanilla values ([parity-policy](parity-policy.md) compatibility rule: content must not depend on them, and a world moved back to
  the original simply gets the original's values).
- **Server-wide values reach clients** like the sandbox options do, so client prediction (moodles, UI) matches the server.
- **Do not hide a mod hook behind a Rust constant.** Where the original reads a constant from a shipped Lua table, a mod may change
  it there; our engine must read the same table at the same time, and only then may a tuning setting sit on top of that value
  (setting, then Lua table, then vanilla default is an order still to decide). Measured 2026-11-05
  ([tunable-constants](../../spec/sim/tunable-constants.md), question sim.body.constants.001 answered): the engine copies 36 keys of the table
  `ZomboidGlobals` once at start-up (after all mod Lua and the game boot event) and ignores later changes; the shipped Lua reads 8 keys live.
  A tuning setting therefore replaces the copy at start-up, and a mod's late change to the table never reaches the rules.
- First candidates, if wanted: the seven base body rates, the `StatsDecrease` steps (more than five), carrying-capacity
  factors, the moodle thresholds.
