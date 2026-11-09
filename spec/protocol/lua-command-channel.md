# Lua command channel and mod data sync

Ledger ids: net.packet.198, net.packet.144, net.packet.113, net.packet.145 to net.packet.150, net.packet.208, mp.lua.001 to mp.lua.010
Tier: exact for the wire layouts, structural for delivery sets
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: the round-trip checker `tests/oracle/multiplayer/world/roundtrip_check.py` (codecs `tools/protocol/mp_codecs/luachannel.py` and the 198/144 codecs of
`tools/protocol/packets.py`); the experiment driver `tools/oracle/mp_world_run.py --only lua,moddata,join` against a scratch stock server with server-side Lua
hooks (rx rows and `lua` rows in `.local/golden/multiplayer/world/<run id>.jsonl`). Rules marked **source only** were read from the decompiled game (class E)
or from the shipped Lua (`media/lua`, class A/D) and were not reproduced; the provenance entry says what was read. Table forms E4.1 and E4.2:
[game-packet-envelope](game-packet-envelope.md). Global objects (the object systems that use 144): [sync-world-objects](sync-world-objects.md).
Object mod data (199): same document. Provenance entry: `spec/PROVENANCE.md` ("spec/protocol/lua-command-channel.md").

## Behaviour

Lua on a client can send a named command with a table of arguments to Lua on the server (`sendClientCommand`), and Lua on the server can send a named
command with a table to one player or to everybody (`sendServerCommand`). The engine only carries them: a command is a module name, a command name and an
optional table. Mods and the shipped Lua use this as their remote-call mechanism. A second family of packets moves **mod data** (the free-form Lua tables
that world squares, objects, containers, items and the game keep) between server and clients. Nothing in the engine acknowledges a command; a reply is
another command in the other direction.

## Packets

| Id | Name | Direction | Reliability, channel | Body |
|---|---|---|---|---|
| 198 | client command | c2s and s2c | reliable, 0 | L1, L2 |
| 144 | global objects | both | reliable (server sends reliable ordered, 0) | object-system commands, see L9 and [sync-world-objects](sync-world-objects.md) |
| 113 | receive command | c2s | reliable ordered, 0 | the chat line starting with `/`, see L11 |
| 145 | receive mod data (square) | both | reliable, 0 | L6 |
| 146 | receive container mod data | both | reliable, 0 | L7 |
| 147 | global mod data | both | reliable, 0 | L5 |
| 148 | global mod data request | c2s | reliable, 0 | L5 |
| 150 | sync item mod data | s2c | reliable, channel 1 | L8 |
| 199 | object mod data | s2c | reliable ordered, 1 | [sync-world-objects](sync-world-objects.md) |
| 208 | get mod data | c2s | reliable, 0 | no body, L10 |

## Rules

### Commands, 198 (L1 to L4)

| Rule | Statement | Source |
|---|---|---|
| L1 | **Client to server**: slot i8, module string, command string, has-args bool, and when set a command table (E4.2). The slot is the sender's local player index (0 to 3), or **-1 when the Lua call named no player** (`sendClientCommand(module, command, args)`). Seen: slot 0 with module `ISLogSystem`, command `writeLog`, args `loggerName`, `logText` (41 packets in captures). Measured (run 20261108T044339Z-89f00f, server-side hook on `OnClientCommand`): slot 0, module `pzrBot`, command `hello`, with `n` 1, `s` "abc", `b` true arrived at Lua with player `ann` and those values (numbers as doubles); slot -1 (module `pzrBot`, command `slotm1`) arrived with player `ann`; slot 3 (no such player) was **not delivered** to Lua; an empty module (module "", command "x") **was delivered** | captures; oracle run |
| L2 | **Server to client**: module string, command string, has-args bool, table (E4.2). No slot: the client delivers it to every local player | captures (module `ISLogSystem`) |
| L3 | Has-args is false when the Lua table is nil or has no entries; an empty table therefore arrives as **nil** at the receiving event (`args == nil`), not as an empty table. Measured (run 20261108T043559Z-3f18ff): `sendServerCommand('pzrMod', 'empty', {})` and `(..., nil)` both produced a 14 or 16 byte packet with has-args 0; a hook on the server saw `args == nil` for a client command sent without args | oracle runs |
| L4 | **Server handling**: the server resolves the player (slot -1 means the first player of the connection; a slot with no player, or a slot above 3, means no player), and if there is none it logs "player is null" and drops the command. Otherwise it raises the Lua event `OnClientCommand(module, command, player, args)` on the server; every Lua handler gets every command and must test `module` itself. One command is delivered to every handler exactly once, in the order the handlers were registered | source only; oracle run rows `hook OnClientCommand` |
| L4a | The only engine-side exception: a command with module `vehicle` and command `remove` is not delivered unless the server runs in debug mode, or the sender's role has the general-cheats capability, or the sender's player is allowed to dismantle (a vehicle-part state) | source only |
| L4b | The server writes a line to its command log for every command whose module/command passes the **client command filter** (server option `ClientCommandFilter`, a `;` separated list of `+module.command` and `-module.command` entries, default `-vehicle.*;+vehicle.damageWindow;+vehicle.fixPart;+vehicle.installPart;+vehicle.uninstallPart`; `*` matches every command; entries are matched against the **last** entry written for the module first; a command that matches no entry passes). The filter affects only that log line, never the delivery | option text: ini; effect: source only |
| L4c | A command that arrives at a client that is still loading is dropped (198 is not a loading-time packet) | packet-ids.tsv (`SC`, no `L`) |

