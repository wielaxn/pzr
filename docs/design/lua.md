# Lua runtime and API surface

The shipped Lua (`media/lua`, about 449k lines in the pinned build) runs unmodified from the user's install. It
is never copied into this repository. The Rust engine provides the functions and classes it calls.

## VM

Why the VM is patched at all, in plain words, and what each of the twenty patches is for: [crates/libs/lua/luajit-patches/README.md](../../crates/libs/lua/luajit-patches/README.md).

- Use an existing Rust-embeddable Lua, `mlua`. Do not port the original's Java Lua VM (Kahlua). Check Kahlua's
  licence before relying on anything from it.
- Candidates: Lua 5.1 and LuaJIT (with 5.2 compatibility). `mlua` picks the VM at compile time, so the options
  are separate builds, not a runtime toggle. Run the same compat suite on each and keep what matches best.
- **Patching the Lua package (the embedded interpreter) is acceptable** (owner decision, 2026-11-03), provided the
  patches are easy to make and easy to apply: a small patch series against a pinned Lua interpreter source, one
  patch per behaviour so each can be dropped or revised, applied by a script or build step, and each tested by
  the probe battery from spike 2.5. **The game's shipped Lua scripts (`media/lua`) and mods are never modified
  or patched**; they run exactly as shipped.
