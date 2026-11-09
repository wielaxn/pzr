# World objects on the wire: tile objects, object state, fires, plants, zones, chunk state, entities

Ledger ids: net.packet.130, net.packet.193, net.packet.194, net.packet.196, net.packet.197, net.packet.199, net.packet.200, net.packet.201, net.packet.203,
net.packet.204, net.packet.205, net.packet.207, net.packet.211, net.packet.212, net.packet.214, net.packet.215, net.packet.216, net.packet.219, net.packet.242,
net.packet.243, net.packet.244, net.packet.301, net.packet.302, net.packet.144 (global objects), mp.world-objects.001 to mp.world-objects.040
Tier: exact for layouts, structural for rules
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence. **Oracle** means reproduced by run 20261108T041514Z-5f620f (`tools/oracle/mp_objects_run.py`, three bots on a scratch stock server; golden output
`.local/golden/multiplayer/objects/`), **capture** means decoded from the stock-client capture `cap12` or the bot captures (`.local/captures/`), **source only** means read
from the decompiled game (class E) and not seen on the wire; the provenance entry (`spec/PROVENANCE.md`, "spec/protocol/sync-world-objects.md") lists the paths read
and the question each answered. Shared primitives and tables: [game-packet-envelope](game-packet-envelope.md) E2 to E4, the Lua command packets 144 and 198:
[packets-first-set](packets-first-set.md) P4. Items, containers, floor items, corpses, timed actions: [sync-items](sync-items.md). Relevance of a position to a client
and the replication channels: the coordinator's replication spec (`spec/protocol/replication.md` if present) and [simulation-ownership](simulation-ownership.md).
Save format of tile objects: [chunk-files](../save/chunk-files.md). Vehicles, animals, zombies, players: other areas (this file only says where they touch objects).

## Behaviour

The map is the server's. A client sees an object because its chunk came in the chunk stream (type 40, the save format of the chunk), and afterwards only
through small update packets. The server learns about a change in four ways, and tells the others in two:

1. **Server Lua and Java code** change an object (the shipped `server/` and `shared/` Lua running timed actions, global-object systems and events). Every
   change that the stock game needs on clients is sent with one of: add (129, K25 of sync-items), remove (132), change (200), mod data (199), sprite (205), overlay (211), full state
   (197), fire (203, 204), zone (243, 244), or a Lua command (144, 198).
2. **Client state reports** (197 from a client): a door opened, a window opened, a switch flipped, a stove turned on, a curtain opened, a barricade damaged. The server applies
   them to its object and relays them. Almost nothing is validated (O6).
3. **Client Lua commands** (144 with system name, 198 with module name) are the main way a client asks the server for a world change; the server's Lua command handlers
   validate and act. This is how placing furniture, planting, harvesting, plumbing, lighting a campfire, setting a trap, or chopping a tree reaches the world.
4. **Client packets with a capability** (130 add a tile object, 139 sledgehammer destroy): the debug tools.
5. To tell the others the server sends the packets of (1) to the clients whose area covers the object (O0). Late joiners are not told about earlier changes; the chunk data has
   the state, and 215 completes the state that the chunk save lacks (O30).

Building (walls, floors, doors, windows, stairs, fences, barricades, containers, generators, rain barrels, farming plots) has no packet of its own. The client runs the
timed action ([sync-items](sync-items.md) K14 to K20), the server's Lua object class adds the tile objects to the square and each one is sent to the clients with 129.
Thumpables, doors and windows then keep their changing state with 197 (state), 200 (a few changes), 199 (mod data) and 196 (lock state of thumpables).

## Rules

### O0 Packet table

Direction: c = client to server, s = server to client. "Cap" is the capability the sender's role needs (a sender without it is a violation, [anti-cheat](anti-cheat.md) K).
"Relevant" is the test of [replication](replication.md) R1.2: the point is within `range x 8` tiles (a square, not a circle) of the last reported position of some local player of the receiving connection
(range in chunks = clamp(view range, 12, 20) / 2 + 2 with integer division); 64 tiles for the stock view range. "All connections" means every connection, relevant or not (fully connected or not where stated). **Oracle**: bots 3 tiles apart both received
every relevant packet; a bot about 70 tiles from a periodically synced object (O6) still received it because the server sends that kind to every connection.

| Id | Name | Handled | Cap | Sent to | Section |
|---|---|---|---|---|---|
| 130 | add object to map | SC | AddItem | c: server relays to relevant clients, including the sender | O10 |
| 144 | global objects | SC | Login | s: all connections (new/remove/update/command) ; c: the server's Lua | O20 |
| 193 | iso region server packet | C | Login | s: connections as the region worker decides | O31 |
| 194 | iso region client request full update | S | Login | c: asks for all region chunks | O31 |
| 196 | sync thumpable | SC | Login | s: relevant clients except the sender | O12 |
| 197 | sync iso object | SC | Login | s: per object kind, O6 | O6 |
| 199 | object mod data | SC | Login | s: relevant clients except the sender | O7 |
| 200 | object change | C | Login | s: relevant clients | O8 |
| 201 | blood splatter | C | Login | s: **every** connection | O15 |
| 203 | start fire | C | Login | s: relevant clients | O13 |
| 204 | stop fire | SC | Login | s: relevant clients except the sender | O13 |
| 205 | update item sprite | SC | Login | s: relevant clients except the sender | O9 |
| 207 | sync compost | SC | Login | s: relevant clients except the sender | O16 |
| 211 | update overlay sprite | SC | Login | s: relevant clients except the sender | O9 |
| 212 | add alarm | C | Login | s: every connection that has a player | O17 |
| 214 | sync custom light settings | SC | Login | s: every connection except the sender | O11 |
| 215 | chunk object state response | C | Login | s: the requester | O30 |
| 216 | chunk object state request | S | Login | c only | O30 |
| 219 | toxic building | C | Login | s: every connection that has a player | O17 |
| 242 | constructed zone | SC | Login | c: the server marks the zone | O35 |
| 243 | register zone | SC | Login | both: relevant clients | O35 |
| 244 | sync zone | SC | Login | both | O35 |
| 301 | game entity | SC | Login | both | O40 |
| 302 | sync entity resource | C | Login | s: see O41 | O41 |

