# Engine settings (options specific to this port)

Owner request, 2026-11-03: fixes and extras need run-time switches, not only build flags, and the port needs its own
settings menu for engine-specific options. This page is the design; the switch list is the registry
([fixes](../parity/fixes.md)).

## Two layers: the stock's options and ours (owner decision, 2026-11-08)

There are two kinds of settings and a name lives in exactly one of them.

1. **The stock game's own options.** The client options `options.ini` (graphics, sound, interface, controls helpers; 157 keys), the server options
   `<server>.ini` (144) and the sandbox variables (269). Names, defaults, ranges, word lists and the load and save rules are measured and specified in
   `spec/data/client-options.md`, `server-options.md` and `sandbox-options.md`; the readers are `pz-data-options`; the plugin that holds them is
   `pz-options` (`plugins/core/options`). The shipped Lua reads and writes them through the Lua-visible API and its options screens are Lua, so the
   engine only keeps the values and the files: the Lua class crate calls the setter API later.
2. **The engine's own settings** (this page: `pz-settings`, `pz-engine-settings`): the parity switches (Q###), the `extra-*` extras, tuning
   numbers, key rebinding, profiles. Only what the stock does **not** have.

**The rule.** A setting the stock has is a stock option and nothing else: it is not also a switch, a number or a key action of the engine. The sneak toggle is ours: the stock has no option for it (a press flips sneaking), so the hold variant is an extra (`toggle-to-sneak`, Q306, D110).

**What `pz-options` holds.**

- `ClientOptionsStore` (all 157 keys), `ServerSettings` and `SandboxVariables`: each with the file path it was read from, the current values, `set`
  (the stock's range and word-list rules decide; a refused value changes nothing), `file_text()` (the stock's format: version line, keys in
  alphabetical order ignoring case, no comments) and `save()` (a temporary file in the same folder and a rename).
- Typed groups of the client options, one resource each, with the stock's names and defaults: `ControlOptions`, `SoundOptions`, `GraphicsOptions`,
  `ZoomOptions`. A group is added when an engine rule reads it; every other option is reached by name through the store.
- The setter API for the Lua class: `set_client_option(resources, name, text)` (store and groups in step) and `save_client_options(resources)`
  (writes only when a change is waiting).
- No file means the stock's defaults and nothing is written. The files are named by the host (the client: `-cachedir=DIR`, `pzr --options FILE`),
  never found by the engine; the real `~/Zomboid` is not read unless the owner names it. The stock rewrites `options.ini` after every read; we write
  only after a change (the format is the same).

**Precedence**, lowest first, per kind.

| | Stock options | Engine settings |
|---|---|---|
| Built-in default | the stock's table default | the profile `faithful-cosmetic` and each declaration's start |
| The player's file | `options.ini` (`-cachedir=`, `--options`) | `pzr-settings.toml` (`--settings`) |
| Profile | none (a profile is about the parity switches) | `--profile` / `profile=` |
| This run | `--set option.NAME=VALUE` (also `option.server.NAME`, `option.sandbox.NAME`) | `--set SLUG=...`, `number.NAME=`, `key.ACTION=`, `audio.*` |

A stock option is never in the settings file and an engine setting is never in `options.ini`. A value given with `--set option.` is for the run: it is
not written back when another option is saved. What is sensible for each kind: a stock option is the player's, kept in the stock's own file so
that a world, a mod or the Lua options screen sees the same value as in the original; an engine setting that changes parity is a choice of the
profile; an extra or a tuning number is the player's or the server owner's choice in the settings file; a server-wide setting the server decides.
`pzr settings list` prints the two layers in two sections, so the owner sees which layer a name belongs to. The camera reads the stock's `zoom`,
`zoomLevels2x`, the first player's `autozoom`, `panCameraWhileAiming` and `panCameraWhileDriving` (`CameraOptions::from_stock_options`); the old flags
`--zoom-levels`, `--no-zoom`, `--auto-zoom`, `--no-aim-pan` still win for a run. The sound volumes (`SoundOptions`) are read by the audio plugin
(section "Sound volumes" below); `audio.mode`, `audio.fmod_dir` and `audio.master_volume` are engine settings (the stock has no master volume or FMOD folder option).