- **Decision update (2026-11-03, step 2.8, [findings](../plans/spikes/luajit-patches.md)):** the VM is a patched
  LuaJIT with the JIT on. The owner wants JIT support and accepts changes to LuaJIT's assembly interpreter. The
  first seven patches of the series reached 680 of 751 probes (patched 5.1: 665; step 6.1d later added ten patches, 0008 to 0017, for 732 of 751
  lenient and 665 strict, same in every JIT mode, see the spike notes; step 6.1e added 0018 to 0020, behaviour-neutral memory and length-speed patches plus one JIT consistency fix; the series is now 46 patches, 0001 to 0046 (0045 the fdlibm math functions, 0046 the ported digits of `%e %f %g`), canonical in `crates/libs/lua/luajit-patches`, which `build.rs` reads, with `spikes/luajit-patches/patches` kept as a mirror while the spike `build.sh` reads it; decided by the assistant under the owner's delegation, 2026-11-05), identically with the JIT on, off and with every
  loop compiled; table order passes a randomised model check (about 700,000 comparisons, JIT on and off); traces
  and allocation sinking still work; compiled code beats the same build interpreted on every per-tick workload
  (0.38 to 0.92 of the time) and beats patched 5.1 (0.25 to 0.87). This removes the blocker named in the
  [per-tick benchmark](../plans/spikes/lua-pertick.md), which found the JIT worth only 2% to 6% of a frame at
  today's Lua share but could not use LuaJIT because table order and `%` did not match. Costs: the series is
  large (1,725 lines added over 28 files, mostly a generated number table) and hand-maintained against upstream
  (patches 0001 and 0005 need work when upstream touches tables, the recorder or the lexer); the C patches are
  memory-unsafe if buggy, so a sanitizer build and a long fuzz run are still to do; floating-point `%` in compiled
  code is 8x slower than stock (exact Java result), array appends in compiled code 2.1x to 2.7x slower than stock
  (still 8x faster than interpreted); memory +14% to +28% on tables; x86-64 only (ARM64 about 150 to 250 lines).
  Patched Lua 5.1.5 below remains the reference baseline and the fallback if the LuaJIT series becomes too costly
  to maintain; the probe battery, trace diff and load check are VM-independent.
- **Update (2026-11-04, step 6.1, owner):** the binding is our own thin direct one over the patched LuaJIT (`crates/libs/lua`, unsafe confined to `src/vm/`), not `mlua`; the decision below is kept as history and its other parts stand.
- **Decision (2026-11-03, step 2.6, [findings](../plans/spikes/lua-vm-approach.md)):** option (a): `mlua` over
  stock Lua 5.1.5 with a patch series to the interpreter, plus the game's `stdlib.lua` and a library-surface shim
  at VM start. The prototype's four patches add 131 lines in 5 C files, build through `mlua` unchanged, and raise
  the 770-probe agreement from 507 to 665 of 751 (lenient) with no regressions. Load-time behaviour of the
  shipped Lua is almost insensitive to table order (2 effects in 1,395 files), though run-time order sensitivity
  is not yet measured. Known costs: ordered tables cost up to 1.48x on string-key building and 20% to 33% extra
  table memory; the first number formatter is 4.4x slower on fractions and needs a Ryu/Grisu-style replacement.
  Userdata method dispatch measured 31 ns; hooking class methods works when each class's `__index` is an ordinary
  Lua table published in a global (the default userdata metatable is protected).
- **Open option (b), a Rust-written VM, if one of these happens:** the Unicode-string or `#`-with-holes patches
  prove brittle or slow; a per-tick benchmark shows interpreter speed dominates (step 2.7 measured it: Lua is 4% to 17% of the original's
  frame and the bridge call is the same speed on every VM, so not triggered); a sandboxing requirement a C VM
  cannot meet appears; the patch series grows past about ten interacting patches; or a quick `rilua` experiment
  (Apache-2.0, safe Rust, a 5.1 implementation) reaches probe parity. The probe battery, the trace diff, the
  shipped-load check and the mod list are VM-independent, so switching is a re-run of that contract.
- **Order-dependent shipped data:** one foraging definition table has 12 numbers whose final value depends on
  `pairs` order (last write wins). Confirm the real game's value with a client oracle run when the terms-dialog
  decision allows.
- Parity rule: differences that only analysis would find are acceptable. Differences a player or mod author
  would notice are not. Where a difference can be matched cheaply, match it.
- Measured against the game's own VM (step 2.5): iteration order, number formatting, string library, `os` and `io`
  access, integer versus float. Findings and the shim list are in the VM probe note.
- **Choice (spikes 2.2 and 2.5, [load](../plans/spikes/lua-load.md), [VM probe](../plans/spikes/lua-vm-probe.md)):**
  stock Lua 5.1 is the base VM and compat target. The game's own VM is a Java Lua implementation that matches
  neither candidate: `pairs` is insertion order, numbers print Java style (`1.0E14`, `0.30000000000000004`), `%` has
  Java sign rules, `#` on tables with holes differs, strings are Unicode text, the library set is cut down (no `io`,
  `debug`, `package`, `load`, `next`, `xpcall`, `math.random`) and extended (`string.split`, `table.isempty`,
  `math.clamp`, ...), the lexer accepts a trailing `f`/`d` on a number, and `require` of a missing module warns and
  returns instead of raising. Where a mod author can see a difference 5.1 is nearer (same escape rules, no `goto`,
  strict `%s`, no `bit`/`jit`/`ffi`); LuaJIT is harder to patch toward the game. So the runtime is 5.1 plus a shim
  layer (list in the VM probe note): run the game's own `stdlib.lua` first, insertion-ordered tables, Java-style
  number text and `%`, the lexer suffix, the `require` rules, the library surface. The LuaJIT build stays in the compat suite as the
  performance candidate. Per-tick cost is now measured ([per-tick note](../plans/spikes/lua-pertick.md), step 2.7):
  LuaJIT is 1.4x to 2.4x faster on the Lua UI toolkit with the JIT on and 1.1x to 1.5x with it off, worth about 2% to
  6% of a frame today; host calls stitch traces and do not abort them; the patched 5.1.5 costs the same speed as
  stock. The decision above is unchanged: no LuaJIT variant is carried unless step 2.8 gives parity and the trigger
  numbers in that note are met.
- **Load order:** shared, then client, then server; shipped files before mod files within a root. Inside a root the
  game sorts the whole relative path as one string, ASCII case-insensitively (a file `a.lua` before a folder `a/`,
  `10` before `9`, `_` before letters). Shipped code relies on this order (6 more files fail when it is reversed).
  Measured on the dedicated server with marker files; the shipped client folder order is inferred.

## The API surface

- The original exposes about 1,010 Java classes to Lua. Which of them and which methods the game and its mods
  actually call is the interface we must provide.
- Build the surface list (class D in the [clean-room](../clean-room.md) rules) from two sources: Lua call sites
  in the shipped Lua and Workshop mods, and the exposed-class list. The list holds names, argument shapes and
  return shapes only. Behaviour behind a name is a spec.
- Track coverage in the behaviour ledger ([ledger](../parity/ledger.md)): each exposed function is a row.

### Where the API list lives (decision, 2026-11-05, step 6.2; the owner may overrule)

The list of Lua-visible names (about 1,044 classes with 89,782 method names, 1,182 class tables, 850 global functions,
267 events) is game interface data observed at run time. A committed file holding every class and method name could be
read as copying game material, so the repository does not carry it.

- **Nothing generated is committed.** `tools/gen_lua_api/gen_lua_api.py` reads the local oracle runs (`api_dump`,
  `api_signatures`, `lua_globals`) and writes one text file, `.local/lua-api/surface.txt` (gitignored with the rest of
  `.local/`). There is no build script and no generated Rust source, so a fresh checkout builds and tests with nothing
  extra.
- **The crate loads the list at run time.** `pz-lua-api` (the reader and the install now live in `pz-lua-classes`, see "The class crate") reads that file (`SurfaceList::read_file_or_empty`; a missing
  file is the empty list) and `install_surface` registers every class, class table, global function and event with the
  VM. Every name starts as a placeholder: calling it logs "not implemented yet" and returns no values (a constructor
  raises). Where the list knows a method's parameter types, the placeholder takes exactly those; elsewhere it takes any
  arguments. Hand-written implementations replace placeholders by name, class by class.
- **Tests do not need the list.** They use small invented lists written in the test files. The harnesses
  `lua_api_surface` and `lua_boot_globals` need it (it is one of their declared inputs) and are red without it.
- **Later:** the same file is made by a `pz-prepare` step from the user's own install, as the other caches are
  ([architecture](architecture.md)); the Python tool is the stand-in until then. The format is described at the top of the
  tool and read by `lua-api/src/surface/text.rs`.
- **Not covered by the list:** constant values (only the kind is observed), class parents, constructor shapes, and the
  parameter lists of the 431 classes with no instance. Those need spec answers (spec/QUESTIONS.md, `lua.api.*`).

## The class crate (owner decision 2026-11-08)

The Lua-visible classes live in their own crate, `pz-lua-classes` (`crates/plugins/runtime/lua_classes`), below the host `pz-lua-api`. Reason:
the classes depend on every domain package (characters, items, clock, sound, later the world, vision, zombies, climate), which the VM crate
`pz-lua` must not; the host (boot, events, hooks, `LuaPlugin`) depends on the classes, not the other way round. The crate depends on the domain
plugins directly (the simple way first).

- **One file per class**, in folders after the package of the class (the folders follow the dotted package name of the class, one folder per segment). Only implemented classes
  and methods are committed. 58 classes and 2 holders of global functions were moved there from the host; behaviour is unchanged (the engine
  output of the Lua harnesses is byte for byte the same).
- **The generator is a run-time step.** The complete list of classes and methods is the install's (`.local/lua-api/surface.txt`, never
  committed); `logic::surface` reads it and `logic::install` registers a placeholder for every name, then lays the hand-written classes over
  them. No `build.rs`: the VM takes class descriptions at run time, the host already reads the list at boot, and generated Rust source would
  bake the install's names into the build. Without the list the crate builds and runs with the hand-written classes alone.
