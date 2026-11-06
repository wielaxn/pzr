# Packet bodies: the second set (zombies, combat, items, chat, vehicles, weather, small packets)

Ledger ids: protocol.packets.zombies.001, protocol.packets.combat.001, protocol.packets.items.001, protocol.packets.chat.001,
protocol.packets.vehicles.001, protocol.packets.weather.001, protocol.packets.misc2.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Scope: packet types not in [packets-first-set](packets-first-set.md), decoded and re-encoded byte for byte by
`tools/protocol/packets.py` plus `tools/protocol/packets_second.py` over two kinds of capture:

- `cap12` (stock client, 4,222 game packets): the zombie, chat set-up and weather packets below.
- Twelve bot sessions recorded through the logging proxy by `tests/oracle/ownership/net_run.py` (run ids in the table of
  [simulation-ownership](simulation-ownership.md), "Runs"; captures `.local/captures/net-<run id>`). Packets the **server** wrote (relays and
  replies) are genuine server output, so they validate a layout. Packets the **bot** sent were built with the same codec, so a
  layout that only a bot sent is validated by the server accepting it (marked "accepted by the stock server" below), not by the
  re-encode alone.

`python3 tools/protocol/roundtrip.py <capture> --expect tools/protocol/expected/<capture>.json` checks the per-type counts (next section).
Layouts marked **source only** were written from the decompiled game (class E) and were not seen on the wire; the provenance entry says
which questions class E answered. Primitive types, strings and tables: [game-packet-envelope](game-packet-envelope.md) E2 to E4.

## Coverage (target for the Rust codecs)

Counts over all 13 captures (cap12 and twelve bot runs): 58,115 game packets, 36,681 fully decoded. Over cap12 alone: **3,004 of 4,222 packets (71.2%)
decode completely (was 2,909, 68.9%)** and 1,181,412 of 1,525,296 body bytes (77.5%, was 75.7%); (direction, type) pairs with a codec that decodes
something: 70 of 80 in cap12 (was 56). Over all captures 95 (direction, type) pairs have a codec that decodes something; 28 pairs seen have none yet (listed at the end).
With all codecs, cap12 gives 4,222 packets, 3,004 full, 776 partial (a decoded prefix and a tail), 442 envelope only, 80 pairs (the `SPEC_HEADLINES` the Rust parity harness will have to take over when it implements these types; until then it compares against the first-set codecs only, `roundtrip.py --codecs first`).
Per-type packet counts for each capture are stored in `tools/protocol/expected/*.json` (counts only); a codec must reach at least the `full` count
of every type with 0 re-encode differences.

| Type | Dir | Packets (all captures) | Fully | Notes |
|---|---|---|---|---|
| 45 zombie list | s2c | 534 | 534 | cap12 27 |
| 46 / 47 zombie simulation | c2s | 23 / 1 | 23 / 1 | cap12 only (a bot does not own simulation) |
| 48 / 49 zombie synchronisation | s2c | 387 / 199 | 387 / 199 | cap12 14 / 15 |
| 152 player hit | c2s / s2c | 49 / 45 | 49 / 45 | bot runs; s2c is server output |
| 159 zombie hit player | c2s / s2c | 84 / 73 | 84 / 73 | |
| 120 item transaction | c2s / s2c | 10 / 15 | 10 / 15 | |
| 125 add items to container | s2c | 4,577 | 0 (head decoded) | item list is a save format (tail) |
| 126 remove items from container | s2c | 27 | 27 | |
| 134 request items for container | c2s | 1 | 1 | cap12 |
| 81 / 82 vehicle enter / exit | both | 7+8 / 6+15 | all | |
| 19 equip | c2s / s2c | 5 / 34 | 5 / 30 | the 4 server packets with an item in hand carry a saved item (not decoded) |
| 188 weather | s2c | 23 | 23 | cap12 1 |
| 269, 270, 275, 277 chat set-up | s2c | 23, 117, 117, 23 | all | cap12: 1, 5, 5, 1 |
| 272 / 273 chat message | c2s / s2c | 35 / 25 | 27 / 11 | rest have a per-chat tail (C3) |
| 113 / 274 / 278 / 271 | | 6 / 2 / 1 / 1 | all | |
| 115 kicked, 105 timeout, 76 vehicle removed | s2c | 4, 10, 1 | all | |
| 110 meta data, 172 experience | s2c | 23, 1,828 | 110: 13 complete; 172: head only | |

