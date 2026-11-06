# The saved world folder of a dedicated server

Ledger ids: save.layout.001, save.files.roundtrip.001, save.small.files.001          Tier: exact (inventory); status per file below
Pinned build: 42.22 (build 26221929), save version 251. Provenance: `spec/PROVENANCE.md`, entry "spec/save/layout.md". Inventory
tool: `tools/save/roundtrip_world.py`; checker `tests/oracle/save/check_save.py`.

## Behaviour

A server world named `<name>` lives in `<cachedir>/Saves/Multiplayer/<name>/` (the server's own scratch cache directory in every oracle run, never
`~/Zomboid`). It is created at the first start, rewritten while the server runs (the sandbox and the server settings are not in this folder) and
written completely when the server is told to quit. Other folders of the cache directory belong to the server, not the world: `Server/<name>.ini`
(server options), `Server/<name>_SandboxVars.lua` (sandbox options), `Server/<name>_spawnregions.lua`, `Server/<name>_spawnpoints.lua`, `db/<name>.db`
(accounts, SQLite), `Logs/`, `Lua/` (mod output), `backups/` (zip copies of the world; `startup/backup_1.zip` and `version/backup_1.zip` after a start,
`last_server_version.txt`), `messaging/`, `options.ini` and `Crafting/` — all outside the scope of this directory.

## Rules

L1. **Inventory of a world folder after one run with one connected player and a clean quit** (the `s1` golden world; 37 entries at the top level, among them 8 directories, and 622 files in all, 576 of them chunk files below `map/`). "Status" is how far `tools/save` decodes the file: **full** = decoded and re-encoded identically in every golden world;
    **head** = framing decoded, rest kept as bytes; **magic** = the header is known, the body is not specified.

    | Path | Size in `s1` | Header | What it is | Status |
    |---|---|---|---|---|
    | `map/<cx>/<cy>.bin` | 576 files, 1,554 to 16,158 bytes | `00 000000fb` | one chunk: squares, objects, items (chunk-files.md) | **full** (1,344 of 1,344) |
    | `WorldDictionary.bin` | 121,521 | `00000001` | item, entity, object-name and sprite-name ids (world-dictionary.md) | **full** (69 of 69) |
    | `WorldDictionaryReadable.lua`, `WorldDictionaryLog.lua` | 953,513; 1,051,574 | text | readable table, registration log | text, not needed |
    | `vehicles.db` | 65,536 | SQLite | all vehicles of the world (vehicles-players.md) | **full** (44 of 44 rows) |
    | `players.db` | 16,384 | SQLite | characters of connected and returning players (vehicles-players.md) | **head** (3 of 3; tail kept as bytes) |
    | `map_meta.bin` | 3,157,750 | `META 000000fb` | the meta grid: per-cell building, room and spawn data (from the map files and basement stamps) | magic |
    | `map_zone.bin` | 309,301 | `ZONE 000000fb` | named zones (Forest, Farm, Nav, Water, ...) as the game's zone list; strings and ints | magic |
    | `map_animals.bin` | 10,821 | `ZONE 000000fb` | animal zones | magic |
    | `map_basements.bin` | 53,167 | `BSMT 000000fb` | basement placement; layout in `spec/data/map-extras.md` B9 (61 of 61 byte-identical in the data harness) | full there, not in `tools/save` |
    | `map_t.bin` | 696 | `GMTM 000000fb` | the game clock and the world's time-related counters (a float 1.0, date/time ints, a table keyed "dynamicRadio" ...) | magic |
    | `map_worldgen.bin` | 29 | `WGEN 000000fb` | world-generation parameters (seed text `pzr` and cell offsets) | magic |
    | `servermap_symbols.bin` | 17 | `WMSY 000000fb` | world-map symbols | magic |
    | `gos_campfire.bin`, `gos_farming.bin`, `gos_feedingTrough.bin`, `gos_rainbarrel.bin`, `gos_trap.bin` | 13; 91,967; 265; 13; 13 | `GLOS 000000fb` | the global-object systems of the Lua modules (one file per system: its mod data and its objects) | **full** (310 of 310 files in 62 worlds) |
    | `global_mod_data.bin` | 39 | `000000fb` | named Lua tables kept by mods (`ModData.getOrCreate`) | **full** (62 of 62) |
    | `id_manager_data.bin` | 41 | `000000fb` | the last unique id of each permanent id kind | **full** (60 of 60) |
    | `important_area_data.bin` | 8 | `000000fb 00000000` | list of important areas | version + i32 count 0 |
    | `reanimated.bin` | 8 | `000000fb 00000000` | reanimated-player list | version + i32 count 0 |
    | `iTrack.bin` | 19,217 | `000000fb` | the instance tracker's table | magic |
    | `entity_data.bin` | 745 | `00000008 ...` | meta entities (component data of entities in unloaded chunks) | magic |
    | `recorded_media.bin` | 13,388 | `00000002 00000160` | recorded-media catalogue (GUID strings, 352 entries) | magic |
    | `z_outfits.bin` | 4,010 | `PSTZ 00000001` | persistent zombie outfits (500 entries of i64 pairs) | magic |
    | `zpop/zpop_<cx>_<cy>.bin`, `zpop_ids.bin`, `zpop_virtual.bin` | 24,140 each; 6; 11,848 | `0007 0262 ...` | zombie population state: one file per cell (the file names count cells of 32 by 32 chunks, e.g. 41_37), an id file and a file of virtual zombies | magic |
    | `apop/apop_<cx>_<cy>.bin` | 9,938 | `000000fb 00000000` | animal population per cell | magic |
    | `chunkdata/chunkdata_<cx>_<cy>.bin` | 4 files, 20,482 to 21,954 | `00 01 ...` | collision summaries of a cell | **full** in `spec/data/map-files.md` K1 to K3 |
    | `metagrid/metacell_<cx>_<cy>.bin` | 4 files, 1 byte | `01` | per-cell meta marker | 1 byte, value 1 |
    | `isoregiondata/` | empty | | iso-region (room/outside flood-fill) data, written when regions are tracked: `RegionHeader.bin` and `datachunk_<cx>_<cy>.bin` (`000000fb`, 92 to 280 bytes) in 2 of 69 worlds | not specified |
    | `radio/data/RADIO_SAVE.txt` | 499 | text | radio schedule save text (`DaysSinceStart = 0`, `LvObfuscation = false`, then 11 rows `93200,1,1,main,0,none,-1`) | text |
    | `erosion.ini` | 815 | text | the erosion generator's twelve seeds (`seeds.seedMain_0 = 16` ...) and the date | text (`spec/data/erosion.md`) |
    | `hidden_authors.ini` | 0 | | list of world-map authors hidden from the map | empty |
    | `map_visited_server/<user>.zip` | 4,076 | zip | per-player visited-squares map | zip, not specified |
    | `map_ver.bin`, `map.bin`, `map_sand.bin`, `statistics.bin`, `fishingData.bin` | 34; 12; 7,089; 4; 12 | | present in 3 of 69 worlds only (runs that ended in a different way); world version, map folder list, the sandbox options in binary, statistics, fish schools | not specified |

    The "what it is" column of the files marked **magic** comes from the file name and from the magic and sizes; their bodies were not decoded
    (and `tools/save` carries no codec for them, so there is no round-trip number). Source: the file list of 63 scratch worlds of 2026-11-03 to 2026-11-05, the survey table of `tools/save/roundtrip_world.py` and a header survey
    (first 8 bytes of each file; all versions 251).