### Sending from the server (L5a)

| Lua call | Delivery |
|---|---|
| `sendServerCommand(module, command, args)` | one 198 to **every** connection (including connections still loading, which drop it) |
| `sendServerCommand(player, module, command, args)` | one 198 to the connection that owns `player`; nothing if the player is not connected |
| `sendServerCommandV(module, command, "k1", v1, "k2", v2, ...)` | builds the table from the pairs (Lua numbers stay doubles) and broadcasts; an odd count of arguments sends nothing and logs an error |
| `sendClientCommand(player, module, command, args)` on the server | **runs the server's own `OnClientCommand` handlers directly** with that player; nothing goes over the network |
| `sendClientCommand(...)` on a client | one 198 to the server; ignored before the client is in game; `sendClientCommandV(player, module, command, "k", v, ...)` builds the table the same way |

Position-based delivery ("relevant clients only") exists in the engine as a Java call used by the object systems (it sends 198 to every connection whose loaded area contains a
given point); **no Lua function exposes it**, so a mod cannot use it. The experiment run asked Lua for it (`relevant variant exposed?` row).
Nothing in the engine batches or de-duplicates commands: five calls in one tick make five packets.

### Tables (L5b)

| Rule | Statement | Source |
|---|---|---|
| L5.1 | Keys are strings or numbers; values are strings, numbers, booleans, tables, inventory items (type 4, an item save with size prefix), map directions (type 5, one byte) and dead bodies (type 6). A key or value of any other type is **skipped silently** on the sending side; the server logs `ERROR: sendServerCommand: can't save key,value=<key>,<value>` once **per recipient connection**. Measured (run 20261108T043559Z-3f18ff): a table with a function value, a boolean key (`[true] = ...`), a nil value, numbers 3.5, 7, -1, 1e300, an empty string, nested tables three deep, integer keys 1 and 2.5 and a boolean false arrived with every entry except the function and the boolean-key entries; the item value (`instanceItem('Base.Axe')`) arrived as type 4 with its size-prefixed item save; the entry count written equals the entries written | oracle run |
| L5.2 | Numbers are always IEEE doubles: integers are sent as doubles and arrive as doubles. `sendServerCommandV` and `sendClientCommandV` convert Java floats, ints and shorts to doubles; booleans and strings pass through | source only |
| L5.3 | The receiver wipes its table, reads the entries in the sender's iteration order (not meaningful) and sets them with raw sets; nested tables are read recursively without a depth limit (a real limit is the 256 levels of the table format; deeper content is not a supported case) | source only |
| L5.4 | Strings are written with a signed 16-bit length. A string above 32,767 bytes is not carried correctly: the stock server wrote the length modulo 65,536 followed by **all** the bytes (40,000 characters gave a prefix 0x9C40 and a 40,028-byte packet; 70,000 gave a prefix of 4,464 and a 70,029-byte packet), so the receiver misreads the table. Keep strings in commands under 32,767 bytes (run 20261108T043559Z-3f18ff) | oracle run |
| L5.5 | There is no limit on the number of entries other than memory and the transport: a table with 3,000 numeric entries went through as one 55,912-byte reliable split message and arrived intact at all five bots (run 20261108T043559Z-3f18ff) | oracle run |
| L5.6 | The module and command are free text; an empty module or command is carried as an empty string and delivered | source only; oracle rows `module empty` |

### Ordering and reliability (L5c)