**Key bindings (2026-11-08).** The stock keeps its bindings in `Lua/keysB42.ini` of the cache folder (written by the shipped Lua; format: `VERSION=2`, `[Section]`
labels, `Name=key:CODE[;altCode:CODE][;shift:true][;ctrl:true][;alt:true]`, `spec/ui/options.md` O14, `spec/ui/input.md` I30), with its own binding names (83; `Forward`,
`Backward`, `Left`, `Right`, `Run`, `Sprint`, `Crouch`, `Aim`, `Zoom in`, `Zoom out`, `PanCamera`, ...) and its own key numbers (the LWJGL scan codes of the
key code table in `spec/ui/input.md`; 10000 plus the button for a mouse button). `pz-options` reads the file once (`StockKeyBindings`, with the
other files of the cache folder; none is no bindings) and `pz-input` maps the codes to its keys (`stock_key_code`, see "Key names" below). The rule is the same as for options: **a binding the stock has lives in the stock's file**. The
client's actions for those bindings (`pz_camera::logic::stock_keys`: forward, backward, left, right as the four pan and walk directions, run, sprint,
crouch for sneak, aim, zoom-in, zoom-out, pan-camera) take their keys from the file, or from the stock's defaults for an action the file does not name
(the codes of a fresh profile's file). They are not in `CLIENT_KEYS`; the settings registry knows them as *stock key actions*
(`Registry::with_stock_keys`): `key.crouch=X` rebinds one for a run, and the `[keys]` table of the settings file refuses them with a pointer to the
bindings file. `CLIENT_KEYS` holds only what the stock has no binding for: the arrow keys that also walk and pan (`arrow-up` ... `arrow-right`), `reset-view`
and `quit`. The stock's 83 binding names are `pz_options::STOCK_BINDING_NAMES`. A binding with shift, control or alt held (`;shift:true`, `;ctrl:true`, `;alt:true`) is a **modified key** (2026-11-08): its main key and its alternate key each count only while the modifiers are held, bound in the input map as chords (`pz_input::input_map_bind_modified_key`; one chord for each choice of the left or the right key of each modifier, so either shift meets `shift:true`). The rules, from `spec/ui/input.md` I29: a mouse button as a code counts whatever is held; a modifier key as the key is its own modifier (`Sprint=56;alt:true` is plain alt); a plain binding of the same key keeps working while a modifier is held, and gives way only while a modified variant of that key is down (the variant wins); the modifier keys keep driving their own actions (shift still runs while shift and a shift key are held); a chord needs all its keys down and extra keys held do not stop it. `key.NAME=KEY` for one run takes single keys only. Still not supported (D112): the eight stock keys SDL has no scancode for (left out with a `keys:` note), the old `keys.ini`, and a change made in the Lua options screen while the client runs.

**Key names: one table (2026-11-08).** A key's identity is written down once, in `pz_input::KEY_TABLE` (`plugins/core/input/src/logic/key_table.rs`, one `KeyRow` per
key): our `PhysicalKey`, the name in the stock's key table (`LCONTROL`, `NUMPAD7`) and its code in `keysB42.ini` (the LWJGL 2 scan codes of `spec/ui/input.md`), the SDL
3 scancode number, the display name (`Left Ctrl`, `Keypad 7`) and the aliases (`Ctrl`, `Esc`, `KP_7`, `LWIN`). Everything else is derived from it: `physical_key_from_name`
(settings files and `key.ACTION=KEY`: the stock's names, the display names and the aliases all work, case, spaces, underscores and hyphens ignored),
`stock_key_code` (a bindings file's number), `physical_key_of_sdl_scancode` (the window plugin's scancode events; `pz-platform` has no key list of its own and its old `Key`
enum is gone, events carry `Option<PhysicalKey>` and the scancode). Tests: every name of every key finds its own row and the display name comes back; no two keys share a
name or a scancode; every row of the spec's code table is in the table under its name and code; every SDL number is a scancode of the window library.
Of the 130 keys of the stock's table, 122 map to an SDL scancode (the Japanese keyboard's `KANA`, `CONVERT`, `NOCONVERT` and `YEN` are SDL's International 2, 4, 5, 3; `SECTION` is
the non-US backslash; `SYSRQ` and the print screen key are one; `LMETA`/`LWIN` and `RMETA`/`RWIN` are the left and right GUI keys; `F13` to `F19`, `STOP`, `CLEAR`, `POWER`, `SLEEP`,
`NUMPADEQUALS` and `NUMPADCOMMA` have scancodes). Eight have none and stay in the table as unsupported with the reason, so a bindings file that names one loads (the action is
unbound there, with a note) and `key.ACTION=KANJI` says why it fails: `CIRCUMFLEX`, `AT`, `COLON`, `UNDERLINE`, `KANJI` (NEC PC-98 keys), `AX`, `UNLABELED` (Japanese keyboard
keys) and `FUNCTION` (the Fn key of Apple keyboards). The mouse buttons 10000 to 10002 are left, right, middle and 10003, 10004 are SDL's two extra buttons in order (the
extra buttons' numbering is not confirmed by the oracle); the stock binds no wheel direction (the wheel has its own events). The media keys have SDL scancodes and no stock code.