L2. **Which files exist depends on the run.** A server that never had a player connected writes no chunk files (the `map/<cx>/` directories can exist empty: seen in the
    first golden runs, 1,290 empty directories); the five files at the end of the table appear only in the worlds of runs that ended with a full save. The
    other top-level entries were present in every one of the 63 worlds that has a `Saves` folder (the "30 entries" of the harness backlog row HB-42 are these without
    `erosion.ini`, the journals and the three text files); the two SQLite `-journal` files are empty and were still present after the stop by `quit` (3 of 69 worlds).
L3. **A reader must tolerate absent files.** A world without `map_animals.bin` or `gos_*.bin` is loaded with defaults; a missing chunk file means "generate this
    chunk from the map" (`spec/data/map-files.md` O1 to O17 for the objects it creates). Our reader treats all files except `WorldDictionary.bin` as optional
    (source only for the exceptions).
L4. **The world is a function of the folder alone** once the map files and scripts of the install and the mods named by the server ini are known; the
    dictionary and the chunk files do not refer to anything outside the folder except sprite ids (sprite sheets) and item registry ids (dictionary).

## Small files with a full layout

L5. **`global_mod_data.bin`**: i32 version (251), i32 entry count, per entry an i32 block length, a string tag and a Lua table (primitives E7); the length covers tag and table.
    Golden: one entry, tag `UniqueVehiclesSpawned`, empty table (39 bytes). Source: 62 of 62 files round-trip.
L6. **`gos_<system>.bin`** (global object systems of Lua mods: campfire, farming, feeding trough, rain barrel, trap): 4 magic bytes `GLOS`, i32 version, u8 has-system-table
    (+ Lua table), i32 object count, per object i32 x, i32 y, i8 z, u8 has-table (+ Lua table: the object's saved mod-data keys). Empty system: 13 bytes. Source: 310 of 310
    files; `gos_farming.bin` reaches 91,967 bytes with 194 objects and a system table.
L7. **`id_manager_data.bin`**: i32 version, u8 count n of permanent id kinds (4), per kind u8 kind index and i64 last id used. Golden: kinds 2, 3, 4, 5, all last ids 0 (41 bytes). Source: 60 of 60.
L8. **`important_area_data.bin`** and **`reanimated.bin`**: i32 version and an i32 count (0 in every golden world; 8 bytes). Entry layouts not known.

## Single player and hosted worlds

Not measured. A single-player or hosted world has the same chunk, dictionary, `map_meta`, `map_zone` and `gos` files, a `players.db` with a `localPlayers` row for the local
character (`networkPlayers` empty), and a sandbox options file; the exact set of extra files (`map_ver.bin`, `map_sand.bin`, `map_p.bin`-style player files in older builds) was not
measured because it needs a game client run (QUESTIONS save.layout.sp.001).

## Harness

`python3 tools/save/roundtrip_world.py .local/scratch/*/Saves/Multiplayer/pzr_oracle` (69 dictionaries, 62 world files per kind, 1,344 chunk files, 44 vehicle rows, 3 player rows); the
rest of the files are inventory only. Ledger: `spec/ledger/save.tsv`.
