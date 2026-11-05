# Server options: the option table, the `<server>.ini` file, start-up flags, spawn files

Ledger id: data.options.server.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

The dedicated server reads its settings from `<cachedir>/Server/<servername>.ini`, a few start-up flags, and creates
the spawn region and spawn point files next to it. The game defines **144** server options. Written by a spec writer
who read the decompiled source (class E) for the file reader, writer and flag parser; everything the dedicated server
shows was reproduced (experiments E41, E45, E47; checker `tests/oracle/options/check_e41.py`, 31 expectations,
0 differences). **Source only** marks the rest. Provenance entry: `spec/PROVENANCE.md`.

Machine-readable table: [server-options.tsv](server-options.tsv) (golden run `20261103T201400Z-15ee99`, columns `index`,
`name`, `type`, `default`, `min`, `max`, `values`, `page`, `comment`). `default` is the default the game reports
(`getDefaultValue`), not what the oracle runner puts in its ini (the runner changes `Mods`, `Map`, `Open`, `UPnP`,
`PauseEmpty` and the ports). Related: [sandbox-options](sandbox-options.md) (value rules V1/V2 apply here too),
[client-options](client-options.md) (shares the file reader).

## The table

O1. 144 options, 73 boolean, 29 integer, 22 string, 11 enum, 7 double, 2 text, in the order of the tsv; the file writes
    them in that order. `text` is a string whose editing control is multi-line (`ServerWelcomeMessage`,
    `PublicDescription`); the stored value is a plain string. Source: golden `server_dump`.
O2. Types, ranges, enum counts and defaults are the tsv columns. The enum options are `BadWordPolicy` (3 values) and
    the ten `AntiCheat*` options (4 values each: 1 ban, 2 kick, 3 log, 4 disabled, texts from the translation keys
    `UI_ServerOption_AntiCheat_option<i>`). `BadWordPolicy` has no value texts of its own (its tooltip lists
    "1 - ban, 2 - kick, 3 - record the violation, 4 - mute", but only 1 to 3 are accepted). Source: golden.
O3. Random defaults: `ResetID` (a whole number from 0 up to 2147483647), `ServerPlayerID` (a number as text) and `Seed`
    (a 16 letter text) get a new random value each time the server runs without a stored value, and are then stored in
    the file. Two oracle starts gave different values for each. The size of the random range is source only
    (ResetID below 1,000,000,000; ServerPlayerID below 2147483647). `-seed=` sets `Seed` (F2).