Channels: 130 to 142 as in `packet-ids.tsv`; 197 and 215, 216 use channel 3 (objects), 199 channel 1, 200 channel 0. 130 and 199 are reliable ordered, 197, 205, 211 reliable.
Reliability of 144: the table says reliable (2), the server sends reliable ordered on channel 0 (envelope E3.3).

### O1 Shared field formats

All numbers big endian.

**O1.1 Tile object reference ("net object").** kind u8 (0 none, 1 tile object); for kind 1: object index i16, x i32, y i32, z i8. Kind 0 is a single byte. The index is the position of
the object in the square's object list (the list of the chunk save). Used by 196, 211, 214 and by the argument tables of net timed actions.
**O1.2 Moving object reference.** The E4.5 table of the envelope spec (kind u8, id i16, and for kinds 1, 6, 7 also x i32, y i32, z i8). Used by 199.
**O1.3 Square (3 x f32).** [sync-items](sync-items.md) K1.7. Used by 130, 203, 204 and as the target of 200 kind 0.
**O1.4 Square index list.** A square holds, in this order, its tile objects (the "object list": floors, walls, furniture, doors, windows, plants, items on tables are separate floor items), a
subset marked "special" (objects with behaviour: radios, generators...), a subset of floor items ("world objects"), static moving objects (corpses) and moving objects. Indices in packets are
always positions in the **object list** except where a packet says corpse (static moving object list) or floor item (found by item id).

### O2 What the server validates and what it does not

Rules that cut across packets (all **source only** unless a step is cited):

1. **Capability.** Each packet needs the capability in O0; a sender without it is dropped and counted by the capability anti-cheat.
2. **Consistency.** A client packet whose referenced square is not loaded on the server, or whose object index is out of range, is dropped with a log line (no answer).
3. **No ownership, distance or rate check on client state reports** (197, 199, 205, 211, 214, 196, 207): the sender may name any loaded square on the server. This is what the stock server does. A
   reimplementation that wants parity must not add checks silently; a hardened server is an extension ([engine-settings](../../docs/design/engine-settings.md)).
4. **Safehouse protection** is in the Lua command handlers and in 120 (`SafehouseAllowLoot`), not in these packets.
5. The server writes an audit line for removals (the "map" log: connection id, user name, "removed <name> (<sprite>) at x,y,z") and for item moves; the logs are text files of the server.

### O6 Sync iso object (197)