198 is reliable but **not ordered** (the id table gives reliability 2, channel 0): the transport retransmits lost datagrams, and a lost datagram can let a later command arrive first. In the experiment five commands sent by Lua in one tick arrived in the order sent (run 20261108T043559Z-3f18ff, row `order`), the normal case on a clean link. A mod that depends on order must put a counter in the table. 144 from the server is reliable ordered on channel 0, from the client reliable ([game-packet-envelope](game-packet-envelope.md) E3.3).

### Mod data tables (L5)

All mod data tables use the world-save table form (E4.1): strings, doubles, booleans and nested tables only; anything else is skipped when the table is saved.

| Rule | Statement | Source |
|---|---|---|
| L5.a | **Global mod data** lives in named tables on every side. Lua API `ModData`: `getTableNames()`, `exists(tag)`, `getOrCreate(tag)`, `get(tag)`, `create()` (a random UUID tag) / `create(tag)` (nil with a log line when the tag exists), `remove(tag)`, `add(tag, table)`, `transmit(tag)`, `request(tag)`. The server saves its tables in `global_mod_data.bin`; the event `OnInitGlobalModData(isNewGame)` fires once after load | source only; ModData names: shipped Lua |
| L5.b | **147 global mod data** body: tag string, has-table bool, E4.1 table. `ModData.transmit(tag)` on the **server** sends 147 to **every** connection (measured, run 20261108T043559Z-3f18ff: all five bots, the one 200 tiles away included; the table with a number, a string, a nested table, a boolean and an integer key arrived as sent, a function entry was dropped); on a **client** it sends 147 to the server only (the server does not store or relay it; it raises the server event `OnReceiveGlobalModData(tag, table)`; measured in run 20261108T044339Z-89f00f: a bot's 147 with tag `pzrTagFromClient` and two entries raised the event with `n=2` on the server and nobody else received it). Receiving 147 raises `OnReceiveGlobalModData(tag, table)` on the client (the receiver must store it itself; the engine does not). A missing table is delivered as `false` | oracle run; client-to-server event: see L10 row |
| L5.c | **148 global mod data request**: body tag string. Sent by `ModData.request(tag)` on a client (on a server the call only logs). The server answers **only the requester** with one 147: has-table true and the table, or has-table false when no such table exists (run 20261108T043559Z-3f18ff: the existing tag returned a 107-byte 147 to the requester only; an unknown tag returned a 12-byte 147 with has-table 0) | oracle run |
| L5.d | The shipped foraging scripts use it: the server keeps the table `forageData`, transmits it when it changes, and the client re-creates it at `OnInitGlobalModData`; other shipped users: `UniqueVehiclesSpawned` (server only) | shipped Lua |

### 145 Square mod data (L6)

Body: x i32, y i32, z i8, then the square's mod data (E4.1). Server to client: sent to every connection whose loaded area contains the square, when Lua calls `square:transmitModdata()` on the
server (or when the server relays a client's 145); the client replaces the square's mod data (creating the square object if the chunk is loaded and the square is not yet
instantiated; if the chunk is not loaded the packet is kept until it is) and raises `onLoadModDataFromServer(square)`. Client to server: `square:transmitModdata()` on a client sends the
square's table; the server replaces the table on its square (ignored if the square is not loaded), raises `onLoadModDataFromServer(square)` and relays to every other connection that
has the square in its area. Side effect kept from the farming implementation of the original: when the table has an `id` key and no `remove` flag (or `remove` is "false"), the server copies the
farming keys of the table (`typeOfSeed`, `nbOfGrow`, `waterLvl`, `lastWaterHour`, ... 18 keys) into the game's own mod data under `planting:<id>:<key>` and `hoursElapsed`. Source only for the side effect. Measured (run 20261108T043559Z-3f18ff): Lua `square:transmitModdata()` on the server sent one 145 to each bot near the square (four bots) and none to the far bot; a 145 sent by a bot was relayed to the near bots except the sender, not to the far bot, and the server's own square then held the table (`sqdata=yes`).

### 146 Container owner mod data (L7)

Body: container reference ([sync-items](sync-items.md) container reference), then the mod data of the container's **owner object** (E4.1). Sent by the server and by clients when a container's custom name changes
(`container:setCustomName(...)`); the server relays to every other fully connected client; the receiver replaces the owner object's mod data and raises `OnContainerUpdate`. Source only.

### 150 Item mod data (L8)

Body: container reference, item id i32, then the item's mod data (E4.1; the codec in the objects area decodes the head). Server to client only (handler side is the client): sent to clients near a player when Lua calls
`syncItemModData(player, item)` on the server (also used by the evolved-recipe code); the receiver sets the item's mod data. A client sending 150 is ignored.

### Player mod data and object mod data (L9)

Player mod data (`player:getModData()`) is saved in the player save; the copy a client gets is whatever the connected-player message ([login-handshake](login-handshake.md) L11) carries at that moment. The engine **never syncs later changes** of a player's mod data; mods use commands (198) for that.
Object mod data: packet 199 ([sync-world-objects](sync-world-objects.md)), sent to the clients whose area contains the object when Lua calls `transmitModData()` on a world object; it is a server-to-client packet only.

### 208 Get mod data (L10) and 113 (L11)

208 has no body. A client sends it **once, when it learns it is connected** (the connected-player message for its own player; cap12: 1 packet at 30.4 s). The server raises the Lua event `SendCustomModData` (no arguments; measured: a bot's extra 208 raised it again, run 20261108T044339Z-89f00f), and a Lua handler uses
`ModData.transmit` or `sendServerCommand` to push whatever it wants the new client to have. The Lua call `getServerModData()` on a client sends it again. 113 is the chat line starting with `/` sent for server commands ([admin-commands](admin-commands.md)).

### Global object commands, 144 (L9b)

144 from a client carries the command of a global object system: slot i8, sub-kind 2, system name string, command string, has-args, table (E4.2); the server forwards it to the Lua object system named `system` as a command. From the server it carries the same
as sub-kind 1 (server command) next to the object add, update and remove sub-kinds. The systems and commands of the shipped game are in the table below. This is **the same transport idea as 198** with the system name in place of the module.

### Order of server-side Lua events when a player joins (L12)

See [sync-world](sync-world.md) W10.3: at the first join of an account the server's Lua saw `OnCreateLivingCharacter`, `OnNewGame` (+92 ms), `OnCreateLivingCharacter`, `SendCustomModData` (+120 ms), then four more `OnCreateLivingCharacter` about 1.3 s later. The commands the shipped client sends first at join: module `ISLogSystem`, command `writeLog`, args `loggerName` ("PerkLog" or other log names) and `logText`.

## Modules and commands used by the shipped Lua

Server side handlers (`OnClientCommand(module, command, player, args)`), from `media/lua/server/ClientCommands.lua` and the other server files; the args are those at the send sites listed (grep of `sendClientCommand(V)` over `media/lua`).

| Module | Commands (client to server) | Args (examples from the senders) |
|---|---|---|
| `object` | addFireOnSquare, addSmokeOnSquare, addExplosionOnSquare, rotate, openCloseCurtain, plumbObject, removeBush, removeWorldItem, removeWorldItemsInArea, shovelGround, OnDestroyIsoThumpable, triggerRemote, emptyTrash, setWaterAmount, addFluidDebug, clearContainerExplore, updateOverlaySprite, addWaterContainer, removeFluidContainer, setBombTimer | x, y, z (squares), index (object index), itemID, time |
| `vehicle` | startEngine, setPartCondition, setContainerContentAmount, toggleHeater, setHeadlightsOn, setTrunkLocked, setStoplightsOn, damageWindow, onHorn, onBackSignal, setLightbarLightsMode, setLightbarSirenMode, putKeyInIgnition, removeKeyFromIgnition, putKeyOnDoor, removeKeyFromDoor, crash, damageObjects, damageFromHitChr, getKey, repair, setBloodIntensity, setRust, repairPart, remove, configHeadlight, attachTrailer, detachTrailer, detachTrailerSpontaneous, cheatHotwire, setHSV, setSkinIndex, setAlarmed | vehicle (vehicle id), part (part id), condition, amount, on, temp, state ("start"/"stop"), mode, rust, hsv, skin, alarmed |
| `player` | onHealthCheat, onHealthCheatCurrentPlayer, setWeight, onVehicleSleep, onDropHeavyItem | id, isAsleep, weight, body-part values |
| `animal` | add, addBaby, addEgg, forceEgg, remove, removeFromHutch, removeEggFromNestBox, forceHutch, forceWander, forceSit, hutch, invincible, kill, killInTrailer, setWool, setMilk, setStress, setAge, setHunger, setThirst, addBucketMilk, acceptance, updateStatsAway, fertilized, fertilizedTime, pregnant, pregnancyTime, dung, randomIdle, happy, attackPlayer, rename | id (animal online id), value, x, y, z, vehicle |
| `hutch` | dirt, nestBoxDirt | x, y, z, value |
| `fireplace`, `bbq` | setFuel | x, y, z, fuel |
| `stove` | setOvenParamsAndToggle | x, y, z, params |
| `feedingThrough` | addWaterDebug, removeWaterDebug, addFoodDebug, removeFoodDebug | x, y, z, amounts |
| `item` | changeRecording | itemID, mediaIndex |
| `map` | setKnownInSquares, forget | squares list |
| `fishing` | brokeRodLine, missFish | itemID |
| `deadBody` | addBody | corpse |
| `erosion` | disableForSquare | x, y, z |
| `event` | thunder | x, y, strike/lightning/rumble flags |
| `debugAction` | getBuildingKey, getDoorKey, mannequinCreateItem, spawnStashMap, reinitStashes | debug tools |
| `debugScenario`, `debugIsoRegions` | addEnclosure, editSquare | debug tools |
| `trapping` | add | x, y, z |
| `camping` | removeTent (and the object system) | x, y, z |
| `forageData` | the forage server functions (a command named like a function of the forage server) | packet from the forage client |
| `ISLogSystem` | writeLog | loggerName, logText |
| `LuaNet` and any mod module | free | the mod library `LuaNet` uses its own name as module and the function name as command |

Client side handlers (`OnServerCommand(module, command, args)`), from `media/lua/client/ServerCommands.lua` and others:

| Module | Commands (server to client) | Args |
|---|---|---|
| `fishing` | attachLure, removeLure, consumeLure, addChumToWater | item ids, positions |
| `erosion` | disableForSquare | x, y, z |
| `character` | rested | none |
| `literature` | readLiterature | book data |
| `square` | removeGrass | x, y, z |
| `animal` | removeDung, setMilk, setThirst, kill | positions, ids, values |
| `animalCorpse` | butcher, getBones | corpse data |
| `hutch` | dirt, nestBoxDirt | x, y, z, value |
| `ui` | dirtyUI (written `DirtyUI` in the handler; the senders write `dirtyUI`: the handler table lookup is case-sensitive, so this command does not reach it) | none |
| `recipe` | OpenMysteryCan, OpenDentedCan, SayText, openAndEat | onlineID, type, names |
| `forage` | complete | none |
| `forageData`, `player` (health panel cheat), and the object system modules | | |

Global-object systems over 144 (system name; server commands, client commands): `farming` (cureFlies, cureMildew, cureAphids, cureSlugs, fertilize, harvest, plow, removePlant, seed, water, kill, destroy, cheat), `trap` (add, remove, removeAnimal, addBait, addAnimalDebug, checkTrap, removeBait, destroy), `campfire`, `feedingTrough`; the module-name check inside the farming handler is the class name `SFarmingSystem`.

## Ranges and edge cases

- A command whose table holds a value of an unsupported type loses that entry, not the command.
- A server command to a player who just disconnected is dropped without error.
- Commands sent by Lua during the first seconds of a join may be dropped by the client if it is still loading (L4c).
- The slot byte of 198 is signed: -1 is a legitimate value.

## Randomness

None.

## Lua-visible API

`sendClientCommand(module, command, args)`, `sendClientCommand(player, module, command, args)`, `sendClientCommandV(player, module, command, ...)`, `sendServerCommand(module, command, args)`, `sendServerCommand(player, module, command, args)`,
`sendServerCommandV(module, command, ...)`, `ModData` (see L5.a), `getServerModData()`, `square:transmitModdata()`, `object:transmitModData()`, `syncItemModData(player, item)`, `isClient()`, `isServer()`; events `OnClientCommand(module, command, player, args)`,
`OnServerCommand(module, command, args)`, `OnReceiveGlobalModData(tag, table)`, `OnInitGlobalModData(isNewGame)`, `onLoadModDataFromServer(square)`, `SendCustomModData`, `OnContainerUpdate`, `OnNewGame`.

## Harness

`python3 tests/oracle/multiplayer/world/roundtrip_check.py`, `python3 tools/oracle/mp_world_run.py --only lua,moddata,join`.

## Not specified (open)

The 144 object-system sub-protocol beyond commands (owned by the objects area); inventory-item (type 4) and dead-body (type 6) values in tables (item save format: sync-items); the behaviour of strings above 32,767 bytes and of tables deeper than 64 levels on the stock client; command throughput limits (the server has no rate limit in this area; the anti-cheat spec covers the cheating counters).
