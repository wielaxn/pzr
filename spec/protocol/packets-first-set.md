# Packet bodies: the first set (types seen in the first stock-client session)

Ledger ids: protocol.packets.player.001, protocol.packets.time.001, protocol.packets.chunk.001,
protocol.packets.objects.001, protocol.packets.luacommands.001, protocol.packets.playersync.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Scope: the packet types in capture `cap12` other than the login and connection exchange ([login-handshake](login-handshake.md)),
in order of first appearance within each group. Every layout below was decoded **and re-encoded byte for byte** by
`tools/protocol/packets.py` over `.local/captures/cap12` (command: `python3 tools/protocol/roundtrip.py
.local/captures/cap12`; 0 re-encode differences, 0 decode errors). The checker shows which cases the capture contained;
a field or branch no packet exercised is marked **source only** (class E read; the layout is written from the decompiled
game and has not been seen on the wire). Field meanings come from the values observed (they are plausible game
values: player at tile (10776.5, 9764.5, 0), health 100.0 for all 17 body parts, skill levels 5, and so on) and, where
marked, from the source. Envelope and shared formats (E4.x): [game-packet-envelope](game-packet-envelope.md).
Provenance entry: `spec/PROVENANCE.md`.

Coverage over cap12 (`roundtrip.py`): 4,222 game packets of 80 (direction, type) pairs; **48 pairs and 2,909 packets
(68.9%) decode completely**, 8 pairs and 488 packets decode a prefix and keep a tail, 24 pairs (825 packets) have the
envelope only. Of the 1,525,296 body bytes, 1,154,609 (75.7%) belong to decoded fields; 789,480 of those bytes are opaque
blob fields (chunk data and download parts), so the share of bytes decoded to real fields is 49.6% of the other 735,816.

## Conventions

"Slot" is the local player index on a connection (0 to 3); "online id" is the server-assigned i16 for a player, zombie,
animal or vehicle. Positions are tile coordinates as f32 (E4.7). Rates are medians over cap12 once the player is in the
world (from 60 s). "Tail" means bytes after the decoded fields that this file does not decode.

## P1 Player movement and state

