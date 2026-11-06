# Lua globals after the shipped Lua has booted (server context) and the data-script callback names

Ledger ids: lua.api.boot.001, lua.api.hooks.001, lua.boot.missing-callback.001
Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-api/boot-globals.md"

## Behaviour

When the dedicated server has loaded the shared and server Lua of the install (and the probe mod's files) and fired its
start event, the global table `_G` holds a fixed set of names. Some are created by the engine before any Lua runs (the
class tables, the global engine functions, `Events`, `__classmetatables`), the rest by the shipped Lua files. A runtime
that boots the shipped Lua unmodified must end with the same names, the same Lua types and the same table sizes. Data
scripts (items, recipes, entities) also name Lua functions in `On...` fields; each name must resolve to a function after
the boot. Measured on the stock dedicated server (build 42.22) with the oracle scenario `lua_globals`, run twice with
identical body lines: runs 20261105T013720Z-f79cd8 and 20261105T013741Z-57bcf0 (probe
`tools/oracle_mod/media/lua/server/PzrApiDump.lua`, function `runGlobals`).

## Inputs

The installed build's shared and server Lua, and its scripts for the callback names. Not the map, seed or settings
(one configuration measured: the map setup of the other oracle scenarios, default sandbox).

## Outputs

One golden line per global (`name`, Lua `type`, `size` = number of entries for a table, `class` = the class's name for a
class table), one per callback name (`name`, the fields that name it, what it resolves to), one per global with a
non-text key.

## Rules

- **B1 Count and types.** After boot `_G` has 2,333 text-named globals plus one global whose key is not text (a Java
  value used as a key, holding a Java value; its text form contains a run-time address, so it is compared only by the
  types `userdata->userdata`). By type: 850 functions, 1,465 tables, 17 numbers, 1 string (`_VERSION`). The size of `_G` is 2,334
  (2,333 named + 1), the oracle mod's own `Pzr`-prefixed globals (11) not counted.
- **B2 Functions.** The 850 are the global functions of `surface.md` G1 (706 + 19 engine, 102 Lua-defined, 23 library).
- **B3 Tables.** 997 of the 1,465 tables are class tables (surface.md R); the other 468 include `_G` itself and
  `__classmetatables` (1,044 entries), and shipped-Lua tables: the largest are the loot distribution table (687 entries),
  the recorded-media table (352), the vehicle distribution table (325), `Events` (267), the sandbox variable table (189)
  and the foraging definitions (158). 9 non-class tables are empty at boot.
- **B4 Numbers and string.** The 17 numbers are named for sound gains, reverb factors and trigger ranges (for example
  `defaultZombieRange`); whether each is set by an engine call or by a Lua file was not checked. The one string is `_VERSION`.
- **B5 Naming.** 1,442 names start with a capital letter, 888 with a lowercase letter, 3 with an underscore. Class tables
  and shipped-Lua tables are capitalised; engine functions are lowercase-first (surface.md G2).
- **B6 Callbacks resolve.** The script text of the install names 328 distinct Lua functions in 7 fields (name, then number
  of distinct function names, then lines naming one): `OnCreate` 153 (584 lines), `OnBreak` 100 (193), `OnAddToMenu` 49
  (76), `OnTest` 14 (20), `OnIsValid` 6 (24), `OnEat` 4 (23), `OnCooked` 2 (11). The five fields
  `OnCreate`, `OnBreak`, `OnEat`, `OnTest`, `OnCooked` name 273 distinct functions (the figure backlog HB-03 counted; the
  older figure of 302 in docs/design/lua.md did not reproduce). Names are dotted paths from `_G`. 327 of the 328
  resolve to a function after boot. One `OnBreak` name (the one of the field-hockey stick with nails) resolves to nothing
  (nil): a script names a function that no shipped file defines. What happens when it fires is rule B8.
- **B7 Not part of the set.** Globals the shipped Lua creates later, while the game runs (after the start event), are
  not in this list. The oracle mod's own globals (`Pzr...`) are left out of the golden.
- **B8 A callback name that resolves to nothing, and the other ways a callback can misbehave** (measured by the break
  callback of weapons, which a server script can fire without a client: setting an item's condition to 0 breaks it
  and fires the `OnBreak` function named in the item's script; probes b18 and b19; b18 twice, b19 once). The callback is called with
  the item and the character using it (nil when the break was not caused by a character, as with a script call).
  - **Name resolves to nothing** (no such global, a missing key in the named table, the table itself nil, a number, or a
    value that is not a function: string, table): the break still happens (condition 0, the item reports broken, the call
    that set the condition returns normally with no values and no Lua error), one `ERROR` line is written to the log per
    break, `no such function "<dotted name>"`, and nothing else happens. The same text is logged for every kind of
    non-function value. Measured: missing key (two breaks, two lines), a string, a table, the owning table nil, the owning
    table a number: 5 kinds, each logged once per break and none raising.
  - **A callback that raises an error:** the error is logged as `Lua(Vanilla).<function name>> Exception thrown` plus the
    Lua and Java stack; the caller of the condition change is not affected (no error, no values) and the item is broken. A
    second break calls the same function again and logs again.
  - **A callback that returns values:** the values are ignored. **A callback that breaks another item inside itself**
    works (three levels deep).
  - **Lookup is remembered.** The first time a name resolves to a function the engine keeps that function for the
    rest of the session: assigning another function, `nil` or a string to the same global path afterwards does not
    change what runs for later breaks (measured: after the function was found, setting the path to nil, to an erroring
    function and to a string still called the first function, 5 of 5: nil, an erroring function, the owning table nil, the owning table a number, a string). A name that did not resolve is looked up again on
    every break, so a function defined later (a mod loading after the first break) is found the next time (1 of 1).
    A mod that replaces a callback must do so before the first break of an item that names it.

## Quirks

The one unresolved callback name (B6) is a data inconsistency of the shipped files, not an engine rule; no registry row.

## Ranges and edge cases

- **Client context.** The client loads the client Lua folder as well and has more globals and classes. Not measured:
  a client run (`.local/client.lock`, audio silenced, a client mod that prints `_G`) was not made in this session
  (QUESTIONS lua.boot.client.001).
- Mods add globals. The golden is the stock set plus the probe mod, with the probe mod's names removed.
- The order of `pairs` over `_G` is not compared (the golden is sorted by name); the load order of files is
  `docs/design/lua.md` "Load order" and the `luavm` scenario.

## Randomness

None; two runs had identical body lines.

## Lua-visible API

`_G`, `_VERSION`, `Events`, `__classmetatables`, `pairs`, `type`. No names are repeated here: the lists are in the golden.

## Where the lists live

`.local/golden/lua_globals/<run>/snapshots.jsonl` (2,662 body lines: 2,333 `global`, 328 `callback`, 1 `nonstring_key`).
The callback name scan is `callback_candidates` in `tools/oracle/run.py` (fields starting `On` in the install's
`media/scripts`).

## Harness

`tools/parity/lua_boot_globals/` (oracle scenario `lua_globals`; blocked until `pz-lua` boots the shipped Lua; `compare.py
--self-test` checks the compare logic). Engine mate: step 6.3, compat-suite steps 1 and 2.