**Sound volumes.** `pz-audio` turns `SoundOptions` into `UserVolumes` (`from_sound_options`): the effects, music and vehicle engine volumes are the option over 10
(0 to 1), the ambience handle is full whatever `ambientVolume` says and `jumpScareVolume` moves nothing (`spec/ui/options.md` O7); the four are set as the
mix's user-volume handles (`vca:/Settings_Sfx`, `_Music`, `_Ambience`, `_VehicleEngines`; the link from an option to a handle is belief from the names, the
call-trace run has not confirmed it, `spec/audio/banks-and-events.md`). The window client applies them after the sound starts
(`UserVolumes::apply_to_device`); a sim app can post `UserVolumes::mix_changes()`. The silent default is unchanged: `audio.mode`/`PZR_AUDIO` choose the backend,
and on the silent backend the volumes are only remembered. Not yet: a volume changed by the Lua option screen while the game runs (the setter API does not post).

**The cache folder.** The host names the folder: `-cachedir=DIR` (client and server; the stock's word, in front of `pzr`), else `PZR_CACHE_DIR`, else `cache_dir` of the `[paths]` table of
`.local/config.toml` (`pz_core::local_config::cache_dir`; a relative path is from the repository root), else no folder: the stock's defaults, nothing read, nothing
written. There is no default to `~/Zomboid`.

## Sandbox options read by the engine today vs the 269 options

The server app (`SimulationSetup` of `pz-server`, used by the dedicated server and by the client's single-player game) holds the `ServerSettings` and the
`SandboxVariables` of `pz-options` (the server: `-cachedir=`, `-servername`, `--set option.server.NAME=` and `option.sandbox.NAME=`; the client:
the same files of its cache folder) and puts both in the app as resources. `SandboxLookup` (`apps/server/src/sandbox_lookup.rs`) answers the plugins' questions
from them. With the stock variables every consumer gets the stock values it had before (tested).

| Consumer | Options it reads (22 of 269) |
|---|---|
| Climate clock (`WorldClock::for_new_world`) | `StartYear`, `StartMonth`, `StartDay`, `StartTime`, `DayLength` |
| Zombie population (`PopulationOptions::from_lookup`) | `Zombies`, `Distribution`, `ZombieConfig.PopulationMultiplier`, `PopulationStartMultiplier`, `PopulationPeakMultiplier`, `PopulationPeakDay`, `RespawnHours`, `RespawnUnseenHours`, `RespawnMultiplier`, `RedistributeHours`, and `ZombieLore.Toughness` |
| Zombie stats when a zombie is made (`ZombieLore::from_lookup`) | `ZombieLore.Speed`, `SprinterPercentage`, `Sight`, `Hearing`, `Strength` |
| World, the stored zombie intensity (`Population::around_with`) | `ZombieVoronoiNoise` |

**Server options (144):** no plugin reads one. The app's own flags decide what they would (`--port`, `--max-players`, `--save`); the resource is there for the Lua class.

**Written in a plugin, not fed from the files yet (the plugin has the input, the server app has no caller):**

- World: `ShutoffModes` (`WaterShut`, `ElecShut`, `AlarmDecay`) and `WorldPlugin::drawing_shutoff_days`: needs the world's seed text, which the server app does not hold (it has a number); nothing reads `ShutoffDays` yet.
- Items: `AgingSettings` (`FoodRotSpeed`, `FridgeFactor`, `ElecShutModifier`) and the use rules' `DiscomfortFactor`: no system ages food or reads them from a resource yet.

The per-option effects, the reader (engine or shipped Lua) and the confirmation of all 269 are in `spec/sim/sandbox-effects.md` (unified table); the implementer tasks SO-1 to SO-9 in `docs/plans/agent-queue.md` say which system reads which option. **Nothing reads the other options yet (this list is the state of 2026-11-10; a later read-only search found more readers in `crates/`, see the spec):** the rest of the 269 (the loot options, `Temperature`, `Rain`, `ErosionSpeed`, `ErosionDays`, `NightLength` and the other
climate and weather options, `Farming*`, vehicle options, `Animal*`, `MultiplierConfig.*`, the other `ZombieLore.*`, `ZombieConfig.Rally*` and
`FollowSoundDistance`, `Basement.SpawnFrequency`, `Map.*` and the rest). They are held and listed (`pzr settings list`); a plugin that starts to read one adds its row here.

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

Built-in profiles, as data in `settings/src/profile.rs`: `faithful` (include `faithful`; every parity harness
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

## Numbers

A few settings are a quantity and not a yes or no (the length of a tree's fade in seconds). They are not switches: the settings file has a
`[numbers]` table (`extra-tree-fade-out-seconds = 0.25`) and the command line takes `number.extra-tree-fade-out-seconds=0.25`; the command line
beats the file. `pz-settings` only carries them (`load_numbers`, module `numbers`); the crate that owns a number says its name, its starting value
and its range, and a number that is not given keeps the starting value. The numbers of the tree fade are in `docs/parity/fixes.md` (Q300).

**A choice is a number with codes (2026-11-12, D312).** The settings have no kind for a choice among words, so the idle blend's variant is the number `extra-idle-blend-variant` of `pz-animation` (`logic/rules.rs`, `ANIMATION_NUMBERS`): 0 draws the variant per node file from the world seed (the default in every profile; the stock draws it at each game start), 1 pins variant X (the breathing clip has its 0.011 share), 2 pins variant Y (none), a value outside 0 to 2 is brought to the nearest end. It is an extension (the stock has no such choice) only in being settable; the matrix and `probe.py --idle-variant` use the pin to play the variant of the stock capture they compare with (`tools/parity/player_motion/idle_variant.py`). The client writes it into the animation plugin's `IdleBlendVariant` resource when a game starts (`PlayedPlayer::start_as`); an app that does not set it draws. A later kind of setting with a word list (`random|x|y`) would replace the codes (queue "LM5 done", Needs owner review).

**The Lua host's random seed (2026-11-12, D357).** The generator behind the host's draws (the world's seed box, the start point, the outfit, `ZombRand`) starts from the clock at each launch of the client program, so every launch plays another world as the stock does. The number `extra-random-seed` (`pz-lua-classes`, `support/random_seed.rs`) pins it: 0 (the default) is the clock, any other whole number up to 2^53 - 1 is that seed. Tests, probes and examples that start the Lua host in their own process keep the library's fixed seed and need no setting; a harness that starts the client program passes `--set number.extra-random-seed=N` or `PZR_SET` (`tools/parity/client_window/run_client.py` adds `1` to every window it starts). A new Lua world made after a game goes on with the draws of the old one.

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
switch). Programs that load `pzr-settings.toml` resolve against the one registry of every owner (next section).

## One registry for the whole engine (2026-11-08)

Every plugin declares its own switches (`SwitchDecl`), numbers (`NumberDecl`: name, starting value, range, one line) and key actions (`KeyDecl`: name, default key
names, one line) as constants in its own crate. The crate `pz-engine-settings` (`plugins/runtime/engine-settings`) lists those declarations once
(`logic/owners.rs`: the renderer's `SWITCHES` and `NUMBERS`, the camera's `CAMERA_SWITCHES` and `CLIENT_KEYS`, the player's `PLAYER_SWITCHES` and
`PLAYER_NUMBERS`) and builds `engine_registry()`. A new owner adds its constants there and nowhere else. Every program that reads settings takes
its registry from it: the client (`--set`, `--profile`, the settings file, `pzr settings list`), the single-player simulation (the client hands the registry to
`SimulationSetup::registry`; before this the in-process server resolved the same pairs against an empty registry and refused every switch as unknown), and
`vanilla_offscreen --setting`. The dedicated server has no registry of its own yet, so it takes none. `pz_settings::Settings::resolve` returns the switches, the
numbers (each declared number with its value, the starting one when none was given), the key names and the audio values together. An unknown switch, number
or key action is an error that names where it was written and lists the names that exist. `pz_settings::catalog_text` prints `pzr settings list`.

**Animation switch (2026-11-14).** `pz-animation` (`logic/rules.rs`) declares `fix-aim-arms-through-taps` (Q339, leaf `faithful.render.cosmetic.aim-arms-through-taps`, kind `Cosmetic`, client-local): off in `faithful`, on in `faithful-cosmetic` and `clean`; `pz-engine-settings` lists it with the other owners. The client reads it when the game starts and gives the played player a `DrawnPose` (`pz_animation::DrawnPose`) when it is on: the drawn pose is mixed apart from the simulated one, so only the picture and the bone log change. Turn it on or off with `--set fix-aim-arms-through-taps=true|false` or `--profile faithful`.

**Interface clip switch (2026-11-16).** `pz-lua-classes` (`support/close_failed_clips.rs`) declares `fix-close-failed-clips` (Q345, leaf `faithful.render.cosmetic.close-failed-clips`, kind `Cosmetic`, client-local): off in `faithful` (the original leaves the clip a failed `prerender` or `render` opened on, which blanks the rest of the interface, `spec/ui/drawing.md` D30), on in `faithful-cosmetic` (the player default, owner decision 2026-11-16) and `clean`; `pz-engine-settings` lists it with the other owners. The client reads it when the menu boots (`MenuOptions::with_close_failed_clips`, `ClientStart::close_failed_clips`, `ClientState::close_failed_clips`); the element callbacks (`LuaElementCallbacks`) mark where the clip stood when an element's `prerender` began and, when a drawing call of it raised an error, close what it left open when its `render` ends. The error is raised and logged either way. A library start (a test, a probe) keeps the faithful default.

**Intro wait switch (2026-11-17).** `pz-lua-classes` (`support/skip_new_game_intro_wait.rs`) declares `skip-new-game-intro-wait` (Q348, D1556, leaf `faithful.render.cosmetic.new-game-intro-wait`, client-local): a new game's loading screen shows its click prompt as soon as the world is ready instead of after the three intro texts' 33 seconds (the texts still play; a loaded game never waited). It is an extension that uses the `Cosmetic` kind only because that kind's profile values are the ones wanted: off in `faithful`, on in `faithful-cosmetic` (the player default) and `clean`. Set it with `--set skip-new-game-intro-wait=true|false`, the settings file's `[switches]` table or `PZR_SET`; `pzr settings list` shows it. The client reads it when it boots the menu and the flow builds the loading screen with it (`enter_loading`). Debug mode (`-debug`) also shows the prompt at once, as the stock does.

**Kinds.** Besides `Quirk`, `Fix`, `Cosmetic` and `Extra`, `SwitchKind::Option(default)` is a choice about how the game is controlled that the stock does not
offer: the same value in every profile, the one inside. Its only user is `toggle-to-sneak` (Q306, on; off is the extension D110). The stock's own control
options (`toggleToRun`, `toggleToSprint`, `dblTapJogToSprint`) are not switches: they are read from `options.ini` (section "Two layers").

**Keys.** The settings file has a `[keys]` table and the command line `key.ACTION=KEY[,KEY]` (an empty value unbinds). `pz-settings` only carries the names; `pz-input`
(`physical_key_from_name`) turns a name into a key (SDL's names, case/space/hyphen-insensitive, a few aliases) and `pz-camera` (`KeyBindings::with_rebound`)
builds the bindings, refusing a name that is no key and a key that drives two actions.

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