**P1.1 Player update (type 13 reliable ordered, channel 5; type 14 is the same body sent unreliable sequenced, channel 5; type 14
not in cap12).** Client to server 156 packets (all fully decoded; 39 or 44 bytes), server to other clients in the same
form (**source only**: the server rebroadcasts the body with the sender's online id in the first field).

| P1.1 | Field | Type | Seen |
|---|---|---|---|
| a | player | i16 | slot (0) from the client; online id on the rebroadcast (**source only**) |
| b | prediction kind | u8 | 0 (132) and 1 (24); 2 is path-following and adds two f32 after `distance` (**source only**) |
| c | x, y, z | 3 x f32 | the player's position: first packet (10776.5, 9764.5, 0.0) |
| d | direction | f32 | facing angle in radians: 0.7854 (pi/4) at spawn, 2.356, -2.356 |
| e | move direction | f32 | movement angle in radians; 0.0 when not moving |
| f | speed | f32 | 2.18 in the walking packets (a constant of the player's movement speed in cap12) |
| g | distance | u8 | predicted travel in 1/8 tile; 0 except one packet with 20 (kind 1) |
| h | path target x, y | 2 x f32 | only when kind = 2 (**source only**) |
| i | flags | u16 | animation booleans: 0x4000 standing (50 packets), 0x4100 moving (106); other bits unknown |
| j | variable count | u8 | 1 (46) or 2 (110) |
| k | variables | count x (id u8, value f32) | ids: 0 idle speed (0.01), 1 walk injury (0.0), 2 walk speed (0.8) seen; the id list continues 3 to 13: delta x, delta y, attack variation x/y, target distance, auto-shoot x/y, recoil x/y, shove aim x/y (**source only**). Standing sends id 0 only, moving sends ids 1 and 2 |
| l | disconnected | bool | 0 |
| m | hit vehicle | i16 | -1 |

Length = 34 + 5 x variable count (+8 when kind = 2). Rate in the world: one packet per 0.40 s median (min 0.09 s, max
0.81 s).

**P1.2 Character state (type 87, reliable ordered, channel 0).** Sent by the client when the player's action state changes;
64 packets in cap12, all decoded.

| P1.2 | Field | Type | Seen |
|---|---|---|---|
| a | x, y, z | 3 x f32 | character position |
| b | character | i16, u8 | online id or slot (0); kind 0 unknown, 1 player, 2 zombie, 3 animal (**source only** except 1) |
| c | state | string | the state's identifier. Seen: `zombie.ai.states.IdleState` (22), `zombie.ai.states.player.PlayerMovementState` (42). The strings are the original's internal state names and are part of the wire format: a server must map them to its own states |
| d | sub-state | bool | 0 |
| e | parameters | E4.3 table | seen: `sprint` and `run`, both bool false (84 entries in 42 packets); empty in the others |
| f | events | string map (E4.6) | empty in 63 packets; one pair (`Turn180Started` with an empty value) in one |
| g | stage | i32 | 0 enter (43), 2 exit (21); 1 execute is **source only** |

**P1.3 Skill levels (type 209, client to server, reliable).** Slot u8, sneak i32, strength i32, fitness i32 (0, 5, 5 seen;
levels of the three skills the server needs for movement checks). 13 bytes. Sent once at entry (L1.17).

**P1.4 Equipped radio frequencies (type 210, client to server, reliable).** Slot u8, count i32, then count x i32 frequency.
Seen once with count 0.

**P1.5 Zombie request (type 51, client to server, reliable).** Count i16, then count x i16 online ids of zombies the
client sees but does not know (16 packets, 1 to 17 ids; one about every 3 s; ids around 19,280 to 19,301).

**P1.6 Animal request (type 61, client to server, reliable).** Deleted count i32 and that many i16; requested count i32 and
that many i16 (71 packets; deleted always 0, requested 1 to 3 ids around 10,355; about one per second). The server-to-client
form (13 packets of 370 bytes) is **not decoded**.

**P1.7 Zombie control (type 55, server to client, reliable).** Zombie online id i16, player online id i16 (6 packets of 4
bytes): which player now simulates a zombie. Seen: zombie 19,283, player 0.

## P2 Server state sent to the player

**P2.1 Body-part health (type 169, server to client, reliable ordered, channel 14).** Player online id i16, then 17 x f32 health,
one per body part in the order of the Lua-visible body part list: Hand_L, Hand_R, ForeArm_L, ForeArm_R,
UpperArm_L, UpperArm_R, Torso_Upper, Torso_Lower, Head, Neck, Groin, UpperLeg_L, UpperLeg_R, LowerLeg_L, LowerLeg_R,
Foot_L, Foot_R (the order is **source only**; the 17 values are all equal in cap12). 100.0 for all 17 in all 147 packets. Every 0.50 s.

**P2.2 Movement injuries (type 170, server to client, reliable ordered, channel 9).** Player id i16, idle speed f32 (0.01), strafe
speed f32 (1.0), walk injury f32 (0.0), walk speed f32 (0.8), run speed f32 (0.65). 37 packets, 22 bytes. Every 2 s.

**P2.3 Drug and pain effects (type 171, server to client, reliable ordered, channel 13).** Player id i16, sleeping-tablet effect f32,
sleeping-tablet delta f32, pills taken i32, beta-blocker effect f32 and delta f32, antidepressant effect f32 and delta
f32, pain effect f32 and delta f32. All 0 in cap12. 73 packets of 38 bytes, every 1 s.

**P2.4 Player damage (type 167, server to client, reliable ordered, channel 10).** Player id i16, carry-weight limit i32 (12 in cap12),
corpse-sickness rate f32 (0.0), then the body-damage save (2,350 bytes, not decoded: tail). 37 packets, every 2 s;
split in two transport pieces.

**P2.5 Player stats (type 168, reliable ordered, channel 12).** Player id i16, then the stats, nutrition and body-damage main
fields (a save format, 158 bytes, tail). 73 packets, every 1 s. **Player experience (type 172, channel 11)**: 73 packets of
84 bytes sent every 1 s; not decoded (no codec).

**P2.6 Clock sync (type 106, server to client, reliable).** Fast-forward bool, time of day f32 (hours; 9.2685 at first), nights
survived i32. 9 body bytes, every 10 s (first at 5.6 s).

**P2.7 Time sync (type 100, both ways, reliable).** Client time i64 (the client's nanosecond clock, 336,791,502,596,057 in
cap12), server time i64 (0 from the client). The server answers with both values, the second one filled in
(server clock 336,791,506,926,500, 4.33 ms later than the client's). One exchange at entry (30.4 s). 16 bytes.

**P2.8 Loaded map cells (type 39, server to client, reliable ordered, channel 4).** Slot u8, centre x i32, centre y i32 (the
player's tile), grid width u8 (13), then one bool per server map cell around the centre (9 in all four packets, 3 x 3): the
first packet all 0, then 3, 7 and 9 cells set. A cell is a block of 8 x 8 chunks (64 x 64 tiles); the packet tells the client which of the
cells around it the server has loaded. The number of flags is width squared with width = ceil((grid width - 1) x 8 / 64) + 1 and the
flags run row by row, x fastest (formula and order **source only**; 9 flags for grid width 13 seen).

**P2.9 Scoreboard (type 187; client request has no body, server answer).** Count i32, then count x (user name string, display name
string, ping i16). Answered in cap12 with 0 entries (4 bytes) and later with one entry (`pzrcapture`, `pzrcapture`, ping 0; 30 bytes).

**P2.10 Extra info (type 222, server to client, reliable).** Player id i16, role (E4.4), then 27 booleans: forced, show admin tag, zombies
don't attack, god mode, invisible, unlimited endurance, unlimited ammo, know all recipes, unlimited carry, build, farming, fishing, health,
mechanics, movables, fast-move and timed-action-instant cheats, no clip, can see all, can hear all, brush tool, loot-zombie tool, loot-log tool, animal cheat, animal
extra values, always-day cheat, debug context menu (**source only** for the names and order). Seen: the first flag 1 (forced), the other 26 flags 0, role "user".

**P2.11 Towing state (type 75).** Count i32, then count x (towed vehicle id i16, towing vehicle id i16). Empty in cap12 (4 bytes).

**P2.12 Puddles (type 192).** Wet ground f32, puddle size f32, muddy puddles f32. 12 bytes, all 0 (9 packets).

**P2.13 Climate update (type 191, server to client, reliable).** Kind u8 (0 = full state; 4 packets of 149 bytes: the climate floats,
colours and booleans, then air-mass, snow, wind and fog fields, **tail not decoded**; kinds other than 0 are **source only**).
First at 20.3 s, then at about 30, 60 and 97 s.

## P3 Map chunk streaming

The client asks for map chunks (8 x 8 tiles; chunk coordinates are tile coordinates divided by 8, so the start
(10776, 9764) is chunk (1347, 1220)) and the server answers with each chunk file compressed.

**P3.1 Chunk request list (type 41, client to server, reliable).** Count i32, then count x (request number i32, chunk x i32,
chunk y i32, CRC i64). The CRC is the checksum of the copy the client already has, or 0; **0 in all 596 requests** in
cap12. 31 lists of 9 to 40 requests (sizes 40 x6, 25, 20 x4, 13 x17, 12, 9 x2); request numbers count up from 0 without gaps (0 to 595) across
lists; chunk x 1,323 to 1,353 and y 1,214 to 1,289 in the lists seen. A repeated CRC matching the server's copy makes the server answer "not required"
(type 42, **source only**).

**P3.2 Chunk data (type 40, server to client, reliable, no channel).** Header of six i32: request number, number of pieces, piece index
(0-based), total compressed length, offset of this piece in the compressed stream, length of this piece; then the piece bytes.
A piece holds at most 1,000 bytes; pieces = ceil(total / 1000). All 596 requests were answered: 828 pieces, pieces in
order for one request, requests interleaved; 424 chunks in 1 piece, 128 in 2, 30 in 3, 12 in 4, 2 in 5 (828 pieces, 596 chunks).
The concatenated pieces are one **zlib stream** (RFC 1950, 2-byte header `78 9c`, default-level deflate; the sender uses a
low compression level and the stream inflates completely with no bytes left over in 596 of 596 chunks). Compressed total
612,793 bytes, inflated 1,885,586 bytes (3.08 to 1); inflated chunk size 1,554 to 11,725 bytes.

| P3 | Inflated chunk header (first 17 bytes) | Type | Seen |
|---|---|---|---|
| P3.3 | zero | i32 | 0 |
| P3.4 | save version | u8 | 251 in all 596 chunks (the world-save version of the pinned build) |
| P3.5 | inflated length | i32 | equals the inflated byte count in 596 of 596 |
| P3.6 | checksum | i64 | CRC-32 of the bytes from offset 17 to the end, in the low 32 bits (high 32 bits 0): equal in 596 of 596 |

The chunk body after the header (tiles, objects, zombie spawn data) is **not specified** (it is the map-chunk save
format; next spec).

**P3.7 Chunk object state request (type 216, client to server, reliable).** Count i32 (2 x the number of chunks), then pairs of
chunk x i16, chunk y i16. 51 requests, 2 to 169 chunks each (169 in the first one; 4 chunks in 12 of the requests and 9 in 9 of them), about every 0.10 s while
chunks stream. The server's answer (type 215, 87 packets, **not decoded**) carries the object state of each chunk.

## P4 World objects and Lua commands

**P4.1 Global objects, server to client (type 144, reliable ordered, channel 0).** Sub-kind u8, then:

| P4.1 | Sub-kind | Body | Seen |
|---|---|---|---|
| a | 3 object added | system string, x i32, y i32, z i8, E4.2 table (the object's fields) | 238 (farming 226, feedingTrough 11, trap 1) |
| b | 5 object updated | the same as 3 | **source only** |
| c | 4 object removed | system string, x i32, y i32, z i8 | **source only** |
| d | 1 server command | system string, command string, has-args bool, E4.2 table when true | **source only** |

The system is a Lua "global object system" name (farming, feedingTrough, trap). Each object table has fields such as
`linkedX`, `maxFeed`, `water` (f64) and `feedAmount` (a nested table). 238 packets: 42 between 26.4 and 30 s, 196 between 30 and 40 s (the initial state of every object near the player).

**P4.2 Global objects, client to server (type 144, reliable).** Slot i8 (-1 allowed), sub-kind u8 = 2, system string, command string,
has-args bool, E4.2 table. 26 packets: system `farming`, command `destroy`, args x, y, z as f64 (tile coordinates).

**P4.3 Lua client command (type 198 client to server, reliable) and server command (type 198 server to client).** Client to
server: slot i8 (-1 allowed), module string, command string, has-args bool, E4.2 table when true. Server to client: the same
without the slot. 2 packets in cap12, both from the game's own log module: module `ISLogSystem`, command `writeLog`,
args `loggerName` ("PerkLog") and `logText` ("[pzrcapture][10776,9764,0][Login][Hours Survived: 0]" and a longer skill line).
Mods use the same packet for `sendClientCommand` / `sendServerCommand`.

**P4.4 Object mod data (type 199, server to client, reliable ordered, channel 1).** (quirk Q062) Object reference (E4.5), has-data bool,
and when set an E4.1 table (the object's mod data). 452 packets, all with data, all kind-1 objects (farming plants:
`state`, `nbOfGrow`, `typeOfSeed`, `fertilizer`, `mildewLvl`, `aphidLvl`, `fliesLvl`, `slugsLvl`, `hasWeeds`, `waterLvl`,
`waterNeeded`, ... 23 entries); 467 to 508 bytes each. The client in cap12 logged
"object is null" for the objects whose tile it had not yet loaded and dropped the data: a receiver may drop data for unknown objects.

**P4.5 Object change (type 200, server to client, reliable ordered, channel 0).** Target kind u8: 0 floor/wall object (tile x, y, z as f32 and
object index i32), 3 world item (tile as f32, item id i32), 4 dead body (tile as f32, body index i32), 1 player (id i16),
2 vehicle (id i16); then change kind u8 and the change's own data. Seen: target 0 only. Change 5 (name) string (145) and change 9
(sprite) sprite id i32 + sprite name string (287, e.g. "vegetation_farming_dying_01_64"). The change-kind list has 44
entries in order (0 energy, 1 light radius, 2 containers, 3 container, 4 container temperature, 5 name, 6 replace with, 7 uses
external water, 8 empty trash, 9 sprite, 10 state, ...); those other than 5 and 9 are **source only** and not decoded (the
codec leaves their data as tail).

**P4.6 Tile object sync (type 197, server to client, reliable).** x i32, y i32, z i32, object index u8, exists u8, state u8,
then an object-specific body (tail, not decoded; 153 of 159 packets have one; 6 end after `state`). 57 bytes typical. Sent in the
initial burst (26.4 s).

**P4.7 Blood on the floor (type 94, server to client, reliable).** Position triple (E4.7), splatter type i32 (9 seen), tile triple.
28 packets of 28 bytes.

**P4.8 Remove world item (type 132, server to client, reliable ordered, channel 1).** x i32, y i32, z i8, index i16 (11 bytes, 14 packets).

**P4.9 Overlay sprite (type 211, server to client, reliable).** Object kind u8 (1 seen: world object by tile), and for kind 1 id i16, x i32,
y i32, z i8; then sprite name string and colour 4 x f32 (-1.0 each = "no tint", seen). 16 packets, e.g. "books&misc_01_58".

**P4.10 Game-entity message (type 301, both ways, reliable ordered, channel 0).** Entity net id i64 (1,100,184,627,576 seen), owner
player i16 (-1), component id i16 (-1 = the entity itself), message kind u16, then a kind-specific body (tail). Client: kind
1002 (3 packets, 14 bytes, nothing after the kind); server: kind 1001 (218 packets, 59 bytes typical, with strings such as
"Water" and "TaintedWater" in the tail). The meaning of the kinds and the body after the kind are **not decoded**.

## P5 Types seen but not decoded

Update 2026-11-05: 45, 46, 47, 48, 49, 134, 188, 269, 270, 275 and 277 from this list are decoded now, and the hit, item, chat and vehicle types were added: see [packets-second-set](packets-second-set.md).

Envelope and size only (the per-type table `packet-ids.tsv` gives reliability and channel): server to client 45 (zombie list, 27),
48 and 49 (zombie sync, 14 and 15), 61 (animal update, 13), 62 (animal update, unreliable, 237 packets, 131,919 bytes, the largest undecoded
type), 110 (meta data), 125 (add items to a container, 215 packets, 65 KB), 129 (add item to the map, 54), 172 (player experience, 73), 188 (weather),
193 (iso-region data, 20), 215 (chunk object state, 87), 218, 244, 269, 270, 275, 277, 294, 295; client to server 46 and 47 (zombie
simulation, 23 and 1), 134, 297.

## Ranges and edge cases

- A body shorter than its fixed fields is malformed; an extra byte after the last field is a tail (the stock client
  tolerates trailing bytes in several types; do not assume exact lengths where the table says "tail").
- Rebroadcasts: the server relays player updates, character states, skill levels and radio frequencies to other clients with
  the sender's online id in place of the slot (**source only**); nothing in cap12 shows it (single player).
- Packet rates above are measured with one player in a farm house; with more zombies in view type 62 (animals) and the zombie types will
  dominate (not measured).

## Randomness

None at the wire level.

## Lua-visible API

Packets 144, 198 and 199 carry `sendClientCommand`, `sendServerCommand`, `OnServerCommand`, global object systems and `getModData()`
(envelope doc, Lua-visible API). No other packet in this file is directly visible to Lua.

## Harness

`python3 tools/protocol/roundtrip.py .local/captures/cap12 --json out.json`: per type coverage table (packets, bytes, bytes
decoded, full/partial/none, mismatches), stream checks (connection details, chunk downloads: reassembly, announced
sizes, zlib inflate, chunk header and CRC). The Rust `pz-protocol` crate (step 7.1) must reproduce this table's counts on
the same capture.