## Z. Zombie packets

**Z1 Zombie list (45, server to client, unreliable).** Count i16, then count x i16 online ids: the zombies this client now owns and must
simulate (ownership: [simulation-ownership](simulation-ownership.md) Z). Whole list each time, not a delta. 523 packets, cap12 27 (median gap 3.1 s,
run 20261105T003621Z-12cd2f).

**Z2 Zombie record (inside 46, 47, 48, 49).** One zombie's state. All numbers big endian.

| Z2 | Field | Type | Present when |
|---|---|---|---|
| a | id | i16 | always |
| b | update bits | u8 | always: 1 state, 2 target, 4 prediction, 8 variables, 16 path, 32 reanimated body, 64 level, 128 grappled |
| c | x, y | 2 x f32 | always (tile coordinates) |
| d | outfit id | i32 | always |
| e | health | i16 | always (values 250 to 3,581 seen; scale **unconfirmed**: probably thousandths of the zombie's health value, which was 1.0 for a fresh spawn on the server) |
| f | walk type | u8 | always (0 to 4 and 10 to 12 seen: the walk-style names "1" to "5" and "slow1" ... in the animation data; order **source only**) |
| g | variables | i16 | bit 8: boolean animation variables as a bit set |
| h | level | u8 | bit 64: floor number |
| i | target, since seen flesh, target angle | 3 x i16 | bit 2 |
| j | direction | f32 | always: facing angle in radians |
| k | speed mod, prediction kind, real x, real y, real z | i16, u8, f32, f32, u8 | bit 4 (prediction kinds 1, 2, 7, 8 seen) |
| l | state | u8 | bit 1: the movement state's number (1, 3, 4, 8 seen; the order of the state list is **source only**: 0 idle, 1 walk toward, 2 turn alerted, 3 path find, 4 sitting, 5 hit reaction, 6 hit reaction hit, 7 thump, 8 climb fence ...) |
| m | reanimated body id | | bit 32: **source only**; the codec refuses it (error) |
| n | path goal | u8, then by goal | bit 16: goal 0 none, 1 character (player id i16), 2 or 3 location or sound (3 x f32); other goals **source only** |
| o | grappled by | i16 + string | bit 128 |
| p | skin texture index | i32 | always |

Update bit patterns seen in cap12 and the bot runs: 8 (993 records), 9, 10, 14, 25, 29. Bits 32, 64 and 128 were not seen (**source only**).

**Z3 Zombie simulation (46 unreliable, 47 reliable; client to server).** Count i16, then count x Z2. The owner sends its zombies about every 0.2 s when another
player is near and every 4 s otherwise (the server tells the client which with Z4; rates **source only**, cap12: 23 packets of 16 KB over 60 s).
**Z4 Zombie synchronisation (48 unreliable, 49 reliable; server to client).** Neighbour flag (bool), count i16, then count x Z2. The neighbour flag says another
player is close (1 in 335 of 380 type-48 packets). The server relays the owner's records to the other clients unchanged apart from what it learned
itself.

## C. Combat reports

**C1 Player hit (152, reliable ordered, channel 0).** A report of one attack with a weapon.

| C1 | Field | Type | Notes |
|---|---|---|---|
| a | player | i16 | client to server: the local player slot (0); server to client: the online id of the attacker |
| b | weapon | i32 | item id of the weapon; the unarmed fists have an id of their own |
| c | report count | u8 | then per report: |
| d | report type | i32 | 153 square, 154 object, 155 vehicle, 156 zombie, 157 player, 158 animal (the type ids of `packet-ids.tsv`). Seen: 156 and 157. 153, 154, 155, 158 **source only** |
| e | report body | | C2 (attacker head), then the target part by type |

**C2 Report body.** Attacker head: character reference (id i16, kind u8: 0 unknown, 1 player, 2 zombie, 3 animal), state flags i16 (1 dead, 2 close kill, 4 hit from
behind, 8 fall on front, 16 knocked down, 32 on floor), three reaction names (strings: character reaction, player reaction, zombie reaction), player flags i16
(1 aim at floor, 2 shove, 4 attack from behind, 8 critical hit, 16 grapple, 32 death drag-down, 64 shove stomp), charge f32, aiming level f32, combat speed f32, attack type u8
(0 bite, 1 charge, 2 default, 3 grapple grab, 4 melee stab, 5 stab to floor, 6 melee swing, 7 melee to floor, 8 miss, 9 none, 10 overhead, 11 shot, 12 shove, 13 spear stab, 14 stomp,
15 uppercut; 6 seen), attack variables, hit list. Attack variables: flags u8 (1 bare hands, 2 aim at floor, 4 close kill, 8 shove, 16 grapple), target on the
ground (a moving-object reference: kind u8, id i16, and for kinds 1, 6, 7 also x i32, y i32, z i8), charge f32, recoil delay i32, standing targets (u8 count, then hit infos),
prone targets (u8 count, hit infos). Hit info: moving-object reference, window reference (kind u8; for 1: index i16, x i32, y i32, z i8), x, y, z, dot, squared distance (5 x f32), chance i32.
After the attacker head: weapon i32 again, hits (u8 count, each: force f32, direction x f32, direction y f32, head hit u8, hit legs bool, ignore damage bool, remove knife bool, damage f32 = 20 bytes),
tracers (u8 count, each: has-end bool, has-square bool, range f32, then 3 x f32 if has-end, then x i32, y i32, z i8 if has-square). Zombie target (156): a zombie head (character reference, state
flags, three reaction strings, zombie flags i16 (1 stagger back, 2 fake dead, 4 become crawler, 8 crawling, 16 knife death, 32 jaw stab, 64 attack did damage), attack outcome string, attack position
string), then a fall (x f32, y f32, z i8, direction f32). Player target (157): a full attacker body for the victim, then the fall. Square (153): 3 x f32. Object (154): 3 x f32 and an object index i32.
Vehicle (155): vehicle id i16. All byte-exact for 156 and 157 on 94 packets; the bot-built ones were accepted by the stock server (an effect on the zombie or player was measured for 156 and 157, run
20261105T001518Z-882038, 20261105T001818Z-a69f68); the server's own output (45 packets to the second bot) re-encodes without difference.

**C3 What the server changes before it relays a hit report** (the other bot's copy against the first bot's packet, same run). The relay goes to the other clients that are
near the attacker, not to the attacker; the attacker's player field becomes its online id. Changed: player flags bit 4 (attack from behind) set by the server (0 became 4 in 22 of 36 matched pairs, unchanged in 14);
every hit's `damage` becomes the server's own value when the target is a player or when the claimed value was outside 0 to 200 (examples: client 0.0 became 0.1169, 250.0 became 0.6948, -5.0 became 0.6718);
unchanged when the target is a zombie and the claim is within 0 to 200 (50.0 stays 50.0); for a player target the fall position becomes the victim's real position (10643.5, 9400.5 for 0.0, 0.0).
A report the server rejects for range or ammunition is still relayed, as an empty report list: player i16, weapon i32, count 0 (7 bytes) (9 of 9 such rejections in run 20261105T002310Z-50b029; a report naming a weapon the server cannot find is dropped with no relay, 2 cases; accept and reject rules in [anti-cheat](anti-cheat.md)).

**C4 Zombie bites player (159, reliable ordered).** Sent by the client that owns the zombie. Body: a zombie head (as in C2), the victim as an attacker body (C2), bite flags i16
(1 eating body target, 2 attack did damage, 4 bite defended, 8 scratch, 16 laceration), hit direction f32, hit reaction string ("Bite" seen), body part u8 (index in the body part
list of [packets-first-set](packets-first-set.md) P2.1). The server relays it unchanged (73 of 73 relayed packets are byte-equal to a packet a bot sent). What the server does with it: [simulation-ownership](simulation-ownership.md) D3.

## I. Containers and items

**I1 Container reference.** Type u8, then by type: 0 undefined (nothing more); 7 player inventory (player slot i16); 8 bag in the inventory (player i16, bag item id i32); 9 floor (x i32, y i32, z i8,
u8 count of extra squares, then that many x i32, y i32); 1 dead body (x, y, z, corpse index i16); 2 world item (x, y, z, item id i32); 3 object, no container index (x, y, z, object index i16);
4 object container (x, y, z, object index i16, container index i16); 5 container inside a vehicle part (x, y, z, vehicle id i16, part index i16, item id i32); 6 vehicle part (x, y, z, vehicle id i16, part index i16).
Seen: 4 (cap12, 215 + 1 packets), 7, 8, 9, 2 (bot runs). The player in 7 and 8 is the sender's local slot when sent by a client and the online id when sent by the server (**source only** for the server form).

**I2 Item transaction (120, reliable ordered, channel 1).** Id u8, state u8 (0 reject, 1 request, 2 accept, 3 done). Unless rejected: player i16, entry count i32, then per entry: item id i32 (-1 when the item is
named by its floor object), source container (I1), destination container (I1); then flags u8 (1 extra string follows, 2 direction u8 follows, 4 duration i64 milliseconds follows, 8 offset 3 x f32 follows).
Client to server: state 1. Server to client: state 2 straight away (with the duration), state 3 when done, or state 0 (just id and state) on rejection. 25 packets, all decoded; the 10 bot requests were accepted
(runs 20261105T003037Z-99ad47). Rules: [anti-cheat](anti-cheat.md) section T.

**I3 Add items to container (125, server to client, reliable ordered, channel 1).** Container reference (I1), then the items in the item-list save format (counts of identical items, item saves): **not
decoded** (tail), 4,577 packets. cap12's 215 are all type-4 containers. **I4 Remove items (126, server to client, channel 1):** container reference, count i16, that many item ids i32 (24 packets).
**I5 Request items for a container (134, client to server, reliable):** player slot i16, container reference. Sent when the player opens a container nobody opened yet; the server fills it with loot and answers with 125 to the nearby clients (source: class E read; 1 packet in cap12).

**I6 Equip (19).** Client to server: player slot i16, primary item id i32, secondary item id i32 (-1 empty; the same id twice = a two-handed item); 5 bot packets, accepted by the stock server (run 20261105T004403Z-dbba15). Server to client: player
online id i16, then per hand a status u8 (0 empty, 1 item, 2 same as primary) and for status 1 a saved item with its size and a visual flag (**not decoded**). 34 packets: 30 with both hands empty (4 bytes), 4 with an item in hand (the equip run: a bat, an axe held in both hands).

## V. Vehicles

**V1 Enter (81), exit (82), switch seat (83), all reliable ordered, both directions, the same body.** Vehicle id i16, player i16 (the sender's local slot when client to server; the online id when
the server relays), seat i32 (switch seat: seat from i32, seat to i32). 81 and 82 decoded on 36 packets (client 13, server 23); 83 **source only**. **V2 Vehicle removed (76):** vehicle id i16 (1 packet).
**V3 Vehicle update (70, server to client):** 27 bytes in the captures (vehicle id i16 first; then fields not yet explained): **not decoded**, 2,662 packets (about once a second per vehicle in view).

## W. Time and weather

**W1 Weather (188, server to client, reliable).** Dawn hour u8, dusk hour u8, thunder day bool, moon phase f32, ambient minimum f32, ambient maximum f32, view distance minimum f32, view distance maximum f32,
weather name string ("sunny" seen), then the erosion clock: epoch ticks i32, ticks i32, epoch i32, snow fraction u8, snow fraction yesterday u8, time of day f32. 48 bytes with "sunny". One per session, at world entry (18 packets).
Clock sync (106) and climate (191, partial) are in [packets-first-set](packets-first-set.md) P2.6, P2.13; their timing from a standing bot over 70 s: 106 every 10.0 s, 191 every 37.5 s (median), 192 every 10.0 s
(run 20261105T003621Z-12cd2f).

## H. Chat

**H1 Chat set-up (server to client, reliable).** Init (269): tab count i16, then per tab: tab id u16, title key string. Join (270): chat type i32 (0 general, 1 whisper, 2 say, 3 shout, 4 faction, 5 safehouse, 6 radio, 7 admin, 8 server),
tab id u16, chat id i32, custom-settings bool, and if set the settings: unique bool, text colour 4 x f32, font name string, bold, images, chat icons, colours, fonts, bbcode, equal line heights, show author, show timestamp, show title (10 bools),
range f32, has-zombie-range bool, [zombie range f32]; for a whisper chat then the two member names (strings). Add tab (275): tab id u16. Remove tab (276): tab id u16 (**source only**). Leave chat (271): chat id i32, chat type i32 (1 packet).
Connected (277): empty. Player not found (278): the name searched (string). Chat ids in a fresh server: general 0, say 1, shout 2, radio 3, server 5 (the ids are handed out in this order; whisper chats get the next number, 6 seen); a client must use the id from its own join packet.
Settings seen: say range 30.0 and zombie range 15.0; shout range 60.0 (zombie range -1.0); the other chats range -1.0 (no limit) (run 20261105T003910Z-28027d).
**H2 Chat message (272 client to server, 273 server to client, reliable).** Chat id i32, author name string, text string; then a per-chat tail: general chat one bool (sent by Discord), server chat two bools (alert, author is the server), the others nothing.
**H3 Start private chat (274, client to server):** author name string, other player's name string. **H4 Command (113, client to server, reliable ordered):** the typed line including the leading slash as a string; the answer is a server-chat
message (273, chat 5, author "Server"). Rules: [anti-cheat](anti-cheat.md) section H.

## M. Small packets

**M1 Kicked (115, server to client, reliable):** description key string, reason key string (the kick of a cheating bot, 4 packets: description `UI_Policy_Kick`). **M2 Player timeout (105, server to client):** online id i16 (10). **M3 Teleport
(223, both ways):** player online id i16, x, y, z f32; the server sends it to move a client; a client may send it only with the teleport capability: **source only**. **M4 Meta data (110, server to client):** counts of safehouses, non-PvP zones, factions and
designation zones (4 x i32), each followed by that many saves (tail); 13 of 23 packets have all counts 0 and no tail. **M5 Player experience (172, server to client, reliable ordered, channel 11):** player id i16, then the experience save (tail),
every 1.0 s per player (median, run 20261105T003621Z-12cd2f).

## Types seen with no codec yet (28)

Server to client: 16, 17, 18 (player visuals and clothing), 23, 53 (zombie death), 61, 62 (animals), 70 (vehicle update), 99, 129 (add item to map: item save), 131 (add corpse), 136, 137, 151, 177, 180, 183, 193 (iso regions), 201, 205 (item sprite),
209, 210 (skills and radio frequencies as the server relays them), 215 (chunk object state), 218 (fishing data), 244 (zone sync), 294, 295 (radio); client to server 297. Several carry item or object saves (the next spec: the item save format).

## Not specified (open)

The item save format (needed for 125, 129, 19 server form); the vehicle update and full update; animals; the body-damage save (167, 168). Types 153, 154, 155, 158, 83, 223, 276 are written from class E only.

## Randomness

None at the wire level; the server-side random choices that these packets trigger are in [simulation-ownership](simulation-ownership.md).

## Lua-visible API

The chat set-up and messages back the game's chat manager (no direct API in the shipped Lua list); 113 backs the chat window's slash commands. `sendClientCommand`/`sendServerCommand` are in the first set.

## Harness

`python3 tools/protocol/roundtrip.py <capture> --expect tools/protocol/expected/<capture>.json`. The bot runs: `python3 tests/oracle/ownership/net_run.py PHASE...` (phases `hitzombie`, `hitplayer`, `bite`, `bite2`, `antihit`, `speed`, `items`, `vehicle`, `chat`, `chat2`, `passive`).
