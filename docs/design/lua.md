# Lua runtime and API surface

The shipped Lua (`media/lua`, about 449k lines in the pinned build) runs unmodified from the user's install. It
is never copied into this repository. The Rust engine provides the functions and classes it calls.

## VM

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
  seven-patch series reaches 680 of 751 probes (patched 5.1: 665), identically with the JIT on, off and with every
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