Both directions, reliable, channel 3. **Common head**: x i32, y i32, z i32, object index u8, exists u8, state u8. Then an object-kind specific body. The exists byte is 1 for a normal object
(**capture**: all 159 + 18 packets; 2 appears in the client's code as a "not found" marker and nothing sends it). The state byte is the object's own "state" for the kinds that keep their
switch in it (curtain: open 1/closed 0, stove: activated, light switch: activated, world item: always 1); it is 0 for the kinds that write their flags in the body.
Because the index is read as a **signed** byte, objects at index 128 or higher in a square's list cannot be addressed (they are never synced): a quirk to copy.
The receiving side ignores the packet when the square is not loaded (the client does not delay it, unlike 129) and when the index is outside the list.

**O6.1 Base object body** (any object kind that has no body of its own, written after the head): reserve water f32 (the amount of rain or plumbed water held, 0 for most), bool has fluid
container and if set the fluid container state (O41), the durability component state if the object has one (a save of a durability component, **source only**; objects with durability are
rain collectors, wall and floor pieces made with the durability system), health i32 if the object has a health (thumpable walls, trees), rope health f32 if the object is a sheet rope. The
receiver reads exactly the same fields in the same order and applies them. **Capture**: 159 packets in cap12 sent at load for rain barrels and water collectors: reserve water 0.0, then a fluid container
(`01` then the fluid container state of O41: capacity 50.0 or 200.0, a water whitelist, a rain catcher value). A sheet rope's health on a client report is accepted only when it dropped by at least 5 and less than 15
(a zombie climbing), the sender's connection owns a zombie within 1.5 tiles of the object on the same floor; otherwise ignored.
**O6.2 Door** (class "Door"; also the door body of a thumpable door): state byte 0, then open bool, locked bool, locked-by-key bool, "was trying to toggle a locked door" bool, "was trying to toggle
a barricaded door" bool, health i32, last player online id i16 (-1 none), has parts bool and, if set, part count u8 and that many tile object references (O1.1) naming every door piece of a
garage door (this door, then the pieces before it, then after). A client report is applied (open state toggled with the door sound for the player named, double doors toggle all four parts); the "tried to
toggle" bools make the clients play the rattle or the barricade-bump of the last player. The server relays a client's report to the relevant, fully connected clients other than the sender.
**O6.3 Window**: state 0, open bool, destroyed bool, locked bool, permanently-locked bool, glass-removed bool, health i32. The receiver switches the sprite to the open, closed, smashed or
glass-removed picture.
**O6.4 Curtain**: head with state = open (1/0); body: none. Applied on receipt (sprite open or closed).
**O6.5 Stove / oven**: state = activated; body: seconds timer i32, max temperature f32. A client report is applied and relayed to all connections except the sender (no relevance filter).
**O6.6 Light switch**: state = activated; no body. The server does **not** apply a client's report: it relays its own current state (the packet it generates carries the server's `activated`) to every connection except the sender (oracle: a report "on" came out as "off" to the other bot; the shipped Lua switches lights with a net timed action, so the server's flag changes there). When the server itself flips a switch it sends the state to the relevant clients.
**O6.7 Generator**: state 0 then fuel f32, condition i32, activated bool, connected bool. Receiver: fuel, condition, connected set; when the activated flag changes the fridge/freezer items in range are
brought up to date for the elapsed time, the starting or stopping sound plays (client), the electricity of the surrounding squares is recomputed and the event `OnElectricityChanged` fires.
**O6.8 Barricade**: the base body (O6.1 fields) followed by metal health i32, metal bar health i32 and four plank healths i32. A client report is applied (client side only) and the server relays to all connections
except the sender; on the server the report itself is **not** applied: the server's own barricade object changes through its Lua/Java handlers and `200 STATE` (O8.5).
**O6.9 Thumpable** (player built walls, floors, doors, windows, stairs, fences, containers): the base body (O6.1) followed by open bool, locked bool, locked-by-key bool, locked-by-padlock bool, key id i32, health
i32, last player online id i16 (a client writes its own online id), "tried barricaded door" bool, "tried locked door" bool. The receiver applies them with the same door sounds as O6.2, recalculates the square, path-finding,
light cache.
**O6.10 Floor item** (class "WorldInventoryItem"): state 1, then x offset f32, y offset f32, z offset f32 (position inside the square), then the fluid container state (bool and O41 state) of the item. A
client may report an offset change; the server applies it and relays to every other connection (no relevance filter).
**O6.11 Hutch**: state 0, door open bool, egg-hatch open bool, hutch dirt f32, nest box dirt f32, nest box count u8, per box egg count u8 and that many sized food items (egg). **Capture and oracle**: the stock map has two hutches on one tile (10713,9392) and each is re-sent to every connection every 3.5 s (median over three observations, bob's tap) while the scratch world runs: 30-byte packets with open 1, hatch 0, dirt 0.0, nest dirt 0.0, 4 nest boxes with no eggs. The periodic send belongs to the animal-hutch logic (animals area); a hutch is a base-kind sync object that goes to all connections.
**O6.12 Butcher hook**: the base body (O6.1) then bool has animal (and f32 current blood), bool removing blood (and f32 blood at start), bool has user (and the player reference i16, i8 slot). **O6.13 Car battery
charger**: state 0, bool has battery (and a sized item), activated bool, charge rate f32.
Kinds not listed use O6.1. **Oracle**: see "Oracle results" at the end for the objects of the scratch world that were synced.
The server sends a 197 at world load for every water collector in range (159 in cap12) and whenever Lua calls `object:sync()`; it sends one per relevant connection and does so to **every** connection (not only relevant)
for floor items and the base kind.

### O7 Object mod data (199)

Both directions. reliable ordered, channel 1. Body: moving object reference (O1.2), bool has data, and if set the table in the world-save form (E4.1, the object's whole mod data table, replacing the old one). A
false bool wipes the object's mod data. Client to server: reading the packet already replaces the server object's mod data table with the sent one (a missing object drops the packet), and the server relays the same bytes to every relevant client except the sender (**source only** for the replacement: the read-back was not done; **oracle**: relayed to the other bot, not echoed to the sender). Server to client: sent by Lua `object:transmitModData()` and by the farming and rain collection code; the client replaces the table,
fires `OnWaterAmountChange(object, oldAmount)` when the object's fluid amount changed, and for a dead body also refreshes the corpse picture and animal rot stage (clamped to -1..4). **Capture**: 452 packets,
all farming plants (23 entries, 465 to 508 bytes).

### O8 Object change (200)

Server to client only (handled by C). reliable ordered, channel 0 (`packet-ids.tsv`: priority 1). Body: target kind u8 (0 tile object, 1 player, 2 vehicle, 3 floor item, 4 dead body), the target (by kind): 0: square (O1.3, three f32), object index i32; 1: player (online id i16, local slot i8
= 0 on the wire from the server); 2: vehicle id i16 (see the vehicles spec); 3: square (O1.3), item id i32; 4: square (O1.3), corpse index i32; then the change kind u8 and the change's data.
Change kinds (the position in the list; the Lua name in quotes is the string `sendObjectChange` takes): 0 "Energy", 1 "LightRadius", 2 "containers", 3 "container", 4 "container.customTemperature", 5 "name", 6 "replaceWith", 7 "usesExternalWaterSource",
8 "emptyTrash", 9 "sprite", 10 "state", 11 "washer.state", 12 "dryer.state", 13 "mode", 14 "becomeSkeleton", 15 "animalRotStage", 16 "zombieRotStage", 17 "objectID", 18 "addSheet", 19 "removeSheet", 20 "setCurtainOpen",
21 "addItem", 22 "addItemOfType", 23 "AddRandomDamageFromZombie", 24 "AddZombieKill", 25 "removeItem", 26 "removeItemID", 27 "removeItemType", 28 "removeOneOf", 29 "reanimatedID", 30 "Shove", 31 "wakeUp", 32 "mechanicActionDone", 33 "exitVehicle",
34 "StopBurning", 35 "vehicleNoKey", 36 "rotate", 37 "lightSource", 38 "paintable", 39 "swapItem", 40 "playGainExperienceLevelSound", 41 "setHaloNote", 42 "Cough", 43 "VehicleHitObject" (44 kinds, envelope P4.5).
Data by change for tile object targets (the character and vehicle changes belong to the people and vehicles areas):

| Change | Data | Receiver |
|---|---|---|
| 0 Energy (fire) | energy i32 | sets the fire's energy |
| 1 LightRadius (fire) | radius i32 | sets the light radius |
| 2 containers | count u8, then per container the container save (type string, explored, groups, ..., [item-records](../save/item-records.md) I1) | all containers replaced (also a corpse's, capacity 8) |
| 4 container.customTemperature | f32 | sets the container's temperature override |
| 5 name | string | sets the object's name (capture: 145 such packets) |
| 6 replaceWith | the tile object save of the replacement ([chunk-files](../save/chunk-files.md) object record: u8 present, u8 class, body) | the object at that index is replaced and the square recalculated |
| 7 usesExternalWaterSource | bool | sets the plumbing flag |
| 8 emptyTrash | none | removes all items of the container and refreshes the overlay |
| 9 sprite | i32 sprite id (0 = none), and if not 0 the sprite name string | sets the sprite (loads it by name when the id is unknown), capture: 287 packets |
| 10 state (barricade) | 4 x i16 plank health, i16 metal health, i16 metal bar health | applies and redraws |
| 10 state (fireplace) | fuel i32, lit bool | |
| 10 state (barbecue) | fuel i32, lit bool, has propane tank bool, smouldering bool | |
| 11 washer.state, 12 dryer.state | activated bool | washer or dryer on/off (a stacked washer dryer sends both) |
| 13 mode (combination washer dryer) | is dryer bool | |
| 14 becomeSkeleton (corpse) | skin texture index i32 | |
| 15 animalRotStage, 16 zombieRotStage (corpse) | i32 | |
| 17 objectID (corpse) | the object id save (i16 + u8) | |
| 18 addSheet (door) | inside bool | |
| 19 removeSheet (door) | none | |
| 20 setCurtainOpen (door) | open bool | |
| 36 rotate (mannequin) | direction u8 | |
| 37 lightSource (thumpable) | on bool, has fuel bool, life left f32, life delta f32 | |
| 38 paintable (thumpable) | bool | |
| 39 swapItem (floor item) | sized item (the new item) | replaces the item of a floor item |

The receiver also recalculates "moves with wind" for the object after any change. Changes 3, 21 to 35, 40 to 43 for tile objects carry no data in this build (they are character or vehicle changes). A target square that is not loaded: the client delays the packet until the chunk arrives; an
index out of range or an item id not on the square: the packet is dropped with an error log. **Capture**: 432 packets, kind 0 (432), changes 5 and 9 only; **oracle**: see results.

### O9 Update item sprite (205), overlay sprite (211)

**205** both directions, reliable, channel 0. Body: sprite id i32, sprite name string, x i32, y i32, z i32, object index i32, attached animation count u8, that many sprite ids i32. The receiver sets the object's sprite
(by id; by name when the id is unknown), replaces its attached animation sprites with the listed ones, and the server relays the same to every relevant client except the sender; a client that sends it
changes the server's object with no check (the sprite of any object on any loaded square). The server sends it with Lua `object:transmitUpdatedSpriteToClients()` (to all relevant clients), the client with `transmitUpdatedSpriteToServer()` (deprecated).
**Capture**: 547 packets in the bot captures (12,581 bytes). **211** server to client or client to server: net object reference (O1.1), overlay sprite name string, colour r g b a (4 x f32; -1.0 each = no tint): the server sets the overlay
on its object and, if it changed, relays to all relevant clients except the sender; the client sets it. Sent when a container's content changes the overlay (an emptied or filled shelf, `ItemPicker.updateOverlaySprite`).
**Capture**: 16 packets, e.g. overlay "books&misc_01_58".

### O10 Add object to map (130)

See [sync-items](sync-items.md) K26. The client sends the three f32 of the square and the sprite name; the server needs the capability AddItem. The packet is the debug "place tile" tool.

### O11 Custom light settings (214)

Both ways, reliable. Body: net object reference (O1.1) of a light switch, bool activated, bool can be modified, bool uses battery, bool has battery, bool has bulb and if set the bulb item type string, power f32,
delta f32, primary colour r f32, g f32, b f32. The receiver sets all of them and flips the light to the activated state. The server relays a client's packet to every other connection and applies it itself. Lua: the light switch
Lua class sends it when a player changes a bulb or battery.

### O12 Sync thumpable (196)

Both ways, reliable. Body: net object reference (O1.1), locked-by-code i32, locked-by-padlock bool, key id i32. The receiver sets those three fields on the thumpable (door, container...) and calls the Lua function
`ISInventoryPage.dirtyUI` when it exists. The server applies a client's values (no check that the sender holds the key or the code) and relays to every relevant client except the sender. The server sends it
(`IsoThumpable:syncIsoThumpable`) when a padlock is attached or removed.

### O13 Fires (203, 204)

**203 start fire**, server to client (a client's 203 is ignored: handled by C). Body: square (O1.3), fire energy i32, ignite bool, life i32, smoke bool, spread delay i32, flame particle count i32. The server sends it to
every client relevant to the square when a fire is created (`IsoFireManager.StartFire` Lua/Java: a cigarette, a campfire, a molotov, spreading); the client creates the fire object on that square (smoke variant when smoke is set) and registers
it with its fire manager. A fire with life above 3000 is refused (consistency). **204 stop fire**: both ways. Body: kind u8 (0 square, 1 player, 2 zombie), and by kind: 0 square (O1.3), 1 player (K1.1 of sync-items, i16), 2 zombie id (i16).
Server to client kind 0: the client puts out the fire on the square. Client to server: kind 0 puts out the fire on the square (a player extinguishing it) and the server relays to the relevant clients except the sender; kind 1 makes the server send a
"StopBurning" object change (O8.30) for that player; kind 2 stops that zombie burning. The Lua function that the shipped code uses is `IsoGridSquare:stopFire` / `transmitStopFire`. **Source only for 203**; **oracle** for 204: see results.

### O15 Blood splatter (201)

Server to client only, sent to **every** connected client (connected or not fully connected), not only the relevant ones: weapon type string (empty when no weapon), x f32, y f32, z f32, hit direction x f32, hit direction y f32, close-kill bool, radial
bool, splat count u8 (at least 1 when there is a weapon; 0 otherwise). The client paints that many blood splashes of the weapon's type. **Capture**: 4 + 2 + 368 + 340 packets in four bot runs (all decode and re-encode; 25 bytes with an empty weapon string, about 34 bytes with a weapon type) and none in the scratch run of this spec.

### O16 Compost (207)

Both ways, reliable. Body: x i32, y i32, z i32, sprite name string, compost value f32. A client sends it when it changes a compost bin (adding or taking compost); the server creates the compost object on the square if missing
(**with the sprite name the client sent**), sets the value and relays to every relevant client other than the sender (the server's own change is sent to all relevant clients). The fill value is the compost amount in the shipped Lua's units.

### O17 Alarm (212) and toxic building (219)

Server to client only. 212: x i32, y i32 (a building's alarm sounds at that tile; the client starts the building alarm sound there). 219: x i32, y i32, toxic bool (the building at that tile is marked toxic or not: the gas-mask hazard
used by the contaminated-building world events). Both are sent to every connection that has a player.

### O20 Global objects (144) and the Lua commands of the shipped systems

The envelope is [packets-first-set](packets-first-set.md) P4.1 and P4.2: server to client sub-kinds 1 (server command: system, command, has-args bool, E4.2 table), 3 (object added: system, x i32, y i32, z i8, table of the object's
**sync keys**), 4 (removed), 5 (updated); client to server: slot i8, sub-kind 2 (client command). The server sends 1, 3, 4, 5 to **every** connection (all connections, not only relevant ones, **source only**; cap12: 238 packets at load). The
client lists a system by name; an unknown system is ignored. A client command is delivered to the Lua system of that name on the server (`OnClientCommand(command, player, args)`). Global-object systems the shipped Lua registers on the server:
`farming`, `rainBarrel`, `campfire`, `trap`, `feedingTrough` (from `server/*/S*System.lua`, class A). A table value type 4 (inventory item) inside E4.2 is a sized item (sync-items K1.4); 5 a direction u8; 6 a dead body id.

The commands of the shipped Lua (class A, 130 rows) are listed in [sync-world-objects-lua-commands.tsv](sync-world-objects-lua-commands.tsv): columns system or module, kind (global object
system through 144, client or server command module through 198), direction, command name, source file in the install, notes. They are `farming` (13 client commands such as plow, seed, water, harvest, destroy, and the server command
that tells clients how many hours have elapsed), `trap` (8), `campfire` (5), `feedingTrough` (2), the client command module `object` (20 commands: fires, smoke and explosions on a square, rotate, curtain, plumbing, bush removal, world
item removal, shovelling, emptying trash, water amount, fluid debug, overlay update, bomb timer), the small modules for fireplace, barbecue, stove, items, map, fishing, erosion, thunder, hutch, dead bodies, players, debug tools and
animals (the animal commands belong to the animals agent), and the server command modules that the client Lua handles (fishing, erosion, character, literature, square, animal, animal corpse, hutch, ui, recipe, forage). The list is
derived by searching the install for the command tables; it is data, not a promise that no mod adds more.

The server's Lua checks (the shipped `server/ClientCommands.lua` and the system command files) include: `object.removeWorldItem` needs Capability.EditItem; farming commands re-check that the plant exists at x,y,z and that the player is the one who
planted or that the player holds the needed item; `object.plumbObject` sets the plumbing flag on any object index of any loaded square, sends mod data (199) and the change "usesExternalWaterSource" (200). Because these files are class A and run
unmodified, an engine only has to carry the packets, the player/square/object API they call, and the order (command before answers). The per-command effects are Lua behaviour, outside this protocol spec.
Farming specifics visible on the wire: each plant is a global object of the system `farming` with sync keys such as state, nbOfGrow, typeOfSeed, fertilizer, mildewLvl, aphidLvl, fliesLvl, slugsLvl, hasWeeds, waterLvl, waterNeeded
(23 keys); its tile object also gets 199 (mod data, 452 packets in cap12) and 200 "sprite" (287) every time the growth stage changes. The client keeps both.

### O30 Chunk object state (215, 216)

216 (client to server) is [packets-first-set](packets-first-set.md) P3.7: i32 count (2 x chunks) then pairs of chunk x i16, chunk y i16. For each pair the server answers with 215 if the chunk is loaded and has any object state;
chunks not loaded are put on a queue for that connection and answered when they load. 215 (server to client; reliable, channel 3): chunk x i16, chunk y i16, then records, each: square code i16 (x + y x 8 + z x 64, x and y 0 to 7 inside the chunk), object index i16, the hash of
the object's name i32 (the Java `String.hashCode` of the object name: for a door "Door", a window "Window", ...), data length i16, the state data; the list ends with an i16 -1 (a chunk with no record at all gets no packet). The state data by kind: door: open
u8, locked u8, locked-by-key u8, key id i32; window: locked u8; wave-signal object (radio, TV): preset count i32, per preset name string + frequency i32, then turned on u8, channel i32, volume f32; mannequin: the object save; other kinds write nothing and are skipped.
The client applies a record only if the object at that index of that square has the same name hash. **Capture**: 87 packets (7,172 bytes) in cap12, all decoded to the end and re-encoded byte for byte by the codec (`tools/protocol/mp_codecs/objects.py`), answering 51 requests; name hashes seen: Window 0x9a70c810 (1 data byte), Door 0x002097ce (7 data bytes: open, locked, locked-by-key, key id), Television 0x28469432 (preset count 10, preset names such as "National Sports" with frequencies, then on/off, channel, volume). The hash is the 32-bit signed value of the formula in "Ranges". This is how a late joiner learns whether a door was opened or locked,
which the chunk save does not hold (the chunk save has the door state at save time only, not live changes since).

### O31 Iso regions (193, 194)

The room/building region index (which squares form an enclosed room, used for building detection). 194 (client to server): empty body; the server queues a "send full data" job for that connection. 193 (server to client; reliable): server time i64, total
length i32 (of the rest of the body, including these 8 bytes of counts), chunk count i32, then per chunk a block: block length i32 (including itself), world version i32 (251), chunk x i32, chunk y i32, chunk data length i32, highest z i32,
flag byte count i32 (= (highest z + 1) x 64), that many square flag bytes (one per square per level; bit 1 wall to the north... flags of the region index: the receiver recomputes regions from them). The server sends a full set after 194 and a delta (changed
chunks) whenever the region worker saw a change. **Capture**: 20 packets, 10,072 bytes in cap12; layout verified on 236-byte (one chunk, 3 levels, 192 flag bytes) and 5,092-byte packets; the flag bit meanings are **source only** and not needed to relay.

### O35 Zones (242, 243, 244)

**242 constructed zone** (client to server): x i32, y i32, z i32 of a zone; the server marks the zone at that position "has a construction" (so loot and animals do not respawn in it per the sandbox option `ConstructionPreventsLootRespawn`, default true).
The client sends it when a player builds something inside a zone. Not relayed. **243 register zone** (both ways, reliable): name string, type string, x i32, y i32, z i32, width i32, height i32, last action timestamp i32. The server relays its own
zone registrations to the relevant clients (the grass regrowth zone, `GrassRegrowth`, 40 x 40 around a square, is the only one the stock game registers at run time) and registers a zone sent by a client (a client that is not an admin can send it too, no check).
If a zone of the same type exists at the position the receiver renames it and updates its timestamp, else registers a new one. **244 sync zone** (both ways, priority 2): bool is designation zone. When false: x i32, y i32, z i32, type string, last action timestamp i32 (updates the timestamp of the zone of that type at that position; source only). When true: bool added, and if added the designation
zone save: id f64, x i32, y i32, z i32, height i32, width i32, type string, name string, hour last seen i32 (only type "AnimalZone" is created by the receiver, any other type is ignored); if not added: the zone id f64 and the receiver removes that zone. The server relays a
designation zone from a client to all other clients and removes it itself on removal. **Capture**: 3 packets (53, 53 and 66 bytes) at world entry: animal zones named "Ranch" and "Ranch Chicken <n>" (ids 9,439,292 and 6,699,357 as f64, heights 6 to 8, widths 9 to 14, hour last seen 0)
sent with the entity burst; these are the ranch zones of the map around the player. The non-PVP zone sync (195) and the safehouse zones are in the people and access areas.

### O40 Game entities (301)

The entity system (crafting stations, fluid containers, stills, fermenters, the components of items and objects). Both ways, reliable ordered, channel 0. Body: entity net id i64, player online id i16 (when the entity is an item in a player's inventory; else -1), component id
i16 (-1 for an entity-level message), then the entity packet type i16 (1000 + ordinal: 1000 using-player update, 1001 entity full sync, 1002 request full sync, 1003 crafting sync, 1004 crafting full sync, 1005 crafting start request, 1006 crafting stop request, 1007 mashing
sync, 1008 mashing full sync, 1009 mashing start request, 1010 mashing stop request, 1011 resources sync), then the message.
- **1002 request** (client to server, 14 bytes: entity id, -1, -1, 1002): sent by a client for every entity it registers (a tile object with components, a container, a craft station). **Capture**: 3 packets in cap12.
- **1001 full sync** (server to client): bool has using player (and the player online id i16), u8 component count, then per component the component id i16 and the component's sync data. The receiver adds missing components, loads the data, and removes components that the list lacks.
  Component ids (**source only** except 2): 1 attributes, 2 fluid container (its sync data is the fluid container state of O41, the same bytes as in 197), 3 sprite config, 6 Lua component, 7 parts, 8 signals, 9 script, 11 UI config, 12 craft logic, 13 furnace logic, 14 test, 15 mashing logic,
  16 drying logic, 17 meta tag, 18 resources, 19 craft bench, 20 craft recipe, 21 durability, 22 drying craft logic, 23 context menu config, 24 sprite overlay config, 25 craft bench sounds, 26 wall covering config (0 = undefined). The sync data of components other than 2 is not specified here.
  **Capture**: 218 packets (12,419 bytes) at world entry, all starting with component 2 (196 with 2 components, 19 with 3, 3 with 1); example payload: no using player, 1 component, id 2, header 0x024f, capacity 50.0, one fluid (type id 4, amount 34.0).
- **1000** using player: bool has player, and then the player's user name string and online id i16; the server relays it to all and sets the user (the person who opened a crafting UI).
- 1003 to 1010: crafting and mashing logic messages (start, stop, progress); the server validates and answers with sync. 1011: the resources of an entity (its fluid/energy/item slots).
- If the entity is not known to the receiver: an item entity is looked up in the sender player's inventory by id; otherwise the packet is dropped ("cannot find registered entity").
The entity net id is the world-unique id the server hands out; for items it is the item id.

### O41 Entity resource sync (302) and fluid container state

**302** (server to client; reliable ordered): resource reference (entity net id i64, resource id string), then the resource's save. The receiver loads the saved state into the resource. Source only (not seen).

**Fluid container state** (the same bytes in the object save, the sync data of 301 and the "has fluid container" parts of 136, 149, 197): a 2-byte bit header (big endian, written first), then the fields of the set bits in bit order:
1 capacity f32 (absent means 1.0); 2 the fluids: with bit 4 also set exactly one fluid instance follows, otherwise a u8 count and that many instances; 8 a whitelist filter; 16 a blacklist filter; 32 input locked (no data); 64 player may empty (no data);
128 container name string (absent means "FluidContainer"); 256 amount hidden (no data); 512 rain catcher f32 (the water collected per rain unit; present for rain barrels and gutters). A fluid instance: u8 bit header (1 a fluid type id u8, 2 a fluid type name string for modded fluids,
4 a colour that differs from the fluid's own: a compact colour without alpha), then amount f32. A filter: u8 whitelist flag (1 whitelist, 0 blacklist), u8 count and that many fluid type ids u8, u8 count and that many fluid type name strings, u8 count and that many fluid category ids u8.
**Capture** (197 of a rain barrel in cap12, 159 packets): header 0x0249 (capacity, whitelist, player may empty, rain catcher), capacity 50.0 (or 200.0), no fluid, whitelist of two fluid types and two names beginning with "Water", rain catcher at the end. The compact colour
format and the fluid type id numbering are in `spec/data/fluids.md`/`fluid-colors.tsv` (data side); the id list is **source only**.

### O50 Trees, plants, farming plots

**Chopping a tree** is a net timed action ([sync-items](sync-items.md) K14): on the server each axe-hit animation event damages the tree (the tree's own damage counter; the tree is a sync object with a health, O6.1, but
the shipped flow does not send the counter between hits; only a 197 for that tree would). The hit also may lower the axe's condition (item fields 149 to the owner). When the damage reaches zero the server topples the tree: it removes the tree object
(132 to relevant clients), plays the falling-tree world sound there (70 tiles), creates the wood items on the square (129 per item) and, for a tree sprite that has one, the stump object (129). A client never decides that a tree falls. **Source only.**
**Plants** are tile objects plus a global object of the `farming` system (O20): sprite changes arrive with 200 (kind 9), data with 199, the list of plants with 144. A farming plot is made by the `plow` client command (144), which creates the dirt tile
objects (129). **Bushes, grass and vines** removed by a client go through the `object`/`square` Lua commands of the tsv (removeBush, removeGrass, shovelGround) and end as 132 and 200.

### O60 Late joiners and chunk load: what each client gets

On entering the world (envelope E5.3 to E5.5) the client receives, in this order, for the objects: chunk data (40) for each requested chunk; 144 (global objects, one per farming plant etc.); 197 (water collectors etc.); 193 (iso regions); 125 for loot generated at load; 199 and 200 for
the plants, 301 entity syncs; the client's own 216 requests lead to 215. Packets for squares the client has not loaded yet are held by the client until the chunk arrives (all 129, 132, 200 and 125/126/127; not 197). Doors and windows toggled before the join are in 215 (O30), not in
any earlier packet. Walls, floors and furniture built earlier are in the chunk data. Fire objects burning are in the chunk data (an object of the fire class); fires started later arrive as 203.

### O70 Generators, electricity, water

There is no electricity packet. Whether a square has power is computed locally from the generators near it (generator state 197/O6.7) and the world shutoff clock (sandbox `ElecShut`, `WaterShut`, with the modifiers `ElecShutModifier`, `WaterShutModifier` in days, `spec/data/sandbox-options.tsv`),
both of which the client has from the sandbox options and the game time. A generator turned on/off, refuelled or repaired is a net timed action on the server whose Lua then calls `sync()` on the generator (O6.7). Water: a plumbed object has `usesExternalWaterSource` (O8.7) and the shut-off clock; a barrel's amount
is in its fluid container (O6.1, O41) and mod data (O7), the water-amount client command in O20. `OnElectricityChanged` and `OnWaterAmountChange` are the Lua events a client sees.

## Ranges and edge cases

- Object index fields: 197 u8 signed (0 to 127 usable), 199 i16, 200 i32, 205 i32, 130 none. A square with more than 127 objects cannot sync its late objects with 197.
- Coordinates: z is i32 in 197, 205, 207; i8 in the references. Tile coordinates are world tile coordinates (the map is about 10,000 wide in the stock map).
- A chunk coordinate is a world chunk x (tile x / 8); chunk records fit i16.
- Hash of an object name: Java `String.hashCode` (s[0]*31^(n-1) + ... in 32-bit two's complement) over the UTF-16 code units of the name.

## Randomness

None at this layer; the server-side choices (zombie damage to barricades, plant growth) are Lua and simulation.

## Lua-visible API

`IsoObject:sync()`, `sync(n)`, `transmitModData()`, `transmitCompleteItemToClients()`, `transmitUpdatedSpriteToClients()`, `transmitUpdatedSpriteToServer()`, `sendObjectChange(change [, table])`, `IsoGridSquare:transmitAddObjectToSquare(obj, index)`,
`transmitRemoveItemFromSquare(obj)`, `transmitRemoveItemFromSquareOnClients(obj)`, `transmitModdata()`, `AddTileObject`, `IsoThumpable:syncIsoThumpable()`, `IsoFireManager.StartFire`, `IsoGridSquare:stopFire()`, `getWorld():registerZone(...)`, the global-object Lua classes
`SGlobalObjectSystem`, `CGlobalObjectSystem` (`RegisterSystemClass`, `OnClientCommand`, `OnServerCommand`), `sendClientCommand`, `sendServerCommand`, events `OnObjectAdded`, `OnObjectAboutToBeRemoved`, `OnContainerUpdate`, `OnTileObjectAdded`, `OnWaterAmountChange`, `OnElectricityChanged`,
`OnDesignationZoneUpdatedNetwork`, `OnServerCommand`, `OnClientCommand`; `getSandboxOptions()` and `getServerOptions()` for the option names used here (`AllowDestructionBySledgehammer`, `SledgehammerOnlyInSafehouse`, `SafehouseAllowFire`, `NoFire`).

## Harness

`python3 tools/oracle/mp_objects_run.py`; decoder `tools/protocol/mp_codecs/objects.py`; checker `python3 tests/oracle/multiplayer/objects/check_objects.py`; the earlier captures cap12 and the bot captures for 144, 193, 197, 199, 200, 205, 211, 215.

## Oracle results

Run `20261108T041514Z-5f620f` (see [sync-items](sync-items.md), "Oracle results", for the setup; golden `.local/golden/multiplayer/objects/`, capture `.local/captures/net-20261108T041514Z-5f620f`). Objects were found by a Lua scan of the 25 x 25 tiles around the bots (a door, a light switch, a stove, a window, a curtain).

| Step | Result |
|---|---|
| server `sync()` of a door at 10640,9406,0 index 2 | 197, 27 bytes, to both bots: state 0, open 0, locked 1, locked-by-key 1, tried-locked 0, tried-barricade 0, health 500, last player -1, no parts (O6.2) |
| of a window | 197, 24 bytes: open 0, destroyed 0, locked 1 (0 in the first run: the stock world locks windows at random when it loads them), permanently locked 0, glass removed 0, health 50 (O6.3) |
| of a curtain | 197, 15 bytes, state 1 (open) (O6.4) |
| of a light switch | 197, 15 bytes, state 0 (O6.6) |
| of a stove | 197, 23 bytes: state 0, timer -1, max temperature 100.0 (O6.5) |
| admin sends 197 for the door with open 1, locked 0, locked-by-key 0 | the server applied it (Lua read back `IsOpen() = true`; the relayed packet shows locked 0 and locked-by-key 0, where the server's own sync showed 1 and 1); ann received the regenerated 197 (27 bytes), admin did not (O6.2) |
| admin sends 197 for the light switch with state 1 | ann received a 197 with state **0**: the server did not apply the report and relayed its own state; the sender received nothing (O6.6) |
| server `transmitModData` on the curtain (mod data `pzrtest = 5`) | 199, 36 bytes, to both: kind 1, id 3, x, y, z, has data, one entry string key to f64 (O7) |
| ann sends 199 (`pzrclient = 9`) | relayed to admin only (O7); not echoed |
| server `sendObjectChange(IsoObjectChange.NAME)` and `SPRITE` | 200 name: 27 bytes (target 0, square as f32, index 3, change 5, string "pzrname"); 200 sprite: 24 bytes (change 9, sprite id 17452, empty name); the capture shows the packet sent to both connections (the second bot's tap missed it: a limit of the test bot, not of the server) (O8) |
| server `transmitUpdatedSpriteToClients` | 205, 23 bytes, to both (O9) |
| admin sends 205 | relayed to ann, not echoed (O9) |
| server starts a fire (`IsoFireManager.StartFire`) | 203, 30 bytes, to both: square as f32 (10645, 9400, 0), energy 65, ignite 1, life 1792 (2744 in the first run), smoke 0, spread delay 259 (482), particles 1 (O13) |
| ann sends 204 (kind 0, square) | relayed to admin only (O13) |
| admin sends 214 for the light switch (net object ref, activated 1, ..., power 0, delta 0, colour 1,1,1) | relayed to ann (37 bytes), not echoed (O11) |
| admin sends 211 (overlay `books&misc_01_58`, colour -1 x 4) for the curtain | relayed to ann (46 bytes) (O9) |
| admin sends 207 (compost 12.5 with sprite name) | relayed to ann (48 bytes); the server created the object (O16) |
| ann sends 194 | 193 (12,040 bytes, 98 chunks, version 251, each 64 flag bytes for 1 level at highest z 0) to ann only, 0.06 s later (O31) |
| `bob` joins | one 193 (12,040 bytes), 53 x 215, 3 x 197 (the hutch), 250 chunk pieces; nothing about the earlier 129/130/139/203 events (O60) |

## Not specified (open)

- The durability component save (O6.1) and the sync data layout of every entity component except the fluid container (O40); the flag bit meanings of iso region chunk data (O31).
- Everything about generators beyond the packet (range, fuel burn): the simulation specs.
- The behaviour of the global-object Lua commands (growth rules, disease): Lua-implemented, run unmodified.