- **The base folder is named after the build** (VER-API, 2026-11-14): the hand-written classes live in `src/versions/b42_22_0_e013dbb529/` (the pinned build and its commit; a module name cannot start with a digit), mounted as `crate::classes` by one `#[path]` line in `lib.rs`; `src/versions.rs` names the folder, the version number (42022) and the list file names in one place. `support/` stays outside, shared by every version.
- **Layout rule** (test `class_files`): the registry and the base folder list the same files, a file declares one class, its long name gives its path.
- How to add a class: `crates/plugins/runtime/lua_classes/README.md`.

## Version profiles (VER-API, extension D359, 2026-11-14)

Patches of Build 42 change the Lua-facing names and many mods break on the pinned patch (42.22). A **version profile** is the API of another
patch as data over the base class set; it is an extension, off by default, and not part of the faithful API (the compatibility rule:
a layer that lets a mod work here that fails in the stock needs the owner's explicit switch; the switch itself comes with the mod loader).
Scope (owner, 2026-11-12): patches of B42, for now only patches newer than 42.22; the pinned 42.22 stays the base. Whether the base moves to
the first B42 release with every later patch a diff is an open owner decision, not built (the folder name and the profile chain would
change; the profile mechanism does not).

- **The classes stay the single source.** A `Profile` (`pz-lua-classes` `profile/`) holds a patch number (`42_024`) and `Change`s, no class
  of its own except a shim: rename a method or a global function (the base name is hidden, the profile's name answers with the base's
  method), hide a method, a global function or a class (no table, no global name; a hand-written subclass takes the hidden class's
  parent), move a class to another package (new long name, new package table; simple and global names stay), replace a method, shim a
  class. An entry names one class; a subclass that lists the same method needs its own entry. Moves apply last, so other entries name a
  class as the base knows it. Not covered: renaming a class, moving a method to another class, renamed events, changed argument lists or
  return shapes of a method the base implements (a replace or a shim does that by hand).
- **Composition.** `registry::compose(host, profile)` builds the base set and applies the changes to the copy; `profile::surface_edit` applies
  the same changes to the surface list, so the generated placeholders follow the profile, and the install is the existing
  `install_surface_with`. `SimApi::under_profile` does both. With no profile nothing is consulted and nothing is copied (`SimApi::new`:
  zero cost, the same code path as before). A build's own list is optional: `.local/lua-api/surface-<major.minor>.txt`
  (`versions::surface_file_of`); the edits are idempotent over a list that already has the profile's names. `surface.txt` stays the 42.22 list.
- **Which profile a mod gets** (`profile::pick_profile`, from the window of `versionMin` and `versionMax`; numbers are `major * 1000 + minor`,
  the mod reader's `VersionBound::number()`): a window that holds 42.22 is the base (no profile, whether the layer is on or not); with the layer
  off any other window is unavailable (as in the stock, `spec/mods/load-rules.md` A-R1); with it on, the profile with the lowest patch inside
  the window (the patch the author wrote for), else unavailable.
- **Hook-up point for the mod loader (not built).** Where the loader reads `mod.info`: build `VersionWindow::new(min, max)` from the bounds,
  call `pick_profile(window, &known_profiles(), layer)`, and for `Pick::Profile` install the API with `SimApi::under_profile`, else `SimApi::new`.
  Two things the loader must still settle: the version folder of such a mod (the rule picks the largest folder not above 42.22; a profile
  would pick the largest not above its own patch, `Profile::version`) and whether a mod sees only its profile's view (one VM has one set of
  globals, so a per-mod view needs a per-mod environment or a run as one version: open, QUESTIONS).
- **Data.** `known_profiles()` is empty: a profile needs the API of its patch, which comes from a signature crawl of that build (the player's
  own install or a beta branch; nothing is shipped). The first profile is written from the diff of two crawls.
- **Tests.** `tests/version_profiles.rs` (rename makes the profile's name callable and the base's hidden, for a hand-written method and for a
  placeholder, hide, hidden and moved class, replace, shim, global rename and hide, the base unchanged, the real sim API under a profile) and
  `tests/version_pick.rs` (the pick).

## What is implemented (step 6.2, second slice, 2026-11-05)

`lua-api/src/sim_api/` is the first set of real classes over the placeholders: the calls the sim scenario runner makes,
backed by `pz-sim`. `SimApi::install(lua, surface)` installs them over the surface list's placeholders (`install_surface_with`:
a class of the list keeps a placeholder for each name and each listed signature that is not implemented here), and
`install_sim_api` installs them without a list. It needs no boot and runs before it.

- **World access.** The world is lent to Lua as an `Rc<RefCell<World>>`, borrowed for one call (the functions are `'static`
  closures in the VM, so they cannot borrow from the caller; no API function calls back into Lua, so borrows do not overlap).
  The embedding's tick loop borrows the same cell between Lua calls. A call that finds the world busy reports an exception.
  `pz-sim` has no Lua types.
- **Handles.** A character is an entity: Lua holds the entity store's handle. Every other object is a target in a table whose
  slots carry generations (kind code 200), interned so the same thing is the same Lua object; the views of a character
  (statistics, moodles, experience, traits, body parts) die with it. A stale handle is a bridge-style Lua error and is logged.
