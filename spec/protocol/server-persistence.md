# Server persistence: what a dedicated server keeps, where, and when

Ledger ids: mp.persist.001 to mp.persist.020 (spec/ledger/multiplayer.tsv, area persistence)
Tier: exact for the file set and the database layout, structural for the timings
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Scope: the files a stock dedicated server writes under its cache directory, the layout of its databases, the moments at which it saves,
the backups, the logs, what a returning player finds, and the multiplayer-specific rules for loot and zombie respawn. The formats of
the world files themselves (chunks, players' blobs, vehicles, corpses, dictionaries) are in `spec/save/` and are not repeated; server
options in [server-options](../data/server-options.md); accounts and roles as they behave on the wire in the access agent's
`accounts-and-access.md` and `admin-tools.md` (this file records only where they are stored). Provenance entry: `spec/PROVENANCE.md`
("spec/protocol/server-persistence.md").

Evidence: golden run `.local/golden/multiplayer/persistence/20261108T035200Z-cdc11d.json` (driver `tools/oracle/mp_persist.py`: one bot, one
item, one zombie, the console commands `save` and `quit`; every file listed with its size at start, after `save` and after `quit`), the
restart on the same directory (driver `tools/oracle/mp_persist_restart.py`, result in the same golden folder), the kept scratch directory read
with sqlite and unzip, and `cap12`. Rules marked **source only** were read from the decompiled game (class E) and not reproduced.

## Behaviour

A server is a name (`-servername`, here `pzr_own`) plus a cache directory (`-cachedir`, default the user's data folder). The name selects
the settings files (`Server/<name>.ini`, `Server/<name>_SandboxVars.lua`, `Server/<name>_spawnregions.lua`, `Server/<name>_spawnpoints.lua`), an
accounts database (`db/<name>.db`) and a world folder (`Saves/Multiplayer/<name>/`). Everything players change lives in the world folder; the
accounts, roles, bans, tickets and user log live in the database. A player's character is saved when the player leaves, at intervals,
and when the server stops; it comes back at the same place with the same belongings.

## Rules

### PS1 The directory tree (observed)

Top level of the cache directory after a start with one player, in the order of the listing:

| PS1 | Path | Content | Notes |
|---|---|---|---|
| PS1.1 | `Server/` | the four settings files named for the server | `<name>.ini` (15,240 bytes, rewritten at every start with every option), `<name>_SandboxVars.lua` (44,512 bytes, every sandbox option), `<name>_spawnregions.lua` (a function `SpawnRegions()` returning a list of `{ name, file }` and the commented example for a server-own file), `<name>_spawnpoints.lua` (a function `SpawnPoints()` returning professions with `{ worldX, worldY, posX, posY }`; seen once with `unemployed`) |
| PS1.2 | `db/<name>.db` | SQLite 3 accounts database | PS2 |
| PS1.3 | `Saves/Multiplayer/<name>/` | the world | PS3 |
| PS1.4 | `backups/` | zip backups | PS5 |
| PS1.5 | `Logs/` | text logs | PS6 |
| PS1.6 | `Lua/` | files the server's Lua writes with the file-writer API (mod data text files); the research probe's command and result files appear here | the shipped game puts no file here by itself |
| PS1.7 | `options.ini` | the game's own client options (version=8, one key per line) written by the server process; ignored by play | 3,404 bytes |
| PS1.8 | `Crafting/AllRecipes.txt`, `messaging/DebugOptions_list.xml`, `server-console.txt`, `server.log`, `ItemTracker.log` | listings and console copies | `server-console.txt` is a copy of the console output; `ItemTracker.log` was present after the first save (18 KB) |
| PS1.9 | `mods/` | only when `Mods=` names a mod | the research mod sits here |

A server start with an empty cache directory creates all of PS1.1 to PS1.5 (the world folder is created by the first start and holds 10
files with a map of zones at that moment; after one player and a save it holds 519 files: 6,988,844 bytes). The ini files are
written even when absent; missing options take their defaults (server-options O1).

### PS2 The accounts database (`db/<name>.db`)

SQLite 3 with these tables (columns in order). Observed with `sqlite3 .schema`:

| PS2 | Table | Columns |
|---|---|---|
| PS2.1 | `whitelist` | `id` integer primary key autoincrement, `world` text (the server name), `username` text, `password` text, `lastConnection` text (`YYYY-MM-DD HH:MM:SS`, local time), `role` integer (a `role.id`), `authType` integer default 1, `googleKey` text, `steamid` text, `ownerid` text, `displayName` text; unique indexes on `id` and `username` |
| PS2.2 | `role` | `id` integer pk autoincrement, `name`, `description`, `colorR`, `colorG`, `colorB` real, `readonly` boolean, `position` integer (sort key, default -1) |
| PS2.3 | `capabilities` | `name` text (a capability name), `role` integer; index on `role` |
| PS2.4 | `defaultRoles` | `name` text, `role` integer: which role the server hands out in each situation |
| PS2.5 | `bannedip` | `ip`, `username`, `reason`; indexes on `ip` and `username` |
| PS2.6 | `bannedid` | `steamid`, `reason` |
| PS2.7 | `allowedsteamid` | `steamid` |
| PS2.8 | `userlog` | `id` pk autoincrement, `username`, `type`, `text`, `issuedBy`, `amount` integer, `lastUpdate` text |
| PS2.9 | `tickets` | `id` pk autoincrement, `message`, `author`, `answeredID` integer, `viewed` boolean default false |

The seed content of a new database (observed, identical on every fresh server):

| PS2 | Role (id, name, position, colour r g b, description) | Capability rows |
|---|---|---|
| PS2.10 | 1 banned, 1000, 0.5 0.5 0.5, "Can't login on server." | none |
| PS2.11 | 2 user, 2000, 0.9 0.9 0.9, "Have no capabilities." | 1 row (the login capability) |
| PS2.12 | 3 priority, 3000, 0.9 0.9 0.9, "Have login priority" | 3 rows |
| PS2.13 | 4 observer, 4000, 0.0 0.6 1.0, "Can use teleport, god mode, go inside safehouse. But he can't add xp, items and make another change." | 22 rows |
| PS2.14 | 5 gm, 5000, 1.0 0.6 0.0, "Can use teleport, god mode, add xp, items and make another change." | 34 rows |
| PS2.15 | 6 moderator, 6000, 0.2 1.0 0.2, "Can make all except edit roles, reload lua files, change server options." | 90 rows |
| PS2.16 | 7 admin, 7000, 1.0 0.2 0.2, "Have all capabilities." | 98 rows |

`defaultRoles` rows: defaultForBanned 1, defaultForNewUser 2, defaultForUser 2, defaultForPriorityUser 3, defaultForObserver 4, defaultForGM 5,
defaultForOverseer 5, defaultForModerator 6, defaultForAdmin 7. All seven roles are read-only (`readonly` 1). The capability names per role
are in the admin agent's file; the wire form of a role is game-packet-envelope E4.4. The account `admin` is created at the first start from
the `-adminpassword` option (role 7, `lastConnection` empty); an account that logs in for the first time is inserted with role 2 and the
bcrypt string the client sent (login-handshake L5). Passwords are stored as sent (the 60 character bcrypt string, cost 12), never in the clear.

### PS3 The world folder (`Saves/Multiplayer/<name>/`)

The set of files after one player, a placed item, a placed zombie and a `save` (names; formats are in `spec/save/` where listed):

| PS3 | Files | Holds |
|---|---|---|
| PS3.1 | `map_t.bin`, `map_meta.bin`, `map_zone.bin`, `map_worldgen.bin`, `map_animals.bin`, `map_basements.bin`, `map_visited_server`, `map/<chunk x>/<chunk y>.bin` (one file per chunk written: 24 columns of 16 files after this run, x 1320 to 1343, y 1168 to 1183), `map_visited_server/<username>.zip` (the player's visited-map record kept by the server), `chunkdata/chunkdata_<x>_<y>.bin`, `metagrid/metacell_<x>_<y>.bin`, `isoregiondata/datachunk_<x>_<y>.bin` (156, 92 or 220 bytes each) and `RegionHeader.bin` (400) | terrain, zones, per-chunk data | save/chunk-files |
| PS3.2 | `players.db` (SQLite: tables `localPlayers`, `networkPlayers`), `vehicles.db` (SQLite: table `vehicles`), `reanimated.bin`, `z_outfits.bin`, `zpop/zpop_<x>_<y>.bin`, `zpop/zpop_ids.bin`, `zpop/zpop_virtual.bin`, `apop/` | players, vehicles, zombies and their outfits, animals population | save/vehicles-players, save/corpses |
| PS3.3 | `global_mod_data.bin`, `gos_campfire.bin`, `gos_farming.bin`, `gos_feedingTrough.bin`, `gos_rainbarrel.bin`, `gos_trap.bin` | mod data and the global-object systems (one file per system: campfires, farming, feeding troughs, rain barrels, traps) | |
| PS3.4 | `id_manager_data.bin`, `iTrack.bin`, `entity_data.bin`, `important_area_data.bin`, `WorldDictionary.bin`, `WorldDictionaryLog.lua`, `WorldDictionaryReadable.lua`, `erosion.ini`, `hidden_authors.ini`, `recorded_media.bin`, `servermap_symbols.bin`, `radio/data/RADIO_SAVE.txt` | id counters, the item tracker, entities, world dictionary, erosion state, chat authors hidden by players, recorded media, the server's map markings, radio channel save | save/world-dictionary |

The tables of `players.db` (observed):

| PS3 | Table | Columns |
|---|---|---|
| PS3.5 | `networkPlayers` | `id` pk, `world` text (server name), `username` text, `playerIndex` integer (slot), `name` string (character name), `steamid` string, `x`, `y`, `z` float, `worldversion` integer, `data` blob (the character save, 3,867 bytes for a new character), `isDead` boolean, `splitUsername` string; index on `username`. One row per (username, slot); seen: id 1, `ann`, slot 0, position (10646.5, 9400.5, 0) |
| PS3.6 | `localPlayers` | `id`, `name`, `wx`, `wy`, `x`, `y`, `z`, `worldversion`, `data` blob, `isDead` | unused on a dedicated server |
| PS3.7 | `vehicles.db` `vehicles` | `id` pk, `wx`, `wy` (chunk), `x`, `y` float, `inMeta` boolean default false, `worldversion`, `data` blob; indexes on `wx` and `wy` |

The `data` blob of a player is the player save format in `spec/save/vehicles-players.md`.

### PS4 Saves, restore and counters

| PS4 | Rule | Source |
|---|---|---|
| PS4.1 | A character is written to `networkPlayers` when its player leaves (disconnect, kick, timeout); a returning login restores it. After a bot walked 6 tiles, was given an axe, left, the server was stopped and started again on the same directory, the same account came back at (10646.5, 9400.5) (the position it left), with eight items including the axe | persistence restart run |
| PS4.2 | The game clock is part of the saved world: before the stop 1993-07-08 09.032 h (day 8 month 6), after the restart 09.097 h on the same day | persistence restart run (the clock does not jump back or forward) |
| PS4.3 | A zombie placed by script and not owned by anyone stayed at its place across the restart (placed at 10648, 9400, found at 10648.7, 9400.7) | restart run |
| PS4.4 | The console command `save` writes the whole world at once and logs "Saving worldgen params", "Saving GlobalModData", "Saving finish" and the time (88.9 ms here); the files of the world folder grew from 10 to 519 by it | persistence run |
| PS4.5 | `quit` on the console saves the world, writes the id counters ("The id_manager_data.bin file is saved" followed by a line per id kind: Player, Zombie, Item, Container, DeadBody, Vehicle with `last` and `new` values), waits for the network thread and logs "Shutdown handling finished" | persistence run |
| PS4.6 | Id counters are persistent and each start moves them on by 100: the first run's quit line read Container last=0 and DeadBody last=2, the second run's read Container last=100 and DeadBody last=102 (the second run made no body). Online ids of players, zombies and vehicles are not these ids (they are assigned per connection and per session) | persistence run |
| PS4.7 | Periodic saves, source only: the server saves each connected player about every 3 minutes, the player database writes at most every 10 s, loaded chunks are written when they unload, "hot" saves of changed chunks run each second, and the option `SaveWorldEveryMinutes` (default 0 = off) triggers a whole-world save every N minutes. A chunk that unloads with changes is written then | source only (not run: needs minutes of play) |
| PS4.8 | Death: the character row is marked `isDead` and kept until the player creates a new character (packet 5, login-handshake L10); `DropOffWhiteListAfterDeath` removes the account from the whitelist at death; corpses stay in the world according to `RemovePlayerCorpsesOnCorpseRemoval` | server-options; source only for the row handling |

### PS5 Backups (`backups/`)

| PS5 | Rule | Source |
|---|---|---|
| PS5.1 | At every start (`BackupsOnStart`, default true) the server writes `backups/startup/backup_1.zip` and renames the earlier ones up (`backup_2.zip` is the previous start; at most `BackupsCount` files, default 5) | two starts on one directory: backup_1 7,275,826 bytes (22:59), backup_2 20,869 bytes (22:52) |
| PS5.2 | When the version recorded in `backups/last_server_version.txt` (text `42.22`) differs from the running one (`BackupsOnVersionChange`, default true), `backups/version/backup_1.zip` is written first; the first start on an empty directory writes one (nothing to compare with) | first run |
| PS5.3 | `BackupsPeriod` (default 0 = off) minutes: a periodic backup in `backups/period/` | server-options; source only (not run) |
| PS5.4 | A backup is a zip of the whole cache subtree for that server: `readme.txt`, `options.ini`, `Lua/`, `db/<name>.db`, `Server/<name>*` and `Saves/Multiplayer/<name>/` with its files (519 + 8). `readme.txt` is five lines: `Backup time: <date> at <time> <zone>`, `ServerName: <name>`, `Current server version:<v>`, `Current world version:<n>` (251 in this build) and `World version in this backup is:<n>` | unzip of backup_1 |

### PS6 Logs (`Logs/`)

Each start opens a new set of files named `<YYYY-MM-DD_HH-MM>_<kind>.txt` and moves the previous set into `logs_<date_time>/`. Kinds seen: `user`,
`connections`, `chat`, `admin`, `pvp`, `DebugLog-server`. Line formats (observed):

| PS6 | File | Line form |
|---|---|---|
| PS6.1 | `user` | `[dd-mm-yy HH:MM:SS.mmm] <ip> "<name>" attempting to join.` ; `... allowed to join.` ; `... attempting to join used queue.` ; `player <name> loading time was: <n> ms.` ; `<ip> "<name>" fully connected (<x>,<y>,<z>).` ; `Connection disconnect index=<n> guid=<n> id=<ip>.` ; `Connection remove index=<n> guid=<n> id=<ip>.` ; `<ip> "<name>" disconnected player (<x>,<y>,<z>).` ; `Connection add index=<n> guid=<n> id=null.` |
| PS6.2 | `connections` | `event="<kind>" message="<what>" guid="<n>" ip="<ip>" steam-id="<id>" role="<role>" username="<name>" connection-type="UDPRakNet".` with kinds `RakNet` (`new-incoming-connection`), `receive-packet` (`login`, `client-connect`, `login-queue-request`, `login-queue-done`, `player-connect`), `send-packet` (`connection-details`) and `fully-connected` |
| PS6.3 | `chat` | `[<date>][info] ...` initialisation lines naming the chat ids at start (`General chat has id = 0`, Say 1, Shout 2, Radio 3, Admin 4, Server 5) and one line per message |
| PS6.4 | `admin` | `[<date>] <admin> <action>.` e.g. `admin closed server.` |
| PS6.5 | `pvp` | `[<date>][LOG] Safety: "<name>" (<x>,<y>,<z>) restore true.` at connect and `... store true.` at disconnect (the safety toggle is stored with the character and restored) |

### PS7 Loot and zombie respawn on a server

| PS7 | Rule | Source |
|---|---|---|
| PS7.1 | Loot respawn runs on the server only (never on a client). With `HoursForLootRespawn` (sandbox, 0 = off) = H, when the whole number of H-hour periods of the world age goes up (floor(age / H); the "7" is an offset of the stored value, not the hour of the pass) every loaded server cell is walked; each chunk whose own last respawn hour is older is re-stocked (again when a chunk is loaded later) | measured on the stock dedicated server 2026-11-11, [loot-spawning](../sim/loot-spawning.md) LT20 |
| PS7.2 | A square is re-stocked only if its zone is a town or trailer park zone; and not if `ConstructionPreventsLootRespawn` (sandbox, default true) and the zone has had construction; not if `SeenHoursPreventLootRespawn` (sandbox) hours have not passed since a player saw the zone; not if the server option `SafehousePreventsLootRespawn` (default true) and the square is inside a safehouse | source only |
| PS7.3 | Zombie respawn on a server is the population manager's (sandbox `RespawnHours`, `RespawnUnseenHours`, `RespawnMultiplier`): behaviour in [zombie-population](../sim/zombie-population.md) P18, measured on a dedicated server; owners and relays in [simulation-ownership](simulation-ownership.md) | zombie-population P18 |
| PS7.4 | A server with no connected player and `PauseEmpty` true (default) does not advance the game clock or load cells; with false it runs | server-options; source only for the clock |

### PS8 Client-side keep and reset

When a client connects, the connection details carry the server's `ResetID` (login-handshake L4). The client stores the last ResetID it saw
for that server. If it differs, the client deletes its locally saved files for that server (per-server player, map and chunk caches) but
**keeps** `map_symbols.bin`, `map_visited.bin` and `recorded_media.bin`. A server owner resets a world by deleting `Saves/Multiplayer/<name>/`
and starting; the `ResetID` option is random at creation (server-options O3) and is changed on a reset so clients drop their cache.
Source only (client behaviour, not run).

## Ranges and edge cases

- A restart with the ports changed in the ini works (the research harness did it); every start rewrites the ini files, so a comment in them does not survive.
- The 519 files include one `map/<x>/<y>.bin` per chunk the players made the server load; the count is a function of play, not a constant.
- The database is opened by the server only; editing it while the server runs is not possible (locked). The `whitelist` table is the source of truth for accounts; a client that registers under `Open=true` adds a row on its first login.

## Randomness

`ResetID`, `ServerPlayerID` and `Seed` default to random values at creation (server-options O3).

## Lua-visible API

`getServerOptions()`, `getSandboxOptions()`, `getFileWriter(name, create, append)` and `getFileReader(name, create)` (files under `Lua/`), `ModData.*` (the global mod data file),
`isServer()`, `Events.OnServerStarted`; the console command `save`.

## Harness

`python3 tools/oracle/mp_persist.py` then `python3 tools/oracle/mp_persist_restart.py <kept cache dir>`; the checker
`python3 tests/oracle/multiplayer/persistence/check_persistence.py` verifies PS2 (schema and seed rows), PS4.1 to PS4.3 and PS5.1 against the newest golden folder.

## Not specified (open)

Periodic saves and `SaveWorldEveryMinutes` timing (PS4.7), `BackupsPeriod` (PS5.3), loot respawn at the real hour (PS7.1 to PS7.2), the content of the
capability rows per role (admin agent), ResetID on the client (PS8), what happens to the database when two servers share a name.
