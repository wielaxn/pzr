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

- A switch covered by an include reproduces the original: quirk patches on, fixes off, cosmetic fixes off.
- A switch covered by an exclude, or by no rule, gets the clean value: quirk patches off, fixes on, cosmetic fixes on.
- The deepest namespace covering the switch decides. At equal depth the later source wins (a settings file reverses
  the profile's rule on the same namespace). One list may not include and exclude the same namespace.
- A per-switch override then sets the final value.

Built-in profiles, as data in `crates/settings/src/profile.rs`: `faithful` (include `faithful`; every parity harness
forces it), `faithful-cosmetic` (include `faithful`, exclude `faithful.render.cosmetic`; the player default) and `clean`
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
--example settings_probe -- --profile clean --explain fix-final-pass-filter` prints the result for the three switches
that exist in code today (its `known_switches.rs`, the first registry). Wiring those switches into their owning crates
and forcing `faithful` in the harnesses are later steps.

## Defaults

Faithful unless the registry row says "default on" (crashes and memory problems). The parity harnesses always run the
faithful defaults.