- **Classes.** Characters (`IsoPlayer`, a position-only `IsoZombie`), their statistics, moodles, experience, traits, descriptor
  and body parts; `ItemContainer`; `InventoryItem` and its kinds; fluids; `GameTime` (clock, date, start fields) and its `PZCalendar`; the sandbox and server option objects
  (the book of names, types and defaults is data: `spec/data/*.tsv`); `CombatConfig`; a stub cell; the globals `instanceItem`,
  `ZombRand`, `ZombRandBetween`, `ZombRandFloat` and the accessors. Enum members are objects in their class tables.
- **Gate.** The stock runner Lua runs on this API: harnesses `sim_body_lua`, `sim_items_lua`, `sim_move_lua`, `sim_combat_lua`
  (2,373 cases, 0 differing) and `sim_time_lua` (the calendar and night count, 466 cases, 0 differing; the clock's date, start fields, `update`,
  `init`, `SandboxOptions:applySettings` and the calendar object). The runner's reset modules for the calendar and the climate manager do
  nothing until a case uses them; the climate manager is not built, so the `temperature/` cases have no Lua-path harness yet. A signature rule that mattered: a Lua number meets a `double` signature before an `int` one.
- **Not yet.** The shipped accept functions (a Rust stand-in), the jam cases through Lua, the other methods of these classes,
  events, `getPlayer`, collections beyond `size`/`get`/`isEmpty`.

## Lua the engine ships (2026-11-05)

