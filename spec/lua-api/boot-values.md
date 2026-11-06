# Values the shipped Lua meets while it loads: roles, holders, constants, package tables, events

Ledger ids: lua.api.boot.002, lua.api.constants.001, lua.api.packages.001, lua.api.events.002
Tier: exact for the names, counts and kinds below; behaviour rules are statistical-free (no randomness)
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-api/boot-values.md"

## Behaviour

`boot-globals.md` says which globals exist after the dedicated server has started. This page says what the engine must
hand the shipped Lua while it loads so that those globals come out the same: which process this is, which objects the
getter functions return, what the constants of the class tables are, how the package tables are shaped, and which
events fire, in which order, before the start event. Measured on the stock dedicated server (build 42.22) with the
oracle scenario `lua_values` (probe `tools/oracle_mod/media/lua/server/PzrApiDump.lua`, function `runValues`), run
twice with identical body lines (runs 20261106T012101Z-b8c0f8 and 20261106T012134Z-cf4651; 16,082 lines).

## Inputs

The installed build and nothing else (the same one map setup and default sandbox as the other API scenarios).

## Outputs

Golden lines of the kinds `constant`, `shape`, `probe` and `event_fired`; the generator
`tools/gen_lua_api/gen_lua_api.py` copies the first, second and fourth into the local surface list.

## Rules

- **B1 Role.** On a dedicated server `isServer()` is true and `isClient()` is false.
- **B2 Debug.** `getDebug()` is false.
- **B3 Holders are one object.** `getTileOverlays()`, `getContainerOverlays()`, `getWorld()`, `getTextManager()` and the
  `getInstance()` of the fence and map-symbol classes return a userdata, and the same one on every call (`rawequal`).
  `BodyLocations.getGroup(name)` and `AttachedLocations.getGroup(name)` return a userdata for any name (an unknown name
  makes the group) and the same one for the same name. `KeyNamer.clear()` returns no value.
- **B4 Global object systems.** `SGlobalObjects.getSystemCount()` is 5 at the start event, after the five server system
  files have run. (How the count grows during the load, and which call registers a system, is not measured: QUESTIONS
  `lua.api.globalobjects.001`.)
- **B5 Constants.** Over the 1,182 class tables (global and nested) the Java-value members number 15,849: 14,410 whose text
  is not a number, 857 whose text is a whole number, 582 whose text is a decimal number. For each the golden gives the
  text it prints as and its class; 109 print as `<class>@<address>`, or give no class (the class is then unknown). An
  enum-like constant prints as its name and has the methods of its class. `tostring` of a whole-number constant is the
  number (`3`), of a decimal constant the number with a point (`0.5`, `1000.0`). Identity: `T.X == T.X`.
- **B6 `copyTable`.** `copyTable(source)` returns a new table that is a deep copy (`copy ~= source`, `copy[3] ~= source[3]`,
  a change to the copy leaves the source); it does not copy the metatable. `copyTable(destination, source)` returns
  `destination`, which has first been emptied and then filled with a deep copy of `source`. (Probes 15 to 18, 20; a table
  that contains itself overflows the stack and invalidates the run: not a rule.)
- **B7 `getText`.** Not measured here; the engine returns the key until translations are loaded (QUESTIONS
  `lua.api.gettext.001`).
- **B8 Events before the start event.** These events fire, in this order, with these argument types (the shipped Lua fires
  the lower-case ones itself from inside `OnLoadMapZones`, and the weather events fire an uncertain number of times):
  `OnGameBoot`, `OnSpawnRegionsLoaded` (table), `OnClimateManagerInit` (userdata), `OnPreDistributionMerge`,
  `OnDistributionMerge`, `OnPostDistributionMerge`, `OnInitWorld`, `OnLoadedTileDefinitions` (userdata),
  `OnTemplateTextInit`, `OnInitRecordedMedia` (userdata), `OnLoadRadioScripts` (userdata, boolean),
  `OnInitGlobalModData` (boolean), `OnInitSeasons` (userdata), `OnLoadMapZones`, `preAddForageDefs`, `preAddSkillDefs`,
  `preAddCatDefs`, `preAddZoneDefs`, `preAddItemDefs`, `onAddForageDefs` (each a table), `OnLoadedMapZones`,
  `OnPostMapLoad` (userdata, number, number), `OnGameTimeLoaded`, `OnSGlobalObjectSystemInit`, `OnServerStarted`.
  Handlers run in the order they were added. Of these, `OnDistributionMerge` adds 38 entries to the loot distribution
  table and `OnLoadedMapZones` one to the foraging system table.
- **P1 Package tables.** `java`, `org`, `se`, `fmod` and `zombie` are tables whose members are sub-package tables and the class
  tables again (`java.util.ArrayList` is the table `ArrayList`). The golden lists 172 such tables (members and kinds,
  to eight levels). `Hook` has eight tables (each with `Add` and `Remove`), `CoopServer` twelve functions, `VoiceManager`
  three functions.
- **P2 The vector entry.** The global `array` is the same table as the metatable of the vector class: keys `__index` (a
  function), `__len`, `__metatable` (the text `restricted`), `__newindex`, `new`, `push`.
- **P3 Server and map files.** `SpawnRegions` is a function defined by the server's spawn region file (a file the server
  writes next to its settings when it first runs, listing one region per map); `SpawnPoints` is a function defined by a map's
  `spawnpoints.lua`. `objects` and `regions` exist as empty tables at the start event (their origin is not measured:
  QUESTIONS `lua.api.objects-regions.001`).

## Quirks

None found.

## Ranges and edge cases

- The weather events are left out of the event list: how often they fire depends on the climate model's draw.
- The constants' values are the texts the oracle printed; a constant that holds a changing value (a counter) is as it was
  at the start event.

## Randomness

None in the recorded lines (addresses in texts are replaced by `@ADDR`; two runs were identical).

## Lua-visible API

`isServer`, `isClient`, `getDebug`, `getTileOverlays`, `getContainerOverlays`, `getWorld`, `getTextManager`,
`getSandboxOptions`, `getCore`, `copyTable`, `getText`, `triggerEvent`, `SGlobalObjects`, `BodyLocations`, `AttachedLocations`,
`LuaEventManager`, `Events`, `Hook`, `CoopServer`, `VoiceManager`, `array`, the package tables.

## Where the lists live

`.local/golden/lua_values/<run>/snapshots.jsonl`; the engine reads them through `.local/lua-api/surface.txt`. Never committed.

## Harness

`tools/parity/lua_api_surface/` and `tools/parity/lua_boot_globals/`; oracle `python3 tools/oracle/run.py --scenario lua_values`.