O4. 137 options are **public** (listed to clients as the server's settings): all except `Password`, `RCONPort`,
    `RCONPassword`, `DiscordToken`, `DiscordChatChannel`, `DiscordLogChannel`, `DiscordCommandChannel`. The list is
    sorted by name. Source: golden (`getPublicOptions`, 137 names).
O5. Tooltip key `UI_ServerOption_<Name>_tooltip`; 130 of the 144 options have a tooltip and so a comment line in the
    written file (tsv column `comment`). Integer options append "Min: a Max: b Default: c", doubles the same with two
    decimals. Page (tsv `page`): the admin screen page from the shipped Lua table (`UI_ServerSettingGroup_<page>`); 45
    options are on no page. Source: golden file and shipped Lua read as data.
O6. `getMaxPlayers()` is the smaller of `MaxPlayers` and 254. Source: golden (32).
O7. Obsolete: none are known by name; unknown keys are ignored (I4).

## The file `<servername>.ini`

I1. Place: `<cachedir>/Server/<servername>.ini`. `cachedir` is the `-cachedir=` flag (default `<home>/Zomboid`, source
    only) and `servername` the `-servername` flag (default `servertest`, source only). Source: oracle runs always set both.
I2. Reading, line by line: remove white space at both ends of the line; skip an empty line and a line starting with
    `#`; a line without `=` is logged and skipped; otherwise cut at the **first** `=` into key and value. The key is
    kept exactly (letters case sensitive, no trimming: `PVP =false` has the key `PVP ` and matches nothing); the value
    is everything after the `=` (spaces after the `=` stay: ` false` is not a boolean, `  spaced pw` keeps its two
    leading spaces; trailing spaces are gone because the whole line was trimmed). An empty value is allowed
    (`ChatStreams=` gives the empty text). `a=b=c` gives the value `a=b=c`. There are no inline comments
    (`true # note` is a bad boolean). Lines may end with `\n` or `\r\n` (E41b: the CR is removed with the trimming).
    A line whose key is empty (`=x`) **makes the whole read fail**: nothing in the file is applied, the options keep
    their defaults, and the file is later overwritten with the defaults (E41c: the ini afterwards held `PVP=true`).
    The line `Version=<n>` (exactly `Version`) is read as a file version, not as an option. Source: E41a/b/c, 0 differences.
I3. A key that names an option sets it by the value rules of the option type: boolean words `true`/`false`/`1`/`0` in
    any case; integer and enum from a decimal number cut toward zero; double from a decimal number (`1e3` is 1000); range
    errors and unparseable text are logged and **leave the value at its earlier value**; text and string options take
    the value as is, **with no length cut** (`PublicName` of 108 characters, `BadWordReplacement` of 19, both over their
    declared 64 and 16, were kept whole). Several lines for one key are applied in order: the last **valid** one wins
    (`KnockedDownAllowed=true` then `=false` gives false; a later invalid line leaves the earlier value). Unknown keys
    are ignored. Source: E41a (31 expectations).
I4. The starting values before the file is applied are the defaults of the tsv.
I5. Writing: after a successful read the file is **rewritten**: for each option in table order, a comment line `# <tooltip>`
    when the option has a tooltip (a tooltip is cut into several `# ` lines at its line breaks; the two-character
    sequence backslash-n inside a tooltip is a space), then `Name=value`; options are separated by one blank line; the
    last line has no line end. Line ends are the platform's. Values are written as the option's text form: booleans
    `true`/`false`, integers plain, doubles in Java text (`70.0`), strings as stored. Unknown keys, old comments and the
    `Version` line are not preserved. When the file does not exist at start it is written with the defaults (and no read
    happens). The same file is written again later in the same start (the command-line port values and the defaults
    after a failed read were found in it after a run). Source: scratch files of E41 and the first start.
I6. A server option can also be changed at run time by the admin command `changeoption` (`ServerOptions:changeOption(name,
    value)` returns "Option <name> doesn't exist." for an unknown name and otherwise parses the value, saves the file and
    answers "Option : <name> is now : <value>") and by `putOption`/`putSaveOption`. Source only.

## Start-up flags

The server's main program takes these arguments (spelling exact). Unknown arguments are logged as
`unknown option "<arg>"` and ignored (E45: `-bogus`).

F1. `-cachedir=<dir>` (one argument, `=` form): the folder where the server keeps `Server/`, `Saves/`, `Logs/`, `Lua/`,
    `db/`, `options.ini` and so on. Oracle: every run.
F2. `-servername <name>` (two arguments): the name of the server; it prefixes every server file
    (`<name>.ini`, `<name>_SandboxVars.lua`, `<name>_spawnregions.lua`, `<name>_spawnpoints.lua`, `<name>_zombies.ini`) and names the save folder
    `Saves/Multiplayer/<name>`. A missing or blank name ends the program. `-seed=<text>` sets the `Seed` option (E45:
    value and default became `ZzSeed`, and it is written to the ini). Oracle.
F3. `-adminpassword <text>`, `-adminusername <name>`: the first administrator account created at first start; a missing
    or blank argument ends the program; a name that is not a valid user name ends the program. `-adminpassword` oracle
    (every run); the rest source only.
F4. `-port <n>`, `-udpport <n>`: override `DefaultPort`, `UDPPort` after the file is read; a non-number or blank argument
    ends the program; a number outside 0..65535 is logged by the option rules and ignored (E45b: `-port 70000` left 16491;
    E45: `-port 16495` was the port the server listened on, `UDPPort` 16496, and both went into the ini).
F5. `-steamvac <true|false>`: overrides `SteamVAC` (E45: false); other words end the program. `-ip <a.b.c.d>`: the address
    for Steam registration (four numbers 0 to 255, else the program ends); `-nosteam`: run without Steam (oracle, every
    run); source only for the effect of `-ip`.
F6. Other flags, source only: `-gui` (server window), `-coop` (run as a co-op host's slave; also turns the admin account
    logic off), `-anti-cheats`, `-debuglog=<list>` and `-disablelog=<list>` (comma lists of log kinds, `All`),
    `-useTimeStampedLogFileNames=<bool>`, `-debugLogFile=<prefix>`, `-console_dot_txt_size_kb=<n>`, and
    `-no-worldgen`, `-no-foraging`, `-no-attachment` (no procedural world pieces, used by the oracle's map runs). The
    Java system property `debug` turns on debug mode.
F7. Order of effects at start (observed through the logs): flags are read, the server name is logged, the file is read
    and written (I2 to I5), the spawn files are created if absent (S1), the flags `-port`, `-udpport`, `-steamvac` are
    applied on top, the map and mod lists are read from `Map` and `Mods`. `Map` is a `;` separated list whose first
    entry becomes the game map; `Mods` is a `;` separated list of mod ids (a backslash is removed first, blanks skipped);
    `WorkshopItems` a `;` list of Steam ids (only with Steam). Source: logs, E45; the lists are source only.

## Spawn files

S1. If `<servername>_spawnregions.lua` or `<servername>_spawnpoints.lua` is missing at start, the server creates it
    (logged "creating server spawnregions file"). Existing files are never touched. Contents when created (tabs for
    indentation, the platform's line ends; golden first start):
    `spawnregions`: a Lua function `SpawnRegions()` returning a list of four regions
    `{ name = "<map>", file = "media/maps/<map>/spawnpoints.lua" }` for `Muldraugh, KY`, `West Point, KY`, `Rosewood, KY`,
    `Riverside, KY`, then a comment line offering a custom region and a commented-out example
    `{ name = "Twiggy's Bar", serverfile = "<servername>_spawnpoints.lua" }`; `spawnpoints`: a function `SpawnPoints()`
    returning `{ unemployed = { { worldX = 40, worldY = 22, posX = 67, posY = 201 } } }`.
S2. The region list the shipped Lua builds (`SpawnRegionMgr.getSpawnRegions()`, used in multiplayer by the server when the
    `<servername>_spawnregions.lua` file exists, otherwise the map's own `spawnregions.lua` or a generated list): run
    the function `SpawnRegions()` and keep each list entry that is a table with a text `name` and either a text `file`
    (path under the install, loaded first), or a text `serverfile` (path under `<cachedir>/Server/`), or an inline
    `points` table. For a region with a `file` or `serverfile` the loader runs that file's `SpawnPoints()` and stores the
    returned table as the region's `points`; a missing file logs `ERROR: "<file>" doesn't exist, spawn points may be
    broken` and the region is dropped. When both `file` and `serverfile` are present `file` wins and the loaded points
    replace anything else. A region without `name`, without any points, or a list entry that is not a table is dropped.
    Duplicates are kept. The entries keep their order. The `points` of a region are returned exactly as the file wrote
    them (a table of profession id -> list of points; entries that are not tables are kept in the Lua table and
    skipped later). Oracle: E47, region order and drops as listed; the stock list at default gave the four regions.
S3. Points, as the game turns them into world positions (confirmed 2026-11-04 by a bot player against the stock server, E56: points
    `posX`, `posY` give the square and the player stands at its centre; the draw and the `SpawnPoint` option are in map-extras S4):
    a point `{ worldX, worldY, posX, posY[, posZ] }` is the square `x = worldX * 300 + posX`, `y = worldY * 300 + posY`
    (with `posZ` default 0) (the default spawn point is x 12067, y 6801); a point without `worldX` is
    the square `posX, posY[, posZ]`; `{ position = "center" }` is a random square near the middle of the map; others
    are skipped; equal positions are kept once. If the server option `SpawnPoint` is `x,y,z` (three whole numbers, x or y
    not 0) it replaces all regions: every new player spawns there; anything else logs an error and the player's point is drawn as map-extras S4 describes (E56: a two-number value gave points of several towns).
S4. The stock map spawn point files (`media/maps/<map>/spawnpoints.lua`, 11 maps) define `SpawnPoints()` returning a table
    whose keys are profession ids (lower case, 25 ids such as `unemployed`, `chef`, `policeofficer`, `fitnessInstructor`)
    and whose values are lists of `{ posX, posY, posZ }` squares. Four maps (Muldraugh, Riverside, Rosewood,
    West Point) have 60 to 66 lines built from shared local lists and the shipped helper `mergeTable`; seven small maps
    give only `unemployed` with one point. The engine reads them by running the Lua. Source: stock files (class A),
    E47 default run `20261103T203101Z-56b563`.

## Other files written at the first start (names only)

Beside `Server/`: `options.ini` (the client option file, [client-options](client-options.md)), `db/<servername>.db`
(accounts), `Logs/`, `backups/`, `Lua/`, `Crafting/AllRecipes.txt`, `messaging/DebugOptions_list.xml`, `server-console.txt`,
and `Saves/Multiplayer/<servername>/`. Their formats belong to other specs.

## Lua-visible API

`getServerOptions()` returns the options object: `getNumOptions`, `getOptionByIndex(i)` (0 based), `getOptionByName(name)`,
`getPublicOptions()` (list of names), `getOptions()`, `getOption(name)` (value as text or nil), `getBoolean(name)`,
`getInteger(name)`, `getDouble(name)`, `getFloat(name)`, `putOption(name, text)`, `putSaveOption(name, text)`,
`changeOption(name, text)`, `getMaxPlayers`, `loadServerTextFile(server)`, `saveServerTextFile(server)`,
`resetRegionFile()`. An option object has `getName`, `getType` (`boolean`, `integer`, `double`, `enum`, `string`,
`text`), `getValueAsString`, `getDefaultValue`, `getMin`, `getMax`, `getNumValues`, `getTooltip`, `parse`, `setValue`,
`resetToDefault`, `isValidString`, `asConfigOption`. Observed on the oracle: `getValueAsString` of a double is Java text
(`70.0`); `getDefaultValue` of a double prints `70`. Source: golden `server_dump`.

## Harness

`data_server_options` (to be written): read the tsv; apply `inputs/e41a_server.ini.txt` and `e41b_crlf.ini.txt` and compare
all 144 values with golden runs `20261103T202603Z-4af3e7` and `20261103T202509Z-b9cb99`; write the file for the
default state and compare line by line with the golden scratch file ignoring `#` lines; compare the stock spawn files
parse. A black-box server test of `-port`/`-seed` flags can compare the dumped option values with run
`20261103T202858Z-7516b2`.