The engine runs a few Lua chunks of its own: the failure rules behind `pcall`, `error` and `coroutine.resume`
(`crates/libs/lua/lua/failure_report.lua`), and at boot the library-surface shim, the time library, the module loader, the
function lister and the table survey helper (`lua-api/lua/*.lua`). They are real `.lua` files, embedded at compile
time with `include_str!` through `pz_lua::engine_script`; none is read at run time and none is held in a Rust string.
Each starts with the marker line `-- pzr engine script (written for this project; not game material)`, which is what
lets `cargo xtask check-tree` accept `.lua` under `crates/*/lua/` (see [conventions](../dev/conventions.md), "Lua the
engine ships"). `engine_script` drops the marker line, so chunk names and the line numbers in error messages and
tracebacks are those of the text without it (line `n` of the chunk is line `n + 1` of the file).

## The world-free API and the server start (step 6.2 and 6.3, phase 2, 2026-11-06)

- **Object text.** An engine object prints through a host function that the VM calls for a userdata without `__tostring` (patch
  0047, `crates/libs/lua/luajit-patches/`); the class metatable holds only `__index` (bridge M1), and a script-added `__tostring` wins (M5).
- **Constants that are Java values** (enum values, numbers of types other than double) are userdata objects of their class that print
  as the text the golden gives (`Lua::java_value`, `Constant::JavaValue`; the surface list's `constant` records). They never go stale.
- **`HostApi`** (`lua-api/src/host/`): the role (`isServer`, `isClient`, `getDebug`), the holder objects the shipped Lua
  fetches while it loads (one object per holder or key), a list and a vector with the methods the load needs, `copyTable`, `getText`
  (returns the key until translations load), and the event registry (`Events.X.Add/Remove`, `triggerEvent`, `LuaEventManager`).
  Everything it does not give stays a placeholder.
- **Package tables, `Hook`, `CoopServer`, `VoiceManager`** are built from the list's `shape` records (`packages.rs`); the special
  class metatables (string, random, coroutine, vector, stack) from the list's key names (`oddities.rs`).
- **Server start** (`boot/start.rs`): after the Lua files, the spawn region file, each loaded map's `spawnpoints.lua`, then the
  events that fire before the start event, in the order the stock server fires them (the list's `fired` records). Errors go to the log.
- Spec: `spec/lua-api/boot-values.md`. The remaining differences are in the local expected list of the boot harness, each with a reason.

## Client context status (2026-11-07, UI research; numbers from the call census `spec/ui/call-census.md`, runs s3 to s5)

Question: how far does `pz-lua-api` get on the client context, the part the shipped UI Lua needs. Findings (written as a read-only look on 2026-11-07, updated
where the boot step changed them):

- **The client role** (interface step U0, 2026-11-10). `HostRole::Client` and `LuaHost::boot_client` run the install's shared then client Lua after the library
  file, with a folder known to `require` only once its own loading has started (a shared file that requires a client file gets the stock's warning), then
  fire `OnLoadSoundBanks`, `OnGameBoot`, `OnResolutionChange`, enter the terms screen and the main menu (`OnMainMenuEnter`). `isClient()` and `isServer()`
  are both false at the menu. The client's classes run over the sim API of an empty world plus `support/client/` of `pz-lua-classes` (the interface tree of
  `pz-ui`, textures, item scripts, trait and profession definitions, fonts, the user's Lua files). All 1,101 shared and client files load and the whole main menu
  is built (2026-11-11: the definitions of the character creation come from the install's scripts, the screens finish, `MainScreen` is in the root list).
  `LuaHost::run_menu_frame` runs a frame of the menu (interface update, `OnFETick`, `OnPreUIDraw`, the roots, `OnPostUIDraw`, `OnRenderTick`); the update and
  the render order are `pz-ui`'s and call the Lua table of each element (step U1). Names of later steps answer with the neutral value of their type
  (`PlaceholderStyle::NotYet`, listed by step in the roadmap entry of 2026-11-11 and in `logic/not_yet_names.rs`). Harnesses: `ui_boot_main_menu`, `ui_tree`.
- **Names.** The census (the stock client at the main menu, the options pages, the new-game screens, the loading, the HUD, the inventory with tooltip, context menus
  and drag, equipment, crafting, the health and character windows, the map, a dialog, text entry, the pause menu and walking; 43 stretches) saw the shipped UI Lua
  call **1,664 distinct engine names**: 1,443 instance methods on 177 receiver classes, 136 functions of 76 class tables, 85 global functions; plus 29 library
  functions, 14 global functions the Lua itself defines and 745 Lua-callback pairs (union of three runs of the visit). **Every one of the 1,664 is already in the server-context list** (`surface.txt`):
  none is client-only, so the dedicated server exposes the same names and `install_surface` registers them all as placeholders.
- **Behaviour.** Of the 374 names of the boot and menu-idle phases, 184 are written by hand (the interface elements and manager, the fade clock, the font heights,
  textures, colours, `Core` window and version answers, the item scripts, the sound bank, the sandbox and server option objects, lists, the client globals) and 53 more
  answer with the neutral value of their type until their step; the rest of the 1,664 names are placeholders that answer the same way on the client and raise an error
  on the dedicated server.
- **By area, ordered by how many of the 43 screens need them** (names / of which needed on 30 or more screens): UI elements 196 / 28; fonts and text 33 / 7; input
  106 / 6; options and core 145 / 4; textures and drawing 117 / 3; world (squares, cell, clock, climate, weather, vehicles, radio) 401 / 2; players and characters
  157 / 0; items and inventory 293 / 0; Java utilities 26 / 1; audio 12 / 0; network and mods 6 / 0; other 172 / 2. The most-used single names: `UIElement` draw calls
  (`DrawTextureScaledColor` is the rectangle and border), `getHeight/getWidth/getX/getY`, scroll getters, `isMouseOver`, `TextManager` measuring, `getCore`, `getTexture`,
  `UITransition`. The engine side of a frame is about 350 to 2,500 engine calls per frame in menus and the HUD (about 950 in the HUD at rest), up to 6,000 in the crafting window.
- **Order of work** (also `docs/plans/agent-queue.md`, "User interface"): client role and boot to the main menu with the placeholders (the first check, harness
  `ui_boot_main_menu`); then the element tree and manager, drawing, text and textures, `Core` options, input, `Events` for the client; then the world-facing names
  (players, items, clock) the HUD reads, which the sim API already starts.
- **Runtime facts found on the way** (for `spec/lua-vm/`): the game's `table.sort` once overflowed the stack on a table of 541 strings inside a game-start handler, though a probe
  sorted up to 2,000 strings in a script without failing (open question `ui.census.sort.001`); the render-tick event fires in menus and in the game; the event table has 270 names
  at the menu and 272 in a game (270 is the number the client list must reach, not the server's 267).

## Hooks referenced from data scripts

Data scripts call Lua by name. In the pinned build the scripts reference about 302 distinct Lua function names
through fields such as `OnCreate` (584 uses), `OnBreak` (193), `OnEat` (23), `OnTest` (20) and `OnCooked` (11).
The Lua runtime resolves these by name from the loaded Lua, so they work without Rust code. The ledger tracks
which of them have been exercised by a harness.

## Events and mutation

- The original fires named events (for example per-tick and per-object updates) to Lua handlers. The event list
  and the argument shapes are part of the API surface.
- Handlers mutate the world synchronously. See the sync-point rule in [architecture](architecture.md).

## Objects

- Lua holds references to game objects. Expose them as userdata wrapping generational handles; a stale handle
  must raise a Lua error, not read freed state.
- Class hierarchy in the original (character, zombie, player, container, item, and so on) is visible to Lua as
  method availability. Provide the same method sets per class; implement with composition in Rust.

## One character: the Lua's player is the simulation's entity (ONE-CHAR, 2026-11-12)

In the stock the Lua's `getSpecificPlayer(0)` is the object the simulation moves: there is no Lua-side copy (measured: the motion oracle reads the
position of one captured object after every update; the S0 run reads `getMaxWeight` 8 at the new-game event and 12 ten seconds later, the statistics
drifting, through the same object). Ours is the same:

- **One world per game**, the entity store (`hecs` world) and the item store (`ItemStore`) the build's character step made: the player is made there
  once, with its `Position`, its parts and its items; `ClientGame::start` gives that entity the parts a played body moves with
  (`give_played_body`) and the session steps it. A `Target::Player(entity)` handle of the Lua is the entity id; `getX` reads the entity's `Position`,
  the statistics, skills and nutrition are its components, the inventory is a container of the one store.
- **Who holds the world when.** The Lua host (`CharacterHost`, behind the shared cell the `Host` lends to every call) holds the game's world between
  updates, so every Lua call anywhere (the interface frame, input, a test) finds it. The session's runner holds it for the length of an update
  (`GameLink::exchange_world`: the entity store and the item store are swapped between the host and the runner, ids unchanged), and each Lua event
  the update fires (`fire_now`) lends it back to the host for the call and takes it again (`lend_world`). No raw pointer and no copy: a world moves
  by `std::mem::swap`. The clock and the climate are still pushed into the host (`set_clock`, `set_climate`).
- **What a host needs**: the Lua events must be fired by systems that have `&mut World` and `&Resources` (exclusive systems), and the code that steps
  the runner must bracket the step with `exchange_world` (the client's `PlayedPlayer::in_game_world`). Nothing in the glue names a window: the dedicated
  server's session does the same over its own Lua host (its own player-argument source for the events is still to be written: queue, "Server seam").
- The dev starts (`pzr play`, `pzr script`, `pzr connect`) have no Lua: they make a default character in the session's world and never exchange.

## Timed actions: the engine half (S2.1, 2026-11-12)

The shipped base action and queue run unmodified; the engine owes the object under them (spec/sim/timed-actions.md TA1 to TA10, TA17):

- **The engine action** (`LuaTimedActionNew`, the class of the character's timed-action queue): its numbers and flags are plain data in `pz-actors`
  (`logic/timed_action/`: `EngineAction` with the clock in multiplier units as 32-bit floats, `ending_of` for the end rules, `StopCall` for the stop
  calls; pure, unit-tested). The Lua table it drives lives in the host's book (`support/timed_actions/book.rs`) beside it, dropped when the action has
  left the character's stack. The class reads the table once at `new` (`settings.rs`).
- **The character's stack** is the component `ActionStack` of `pz-actors`; `getCharacterActions()` answers a live `Stack` object that reads it whenever
  it is used. `StartAction`, the four `StopAllActionQueue*` calls and the character's update of the head action are in `support/timed_actions/lifecycle.rs`;
  the callbacks are called in `callbacks.rs` (looked up by name through the table's classes, a protected call, an error counts as no answer; `isValid`
  only when exactly true, `waitToStart` starts only when exactly false). The world is never borrowed while a callback runs: the callbacks call back
  into the character.
- **Who drives the update.** `IsoPlayer:update()` in a probe host (a script-made player) and, in a game, the exclusive system `update_player_action`
  of the Lua plugin (Zombies stage, before `OnPlayerUpdate`, inside the exchange of the one world; it counts the session's `UpdatePacing` multiplier).
- **Character state the Lua reads** is the component `CharacterState` of `pz-actors` (`aiming`, `sneaking`, `moving`, `running`, `asleep`, `dead`); the
  player plugin writes the first four every tick (`publish_character_state`, after the gait is known); `pz-lua-classes` reads it and never names the
  player plugin.
- **The player's input stops its action** (PJ5): before the update, `update_player_action` hands the facts (`moving`, `running`, `aiming`) to
  `stop_by_input`, which makes the calls `input_stop_calls` (pure, `pz-actors`) names: walking, running or aiming, none while the head action owns the
  animation.
- **The character's variables** are the component `CharacterVariables` (`setVariable`, `getVariableString`, the action's animation calls in
  `support/timed_actions/animation.rs`; the engine ends the animation before `perform` and `stop`); the `Weapon` variable follows the hands
  (`logic/weapon_type.rs`). `reportEvent` fills `ReportedActionEvents`, `setReading` and `setMetabolicTarget` the component `ActionBody`. The animation
  plugin does not read any of them yet (S2.7): one system that copies the variables into its own and takes the events is the bridge.
- **Names the classes call** that no rule of ours answers yet are small members tagged `pzr:dev` (D400 to D414): the Lua's squares are open ground, the
  network notices do nothing, sounds are silent. `item_probe --missing` lists the names a probe calls that the API does not implement.
- Not here yet: the sit-on-ground wait before a start (PJ2), the weapon-model hiding (TA4), the game speed reset (TA18, TA23), the path follower the
  walking actions use, the effects of eating, drinking, pills and reading (S2.6).

## Compat suite

1. Load every shipped Lua file for the client, server and shared contexts. Any load error is a failure.
2. Run each context's startup events and compare the observable result to the oracle.
3. Load a fixed list of popular Workshop mods and record which load and run without API errors. Mod
   compatibility is a headline metric.
4. Compare VM variants on the same suite and keep the results.

## Rust ports of built-in gameplay Lua (Track P, optimisation)

Owner decision, 2026-11-03: the built-in gameplay Lua may be ported to Rust, while the UI Lua stays Lua. This is
an optimisation and a later phase ([roadmap](../plans/roadmap.md) step 6.5). It does not replace the Lua
runtime, and parity does not depend on it, because the shipped Lua always runs unmodified as the baseline.

- **Size:** the shipped Lua is about 439k lines (shared 86k, client 222k, server 132k). About 119k lines are
  the `ISUI` UI toolkit, which stays Lua. Gameplay Lua is therefore roughly 320k lines. The Java part of the
  game is larger (about 741k lines in the game's own package).
- **Toggle (owner decision, 2026-11-03): every port keeps the shipped Lua next to it and can be switched back to
  it, as fine as per file.** The Rust port lives in `pz-lua-ports`; the shipped Lua is always loaded as the baseline
  and is never edited. Each port is registered over the Lua function it replaces, by name, and is grouped by the
  shipped Lua file it covers. Three levels, the most specific wins:
  1. **Global:** all ports on or off (default on once a port is verified, off until then).
  2. **Per shipped Lua file:** one switch per ported file, for example "use the shipped Lua for this file". This is
     the level a player or mod author uses when a mod does not work with a port: set that file to Lua and the
     shipped functions run unchanged. This is the level the owner asked for.
  3. **Per function:** for fine tuning and for tests. A file switch covers all of the file's functions.
  - **Where it is set:** a settings file under the user's data directory (per install), plus a command-line
    override, plus a compatibility list that ships with the engine (our own data: mod ids, or mod file paths, mapped
    to the shipped Lua files that must run as Lua while that mod is enabled, found by the mod compatibility run in
    step 6.4). Mods declare nothing: a mod-side declaration would be specific to this engine, so no mod author
    would ever add it. Everything works with unmodified Workshop mods. (Considered and dropped, 2026-11-03.)
  - **Automatic fallback at run time (owner decision, 2026-11-03):** the player is never expected to know which
    mod touches what. The engine switches a ported file back to the shipped Lua by itself when a mod needs it, and
    logs it. Triggers:
    1. A mod replaces a ported function (the global no longer holds the port) with something that does not call
       the original: the mod's version runs, and the port is not reinstalled over it.
    2. A mod replaces a shipped Lua file by path: that file switches to Lua.
    3. A mod redefines a Lua function or table entry that a port uses internally (each port declares the shipped
       names it depends on, its watch list): the port's file switches to Lua, because the port would no longer see
       the mod's change.
    4. A mod changes a class method table or metatable that a port bypasses (the `__classmetatables` hook
       tables): same, for the files that use that class.
    - **Detection:** after all Lua of a load stage has run (shared, client, server, each mod), and again at game
      start and at a slow interval, the engine compares each watched name with the shipped function it recorded at
      boot (a pointer comparison per name, so the cost is tiny). Assignments to a new key are caught at once with
      a metatable on the global table. A debug option checks on every assignment.
    - **Switching mid-run is safe** because a port keeps no state outside what Lua can see (a port rule): it reads
      and writes the same tables and objects as the shipped function, so installing the shipped function back
      over the global changes nothing but who runs the code.
    - **Log:** one line the first time per file, naming the mod, the file, the function or table, and which
      trigger fired, in the console log and in a `ports-fallback` section of the debug overlay. A summary is
      written at shutdown. The player may override in the settings file (force Rust, or force Lua).
    - **Wrapping is not a trigger:** a mod that saves the original and calls it from its own version keeps
      working through the same entry point, so the port stays on for the calls the mod forwards.
  - **Mods that call or wrap the original function** keep working through the same entry point in either mode.
  - **Switching never changes behaviour,** only cost: both implementations are held to the same differential
    tests, and a port that differs from the shipped Lua on any test input is fixed or disabled by default.
  - **A port holds no hidden state** (see run-time fallback) and **declares its watch list** of shipped names.
  - **A port is not allowed to exist without its Lua twin working:** the toggle is tested in both positions in
    the mod compatibility run (step 6.4).
- **Differential testing:** the shipped Lua running in our runtime is an in-process oracle for the port. Run the
  Rust port and the Lua function on the same inputs and compare outputs and world changes. This is stronger than
  black-box checks and needs no game server.
- **Choosing what to port:** profile first. Port what is hot (per-tick and per-object loops, recipe and
  inventory logic, spawn and loot tables), not everything.
- **Track P:** these ports are written with the shipped Lua open, so they are marked `origin: ported` and sit in
  their own module, separable from the clean code ([clean-room](../clean-room.md)).
- **Mods and ported functions (measured 2026-11-03).** Mods hook the original's Lua by name. Public guidance
  ([PZwiki Lua (API)](https://pzwiki.net/wiki/Lua_(API)), [Konijima's guide](https://gist.github.com/Konijima/7e6bd1adb6f69444e7b620965a611b74))
  is: save the original function in a local, redefine the global, call the original from the new version;
  replacing a whole file by giving it the same relative path also works but is discouraged. Game Lua loads before
  mod Lua, so the original exists when the mod runs. Measured on the 233 Workshop items installed on the owner's
  machine (224 contain Lua; a heuristic regex scan, so approximate):
  - 72 items redefine at least one vanilla `Table.method`, and about 60 use the capture-original-then-redefine
    wrapper pattern. 472 of the 16,202 vanilla `Table.method` definitions (2.9%) are redefined by at least one
    item: 312 client, 146 shared, 14 server.
  - 392 of those 472 are on `IS*` tables. That prefix covers the UI toolkit and also timed actions
    (`ISInventoryTransferAction`, `ISWearClothing` and similar), which are gameplay logic. The "UI stays Lua"
    boundary is therefore not the `IS*` prefix; gameplay timed actions are among the most commonly hooked
    functions.
  - 1 item replaces a vanilla Lua file by path (2 files). 150 items register `Events.*` handlers.
  - Rules for ports that follow from this: (1) a ported function is installed as the Lua global it replaces, so
    a mod can capture it and wrap it; (2) callers, Lua or Rust, reach it through the global (a lookup by name),
    not by a direct Rust call, wherever a mod could have replaced it; (3) if a mod replaces a ported function,
    the mod's version runs, and the port is used only for the unreplaced path; (4) the set of functions mods
    redefine in practice is recorded in `tests/mods.toml` results (step 6.4) and drives which ports keep Lua
    dispatch points. Inner helpers no mod redefines can call each other directly in Rust.
  - Nothing found requires gameplay logic to be written in Lua; it requires the Lua-visible entry points to
    exist and to be replaceable.

## Reflection helpers are debug-only

Per the Lua API documentation the owner found (checked 2026-11-03; source page to be cited when this is
specified): since Build 42.15.0 the original restricts reflection of instance fields from Lua to debug mode
(`getNumClassFields`, `getClassField`, `getClassFieldVal`). Static fields stay accessible. The engine matches
this: the field-reflection helpers work only in debug mode, and the Lua API ledger rows for them say so.

- **Use is rare:** the shipped Lua calls the reflection helpers in 2 files (9 calls), and 5 of the 233
  installed Workshop items use them.
- **Our own tooling:** the oracle scenarios may use method reflection (`getNumClassFunctions`,
  `getClassFunction`) to dump objects. If any of it turns out to be debug-gated, the oracle server runs with
  debug enabled. That is a property of the measuring tool, not of the engine.
- **To verify:** whether the method-reflection helpers are also restricted, and exactly what "debug mode" means
  for a dedicated server; record both from oracle runs.

## Bridge semantics (from the PZwiki "Lua (API)" page)

Source: https://pzwiki.net/wiki/Lua_(API), read in full from text the owner pasted on 2026-11-03 (direct fetches
return 403). These statements are from public documentation (class C); each still needs confirming with oracle
probes before it becomes a spec.

- **Java objects are not Lua tables.** They are direct links to Java classes and objects, so they cannot be used
  as Lua tables. Calls across the bridge cost more than a plain Lua call, which is a known performance impact.
- **Instance and static calls.** Instance methods use `instance:method(args)`; static methods use
  `ClassName.method(args)`. Only public members of exposed classes are exposed, and not every class is exposed.
  Subclasses inherit the public and protected methods of their parents.
- **Global functions.** Static methods of one special holder (`LuaManager.GlobalObject`) are called as plain global
  functions, for example `getPlayer()` and `getCell()`.
- **Static fields** of exposed classes are exposed in a global table named like the class
  (`IsoPlayer.DEATH_MUSIC_NAME`).
- **Instance fields** are not exposed. They can be read only through the reflection helpers, and since Build
  42.15.0 only in debug mode (see above). Inherited fields cannot be read from a subclass.
- **Constructors:** `ClassName.new(args)`, with the arguments depending on the class. Constructing an object does
  not create a world entity.
- **Nested classes** are written `ClassName.NestedClassName` (for example `PerkFactory.Perks`).
- **Events** hand Java objects to Lua handlers (`Events.OnZombieUpdate.Add(f)` receives each zombie on every
  zombie update).
- **Hooking Java methods from Lua:** `__classmetatables[ClassName.class].__index` is a table of that class's
  methods; a mod saves the old method and assigns a new one. The hook runs only when the method is called from Lua,
  never when the original's own code calls it. The engine must expose the same structure and keep this property.
- **Lua objects:** the Lua side defines its own classes with `ISBaseObject` (`:derive`), including timed actions
  and UI elements.
- **Load order and lifecycle:** shared (vanilla files, then mod files), then client (vanilla, then mod). The
  server folder is loaded only when a save is launched (vanilla, then mod). Lua is loaded when the game
  launches, when exiting a save, and when reloaded manually in debug mode; at those points the server files
  are unloaded until a save is loaded. A client-only folder is not loaded on a multiplayer server. A file with the
  same relative path as a vanilla file replaces it. The engine's Lua state must therefore support being torn
  down and rebuilt, with no stale references from the engine into old Lua values.
- **Unofficial API docs:** the LuaDocs project and the official JavaDocs are class C references for the API
  surface; the JavaDocs show only the exposed methods of exposed classes.

### How much the shipped Lua and the installed mods use these features

Counts from a text scan (approximate; counts of occurrences and of files or items):

| Feature | Shipped Lua | 233 installed Workshop items |
|---|---|---|
| Instance calls of getters/setters (`:get...(`, `:set...(`, `:is...(` and similar) | 73,114 in 1,129 files | 111,834 in 207 items |
| `ClassName.new(` (Java or Lua constructors) | 1,376 in 632 files | 754 in 63 items |
| `Events.X.Add(` | 427 in 182 files | 3,672 in 150 items |
| `:derive(` (Lua classes) | 1,160 in 907 files | 1,087 in 53 items |
| `__classmetatables` (Java method hooking) | 0 | 77 in 4 items |
| `Name.class` | 2 in 2 files | 100 in 5 items |
| `DOME` library | 0 | 0 |

Consequences:

1. The instance-call path is the hot path of the whole scripting layer (tens of thousands of call sites). Keep
   userdata dispatch cheap: a handle to a method table lookup, then a direct call. The entity-store spike
   measured an id-to-component lookup at about 6.6 ns, so the bridge itself should not dominate.
2. Java-method hooking through `__classmetatables` is rare (4 of 233 items) and absent from the shipped Lua, but
   it exists in real mods, so the structure must exist (lower priority than the common path).
3. Nothing in the shipped Lua or the installed mods uses the `DOME` library.

### To confirm with the oracle (roadmap step 6.6)

Overload resolution by argument types, argument and return conversion (numbers, strings, booleans, `nil`, lists),
errors raised by Java methods (do they raise a Lua error or return nil), `nil` handling, the contents and
mutability of `__classmetatables`, `.class` values, method-table sharing between subclass and parent, and
which Java collections come back as what in Lua.

**Done 2026-11-04:** every item above is specified in [spec/lua-bridge/lua-java-bridge.md](../../spec/lua-bridge/lua-java-bridge.md) from oracle probes (`tests/oracle/bridge/`), including the answers to the reflection-helper question (both fields and methods are debug-only). Open there: the numeric overload order for the game's own classes.

## Planned constraint: our own allocator (time travel debugger)

The time travel debugger ([extensions](../plans/extensions.md)) snapshots the whole Lua state by copying pages, so the fork is planned to take all of its memory (heap, global state, stacks, string table) from an allocator over arenas at fixed addresses. This is not built. Until the measuring prototype (task TT2) sets the rule, a new patch of the fork that allocates memory of its own says so in its README. Compiled traces are a cache and are flushed on a restore.

## Debug tools run over the emulated-Java layer

The debug tools are Lua windows over the class layer this document describes, and our own extras are classes of a `pzr` namespace registered only in debug mode: see [debug tools](debug-tools.md) (owner decisions of 2026-11-12, with the security rules).
